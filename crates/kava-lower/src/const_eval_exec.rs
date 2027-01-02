use kava_vocab::{
    F64Op, Id, IntegerType, Relation, Rounding, Trap, DEPTH_LIMIT, I64_MIN_F64, I64_UPPER_F64,
    SLOT_STACK_BYTES, U8_MAX_F64, U8_MIN_F64,
};

use crate::const_eval::{AllowedTargets, EvalState, Frame, SlotLoc};
use crate::const_eval_ops::{eval_compare, format_to_string, EvalAbort, EvalVal, SlotWord};
use crate::{Cond, FuncId, LowerArg, LowerParam, Op, Stmt, ToStringFmt, ValueFmt, Var};

pub(crate) enum Flow {
    Normal,
    Break,
    Continue,
    Return(Vec<EvalVal>),
}

impl EvalState<'_> {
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
            Op::SlotGetWord {
                src,
                offset,
                ty: _,
            } => {
                let loc = self.resolve_slot(frame, *src, *offset)?;
                let words = self.read_slot_slice(loc, 1)?;
                Ok(words[0].val)
            }
            Op::SlotArrayGetWord {
                array,
                layout: _,
                index,
                word_offset,
                ty: _,
                bounds: _,
            } => {
                let sid = self.resolve_slot_array(frame, *array)?;
                let arr = self.slot_arrays.get(sid);
                if !arr.initialized {
                    return Err(EvalAbort::Impure(
                        "reads uninitialized slot array in const initializer",
                    ));
                }
                let raw = self.read_bits(frame, *index)? as i64;
                if raw < 0 {
                    return Err(EvalAbort::Trapped(Trap::IndexOutOfBounds));
                }
                let idx = usize::try_from(raw)
                    .map_err(|_| EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                let elem = arr
                    .elems
                    .get(idx)
                    .ok_or(EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                elem.get(*word_offset as usize)
                    .map(|w| w.val)
                    .ok_or(EvalAbort::Impure("slot array word offset out of bounds"))
            }
            Op::SlotArrayLen(sref) => {
                let sid = self.resolve_slot_array(frame, *sref)?;
                let arr = self.slot_arrays.get(sid);
                if !arr.initialized {
                    return Err(EvalAbort::Impure(
                        "reads length of uninitialized slot array in const initializer",
                    ));
                }
                Ok(EvalVal::Bits(arr.elems.len() as u64))
            }
            Op::SlotArrayHandle(sref) => {
                let sid = self.resolve_slot_array(frame, *sref)?;
                Ok(EvalVal::SlotArray(sid))
            }
            Op::Call { func, args } => {
                let rets = self.eval_call(frame, *func, args, None)?;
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
        ret_slot: Option<SlotLoc>,
    ) -> Result<Vec<EvalVal>, EvalAbort> {
        self.tick()?;
        if self.depth >= DEPTH_LIMIT {
            return Err(EvalAbort::Trapped(Trap::CallTooDeep));
        }
        let callee = &self.funcs[func.index()];
        let frame_words = usize::try_from(callee.slot_frame_words())
            .map_err(|_| EvalAbort::Trapped(Trap::CallTooDeep))?;
        let max_slot_words = (SLOT_STACK_BYTES as usize) / 8;
        if self.slot_stack_words.saturating_add(frame_words) > max_slot_words {
            return Err(EvalAbort::Trapped(Trap::CallTooDeep));
        }
        let slot_local_base = self.slot_stack.len();
        let mut callee_frame = Frame {
            values: vec![None; callee.value_types.len()],
            value_is_f64: callee.value_types.iter().map(|ty| ty.is_f64()).collect(),
            locals: vec![None; callee.local_types.len()],
            array_params: vec![None; callee.array_param_count],
            slot_local_base,
            slot_params: vec![None; callee.slot_param_words.len()],
            slot_array_params: vec![None; callee.slot_array_param_layouts.len()],
            ret_slot,
        };
        for (arg, slot) in args.iter().zip(&callee.params) {
            match (arg, slot) {
                (LowerArg::Scalar(v), LowerParam::Scalar(lid)) => {
                    let val = self.read_val(caller, *v)?;
                    callee_frame.locals[lid.index()] = Some(val);
                }
                (LowerArg::ArrayHandle(v), LowerParam::Array(pid)) => {
                    match self.read_val(caller, *v)? {
                        EvalVal::Array(gid) => callee_frame.array_params[pid.index()] = Some(gid),
                        EvalVal::Bits(_) | EvalVal::Str(_) | EvalVal::SlotArray(_) => {
                            return Err(EvalAbort::Impure("expected array handle arg"));
                        }
                    }
                }
                (LowerArg::Slot { slot: sref, offset }, LowerParam::Slot(spid)) => {
                    let loc = self.resolve_slot(caller, *sref, *offset)?;
                    callee_frame.slot_params[spid.index()] = Some(loc);
                }
                (LowerArg::SlotArrayHandle(v), LowerParam::SlotArray(spid)) => {
                    match self.read_val(caller, *v)? {
                        EvalVal::SlotArray(gid) => {
                            callee_frame.slot_array_params[spid.index()] = Some(gid)
                        }
                        EvalVal::Bits(_) | EvalVal::Str(_) | EvalVal::Array(_) => {
                            return Err(EvalAbort::Impure("expected slot array handle arg"));
                        }
                    }
                }
                (LowerArg::Scalar(_), LowerParam::Array(_) | LowerParam::Slot(_) | LowerParam::SlotArray(_))
                | (LowerArg::ArrayHandle(_), LowerParam::Scalar(_) | LowerParam::Slot(_) | LowerParam::SlotArray(_))
                | (LowerArg::Slot { .. }, LowerParam::Scalar(_) | LowerParam::Array(_) | LowerParam::SlotArray(_))
                | (LowerArg::SlotArrayHandle(_), LowerParam::Scalar(_) | LowerParam::Array(_) | LowerParam::Slot(_)) => {
                    return Err(EvalAbort::Impure("mismatched call arg slot"));
                }
            }
        }
        let prev_slot_words = self.slot_stack_words;
        for (_, &words) in callee.slot_local_words.iter() {
            self.slot_stack.push(vec![SlotWord::ZERO; words as usize]);
        }
        self.slot_stack_words = prev_slot_words + frame_words;
        self.depth += 1;
        let flow = self.eval_stmts(&callee.body, &mut callee_frame, AllowedTargets::EMPTY);
        self.depth -= 1;
        self.slot_stack.truncate(slot_local_base);
        self.slot_stack_words = prev_slot_words;
        match flow? {
            Flow::Return(vals) => Ok(vals),
            Flow::Normal => Ok(Vec::new()),
            Flow::Break | Flow::Continue => {
                Err(EvalAbort::Impure("unexpected break/continue across call"))
            }
        }
    }

    pub(crate) fn eval_stmts(
        &mut self,
        stmts: &[Stmt],
        frame: &mut Frame,
        allowed: AllowedTargets<'_>,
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
                    match self.eval_stmts(branch, frame, allowed)? {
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
                    match self.eval_stmts(branch, frame, allowed)? {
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
                    match self.eval_stmts(cond_stmts, frame, allowed)? {
                        Flow::Normal => {}
                        other => return Ok(other),
                    }
                    if !self.eval_cond(frame, cond)? {
                        break;
                    }
                    match self.eval_stmts(body, frame, allowed)? {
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
                        && (allowed.globals.contains(g) || allowed.temp_globals.contains(g));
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
                    let _ = self.eval_call(frame, *func, args, None)?;
                }
                Stmt::CallMulti { dsts, func, args } => {
                    let rets = self.eval_call(frame, *func, args, None)?;
                    if rets.len() != dsts.len() {
                        return Err(EvalAbort::Impure("call return arity mismatch"));
                    }
                    for (&dst, val) in dsts.iter().zip(rets) {
                        frame.values[dst.index()] = Some(val);
                    }
                }
                Stmt::SlotCopy {
                    dst,
                    dst_off,
                    src,
                    src_off,
                    len,
                } => {
                    let src_loc = self.resolve_slot(frame, *src, *src_off)?;
                    let dst_loc = self.resolve_slot(frame, *dst, *dst_off)?;
                    let words = self.read_slot_slice(src_loc, *len as usize)?;
                    self.write_slot_slice(dst_loc, &words, allowed)?;
                }
                Stmt::SlotSetWord { dst, offset, value } => {
                    let val = self.read_val(frame, *value)?;
                    let is_f64 = frame.value_is_f64[value.index()];
                    let dst_loc = self.resolve_slot(frame, *dst, *offset)?;
                    self.write_slot_slice(dst_loc, &[SlotWord { val, is_f64 }], allowed)?;
                }
                Stmt::SlotZero { dst, offset, len } => {
                    let dst_loc = self.resolve_slot(frame, *dst, *offset)?;
                    let zeros = vec![SlotWord::ZERO; *len as usize];
                    self.write_slot_slice(dst_loc, &zeros, allowed)?;
                }
                Stmt::InitSlotArray { id, layout } => {
                    let permitted = self.depth == 0
                        && (allowed.init_slot_array == Some(*id)
                            || self.is_func_local_slot_array[id.index()]);
                    if !permitted && !self.is_func_local_slot_array[id.index()] {
                        return Err(EvalAbort::Impure(
                            "initializes unexpected slot array in const initializer",
                        ));
                    }
                    let arr = self.slot_arrays.get_mut(*id);
                    let freed = (arr.elems.len() as u64) * u64::from(arr.layout.elem_byte_size);
                    arr.layout = *layout;
                    arr.elems.clear();
                    arr.initialized = true;
                    self.heap_bytes = self.heap_bytes.saturating_sub(freed);
                }
                Stmt::SlotArrayGet {
                    array,
                    layout: _,
                    index,
                    src_off,
                    dst,
                    dst_off,
                    len,
                    bounds: _,
                } => {
                    let sid = self.resolve_slot_array(frame, *array)?;
                    let raw = self.read_bits(frame, *index)? as i64;
                    if raw < 0 {
                        return Err(EvalAbort::Trapped(Trap::IndexOutOfBounds));
                    }
                    let idx = usize::try_from(raw)
                        .map_err(|_| EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                    let words = {
                        let arr = self.slot_arrays.get(sid);
                        if !arr.initialized {
                            return Err(EvalAbort::Impure(
                                "reads uninitialized slot array in const initializer",
                            ));
                        }
                        let elem = arr
                            .elems
                            .get(idx)
                            .ok_or(EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                        let s = *src_off as usize;
                        elem.get(s..s + *len as usize)
                            .map(|w| w.to_vec())
                            .ok_or(EvalAbort::Impure("slot array get slice out of bounds"))?
                    };
                    let dst_loc = self.resolve_slot(frame, *dst, *dst_off)?;
                    self.write_slot_slice(dst_loc, &words, allowed)?;
                }
                Stmt::SlotArraySet {
                    array,
                    layout,
                    index,
                    src,
                    src_off,
                    bounds: _,
                } => {
                    let sid = self.resolve_slot_array(frame, *array)?;
                    if !self.is_func_local_slot_array[sid.index()] {
                        return Err(EvalAbort::Impure(
                            "mutates non-local slot array in const initializer",
                        ));
                    }
                    let raw = self.read_bits(frame, *index)? as i64;
                    if raw < 0 {
                        return Err(EvalAbort::Trapped(Trap::IndexOutOfBounds));
                    }
                    let idx = usize::try_from(raw)
                        .map_err(|_| EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                    let src_loc = self.resolve_slot(frame, *src, *src_off)?;
                    let words = self.read_slot_slice(src_loc, layout.elem_words as usize)?;
                    let arr = self.slot_arrays.get_mut(sid);
                    let elem = arr
                        .elems
                        .get_mut(idx)
                        .ok_or(EvalAbort::Trapped(Trap::IndexOutOfBounds))?;
                    *elem = words;
                }
                Stmt::SlotArrayPush {
                    array,
                    layout,
                    src,
                    src_off,
                } => {
                    let sid = self.resolve_slot_array(frame, *array)?;
                    let permitted = self.is_func_local_slot_array[sid.index()]
                        || (self.depth == 0 && allowed.init_slot_array == Some(sid));
                    if !permitted {
                        return Err(EvalAbort::Impure(
                            "pushes to non-local slot array in const initializer",
                        ));
                    }
                    let src_loc = self.resolve_slot(frame, *src, *src_off)?;
                    let words = self.read_slot_slice(src_loc, layout.elem_words as usize)?;
                    self.charge_heap(u64::from(layout.elem_byte_size))?;
                    let arr = self.slot_arrays.get_mut(sid);
                    arr.elems.push(words);
                    arr.initialized = true;
                }
                Stmt::SlotArrayPop {
                    array,
                    layout,
                    bounds: _,
                } => {
                    let sid = self.resolve_slot_array(frame, *array)?;
                    if !self.is_func_local_slot_array[sid.index()] {
                        return Err(EvalAbort::Impure(
                            "pops from non-local slot array in const initializer",
                        ));
                    }
                    let arr = self.slot_arrays.get_mut(sid);
                    if arr.elems.pop().is_none() {
                        return Err(EvalAbort::Trapped(Trap::IndexOutOfBounds));
                    }
                    self.heap_bytes = self
                        .heap_bytes
                        .saturating_sub(u64::from(layout.elem_byte_size));
                }
                Stmt::SlotArrayClear { array, layout } => {
                    let sid = self.resolve_slot_array(frame, *array)?;
                    if !self.is_func_local_slot_array[sid.index()] {
                        return Err(EvalAbort::Impure(
                            "clears non-local slot array in const initializer",
                        ));
                    }
                    let arr = self.slot_arrays.get_mut(sid);
                    let freed = (arr.elems.len() as u64) * u64::from(layout.elem_byte_size);
                    arr.elems.clear();
                    self.heap_bytes = self.heap_bytes.saturating_sub(freed);
                }
                Stmt::CallSlot {
                    func,
                    args,
                    ret_dst,
                    ret_dst_off,
                } => {
                    let dst_loc = self.resolve_slot(frame, *ret_dst, *ret_dst_off)?;
                    match dst_loc {
                        SlotLoc::Global(g, _) => {
                            let permitted = self.depth == 0
                                && (allowed.slot_globals.contains(&g)
                                    || allowed.temp_slot_globals.contains(&g));
                            if !permitted {
                                return Err(EvalAbort::Impure(
                                    "CallSlot targets unexpected slot global in const initializer",
                                ));
                            }
                            let ret_words = self.funcs[func.index()]
                                .ret_slot_words
                                .ok_or(EvalAbort::Impure("CallSlot target has no ret slot"))?
                                as usize;
                            let scratch_idx = self.slot_stack.len();
                            self.slot_stack.push(vec![SlotWord::ZERO; ret_words]);
                            let res = self.eval_call(
                                frame,
                                *func,
                                args,
                                Some(SlotLoc::Stack(scratch_idx, 0)),
                            );
                            let written = self.slot_stack.pop().unwrap_or_default();
                            let _ = res?;
                            self.write_slot_slice(dst_loc, &written, allowed)?;
                        }
                        SlotLoc::Stack(_, _) => {
                            let _ = self.eval_call(frame, *func, args, Some(dst_loc))?;
                        }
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
}
