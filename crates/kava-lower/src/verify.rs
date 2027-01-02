use kava_vocab::{Id, PrimaryMap, HEAP_BUDGET, MAX_STMT_NESTING, SLOT_STACK_BYTES};

use crate::{
    ArrayRef, Cond, LowerArg, LowerParam, LowerProgram, Op, SlotArrayLayout, SlotArrayParamId,
    SlotArrayRef, SlotLocalId, SlotParamId, SlotRef, Stmt, ValueFmt, ValueId, Var,
};

fn check_id_bounds<I: Id>(ctx: &str, label: &str, id: I, count: usize) -> Result<usize, String> {
    let i = id.index();
    if i >= count {
        return Err(format!("{ctx}: {label} {i} out of range (count {count})"));
    }
    Ok(i)
}

pub(crate) fn slice_get<I: Id, T>(slice: &[T], id: I) -> Option<&T> {
    slice.get(id.index())
}

enum SlotStmtRef<'a> {
    Copy {
        dst: SlotRef,
        dst_off: u32,
        src: SlotRef,
        src_off: u32,
        len: u32,
    },
    SetWord {
        dst: SlotRef,
        offset: u32,
        value: ValueId,
    },
    Zero {
        dst: SlotRef,
        offset: u32,
        len: u32,
    },
    InitArray {
        id: crate::SlotArrayGlobalId,
        layout: SlotArrayLayout,
    },
    ArrayGet {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
        index: ValueId,
        src_off: u32,
        dst: SlotRef,
        dst_off: u32,
        len: u32,
    },
    ArraySet {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
        index: ValueId,
        src: SlotRef,
        src_off: u32,
    },
    ArrayPush {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
        src: SlotRef,
        src_off: u32,
    },
    ArrayPopOrClear {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
    },
    CallSlot {
        func: crate::FuncId,
        args: &'a [LowerArg],
        ret_dst: SlotRef,
        ret_dst_off: u32,
    },
}

fn check_layout(ctx: &str, label: &str, layout: SlotArrayLayout) -> Result<(), String> {
    if layout.elem_words == 0 {
        return Err(format!("{ctx}: {label} has elem_words == 0"));
    }
    let max_bytes = u64::from(layout.elem_words) * 8;
    if layout.elem_byte_size < layout.elem_words || u64::from(layout.elem_byte_size) > max_bytes {
        return Err(format!(
            "{ctx}: {label} has invalid elem_byte_size {} for elem_words {}",
            layout.elem_byte_size, layout.elem_words
        ));
    }
    Ok(())
}

struct Scope<'a> {
    ctx: &'a str,
    program: &'a LowerProgram,
    local_count: Option<usize>,
    array_param_count: usize,
    slot_local_words: Option<&'a PrimaryMap<SlotLocalId, u32>>,
    slot_param_words: Option<&'a PrimaryMap<SlotParamId, u32>>,
    slot_array_param_layouts: Option<&'a PrimaryMap<SlotArrayParamId, SlotArrayLayout>>,
    ret_slot_words: Option<u32>,
    ret_tys: Option<&'a [kava_vocab::ScalarType]>,
    value_types: &'a [kava_vocab::ScalarType],
    defined_ever: Vec<bool>,
    in_loop: bool,
}

impl Scope<'_> {
    fn check_val(&self, v: ValueId, in_scope: &[bool]) -> Result<(), String> {
        let i = check_id_bounds(self.ctx, "ValueId", v, self.value_types.len())?;
        if !in_scope[i] {
            return Err(format!(
                "{}: ValueId {} used before definition in dominating scope",
                self.ctx, i
            ));
        }
        Ok(())
    }

    fn define_val(&mut self, v: ValueId, in_scope: &mut [bool]) -> Result<(), String> {
        let i = check_id_bounds(self.ctx, "defined ValueId", v, self.value_types.len())?;
        if self.defined_ever[i] {
            return Err(format!(
                "{}: ValueId {} defined more than once (SSA violated)",
                self.ctx, i
            ));
        }
        self.defined_ever[i] = true;
        in_scope[i] = true;
        Ok(())
    }

    fn check_var(&self, var: Var) -> Result<(), String> {
        match var {
            Var::Global(g) => {
                check_id_bounds(self.ctx, "GlobalId", g, self.program.global_count())?;
            }
            Var::Local(l) => match self.local_count {
                Some(n) => {
                    check_id_bounds(self.ctx, "LocalId", l, n)?;
                }
                None => {
                    return Err(format!("{}: {:?} used in main", self.ctx, l));
                }
            },
        }
        Ok(())
    }

    fn check_array(&self, array: ArrayRef) -> Result<(), String> {
        match array {
            ArrayRef::Global(id) => {
                check_id_bounds(self.ctx, "ArrayGlobalId", id, self.program.array_count)?;
            }
            ArrayRef::Param(id) => {
                check_id_bounds(self.ctx, "ArrayParamId", id, self.array_param_count)?;
            }
        }
        Ok(())
    }

    fn slot_words(&self, slot: SlotRef, write: bool) -> Result<u32, String> {
        match slot {
            SlotRef::Global(sg) => slice_get(self.program.slot_global_words.as_slice(), sg)
                .copied()
                .ok_or_else(|| format!("{}: {:?} out of range", self.ctx, sg)),
            SlotRef::Local(sl) => self
                .slot_local_words
                .and_then(|m| slice_get(m.as_slice(), sl).copied())
                .ok_or_else(|| format!("{}: {:?} invalid or used in main", self.ctx, sl)),
            SlotRef::Param(sp) => {
                if write {
                    return Err(format!("{}: cannot write read-only {:?}", self.ctx, sp));
                }
                self.slot_param_words
                    .and_then(|m| slice_get(m.as_slice(), sp).copied())
                    .ok_or_else(|| format!("{}: {:?} invalid or used in main", self.ctx, sp))
            }
            SlotRef::Ret => {
                if !write {
                    return Err(format!("{}: cannot read write-only SlotRef::Ret", self.ctx));
                }
                self.ret_slot_words
                    .ok_or_else(|| format!("{}: SlotRef::Ret used without ret_slot_words", self.ctx))
            }
        }
    }

    fn check_slot_range(
        &self,
        slot: SlotRef,
        offset: u32,
        len: u32,
        write: bool,
    ) -> Result<(), String> {
        let total = self.slot_words(slot, write)?;
        match offset.checked_add(len) {
            Some(end) if end <= total => Ok(()),
            _ => Err(format!(
                "{}: slot range [{offset}..+{len}) out of bounds for {:?} (words {total})",
                self.ctx, slot
            )),
        }
    }

    fn slot_array_layout(&self, array: SlotArrayRef) -> Result<SlotArrayLayout, String> {
        match array {
            SlotArrayRef::Global(id) => slice_get(self.program.slot_array_layouts.as_slice(), id)
                .copied()
                .ok_or_else(|| format!("{}: {:?} out of range", self.ctx, id)),
            SlotArrayRef::Param(id) => self
                .slot_array_param_layouts
                .and_then(|m| slice_get(m.as_slice(), id).copied())
                .ok_or_else(|| format!("{}: {:?} invalid or used in main", self.ctx, id)),
        }
    }

    fn check_slot_array(
        &self,
        array: SlotArrayRef,
        layout: SlotArrayLayout,
    ) -> Result<(), String> {
        let declared = self.slot_array_layout(array)?;
        if declared != layout {
            return Err(format!(
                "{}: {:?} layout {:?} mismatches declared {:?}",
                self.ctx, array, layout, declared
            ));
        }
        Ok(())
    }

    fn check_fmt(&self, fmt: ValueFmt) -> Result<(), String> {
        if let ValueFmt::Enum(idx) = fmt {
            if (idx as usize) >= self.program.enum_tables.len() {
                return Err(format!(
                    "{}: enum table {} out of range (count {})",
                    self.ctx,
                    idx,
                    self.program.enum_tables.len()
                ));
            }
        }
        Ok(())
    }

    fn check_cond(&self, cond: &Cond, in_scope: &[bool]) -> Result<(), String> {
        let (l, r) = cond.operands();
        self.check_val(l, in_scope)?;
        self.check_val(r, in_scope)
    }

    fn check_call_args(
        &self,
        func: crate::FuncId,
        args: &[LowerArg],
        in_scope: &[bool],
    ) -> Result<&crate::LowerFunc, String> {
        let fidx = check_id_bounds(self.ctx, "FuncId", func, self.program.funcs.len())?;
        let callee = &self.program.funcs[fidx];
        if args.len() != callee.params.len() {
            return Err(format!(
                "{}: call to func#{} has {} args, expected {}",
                self.ctx,
                fidx,
                args.len(),
                callee.params.len()
            ));
        }
        for (param, arg) in callee.params.iter().zip(args.iter()) {
            match (*param, *arg) {
                (LowerParam::Scalar(_), LowerArg::Scalar(v))
                | (LowerParam::Array(_), LowerArg::ArrayHandle(v))
                | (LowerParam::SlotArray(_), LowerArg::SlotArrayHandle(v)) => {
                    self.check_val(v, in_scope)?;
                }
                (LowerParam::Slot(sp), LowerArg::Slot { slot, offset }) => {
                    let words = *callee.slot_param_words.get(sp);
                    self.check_slot_range(slot, offset, words, false)?;
                }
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
                ) => {
                    return Err(format!(
                        "{}: call to func#{} arg {:?} mismatches param {:?}",
                        self.ctx, fidx, arg, param
                    ));
                }
            }
        }
        Ok(callee)
    }

    #[inline(never)]
    fn check_def_op(&mut self, v: ValueId, op: &Op, in_scope: &mut [bool]) -> Result<(), String> {
        match op {
            Op::ConstBits(_) => {}
            Op::ConstString(idx) => {
                if (*idx as usize) >= self.program.strings.len() {
                    return Err(format!(
                        "{}: ConstString {} out of range (count {})",
                        self.ctx,
                        idx,
                        self.program.strings.len()
                    ));
                }
            }
            Op::StringConcat { left, right } => {
                self.check_val(*left, in_scope)?;
                self.check_val(*right, in_scope)?;
            }
            Op::StringLen(s) => self.check_val(*s, in_scope)?,
            Op::ToString { fmt, value } => {
                if let crate::ToStringFmt::Enum(idx) = *fmt {
                    self.check_fmt(ValueFmt::Enum(idx))?;
                }
                self.check_val(*value, in_scope)?;
            }
            Op::LoadVar(var) => self.check_var(*var)?,
            Op::Binary { left, right, .. } | Op::F64Binary { left, right, .. } => {
                self.check_val(*left, in_scope)?;
                self.check_val(*right, in_scope)?;
            }
            Op::F64Negate(x)
            | Op::Sqrt(x)
            | Op::ToF64 { value: x, .. }
            | Op::RoundToI64 { value: x, .. }
            | Op::RoundToU8 { value: x } => {
                self.check_val(*x, in_scope)?;
            }
            Op::ArrayGet { array, index, .. } => {
                self.check_array(*array)?;
                self.check_val(*index, in_scope)?;
            }
            Op::ArrayLen(array) | Op::ArrayHandle(array) => {
                self.check_array(*array)?;
            }
            Op::SlotGetWord { src, offset, .. } => {
                self.check_slot_range(*src, *offset, 1, false)?;
            }
            Op::SlotArrayGetWord {
                array,
                layout,
                index,
                word_offset,
                ..
            } => {
                self.check_slot_array(*array, *layout)?;
                self.check_val(*index, in_scope)?;
                if *word_offset >= layout.elem_words {
                    return Err(format!(
                        "{}: SlotArrayGetWord word_offset {} >= elem_words {}",
                        self.ctx, word_offset, layout.elem_words
                    ));
                }
            }
            Op::SlotArrayLen(array) | Op::SlotArrayHandle(array) => {
                self.slot_array_layout(*array)?;
            }
            Op::Call { func, args } => {
                let callee = self.check_call_args(*func, args, in_scope)?;
                if callee.ret_slot_words.is_some() || callee.ret_tys.len() != 1 {
                    return Err(format!(
                        "{}: Op::Call to func#{} expects 1 scalar return value, got {} (ret_slot={:?})",
                        self.ctx,
                        func.index(),
                        callee.ret_tys.len(),
                        callee.ret_slot_words
                    ));
                }
                let expected_ty = callee.ret_tys[0];
                if let Some(&dst_ty) = slice_get(self.value_types, v) {
                    if dst_ty != expected_ty {
                        return Err(format!(
                            "{}: Op::Call dst {:?} type {:?} mismatches callee return {:?}",
                            self.ctx, v, dst_ty, expected_ty
                        ));
                    }
                }
            }
        }
        self.define_val(v, in_scope)
    }

    #[inline(never)]
    fn check_return(&self, vals: &[ValueId], in_scope: &[bool]) -> Result<(), String> {
        match self.ret_tys {
            None => Err(format!("{}: Return not allowed in main", self.ctx)),
            Some(expected) => {
                if vals.len() != expected.len() {
                    return Err(format!(
                        "{}: Return arity {} mismatches function signature {}",
                        self.ctx,
                        vals.len(),
                        expected.len()
                    ));
                }
                for (&v, &ty) in vals.iter().zip(expected.iter()) {
                    self.check_val(v, in_scope)?;
                    if !self.value_types[v.index()].can_assign_to(ty) {
                        return Err(format!(
                            "{}: Return value type {:?} mismatches signature {:?}",
                            self.ctx,
                            self.value_types[v.index()],
                            ty
                        ));
                    }
                }
                Ok(())
            }
        }
    }

    #[inline(never)]
    fn check_call_multi(
        &mut self,
        dsts: &[ValueId],
        func: crate::FuncId,
        args: &[LowerArg],
        in_scope: &mut [bool],
    ) -> Result<(), String> {
        let callee = self.check_call_args(func, args, in_scope)?;
        if callee.ret_slot_words.is_some() || callee.ret_tys.len() < 2 {
            return Err(format!(
                "{}: CallMulti to func#{} expects >= 2 scalar returns, got {}",
                self.ctx,
                func.index(),
                callee.ret_tys.len()
            ));
        }
        if dsts.len() != callee.ret_tys.len() {
            return Err(format!(
                "{}: CallMulti dst count {} mismatches callee return count {}",
                self.ctx,
                dsts.len(),
                callee.ret_tys.len()
            ));
        }
        let expected_tys = callee.ret_tys.clone();
        for (&d, ty) in dsts.iter().zip(expected_tys) {
            self.define_val(d, in_scope)?;
            if self.value_types[d.index()] != ty {
                return Err(format!(
                    "{}: CallMulti dst {:?} type {:?} mismatches callee return {:?}",
                    self.ctx,
                    d,
                    self.value_types[d.index()],
                    ty
                ));
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn check_call_slot(
        &self,
        func: crate::FuncId,
        args: &[LowerArg],
        ret_dst: SlotRef,
        ret_dst_off: u32,
        in_scope: &[bool],
    ) -> Result<(), String> {
        let callee = self.check_call_args(func, args, in_scope)?;
        let Some(ret_w) = callee.ret_slot_words else {
            return Err(format!(
                "{}: CallSlot to func#{} requires ret_slot_words",
                self.ctx,
                func.index()
            ));
        };
        self.check_slot_range(ret_dst, ret_dst_off, ret_w, true)?;
        let ret_end = ret_dst_off + ret_w;
        for (param, arg) in callee.params.iter().zip(args.iter()) {
            if let (LowerParam::Slot(sp), LowerArg::Slot { slot, offset }) = (*param, *arg) {
                if slot == ret_dst {
                    let arg_end = offset + *callee.slot_param_words.get(sp);
                    if offset < ret_end && ret_dst_off < arg_end {
                        return Err(format!(
                            "{}: CallSlot to func#{} aliases ret_dst {:?}[{ret_dst_off}..{ret_end}) with arg [{offset}..{arg_end})",
                            self.ctx,
                            func.index(),
                            ret_dst
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn check_slot_stmt(&self, stmt: SlotStmtRef<'_>, in_scope: &[bool]) -> Result<(), String> {
        match stmt {
            SlotStmtRef::Copy {
                dst,
                dst_off,
                src,
                src_off,
                len,
            } => {
                self.check_slot_range(dst, dst_off, len, true)?;
                self.check_slot_range(src, src_off, len, false)
            }
            SlotStmtRef::SetWord { dst, offset, value } => {
                self.check_slot_range(dst, offset, 1, true)?;
                self.check_val(value, in_scope)
            }
            SlotStmtRef::Zero { dst, offset, len } => self.check_slot_range(dst, offset, len, true),
            SlotStmtRef::InitArray { id, layout } => {
                self.check_slot_array(SlotArrayRef::Global(id), layout)
            }
            SlotStmtRef::ArrayGet {
                array,
                layout,
                index,
                src_off,
                dst,
                dst_off,
                len,
            } => {
                self.check_slot_array(array, layout)?;
                self.check_val(index, in_scope)?;
                match src_off.checked_add(len) {
                    Some(end) if end <= layout.elem_words => {}
                    _ => {
                        return Err(format!(
                            "{}: SlotArrayGet slice [{src_off}..+{len}) exceeds elem_words {}",
                            self.ctx, layout.elem_words
                        ));
                    }
                }
                self.check_slot_range(dst, dst_off, len, true)
            }
            SlotStmtRef::ArraySet {
                array,
                layout,
                index,
                src,
                src_off,
            } => {
                self.check_slot_array(array, layout)?;
                self.check_val(index, in_scope)?;
                self.check_slot_range(src, src_off, layout.elem_words, false)
            }
            SlotStmtRef::ArrayPush {
                array,
                layout,
                src,
                src_off,
            } => {
                self.check_slot_array(array, layout)?;
                self.check_slot_range(src, src_off, layout.elem_words, false)
            }
            SlotStmtRef::ArrayPopOrClear { array, layout } => self.check_slot_array(array, layout),
            SlotStmtRef::CallSlot {
                func,
                args,
                ret_dst,
                ret_dst_off,
            } => self.check_call_slot(func, args, ret_dst, ret_dst_off, in_scope),
        }
    }

    fn check_stmts(
        &mut self,
        stmts: &[Stmt],
        in_scope: &mut [bool],
        depth: usize,
    ) -> Result<(), String> {
        if depth > MAX_STMT_NESTING {
            return Err(format!(
                "{}: statement nesting depth {depth} exceeds limit {MAX_STMT_NESTING}",
                self.ctx
            ));
        }
        for stmt in stmts {
            match stmt {
                Stmt::Def(v, op) => self.check_def_op(*v, op, in_scope)?,
                Stmt::InitArray { id, elements, .. } => {
                    self.check_array(ArrayRef::Global(*id))?;
                    for &e in elements {
                        self.check_val(e, in_scope)?;
                    }
                }
                Stmt::ArraySet {
                    array,
                    index,
                    value,
                    ..
                } => {
                    self.check_array(*array)?;
                    self.check_val(*index, in_scope)?;
                    self.check_val(*value, in_scope)?;
                }
                Stmt::ArrayPush { array, value, .. } => {
                    self.check_array(*array)?;
                    self.check_val(*value, in_scope)?;
                }
                Stmt::ArrayPop { array, .. } | Stmt::ArrayClear { array, .. } => {
                    self.check_array(*array)?;
                }
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    self.check_cond(cond, in_scope)?;
                    let prev_loop = self.in_loop;
                    self.in_loop = false;
                    let mut then_scope = in_scope.to_vec();
                    self.check_stmts(then_stmts, &mut then_scope, depth + 1)?;
                    self.check_val(*then_result, &then_scope)?;
                    let mut else_scope = in_scope.to_vec();
                    self.check_stmts(else_stmts, &mut else_scope, depth + 1)?;
                    self.check_val(*else_result, &else_scope)?;
                    self.in_loop = prev_loop;
                    self.define_val(*dst, in_scope)?;
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    self.check_cond(cond, in_scope)?;
                    let mut then_scope = in_scope.to_vec();
                    self.check_stmts(then_stmts, &mut then_scope, depth + 1)?;
                    let mut else_scope = in_scope.to_vec();
                    self.check_stmts(else_stmts, &mut else_scope, depth + 1)?;
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    ..
                } => {
                    let prev_loop = self.in_loop;
                    self.in_loop = false;
                    let mut cond_scope = in_scope.to_vec();
                    self.check_stmts(cond_stmts, &mut cond_scope, depth + 1)?;
                    self.check_cond(cond, &cond_scope)?;
                    let mut body_scope = cond_scope;
                    self.in_loop = true;
                    self.check_stmts(body, &mut body_scope, depth + 1)?;
                    self.in_loop = prev_loop;
                }
                Stmt::Expect {
                    fmt, left, right, ..
                } => {
                    self.check_fmt(*fmt)?;
                    self.check_val(*left, in_scope)?;
                    self.check_val(*right, in_scope)?;
                }
                Stmt::Fail { msg, .. } => {
                    self.check_val(*msg, in_scope)?;
                    let ty = self.value_types[msg.index()];
                    if ty != kava_vocab::ScalarType::Int(kava_vocab::IntegerType::U64) {
                        return Err(format!(
                            "{}: Fail msg v{} has type {}, expected u64 string handle",
                            self.ctx,
                            msg.index(),
                            ty.as_str()
                        ));
                    }
                }
                Stmt::StoreVar(var, val) => {
                    self.check_var(*var)?;
                    self.check_val(*val, in_scope)?;
                }
                Stmt::Return(vals) => self.check_return(vals, in_scope)?,
                Stmt::Break => {
                    if !self.in_loop {
                        return Err(format!("{}: Break outside loop", self.ctx));
                    }
                }
                Stmt::Continue => {
                    if !self.in_loop {
                        return Err(format!("{}: Continue outside loop", self.ctx));
                    }
                }
                Stmt::CallVoid { func, args } => {
                    let callee = self.check_call_args(*func, args, in_scope)?;
                    if !callee.ret_tys.is_empty() || callee.ret_slot_words.is_some() {
                        return Err(format!(
                            "{}: CallVoid to func#{} expects void callee",
                            self.ctx,
                            func.index()
                        ));
                    }
                }
                Stmt::CallMulti { dsts, func, args } => {
                    self.check_call_multi(dsts, *func, args, in_scope)?;
                }
                Stmt::Print { fmt, value, .. } => {
                    self.check_fmt(*fmt)?;
                    self.check_val(*value, in_scope)?;
                }
                Stmt::Line { x1, y1, x2, y2 } => {
                    for &v in [x1, y1, x2, y2].iter() {
                        self.check_val(*v, in_scope)?;
                    }
                }
                Stmt::WriteBin { kind, value } => {
                    self.check_val(*value, in_scope)?;
                    let ty = self.value_types[value.index()];
                    let expected = kind.expected_scalar_type();
                    if ty != expected {
                        return Err(format!(
                            "{}: WriteBin({kind:?}) v{} has type {}, expected {}",
                            self.ctx,
                            value.index(),
                            ty.as_str(),
                            expected.as_str()
                        ));
                    }
                }
                Stmt::WriteFlush => {}
                Stmt::SlotCopy { dst, dst_off, src, src_off, len } => {
                    self.check_slot_stmt(SlotStmtRef::Copy { dst: *dst, dst_off: *dst_off, src: *src, src_off: *src_off, len: *len }, in_scope)?;
                }
                Stmt::SlotSetWord { dst, offset, value } => {
                    self.check_slot_stmt(SlotStmtRef::SetWord { dst: *dst, offset: *offset, value: *value }, in_scope)?;
                }
                Stmt::SlotZero { dst, offset, len } => {
                    self.check_slot_stmt(SlotStmtRef::Zero { dst: *dst, offset: *offset, len: *len }, in_scope)?;
                }
                Stmt::InitSlotArray { id, layout } => {
                    self.check_slot_stmt(SlotStmtRef::InitArray { id: *id, layout: *layout }, in_scope)?;
                }
                Stmt::SlotArrayGet { array, layout, index, src_off, dst, dst_off, len, .. } => {
                    self.check_slot_stmt(SlotStmtRef::ArrayGet { array: *array, layout: *layout, index: *index, src_off: *src_off, dst: *dst, dst_off: *dst_off, len: *len }, in_scope)?;
                }
                Stmt::SlotArraySet { array, layout, index, src, src_off, .. } => {
                    self.check_slot_stmt(SlotStmtRef::ArraySet { array: *array, layout: *layout, index: *index, src: *src, src_off: *src_off }, in_scope)?;
                }
                Stmt::SlotArrayPush { array, layout, src, src_off } => {
                    self.check_slot_stmt(SlotStmtRef::ArrayPush { array: *array, layout: *layout, src: *src, src_off: *src_off }, in_scope)?;
                }
                Stmt::SlotArrayPop { array, layout, .. }
                | Stmt::SlotArrayClear { array, layout } => {
                    self.check_slot_stmt(SlotStmtRef::ArrayPopOrClear { array: *array, layout: *layout }, in_scope)?;
                }
                Stmt::CallSlot { func, args, ret_dst, ret_dst_off } => {
                    self.check_slot_stmt(SlotStmtRef::CallSlot { func: *func, args, ret_dst: *ret_dst, ret_dst_off: *ret_dst_off }, in_scope)?;
                }
            }
        }
        Ok(())
    }
}

/// Verifies structural, SSA, and `Slot(N)` / `SlotArray` invariants of a `LowerProgram`.
pub fn verify(program: &LowerProgram) -> Result<(), String> {
    let mut total_slot_global_words = 0u64;
    for (sg, &words) in program.slot_global_words.iter() {
        if words == 0 {
            return Err(format!("main: {:?} has 0 words", sg));
        }
        total_slot_global_words = total_slot_global_words.saturating_add(u64::from(words));
    }
    if total_slot_global_words.saturating_mul(8) > HEAP_BUDGET {
        return Err(format!(
            "main: total slot globals ({total_slot_global_words} words) exceed HEAP_BUDGET"
        ));
    }
    for (sa, &layout) in program.slot_array_layouts.iter() {
        check_layout("main", &format!("{sa:?}"), layout)?;
    }

    for (idx, func) in program.funcs.iter().enumerate() {
        let ctx = format!("func#{idx}");
        if !func.ret_tys.is_empty() && func.ret_slot_words.is_some() {
            return Err(format!("{ctx}: ret_tys and ret_slot_words are both set"));
        }
        if let Some(rw) = func.ret_slot_words {
            if rw == 0 || u64::from(rw).saturating_mul(8) > SLOT_STACK_BYTES {
                return Err(format!("{ctx}: invalid ret_slot_words {rw}"));
            }
        }
        for (sl, &words) in func.slot_local_words.iter() {
            if words == 0 {
                return Err(format!("{ctx}: {:?} has 0 words", sl));
            }
        }
        if func.slot_frame_words().saturating_mul(8) > u64::from(SLOT_STACK_BYTES) {
            return Err(format!(
                "{ctx}: slot frame ({} words) exceeds SLOT_STACK_BYTES",
                func.slot_frame_words()
            ));
        }
        for (sp, &words) in func.slot_param_words.iter() {
            if words == 0 {
                return Err(format!("{ctx}: {:?} has 0 words", sp));
            }
        }
        for (sap, &layout) in func.slot_array_param_layouts.iter() {
            check_layout(&ctx, &format!("{sap:?}"), layout)?;
        }
        for &p in &func.params {
            match p {
                LowerParam::Scalar(lid) => {
                    check_id_bounds(&ctx, "param LocalId", lid, func.local_count())?;
                }
                LowerParam::Array(aid) => {
                    check_id_bounds(&ctx, "param ArrayParamId", aid, func.array_param_count)?;
                }
                LowerParam::Slot(sp) => {
                    check_id_bounds(
                        &ctx,
                        "param SlotParamId",
                        sp,
                        func.slot_param_words.len(),
                    )?;
                }
                LowerParam::SlotArray(sap) => {
                    check_id_bounds(
                        &ctx,
                        "param SlotArrayParamId",
                        sap,
                        func.slot_array_param_layouts.len(),
                    )?;
                }
            }
        }
        let mut scope = Scope {
            ctx: &ctx,
            program,
            local_count: Some(func.local_count()),
            array_param_count: func.array_param_count,
            slot_local_words: Some(&func.slot_local_words),
            slot_param_words: Some(&func.slot_param_words),
            slot_array_param_layouts: Some(&func.slot_array_param_layouts),
            ret_slot_words: func.ret_slot_words,
            ret_tys: Some(&func.ret_tys),
            value_types: &func.value_types,
            defined_ever: vec![false; func.value_count()],
            in_loop: false,
        };
        let mut in_scope = vec![false; func.value_count()];
        scope.check_stmts(&func.body, &mut in_scope, 0)?;
    }
    for (name, fid) in &program.exports {
        if name.is_empty() || slice_get(&program.funcs, *fid).is_none() {
            return Err(format!("export `{name}` references out-of-range {fid:?}"));
        }
    }
    let mut main_scope = Scope {
        ctx: "main",
        program,
        local_count: None,
        array_param_count: 0,
        slot_local_words: None,
        slot_param_words: None,
        slot_array_param_layouts: None,
        ret_slot_words: None,
        ret_tys: None,
        value_types: &program.main_value_types,
        defined_ever: vec![false; program.main_value_count()],
        in_loop: false,
    };
    let mut in_scope = vec![false; program.main_value_count()];
    main_scope.check_stmts(&program.stmts, &mut in_scope, 0)
}
