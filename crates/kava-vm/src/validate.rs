use kava_lower::{
    ArrayRef, Cond, FuncId, LowerArg, LowerFunc, LowerParam, LowerProgram, Op, Stmt, ValueFmt,
    ValueId, Var,
};
use kava_vocab::{Id, IntegerType, Relation, ScalarType};

use crate::codec::DecodeError;

/// True when a `ValueId` of type `from` can flow into a slot/operand of type `to`
/// (exact match or kava's zero-cost integer widening).
fn can_assign(from: ScalarType, to: ScalarType) -> bool {
    from.can_assign_to(to)
}

pub(crate) fn fits_scalar_bits(ty: ScalarType, bits: u64) -> bool {
    match ty {
        ScalarType::Int(IntegerType::U8) => bits <= u64::from(u8::MAX),
        ScalarType::Int(IntegerType::U32) => bits <= u64::from(u32::MAX),
        ScalarType::Int(IntegerType::I32) => {
            let signed = bits as i64;
            signed >= i64::from(i32::MIN) && signed <= i64::from(i32::MAX)
        }
        ScalarType::Int(IntegerType::U64 | IntegerType::I64) | ScalarType::F64 => true,
    }
}

struct ValidateCtx<'a> {
    string_count: usize,
    global_types: &'a [ScalarType],
    local_types: &'a [ScalarType],
    value_types: &'a [ScalarType],
    funcs: &'a [LowerFunc],
    /// `None` in `main` (returns forbidden); `Some(ret_tys)` inside a function.
    func_ret_tys: Option<&'a [ScalarType]>,
    global_array_tys: &'a mut [Option<ScalarType>],
    param_array_tys: &'a mut [Option<ScalarType>],
    at_byte: usize,
}

impl ValidateCtx<'_> {
    fn check_array_elem_ty(
        &mut self,
        array: ArrayRef,
        elem_ty: ScalarType,
    ) -> Result<(), DecodeError> {
        let slot = match array {
            ArrayRef::Global(id) => &mut self.global_array_tys[id.index()],
            ArrayRef::Param(id) => &mut self.param_array_tys[id.index()],
        };
        match *slot {
            Some(prev) if prev != elem_ty => Err(self.err()),
            Some(_) => Ok(()),
            None => {
                *slot = Some(elem_ty);
                Ok(())
            }
        }
    }

    fn err(&self) -> DecodeError {
        DecodeError {
            at_byte: self.at_byte,
        }
    }

    fn val_ty(&self, v: ValueId) -> ScalarType {
        self.value_types[v.index()]
    }

    fn var_ty(&self, var: Var) -> ScalarType {
        match var {
            Var::Global(g) => self.global_types[g.index()],
            Var::Local(l) => self.local_types[l.index()],
        }
    }

    fn check_val(&self, v: ValueId, want: ScalarType) -> Result<(), DecodeError> {
        if can_assign(self.val_ty(v), want) {
            Ok(())
        } else {
            Err(self.err())
        }
    }

    fn check_cond(&self, cond: &Cond) -> Result<(), DecodeError> {
        match *cond {
            Cond::Compare {
                ty, left, right, ..
            } => {
                self.check_val(left, ty)?;
                self.check_val(right, ty)
            }
            Cond::StringEq { left, right, .. } => {
                let u64_ty = ScalarType::Int(IntegerType::U64);
                if self.val_ty(left) != u64_ty || self.val_ty(right) != u64_ty {
                    return Err(self.err());
                }
                Ok(())
            }
        }
    }

    fn check_call_args(&self, func: FuncId, args: &[LowerArg]) -> Result<&LowerFunc, DecodeError> {
        let f = &self.funcs[func.index()];
        if args.len() != f.params.len() {
            return Err(self.err());
        }
        for (slot, arg) in f.params.iter().zip(args) {
            match (slot, arg) {
                (LowerParam::Scalar(local), LowerArg::Scalar(v)) => {
                    self.check_val(*v, f.local_types[local.index()])?;
                }
                (LowerParam::Array(_), LowerArg::ArrayHandle(v))
                | (LowerParam::SlotArray(_), LowerArg::SlotArrayHandle(v)) => {
                    self.check_val(*v, ScalarType::Int(IntegerType::U64))?;
                }
                (LowerParam::Slot(_), LowerArg::Slot { .. }) => {}
                (
                    LowerParam::Scalar(_),
                    LowerArg::ArrayHandle(_)
                    | LowerArg::Slot { .. }
                    | LowerArg::SlotArrayHandle(_),
                )
                | (
                    LowerParam::Array(_),
                    LowerArg::Scalar(_) | LowerArg::Slot { .. } | LowerArg::SlotArrayHandle(_),
                )
                | (
                    LowerParam::Slot(_),
                    LowerArg::Scalar(_) | LowerArg::ArrayHandle(_) | LowerArg::SlotArrayHandle(_),
                )
                | (
                    LowerParam::SlotArray(_),
                    LowerArg::Scalar(_) | LowerArg::ArrayHandle(_) | LowerArg::Slot { .. },
                ) => return Err(self.err()),
            }
        }
        Ok(f)
    }

    fn check_call(
        &self,
        func: FuncId,
        args: &[LowerArg],
        dsts: &[ValueId],
    ) -> Result<(), DecodeError> {
        let f = self.check_call_args(func, args)?;
        if f.ret_slot_words.is_some() || dsts.len() != f.ret_tys.len() {
            return Err(self.err());
        }
        for (&d, &rt) in dsts.iter().zip(&f.ret_tys) {
            if !can_assign(rt, self.val_ty(d)) {
                return Err(self.err());
            }
        }
        Ok(())
    }

    fn validate_stmts(&mut self, stmts: &[Stmt]) -> Result<(), DecodeError> {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u64_ty = ScalarType::Int(IntegerType::U64);
        for s in stmts {
            match s {
                Stmt::Def(v, op) => match op {
                    Op::ConstBits(bits) => {
                        if !fits_scalar_bits(self.val_ty(*v), *bits) {
                            return Err(self.err());
                        }
                    }
                    Op::ConstString(idx) => {
                        if self.val_ty(*v) != u64_ty || (*idx as usize) >= self.string_count {
                            return Err(self.err());
                        }
                    }
                    Op::StringConcat { left, right } => {
                        if self.val_ty(*v) != u64_ty
                            || self.val_ty(*left) != u64_ty
                            || self.val_ty(*right) != u64_ty
                        {
                            return Err(self.err());
                        }
                    }
                    Op::StringLen(s) => {
                        if self.val_ty(*v) != i64_ty || self.val_ty(*s) != u64_ty {
                            return Err(self.err());
                        }
                    }
                    Op::ToString { fmt, value } => {
                        if self.val_ty(*v) != u64_ty {
                            return Err(self.err());
                        }
                        self.check_val(*value, fmt.scalar_type())?;
                    }
                    Op::LoadVar(var) => {
                        if !can_assign(self.var_ty(*var), self.val_ty(*v)) {
                            return Err(self.err());
                        }
                    }
                    Op::Binary {
                        ty, left, right, ..
                    } => {
                        let it = ScalarType::Int(*ty);
                        if self.val_ty(*v) != it {
                            return Err(self.err());
                        }
                        self.check_val(*left, it)?;
                        self.check_val(*right, it)?;
                    }
                    Op::F64Binary { left, right, .. } => {
                        if self.val_ty(*v) != ScalarType::F64 {
                            return Err(self.err());
                        }
                        self.check_val(*left, ScalarType::F64)?;
                        self.check_val(*right, ScalarType::F64)?;
                    }
                    Op::F64Negate(x) | Op::Sqrt(x) => {
                        if self.val_ty(*v) != ScalarType::F64 {
                            return Err(self.err());
                        }
                        self.check_val(*x, ScalarType::F64)?;
                    }
                    Op::ToF64 { from, value } => {
                        if self.val_ty(*v) != ScalarType::F64 {
                            return Err(self.err());
                        }
                        self.check_val(*value, ScalarType::Int(*from))?;
                    }
                    Op::RoundToI64 { value, .. } => {
                        if self.val_ty(*v) != i64_ty {
                            return Err(self.err());
                        }
                        self.check_val(*value, ScalarType::F64)?;
                    }
                    Op::RoundToU8 { value } => {
                        if self.val_ty(*v) != ScalarType::Int(kava_vocab::IntegerType::U8) {
                            return Err(self.err());
                        }
                        self.check_val(*value, ScalarType::F64)?;
                    }
                    Op::ArrayGet {
                        array,
                        elem_ty,
                        index,
                        ..
                    } => {
                        self.check_array_elem_ty(*array, *elem_ty)?;
                        if self.val_ty(*v) != *elem_ty {
                            return Err(self.err());
                        }
                        self.check_val(*index, i64_ty)?;
                    }
                    Op::ArrayLen(_) => {
                        if self.val_ty(*v) != i64_ty {
                            return Err(self.err());
                        }
                    }
                    Op::ArrayHandle(_) | Op::SlotArrayHandle(_) => {
                        if self.val_ty(*v) != u64_ty {
                            return Err(self.err());
                        }
                    }
                    Op::SlotGetWord { ty, .. } => {
                        if !can_assign(*ty, self.val_ty(*v)) {
                            return Err(self.err());
                        }
                    }
                    Op::SlotArrayGetWord { index, ty, .. } => {
                        self.check_val(*index, i64_ty)?;
                        if !can_assign(*ty, self.val_ty(*v)) {
                            return Err(self.err());
                        }
                    }
                    Op::SlotArrayLen(_) => {
                        if self.val_ty(*v) != i64_ty {
                            return Err(self.err());
                        }
                    }
                    Op::Call { func, args } => self.check_call(*func, args, &[*v])?,
                },
                Stmt::InitArray {
                    id,
                    elem_ty,
                    elements,
                } => {
                    self.check_array_elem_ty(ArrayRef::Global(*id), *elem_ty)?;
                    for &e in elements {
                        self.check_val(e, *elem_ty)?;
                    }
                }
                Stmt::ArraySet {
                    array,
                    elem_ty,
                    index,
                    value,
                    ..
                } => {
                    self.check_array_elem_ty(*array, *elem_ty)?;
                    self.check_val(*index, i64_ty)?;
                    self.check_val(*value, *elem_ty)?;
                }
                Stmt::ArrayPush {
                    array,
                    elem_ty,
                    value,
                } => {
                    self.check_array_elem_ty(*array, *elem_ty)?;
                    self.check_val(*value, *elem_ty)?;
                }
                Stmt::ArrayPop { array, elem_ty, .. } | Stmt::ArrayClear { array, elem_ty } => {
                    self.check_array_elem_ty(*array, *elem_ty)?;
                }
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    self.check_cond(cond)?;
                    self.validate_stmts(then_stmts)?;
                    self.validate_stmts(else_stmts)?;
                    let dst_ty = self.val_ty(*dst);
                    self.check_val(*then_result, dst_ty)?;
                    self.check_val(*else_result, dst_ty)?;
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    self.check_cond(cond)?;
                    self.validate_stmts(then_stmts)?;
                    self.validate_stmts(else_stmts)?;
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    ..
                } => {
                    self.validate_stmts(cond_stmts)?;
                    self.check_cond(cond)?;
                    self.validate_stmts(body)?;
                }
                Stmt::Expect {
                    rel,
                    fmt,
                    left,
                    right,
                    ..
                } => match *fmt {
                    ValueFmt::String => {
                        if !matches!(rel, Relation::Equal | Relation::NotEqual)
                            || self.val_ty(*left) != u64_ty
                            || self.val_ty(*right) != u64_ty
                        {
                            return Err(self.err());
                        }
                    }
                    ValueFmt::Enum(_) => {
                        if !matches!(rel, Relation::Equal | Relation::NotEqual) {
                            return Err(self.err());
                        }
                        let ty = fmt.scalar_type();
                        self.check_val(*left, ty)?;
                        self.check_val(*right, ty)?;
                    }
                    ValueFmt::Scalar(ty) => {
                        self.check_val(*left, ty)?;
                        self.check_val(*right, ty)?;
                    }
                },
                Stmt::Fail { msg, .. } => {
                    if self.val_ty(*msg) != u64_ty {
                        return Err(self.err());
                    }
                }
                Stmt::StoreVar(var, val) => {
                    self.check_val(*val, self.var_ty(*var))?;
                }
                Stmt::Return(vals) => match self.func_ret_tys {
                    Some(ret_tys) if vals.len() == ret_tys.len() => {
                        for (&v, &rt) in vals.iter().zip(ret_tys) {
                            self.check_val(v, rt)?;
                        }
                    }
                    Some(_) | None => return Err(self.err()),
                },
                Stmt::Break | Stmt::Continue => {}
                Stmt::CallVoid { func, args } => self.check_call(*func, args, &[])?,
                Stmt::CallMulti { dsts, func, args } => {
                    if dsts.len() < 2 {
                        return Err(self.err());
                    }
                    self.check_call(*func, args, dsts)?;
                }
                Stmt::Print { fmt, value, .. } => {
                    if *fmt == ValueFmt::String {
                        if self.val_ty(*value) != u64_ty {
                            return Err(self.err());
                        }
                    } else {
                        self.check_val(*value, fmt.scalar_type())?;
                    }
                }
                Stmt::Line { x1, y1, x2, y2 } => {
                    for &v in [x1, y1, x2, y2].iter() {
                        self.check_val(*v, ScalarType::F64)?;
                    }
                }
                Stmt::WriteBin { kind, value } => {
                    self.check_val(*value, kind.expected_scalar_type())?;
                }
                Stmt::WriteFlush
                | Stmt::SlotCopy { .. }
                | Stmt::SlotSetWord { .. }
                | Stmt::SlotZero { .. }
                | Stmt::InitSlotArray { .. }
                | Stmt::SlotArrayPush { .. }
                | Stmt::SlotArrayPop { .. }
                | Stmt::SlotArrayClear { .. } => {}
                Stmt::SlotArrayGet { index, .. } | Stmt::SlotArraySet { index, .. } => {
                    self.check_val(*index, i64_ty)?;
                }
                Stmt::CallSlot { func, args, .. } => {
                    let f = self.check_call_args(*func, args)?;
                    if f.ret_slot_words.is_none() {
                        return Err(self.err());
                    }
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn validate_program(program: &LowerProgram, at_byte: usize) -> Result<(), DecodeError> {
    kava_lower::verify(program).map_err(|_| DecodeError { at_byte })?;
    let mut global_array_tys: Vec<Option<ScalarType>> = vec![None; program.array_count];
    let mut func_param_array_tys: Vec<Vec<Option<ScalarType>>> = program
        .funcs
        .iter()
        .map(|f| vec![None; f.array_param_count])
        .collect();
    for (fi, func) in program.funcs.iter().enumerate() {
        let mut vctx = ValidateCtx {
            string_count: program.strings.len(),
            global_types: &program.global_types,
            local_types: &func.local_types,
            value_types: &func.value_types,
            funcs: &program.funcs,
            func_ret_tys: Some(&func.ret_tys),
            global_array_tys: &mut global_array_tys,
            param_array_tys: &mut func_param_array_tys[fi],
            at_byte,
        };
        vctx.validate_stmts(&func.body)?;
    }
    let mut main_param_tys = Vec::new();
    let mut main_vctx = ValidateCtx {
        string_count: program.strings.len(),
        global_types: &program.global_types,
        local_types: &[],
        value_types: &program.main_value_types,
        funcs: &program.funcs,
        func_ret_tys: None,
        global_array_tys: &mut global_array_tys,
        param_array_tys: &mut main_param_tys,
        at_byte,
    };
    main_vctx.validate_stmts(&program.stmts)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_lower::{ArrayGlobalId, BoundsCheck};

    #[test]
    fn rejects_mismatched_array_element_types() {
        let g0 = ArrayGlobalId::from_index(0);
        let v0 = ValueId::from_index(0);
        let v1 = ValueId::from_index(1);
        let v2 = ValueId::from_index(2);
        let prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 1,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![],
            exports: vec![],
            main_value_types: vec![
                ScalarType::F64,
                ScalarType::Int(IntegerType::I64),
                ScalarType::Int(IntegerType::U8),
            ],
            stmts: vec![
                Stmt::Def(v0, Op::ConstBits(0x7ff8_0000_0000_0000)),
                Stmt::InitArray {
                    id: g0,
                    elem_ty: ScalarType::F64,
                    elements: vec![v0],
                },
                Stmt::Def(v1, Op::ConstBits(0)),
                Stmt::Def(
                    v2,
                    Op::ArrayGet {
                        array: ArrayRef::Global(g0),
                        elem_ty: ScalarType::Int(IntegerType::U8),
                        index: v1,
                        bounds: BoundsCheck::Checked,
                    },
                ),
            ],
        };
        assert!(validate_program(&prog, 0).is_err());
    }
}
