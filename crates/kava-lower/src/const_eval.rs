use std::collections::BTreeMap;

use kava_check::ModuleConstOrigin;
use kava_vocab::{
    F64Op, Id, IntegerType, Relation, Rounding, ScalarType, Trap, DEPTH_LIMIT, HEAP_BUDGET,
    I64_MIN_F64, I64_UPPER_F64, STRING_HEADER_BYTES, U8_MAX_F64, U8_MIN_F64,
};

use crate::const_eval_ops::{
    check_output_foldable, eval_compare, format_to_string, EvalAbort, EvalVal, Refusal,
    CONST_EVAL_STEP_BUDGET,
};
use crate::{
    ArrayGlobalId, ArrayRef, Cond, FuncId, GlobalId, LowerArg, LowerFunc, LowerProgram, Op,
    ParamSlot, Stmt, ToStringFmt, ValueFmt, ValueId, Var,
};

pub(crate) enum TopStmtKind {
    Bind(Vec<GlobalId>),
    InitArray(Vec<(ArrayGlobalId, ScalarType)>),
    Other,
}

pub(crate) struct TopStmtSpan {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) kind: TopStmtKind,
    pub(crate) temp_globals: Vec<GlobalId>,
    pub(crate) module_idx: Option<usize>,
}

enum Flow {
    Normal,
    Break,
    Continue,
    Return(Vec<EvalVal>),
}

struct EvalArray {
    elem_ty: ScalarType,
    elems: Vec<EvalVal>,
    initialized: bool,
}

struct Frame {
    values: Vec<Option<EvalVal>>,
    locals: Vec<Option<EvalVal>>,
    array_params: Vec<Option<ArrayGlobalId>>,
}

struct EvalState<'a> {
    funcs: &'a [LowerFunc],
    enum_tables: &'a [Vec<String>],
    global_types: &'a [ScalarType],
    is_func_local_array: &'a [bool],
    strings: Vec<String>,
    str_map: BTreeMap<String, u32>,
    globals: Vec<Option<EvalVal>>,
    arrays: Vec<EvalArray>,
    heap_bytes: u64,
    steps: u64,
    depth: u32,
}

impl<'a> EvalState<'a> {
    fn new(program: &'a LowerProgram, is_func_local_array: &'a [bool]) -> Self {
        let mut str_map = BTreeMap::new();
        for (i, s) in program.strings.iter().enumerate() {
            if let Ok(idx) = u32::try_from(i) {
                str_map.entry(s.clone()).or_insert(idx);
            }
        }
        let mut arrays = Vec::with_capacity(program.array_count);
        for &is_local in is_func_local_array {
            arrays.push(EvalArray {
                elem_ty: ScalarType::Int(IntegerType::U8),
                elems: Vec::new(),
                initialized: is_local,
            });
        }
        Self {
            funcs: &program.funcs,
            enum_tables: &program.enum_tables,
            global_types: &program.global_types,
            is_func_local_array,
            strings: program.strings.clone(),
            str_map,
            globals: vec![None; program.global_types.len()],
            arrays,
            heap_bytes: 0,
            steps: 0,
            depth: 0,
        }
    }

    fn tick(&mut self) -> Result<(), EvalAbort> {
        self.steps += 1;
        if self.steps > CONST_EVAL_STEP_BUDGET {
            Err(EvalAbort::StepBudget)
        } else {
            Ok(())
        }
    }

    fn charge_heap(&mut self, bytes: u64) -> Result<(), EvalAbort> {
        let next = self.heap_bytes.saturating_add(bytes);
        if next > HEAP_BUDGET {
            Err(EvalAbort::Trapped(Trap::OutOfMemory))
        } else {
            self.heap_bytes = next;
            Ok(())
        }
    }

    fn intern_string(&mut self, s: String, charge_runtime_heap: bool) -> Result<u32, EvalAbort> {
        if charge_runtime_heap && !s.is_empty() {
            let cost = STRING_HEADER_BYTES.saturating_add(s.len() as u64);
            self.charge_heap(cost)?;
        }
        if let Some(&idx) = self.str_map.get(&s) {
            return Ok(idx);
        }
        let idx = u32::try_from(self.strings.len()).map_err(|_| EvalAbort::StringTooLarge)?;
        self.strings.push(s.clone());
        self.str_map.insert(s, idx);
        Ok(idx)
    }

    fn read_val(&self, frame: &Frame, v: ValueId) -> Result<EvalVal, EvalAbort> {
        frame.values[v.index()].ok_or(EvalAbort::Impure("uninitialized value in const eval"))
    }

    fn read_bits(&self, frame: &Frame, v: ValueId) -> Result<u64, EvalAbort> {
        match self.read_val(frame, v)? {
            EvalVal::Bits(b) => Ok(b),
            EvalVal::Str(_) | EvalVal::Array(_) => {
                Err(EvalAbort::Impure("non-scalar value in scalar op"))
            }
        }
    }

    fn read_str(&self, frame: &Frame, v: ValueId) -> Result<u32, EvalAbort> {
        match self.read_val(frame, v)? {
            EvalVal::Str(idx) => Ok(idx),
            EvalVal::Bits(_) | EvalVal::Array(_) => {
                Err(EvalAbort::Impure("non-string value in string op"))
            }
        }
    }

    fn resolve_array(&self, frame: &Frame, aref: ArrayRef) -> Result<ArrayGlobalId, EvalAbort> {
        match aref {
            ArrayRef::Global(g) => Ok(g),
            ArrayRef::Param(p) => frame.array_params[p.index()]
                .ok_or(EvalAbort::Impure("missing array parameter in const eval")),
        }
    }

    fn eval_cond(&self, frame: &Frame, cond: &Cond) -> Result<bool, EvalAbort> {
        match *cond {
            Cond::Compare {
                rel,
                ty,
                left,
                right,
            } => {
                let l = self.read_bits(frame, left)?;
                let r = self.read_bits(frame, right)?;
                Ok(eval_compare(rel, ty, l, r))
            }
            Cond::StringEq { equal, left, right } => {
                let l = self.read_str(frame, left)?;
                let r = self.read_str(frame, right)?;
                let same = self.strings[l as usize] == self.strings[r as usize];
                Ok(if equal { same } else { !same })
            }
        }
    }

    fn eval_op(&mut self, frame: &Frame, op: &Op) -> Result<EvalVal, EvalAbort> {
        match op {
            Op::ConstBits(bits) => Ok(EvalVal::Bits(*bits)),
            Op::ConstString(idx) => Ok(EvalVal::Str(*idx)),
            Op::StringConcat { left, right } => {
                let l = self.read_str(frame, *left)?;
                let r = self.read_str(frame, *right)?;
                if self.strings[l as usize].is_empty() {
                    return Ok(EvalVal::Str(r));
                }
                if self.strings[r as usize].is_empty() {
                    return Ok(EvalVal::Str(l));
                }
                let mut combined = String::with_capacity(
                    self.strings[l as usize].len() + self.strings[r as usize].len(),
                );
                combined.push_str(&self.strings[l as usize]);
                combined.push_str(&self.strings[r as usize]);
                let idx = self.intern_string(combined, true)?;
                Ok(EvalVal::Str(idx))
            }
            Op::StringLen(v) => {
                let s = self.read_str(frame, *v)?;
                Ok(EvalVal::Bits(self.strings[s as usize].len() as u64))
            }
            Op::ToString { fmt, value } => {
                let bits = self.read_bits(frame, *value)?;
                let rendered = format_to_string(*fmt, bits, self.enum_tables)?;
                let charge_heap = !matches!(fmt, ToStringFmt::Enum(_));
                let idx = self.intern_string(rendered, charge_heap)?;
                Ok(EvalVal::Str(idx))
            }
            Op::LoadVar(Var::Global(g)) => self.globals[g.index()]
                .ok_or(EvalAbort::Impure("reads non-constant global in const initializer")),
            Op::LoadVar(Var::Local(l)) => frame.locals[l.index()]
                .ok_or(EvalAbort::Impure("reads uninitialized local in const eval")),
            Op::Binary {
                op,
                ty,
                left,
                right,
                overflow: _,
            } => {
                let l = self.read_bits(frame, *left)?;
                let r = self.read_bits(frame, *right)?;
                ty.eval_binary(*op, l, r)
                    .map(EvalVal::Bits)
                    .map_err(EvalAbort::Trapped)
            }
            Op::F64Binary { op, left, right } => {
                let a = f64::from_bits(self.read_bits(frame, *left)?);
                let b = f64::from_bits(self.read_bits(frame, *right)?);
                let res = match op {
                    F64Op::Add => a + b,
                    F64Op::Sub => a - b,
                    F64Op::Mul => a * b,
                    F64Op::Div => a / b,
                };
                Ok(EvalVal::Bits(res.to_bits()))
            }
            Op::F64Negate(v) => {
                let bits = self.read_bits(frame, *v)?;
                Ok(EvalVal::Bits(bits ^ (1u64 << 63)))
            }
            Op::Sqrt(v) => {
                let a = f64::from_bits(self.read_bits(frame, *v)?);
                Ok(EvalVal::Bits(a.sqrt().to_bits()))
            }
            Op::ToF64 { from, value } => {
                let bits = self.read_bits(frame, *value)?;
                let f = match from {
                    IntegerType::U8 | IntegerType::U32 | IntegerType::U64 => bits as f64,
                    IntegerType::I32 => (bits as i32) as f64,
                    IntegerType::I64 => (bits as i64) as f64,
                };
                Ok(EvalVal::Bits(f.to_bits()))
            }
            Op::RoundToI64 { rounding, value } => {
                let a = f64::from_bits(self.read_bits(frame, *value)?);
                let rounded = match rounding {
                    Rounding::TiesToEven => a.round_ties_even(),
                    Rounding::TowardZero => a.trunc(),
                };
                if !rounded.is_finite() || rounded < I64_MIN_F64 || rounded >= I64_UPPER_F64 {
                    return Err(EvalAbort::Trapped(Trap::NoI64));
                }
                Ok(EvalVal::Bits((rounded as i64) as u64))
            }
            Op::RoundToU8 { value } => {
                let a = f64::from_bits(self.read_bits(frame, *value)?);
                let rounded = a.round_ties_even();
                if !rounded.is_finite() || rounded < U8_MIN_F64 || rounded > U8_MAX_F64 {
                    return Err(EvalAbort::Trapped(Trap::NoU8));
                }
                Ok(EvalVal::Bits((rounded as u8) as u64))
            }
            Op::ArrayGet {
                array,
                elem_ty: _,
                index,
                bounds: _,
            } => {
                let gid = self.resolve_array(frame, *array)?;
                let arr = &self.arrays[gid.index()];
                if !arr.initialized {
                    return Err(EvalAbort::Impure(
                        "reads uninitialized array in const initializer",
                    ));
                }
                let raw = self.read_bits(frame, *index)? as i64;
                if raw < 0 {
                    return Err(EvalAbort::Trapped(Trap::IndexOutOfBounds));
                }
                let idx = usize::try_from(raw)
                    .map_err(|_| EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                arr.elems
                    .get(idx)
                    .copied()
                    .ok_or(EvalAbort::Trapped(Trap::IndexOutOfBounds))
            }
            Op::ArrayLen(aref) => {
                let gid = self.resolve_array(frame, *aref)?;
                let arr = &self.arrays[gid.index()];
                if !arr.initialized {
                    return Err(EvalAbort::Impure(
                        "reads length of uninitialized array in const initializer",
                    ));
                }
                Ok(EvalVal::Bits(arr.elems.len() as u64))
            }
            Op::ArrayHandle(aref) => {
                let gid = self.resolve_array(frame, *aref)?;
                Ok(EvalVal::Array(gid))
            }
            Op::Call { func, args } => {
                let rets = self.eval_call(frame, *func, args)?;
                rets.into_iter()
                    .next()
                    .ok_or(EvalAbort::Impure("call returned no value"))
            }
        }
    }

    fn eval_call(
        &mut self,
        caller: &Frame,
        func: FuncId,
        args: &[LowerArg],
    ) -> Result<Vec<EvalVal>, EvalAbort> {
        self.tick()?;
        if self.depth >= DEPTH_LIMIT {
            return Err(EvalAbort::Trapped(Trap::CallTooDeep));
        }
        let callee = &self.funcs[func.index()];
        let mut callee_frame = Frame {
            values: vec![None; callee.value_types.len()],
            locals: vec![None; callee.local_types.len()],
            array_params: vec![None; callee.array_param_count],
        };
        for (arg, slot) in args.iter().zip(&callee.params) {
            match (arg, slot) {
                (LowerArg::Scalar(v), ParamSlot::Scalar(lid)) => {
                    let val = self.read_val(caller, *v)?;
                    callee_frame.locals[lid.index()] = Some(val);
                }
                (LowerArg::ArrayHandle(v), ParamSlot::Array(pid)) => match self.read_val(caller, *v)? {
                    EvalVal::Array(gid) => callee_frame.array_params[pid.index()] = Some(gid),
                    EvalVal::Bits(_) | EvalVal::Str(_) => {
                        return Err(EvalAbort::Impure("expected array handle arg"))
                    }
                },
                (LowerArg::Scalar(_), ParamSlot::Array(_))
                | (LowerArg::ArrayHandle(_), ParamSlot::Scalar(_)) => {
                    return Err(EvalAbort::Impure("mismatched call arg slot"))
                }
            }
        }
        self.depth += 1;
        let flow = self.eval_stmts(&callee.body, &mut callee_frame, &[], &[]);
        self.depth -= 1;
        match flow? {
            Flow::Return(vals) => Ok(vals),
            Flow::Normal => Ok(Vec::new()),
            Flow::Break | Flow::Continue => {
                Err(EvalAbort::Impure("unexpected break/continue across call"))
            }
        }
    }

    fn eval_stmts(
        &mut self,
        stmts: &[Stmt],
        frame: &mut Frame,
        allowed_globals: &[GlobalId],
        temp_globals: &[GlobalId],
    ) -> Result<Flow, EvalAbort> {
        for stmt in stmts {
            self.tick()?;
            match stmt {
                Stmt::Def(v, op) => {
                    let val = self.eval_op(frame, op)?;
                    frame.values[v.index()] = Some(val);
                }
                Stmt::InitArray {
                    id,
                    elem_ty,
                    elements,
                } => {
                    if self.depth > 0 && !self.is_func_local_array[id.index()] {
                        return Err(EvalAbort::Impure("initializes global array in function"));
                    }
                    let mut vals = Vec::with_capacity(elements.len());
                    for &e in elements {
                        vals.push(self.read_val(frame, e)?);
                    }
                    let arr = &mut self.arrays[id.index()];
                    let old_bytes = (arr.elems.len() as u64) * u64::from(arr.elem_ty.byte_size());
                    let new_bytes = (vals.len() as u64) * u64::from(elem_ty.byte_size());
                    self.heap_bytes = self.heap_bytes.saturating_sub(old_bytes);
                    self.charge_heap(new_bytes)?;
                    let arr = &mut self.arrays[id.index()];
                    arr.elem_ty = *elem_ty;
                    arr.elems = vals;
                    arr.initialized = true;
                }
                Stmt::ArraySet {
                    array,
                    elem_ty: _,
                    index,
                    value,
                    bounds: _,
                } => {
                    let gid = self.resolve_array(frame, *array)?;
                    if !self.is_func_local_array[gid.index()] {
                        return Err(EvalAbort::Impure(
                            "mutates non-local array in const initializer",
                        ));
                    }
                    let raw = self.read_bits(frame, *index)? as i64;
                    if raw < 0 {
                        return Err(EvalAbort::Trapped(Trap::IndexOutOfBounds));
                    }
                    let idx = usize::try_from(raw)
                        .map_err(|_| EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                    let val = self.read_val(frame, *value)?;
                    let arr = &mut self.arrays[gid.index()];
                    let slot = arr
                        .elems
                        .get_mut(idx)
                        .ok_or(EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                    *slot = val;
                }
                Stmt::ArrayPush {
                    array,
                    elem_ty,
                    value,
                } => {
                    let gid = self.resolve_array(frame, *array)?;
                    if !self.is_func_local_array[gid.index()] {
                        return Err(EvalAbort::Impure(
                            "pushes to non-local array in const initializer",
                        ));
                    }
                    let val = self.read_val(frame, *value)?;
                    self.charge_heap(u64::from(elem_ty.byte_size()))?;
                    let arr = &mut self.arrays[gid.index()];
                    arr.elem_ty = *elem_ty;
                    arr.elems.push(val);
                    arr.initialized = true;
                }
                Stmt::ArrayPop {
                    array,
                    elem_ty,
                    bounds: _,
                } => {
                    let gid = self.resolve_array(frame, *array)?;
                    if !self.is_func_local_array[gid.index()] {
                        return Err(EvalAbort::Impure(
                            "pops from non-local array in const initializer",
                        ));
                    }
                    let arr = &mut self.arrays[gid.index()];
                    if arr.elems.pop().is_none() {
                        return Err(EvalAbort::Trapped(Trap::IndexOutOfBounds));
                    }
                    self.heap_bytes = self
                        .heap_bytes
                        .saturating_sub(u64::from(elem_ty.byte_size()));
                }
                Stmt::ArrayClear { array, elem_ty } => {
                    let gid = self.resolve_array(frame, *array)?;
                    if !self.is_func_local_array[gid.index()] {
                        return Err(EvalAbort::Impure(
                            "clears non-local array in const initializer",
                        ));
                    }
                    let arr = &mut self.arrays[gid.index()];
                    let freed = (arr.elems.len() as u64) * u64::from(elem_ty.byte_size());
                    arr.elems.clear();
                    self.heap_bytes = self.heap_bytes.saturating_sub(freed);
                }
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    let take_then = self.eval_cond(frame, cond)?;
                    let (branch, res_id) = if take_then {
                        (then_stmts, *then_result)
                    } else {
                        (else_stmts, *else_result)
                    };
                    match self.eval_stmts(branch, frame, allowed_globals, temp_globals)? {
                        Flow::Normal => {
                            let val = self.read_val(frame, res_id)?;
                            frame.values[dst.index()] = Some(val);
                        }
                        other => return Ok(other),
                    }
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    let branch = if self.eval_cond(frame, cond)? {
                        then_stmts
                    } else {
                        else_stmts
                    };
                    match self.eval_stmts(branch, frame, allowed_globals, temp_globals)? {
                        Flow::Normal => {}
                        other => return Ok(other),
                    }
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    facts: _,
                } => loop {
                    self.tick()?;
                    match self.eval_stmts(cond_stmts, frame, allowed_globals, temp_globals)? {
                        Flow::Normal => {}
                        other => return Ok(other),
                    }
                    if !self.eval_cond(frame, cond)? {
                        break;
                    }
                    match self.eval_stmts(body, frame, allowed_globals, temp_globals)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        Flow::Return(vals) => return Ok(Flow::Return(vals)),
                    }
                },
                Stmt::Expect {
                    rel,
                    fmt,
                    left,
                    right,
                    line,
                    column,
                } => {
                    let ok = match *fmt {
                        ValueFmt::String => {
                            let l = self.read_str(frame, *left)?;
                            let r = self.read_str(frame, *right)?;
                            let eq = self.strings[l as usize] == self.strings[r as usize];
                            match rel {
                                Relation::Equal => eq,
                                Relation::NotEqual => !eq,
                                Relation::Less
                                | Relation::LessEqual
                                | Relation::Greater
                                | Relation::GreaterEqual => false,
                            }
                        }
                        ValueFmt::Scalar(_) | ValueFmt::Enum(_) => {
                            let l = self.read_bits(frame, *left)?;
                            let r = self.read_bits(frame, *right)?;
                            eval_compare(*rel, fmt.scalar_type(), l, r)
                        }
                    };
                    if !ok {
                        return Err(EvalAbort::Failed(format!(
                            "expect failed at line {line}, column {column}"
                        )));
                    }
                }
                Stmt::Fail {
                    kind: _,
                    msg,
                    line,
                    column,
                } => {
                    let s = self.read_str(frame, *msg)?;
                    return Err(EvalAbort::Failed(format!(
                        "{} (at line {line}, column {column})",
                        self.strings[s as usize]
                    )));
                }
                Stmt::StoreVar(Var::Global(g), v) => {
                    let permitted = self.depth == 0
                        && (allowed_globals.contains(g) || temp_globals.contains(g));
                    if !permitted {
                        return Err(EvalAbort::Impure(
                            "writes unexpected global in const initializer",
                        ));
                    }
                    let val = self.read_val(frame, *v)?;
                    self.globals[g.index()] = Some(val);
                }
                Stmt::StoreVar(Var::Local(l), v) => {
                    let val = self.read_val(frame, *v)?;
                    frame.locals[l.index()] = Some(val);
                }
                Stmt::Return(vals) => {
                    let mut out = Vec::with_capacity(vals.len());
                    for &v in vals {
                        out.push(self.read_val(frame, v)?);
                    }
                    return Ok(Flow::Return(out));
                }
                Stmt::Break => return Ok(Flow::Break),
                Stmt::Continue => return Ok(Flow::Continue),
                Stmt::CallVoid { func, args } => {
                    let _ = self.eval_call(frame, *func, args)?;
                }
                Stmt::CallMulti { dsts, func, args } => {
                    let rets = self.eval_call(frame, *func, args)?;
                    if rets.len() != dsts.len() {
                        return Err(EvalAbort::Impure("call return arity mismatch"));
                    }
                    for (&dst, val) in dsts.iter().zip(rets) {
                        frame.values[dst.index()] = Some(val);
                    }
                }
                Stmt::Print { .. }
                | Stmt::Line { .. }
                | Stmt::WriteBin { .. }
                | Stmt::WriteFlush => {
                    return Err(EvalAbort::Impure("I/O in const initializer"));
                }
            }
        }
        Ok(Flow::Normal)
    }

    fn clear_scratch_arrays(&mut self) {
        for (i, &is_local) in self.is_func_local_array.iter().enumerate() {
            if is_local {
                let arr = &mut self.arrays[i];
                let freed = (arr.elems.len() as u64) * u64::from(arr.elem_ty.byte_size());
                arr.elems.clear();
                self.heap_bytes = self.heap_bytes.saturating_sub(freed);
            }
        }
    }

    fn rollback_strings(&mut self, saved_len: usize) {
        while self.strings.len() > saved_len {
            if let Some(s) = self.strings.pop() {
                self.str_map.remove(&s);
            }
        }
    }
}

fn emit_const_def(
    val: EvalVal,
    ty: ScalarType,
    main_value_types: &mut Vec<ScalarType>,
    out: &mut Vec<Stmt>,
) -> Result<ValueId, EvalAbort> {
    let op = match val {
        EvalVal::Bits(b) => Op::ConstBits(b),
        EvalVal::Str(idx) => Op::ConstString(idx),
        EvalVal::Array(_) => return Err(EvalAbort::Impure("array handle as scalar constant")),
    };
    let vid = ValueId::from_index(main_value_types.len());
    main_value_types.push(ty);
    out.push(Stmt::Def(vid, op));
    Ok(vid)
}

pub(crate) fn eval_const_prefix(
    program: &mut LowerProgram,
    prefix_inits_end: usize,
    spans: &[TopStmtSpan],
    module_consts: &[ModuleConstOrigin],
    is_func_local_array: &[bool],
) -> Result<(), Refusal> {
    if spans.is_empty() {
        return Ok(());
    }
    let old_stmts = std::mem::take(&mut program.stmts);
    let mut new_stmts: Vec<Stmt> = Vec::with_capacity(old_stmts.len());
    new_stmts.extend_from_slice(&old_stmts[..prefix_inits_end]);

    let mut state = EvalState::new(program, is_func_local_array);
    let mut main_frame = Frame {
        values: vec![None; program.main_value_types.len()],
        locals: Vec::new(),
        array_params: Vec::new(),
    };
    let mut new_value_types = program.main_value_types.clone();

    let mut stopped_at: Option<usize> = None;
    for span in spans {
        let span_slice = &old_stmts[span.start..span.end];
        let is_module_span = span.module_idx.is_some();
        let origin = span.module_idx.and_then(|i| module_consts.get(i));

        let saved_str_len = state.strings.len();
        let saved_heap = state.heap_bytes;

        let eval_res: Result<(), EvalAbort> = match &span.kind {
            TopStmtKind::Bind(globals) => {
                match state.eval_stmts(span_slice, &mut main_frame, globals, &span.temp_globals) {
                    Ok(Flow::Normal) => {
                        let mut check_ok = Ok(());
                        for &g in globals {
                            match state.globals[g.index()] {
                                Some(val) => {
                                    if let Err(e) = check_output_foldable(
                                        state.global_types[g.index()],
                                        val,
                                        &state.strings,
                                    ) {
                                        check_ok = Err(e);
                                        break;
                                    }
                                }
                                None => {
                                    check_ok = Err(EvalAbort::Impure("const binding not written"));
                                    break;
                                }
                            }
                        }
                        check_ok
                    }
                    Ok(Flow::Break | Flow::Continue | Flow::Return(_)) => {
                        Err(EvalAbort::Impure("control flow in const binding"))
                    }
                    Err(e) => Err(e),
                }
            }
            TopStmtKind::InitArray(cols) => {
                match state.eval_stmts(span_slice, &mut main_frame, &[], &span.temp_globals) {
                    Ok(Flow::Normal) => {
                        let mut check_ok = Ok(());
                        for &(aid, sty) in cols {
                            let arr = &state.arrays[aid.index()];
                            if !arr.initialized {
                                check_ok = Err(EvalAbort::Impure("const array not initialized"));
                                break;
                            }
                            for &val in &arr.elems {
                                if let Err(e) = check_output_foldable(sty, val, &state.strings) {
                                    check_ok = Err(e);
                                    break;
                                }
                            }
                            if check_ok.is_err() {
                                break;
                            }
                        }
                        check_ok
                    }
                    Ok(Flow::Break | Flow::Continue | Flow::Return(_)) => {
                        Err(EvalAbort::Impure("control flow in const array"))
                    }
                    Err(e) => Err(e),
                }
            }
            TopStmtKind::Other => {
                stopped_at = Some(span.start);
                break;
            }
        };

        match eval_res {
            Ok(()) => {
                let mut staged_stmts = Vec::new();
                let mut staged_types = new_value_types.clone();
                let emit_ok: Result<(), EvalAbort> = match &span.kind {
                    TopStmtKind::Bind(globals) => {
                        let mut res = Ok(());
                        for &g in globals {
                            match state.globals[g.index()] {
                                Some(val) => {
                                    let ty = state.global_types[g.index()];
                                    match emit_const_def(
                                        val,
                                        ty,
                                        &mut staged_types,
                                        &mut staged_stmts,
                                    ) {
                                        Ok(vid) => {
                                            staged_stmts.push(Stmt::StoreVar(Var::Global(g), vid))
                                        }
                                        Err(e) => {
                                            res = Err(e);
                                            break;
                                        }
                                    }
                                }
                                None => {
                                    res = Err(EvalAbort::Impure("const binding missing"));
                                    break;
                                }
                            }
                        }
                        res
                    }
                    TopStmtKind::InitArray(cols) => {
                        // Emit all column element defs first, then all `InitArray`s
                        // immediately adjacent in original column order so
                        // `verify_soa_lockstep` stays satisfied.
                        let mut res = Ok(());
                        let mut col_vids: Vec<(ArrayGlobalId, ScalarType, Vec<ValueId>)> =
                            Vec::with_capacity(cols.len());
                        for &(aid, sty) in cols {
                            let elems = state.arrays[aid.index()].elems.clone();
                            let mut vids = Vec::with_capacity(elems.len());
                            for val in elems {
                                match emit_const_def(
                                    val,
                                    sty,
                                    &mut staged_types,
                                    &mut staged_stmts,
                                ) {
                                    Ok(vid) => vids.push(vid),
                                    Err(e) => {
                                        res = Err(e);
                                        break;
                                    }
                                }
                            }
                            if res.is_err() {
                                break;
                            }
                            col_vids.push((aid, sty, vids));
                        }
                        if res.is_ok() {
                            for (aid, elem_ty, elements) in col_vids {
                                staged_stmts.push(Stmt::InitArray {
                                    id: aid,
                                    elem_ty,
                                    elements,
                                });
                            }
                        }
                        res
                    }
                    TopStmtKind::Other => Ok(()),
                };
                match emit_ok {
                    Ok(()) => {
                        new_value_types = staged_types;
                        new_stmts.extend(staged_stmts);
                    }
                    Err(abort) => {
                        state.clear_scratch_arrays();
                        state.rollback_strings(saved_str_len);
                        state.heap_bytes = saved_heap;
                        if let Some(orig) = origin {
                            if orig.module.is_some() {
                                program.stmts = old_stmts;
                                return Err(Refusal {
                                    module: orig.module.clone(),
                                    name: orig.name.clone(),
                                    line: orig.line,
                                    column: orig.column,
                                    reason: abort.reason(),
                                });
                            }
                            new_stmts.extend_from_slice(span_slice);
                        } else {
                            stopped_at = Some(span.start);
                            break;
                        }
                    }
                }
            }
            Err(EvalAbort::NanOutput | EvalAbort::StringTooLarge) => {
                // Leave NaN-producing consts (such as `math.kava`'s `0.0 / 0.0`)
                // and oversized dynamic strings (>256 B) unfolded for runtime
                // while retaining the evaluated value in `state.globals` for
                // downstream compile-time reads.
                state.clear_scratch_arrays();
                if is_module_span {
                    new_stmts.extend_from_slice(span_slice);
                } else {
                    state.rollback_strings(saved_str_len);
                    state.heap_bytes = saved_heap;
                    stopped_at = Some(span.start);
                    break;
                }
            }
            Err(abort) => {
                state.clear_scratch_arrays();
                state.rollback_strings(saved_str_len);
                state.heap_bytes = saved_heap;
                if let Some(orig) = origin {
                    if orig.module.is_some() {
                        program.stmts = old_stmts;
                        return Err(Refusal {
                            module: orig.module.clone(),
                            name: orig.name.clone(),
                            line: orig.line,
                            column: orig.column,
                            reason: abort.reason(),
                        });
                    }
                    // Built-in `math.kava` fallback: keep original span untouched.
                    new_stmts.extend_from_slice(span_slice);
                } else {
                    stopped_at = Some(span.start);
                    break;
                }
            }
        }
    }

    if let Some(rest_start) = stopped_at {
        new_stmts.extend_from_slice(&old_stmts[rest_start..]);
    }
    program.strings = state.strings;
    program.main_value_types = new_value_types;
    program.stmts = new_stmts;
    Ok(())
}
