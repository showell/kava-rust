use kava_lower::{
    ArrayGlobalId, ArrayRef, Cond, FuncId, LowerArg, LowerFunc, LowerParam, Op, SlotArrayGlobalId,
    SlotGlobalId, SlotLocalId, Stmt, ToStringFmt, ValueFmt, Var,
};
use kava_vocab::{
    expect_prefix, f64_text, F64Op, Id, PrimaryMap, Relation, Rounding, ScalarType, Trap,
    DEPTH_LIMIT, HEAP_BUDGET, I64_MIN_F64, I64_UPPER_F64, LINE_PREFIX, STRING_HEADER_BYTES,
};

use crate::codec::{decode, DecodeError};
use crate::exec_slots::{
    copy_slot_words, exec_init_slot_array, exec_slot_array_clear, exec_slot_array_get,
    exec_slot_array_get_word, exec_slot_array_pop, exec_slot_array_push, exec_slot_array_set,
    read_slot_word, resolve_slot, resolve_slot_array, write_slot_word, zero_slot_words, SlotAddr,
    SlotArrayData, SlotArrayGetOp, SlotArraySetOp, SlotOrigin, MAX_SLOT_STACK_WORDS,
};

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Outcome {
    Finished,
    Trapped(Trap),
    Failed(String),
    Broken(String),
}

pub(crate) enum Stop {
    Trap(Trap),
    ExpectFailed(String),
    Broken(String),
    Returned(Vec<u64>),
    Break,
    Continue,
}

pub(crate) struct State<'a> {
    enum_tables: &'a [Vec<String>],
    enum_string_handles: Vec<Vec<u64>>,
    strings: Vec<String>,
    funcs: &'a [LowerFunc],
    globals: Vec<u64>,
    arrays: Vec<Vec<u64>>,
    pub(crate) slot_globals: Vec<u64>,
    pub(crate) slot_global_offsets: PrimaryMap<SlotGlobalId, usize>,
    func_slot_local_offsets: Vec<PrimaryMap<SlotLocalId, usize>>,
    func_slot_frame_words: Vec<usize>,
    pub(crate) slot_stack: Vec<u64>,
    pub(crate) slot_arrays: Vec<SlotArrayData>,
    pub(crate) heap_used: u64,
    emit: &'a mut dyn FnMut(&[u8]),
}

pub(crate) struct Frame<'a> {
    locals: &'a mut [u64],
    pub(crate) values: &'a mut [u64],
    array_params: &'a [ArrayGlobalId],
    pub(crate) slot_frame_base: usize,
    pub(crate) slot_local_offsets: Option<&'a PrimaryMap<SlotLocalId, usize>>,
    pub(crate) slot_params: &'a [SlotAddr],
    pub(crate) slot_array_params: &'a [SlotArrayGlobalId],
    pub(crate) ret_slot: Option<SlotAddr>,
    depth: u32,
}

pub(crate) fn charge_heap(st: &mut State<'_>, bytes: u64) -> Result<(), Trap> {
    if bytes > HEAP_BUDGET || st.heap_used > HEAP_BUDGET - bytes {
        return Err(Trap::OutOfMemory);
    }
    st.heap_used += bytes;
    Ok(())
}

fn format_line(values: &[u64], x1: kava_lower::ValueId, y1: kava_lower::ValueId, x2: kava_lower::ValueId, y2: kava_lower::ValueId) -> String {
    let f = |v: kava_lower::ValueId| format_value(ScalarType::F64, values[v.index()]);
    format!("{LINE_PREFIX}{} {} {} {}\n", f(x1), f(y1), f(x2), f(y2))
}

fn string_at(strings: &[String], handle: u64) -> Result<&str, Stop> {
    usize::try_from(handle)
        .ok()
        .and_then(|i| strings.get(i))
        .map(String::as_str)
        .ok_or_else(|| Stop::Broken(format!("invalid string handle {handle}")))
}

fn format_fmt(
    fmt: ValueFmt,
    bits: u64,
    enum_tables: &[Vec<String>],
    strings: &[String],
) -> Result<String, Stop> {
    match fmt {
        ValueFmt::Scalar(ty) => Ok(format_value(ty, bits)),
        ValueFmt::Enum(idx) => enum_tables
            .get(idx as usize)
            .and_then(|t| usize::try_from(bits).ok().and_then(|i| t.get(i)))
            .cloned()
            .ok_or_else(|| Stop::Broken(format!("invalid enum value {idx}:{bits}"))),
        ValueFmt::String => Ok(string_at(strings, bits)?.to_owned()),
    }
}

fn format_value(ty: ScalarType, bits: u64) -> String {
    match ty {
        ScalarType::F64 => f64_text(bits),
        ScalarType::Int(it) if it.is_signed() => format!("{}", bits as i64),
        ScalarType::Int(_) => format!("{bits}"),
    }
}

fn eval_f64_binary(op: F64Op, l: u64, r: u64) -> u64 {
    let lf = f64::from_bits(l);
    let rf = f64::from_bits(r);
    let res = match op {
        F64Op::Add => lf + rf,
        F64Op::Sub => lf - rf,
        F64Op::Mul => lf * rf,
        F64Op::Div => lf / rf,
    };
    res.to_bits()
}

fn eval_relation(rel: Relation, ty: ScalarType, l: u64, r: u64) -> bool {
    match ty {
        ScalarType::F64 => {
            let lf = f64::from_bits(l);
            let rf = f64::from_bits(r);
            match rel {
                Relation::Less => lf < rf,
                Relation::LessEqual => lf <= rf,
                Relation::Greater => lf > rf,
                Relation::GreaterEqual => lf >= rf,
                Relation::Equal => lf == rf,
                Relation::NotEqual => lf != rf,
            }
        }
        ScalarType::Int(it) if it.is_signed() => {
            let li = l as i64;
            let ri = r as i64;
            match rel {
                Relation::Less => li < ri,
                Relation::LessEqual => li <= ri,
                Relation::Greater => li > ri,
                Relation::GreaterEqual => li >= ri,
                Relation::Equal => li == ri,
                Relation::NotEqual => li != ri,
            }
        }
        ScalarType::Int(_) => match rel {
            Relation::Less => l < r,
            Relation::LessEqual => l <= r,
            Relation::Greater => l > r,
            Relation::GreaterEqual => l >= r,
            Relation::Equal => l == r,
            Relation::NotEqual => l != r,
        },
    }
}

fn resolve_array(r: ArrayRef, array_params: &[ArrayGlobalId]) -> ArrayGlobalId {
    match r {
        ArrayRef::Global(id) => id,
        ArrayRef::Param(id) => array_params[id.index()],
    }
}

fn eval_cond(cond: &Cond, frame: &Frame<'_>, strings: &[String]) -> Result<bool, Stop> {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => Ok(eval_relation(
            *rel,
            *ty,
            frame.values[left.index()],
            frame.values[right.index()],
        )),
        Cond::StringEq { equal, left, right } => {
            let ls = string_at(strings, frame.values[left.index()])?;
            let rs = string_at(strings, frame.values[right.index()])?;
            Ok((ls == rs) == *equal)
        }
    }
}

fn eval_call(
    st: &mut State<'_>,
    func_id: FuncId,
    args: &[LowerArg],
    ret_slot: Option<SlotAddr>,
    caller: &Frame<'_>,
) -> Result<Vec<u64>, Stop> {
    let next_depth = caller.depth + 1;
    if next_depth > DEPTH_LIMIT {
        return Err(Stop::Trap(Trap::CallTooDeep));
    }
    let func = &st.funcs[func_id.index()];
    let frame_words = st.func_slot_frame_words[func_id.index()];
    let prev_stack_len = st.slot_stack.len();
    if prev_stack_len.saturating_add(frame_words) > MAX_SLOT_STACK_WORDS {
        return Err(Stop::Trap(Trap::CallTooDeep));
    }
    let mut callee_locals = vec![0u64; func.local_count()];
    let mut callee_values = vec![0u64; func.value_count()];
    let mut callee_arrays = vec![ArrayGlobalId::from_index(0); func.array_param_count];
    let mut callee_slot_params = vec![
        SlotAddr {
            origin: SlotOrigin::Global,
            word_base: 0,
        };
        func.slot_param_words.len()
    ];
    let mut callee_slot_arrays =
        vec![SlotArrayGlobalId::from_index(0); func.slot_array_param_layouts.len()];
    for (slot, arg) in func.params.iter().zip(args) {
        match (slot, arg) {
            (LowerParam::Scalar(id), LowerArg::Scalar(v)) => {
                callee_locals[id.index()] = caller.values[v.index()];
            }
            (LowerParam::Array(id), LowerArg::ArrayHandle(v)) => {
                let handle = usize::try_from(caller.values[v.index()])
                    .ok()
                    .filter(|&h| h < st.arrays.len())
                    .ok_or(Stop::Trap(Trap::IndexOutOfBounds))?;
                callee_arrays[id.index()] = ArrayGlobalId::from_index(handle);
            }
            (LowerParam::Slot(sp), LowerArg::Slot { slot: src, offset }) => {
                let base = resolve_slot(*src, caller, st)?;
                callee_slot_params[sp.index()] = SlotAddr {
                    origin: base.origin,
                    word_base: base.word_base + (*offset as usize),
                };
            }
            (LowerParam::SlotArray(sap), LowerArg::SlotArrayHandle(v)) => {
                let handle = usize::try_from(caller.values[v.index()])
                    .ok()
                    .filter(|&h| h < st.slot_arrays.len())
                    .ok_or(Stop::Trap(Trap::IndexOutOfBounds))?;
                let expected_layout = *func.slot_array_param_layouts.get(*sap);
                if st.slot_arrays[handle].layout != expected_layout {
                    return Err(Stop::Broken(format!(
                        "slot array handle {handle} layout mismatches param in function {}",
                        func_id.index()
                    )));
                }
                callee_slot_arrays[sap.index()] = SlotArrayGlobalId::from_index(handle);
            }
            (
                LowerParam::Scalar(_),
                LowerArg::ArrayHandle(_) | LowerArg::Slot { .. } | LowerArg::SlotArrayHandle(_),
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
                return Err(Stop::Broken(format!(
                    "mismatched param/arg kind calling function {}",
                    func_id.index()
                )));
            }
        }
    }
    st.slot_stack.resize(prev_stack_len + frame_words, 0);
    let local_offsets = st.func_slot_local_offsets[func_id.index()].clone();
    let mut callee_frame = Frame {
        locals: &mut callee_locals,
        values: &mut callee_values,
        array_params: &callee_arrays,
        slot_frame_base: prev_stack_len,
        slot_local_offsets: Some(&local_offsets),
        slot_params: &callee_slot_params,
        slot_array_params: &callee_slot_arrays,
        ret_slot,
        depth: next_depth,
    };
    let res = exec_stmts(st, &st.funcs[func_id.index()].body, &mut callee_frame);
    st.slot_stack.truncate(prev_stack_len);
    match res {
        Ok(()) => {
            if st.funcs[func_id.index()].ret_tys.is_empty()
                && st.funcs[func_id.index()].ret_slot_words.is_none()
            {
                Ok(Vec::new())
            } else {
                Err(Stop::Broken(format!(
                    "non-void function {} fell off end without returning",
                    func_id.index()
                )))
            }
        }
        Err(Stop::Returned(vals)) => Ok(vals),
        Err(other) => Err(other),
    }
}

fn exec_stmts(st: &mut State<'_>, stmts: &[Stmt], frame: &mut Frame<'_>) -> Result<(), Stop> {
    for stmt in stmts {
        match stmt {
            Stmt::Def(val, op) => {
                let result = match op {
                    Op::ConstBits(bits) => *bits,
                    Op::ConstString(idx) => u64::from(*idx),
                    Op::StringConcat { left, right } => {
                        let lh = frame.values[left.index()];
                        let rh = frame.values[right.index()];
                        let ls_len = string_at(&st.strings, lh)?.len();
                        let rs_len = string_at(&st.strings, rh)?.len();
                        if ls_len == 0 {
                            rh
                        } else if rs_len == 0 {
                            lh
                        } else {
                            let total = (ls_len as u64)
                                .checked_add(rs_len as u64)
                                .and_then(|n| n.checked_add(STRING_HEADER_BYTES))
                                .ok_or(Stop::Trap(Trap::OutOfMemory))?;
                            charge_heap(st, total).map_err(Stop::Trap)?;
                            let ls = string_at(&st.strings, lh)?;
                            let rs = string_at(&st.strings, rh)?;
                            let mut joined = String::with_capacity(ls.len() + rs.len());
                            joined.push_str(ls);
                            joined.push_str(rs);
                            let handle = st.strings.len() as u64;
                            st.strings.push(joined);
                            handle
                        }
                    }
                    Op::StringLen(s) => {
                        let text = string_at(&st.strings, frame.values[s.index()])?;
                        text.len() as u64
                    }
                    Op::ToString { fmt, value } => {
                        let bits = frame.values[value.index()];
                        match *fmt {
                            ToStringFmt::Enum(idx) => st
                                .enum_string_handles
                                .get(idx as usize)
                                .and_then(|t| usize::try_from(bits).ok().and_then(|i| t.get(i)))
                                .copied()
                                .ok_or_else(|| {
                                    Stop::Broken(format!("invalid enum value {idx}:{bits}"))
                                })?,
                            ToStringFmt::Scalar(ty) => {
                                let text = format_value(ty, bits);
                                let cost = STRING_HEADER_BYTES + (text.len() as u64);
                                charge_heap(st, cost).map_err(Stop::Trap)?;
                                let handle = st.strings.len() as u64;
                                st.strings.push(text);
                                handle
                            }
                        }
                    }
                    Op::LoadVar(Var::Global(id)) => st.globals[id.index()],
                    Op::LoadVar(Var::Local(id)) => frame.locals[id.index()],
                    Op::Binary {
                        op,
                        ty,
                        left,
                        right,
                        overflow: _,
                    } => ty
                        .eval_binary(*op, frame.values[left.index()], frame.values[right.index()])
                        .map_err(Stop::Trap)?,
                    Op::F64Binary { op, left, right } => eval_f64_binary(
                        *op,
                        frame.values[left.index()],
                        frame.values[right.index()],
                    ),
                    Op::F64Negate(v) => frame.values[v.index()] ^ (1u64 << 63),
                    Op::Sqrt(v) => f64::from_bits(frame.values[v.index()]).sqrt().to_bits(),
                    Op::ToF64 { from, value } => {
                        let bits = frame.values[value.index()];
                        if from.is_signed() {
                            (bits as i64 as f64).to_bits()
                        } else {
                            (bits as f64).to_bits()
                        }
                    }
                    Op::RoundToI64 { rounding, value } => {
                        let x = f64::from_bits(frame.values[value.index()]);
                        if !((x >= I64_MIN_F64) && (x < I64_UPPER_F64)) {
                            return Err(Stop::Trap(Trap::NoI64));
                        }
                        let rounded = match rounding {
                            Rounding::TiesToEven => x.round_ties_even(),
                            Rounding::TowardZero => x.trunc(),
                        };
                        (rounded as i64) as u64
                    }
                    Op::RoundToU8 { value } => {
                        let r = f64::from_bits(frame.values[value.index()]).round_ties_even();
                        if !(kava_vocab::U8_MIN_F64..=kava_vocab::U8_MAX_F64).contains(&r) {
                            return Err(Stop::Trap(Trap::NoU8));
                        }
                        r as u64
                    }
                    Op::ArrayGet {
                        array,
                        elem_ty: _,
                        index,
                        bounds: _,
                    } => {
                        let idx = frame.values[index.index()] as i64;
                        let arr = &st.arrays[resolve_array(*array, frame.array_params).index()];
                        let Ok(i) = usize::try_from(idx) else {
                            return Err(Stop::Trap(Trap::IndexOutOfBounds));
                        };
                        if i >= arr.len() {
                            return Err(Stop::Trap(Trap::IndexOutOfBounds));
                        }
                        arr[i]
                    }
                    Op::ArrayLen(array) => {
                        st.arrays[resolve_array(*array, frame.array_params).index()].len() as u64
                    }
                    Op::ArrayHandle(array) => {
                        resolve_array(*array, frame.array_params).index() as u64
                    }
                    Op::SlotGetWord { src, offset, ty } => {
                        let addr = resolve_slot(*src, frame, st)?;
                        let bits = read_slot_word(st, addr, *offset);
                        if !crate::validate::fits_scalar_bits(*ty, bits) {
                            return Err(Stop::Broken(format!(
                                "slot word bits {bits} invalid for type {}",
                                ty.as_str()
                            )));
                        }
                        bits
                    }
                    Op::SlotArrayGetWord {
                        array,
                        layout,
                        index,
                        word_offset,
                        ty,
                        ..
                    } => {
                        let bits = exec_slot_array_get_word(
                            st,
                            frame,
                            *array,
                            *layout,
                            *index,
                            *word_offset,
                        )?;
                        if !crate::validate::fits_scalar_bits(*ty, bits) {
                            return Err(Stop::Broken(format!(
                                "slot array word bits {bits} invalid for type {}",
                                ty.as_str()
                            )));
                        }
                        bits
                    }
                    Op::SlotArrayLen(array) => {
                        let sid = resolve_slot_array(*array, frame.slot_array_params);
                        let arr = &st.slot_arrays[sid.index()];
                        (arr.words.len() / (arr.layout.elem_words as usize)) as u64
                    }
                    Op::SlotArrayHandle(array) => {
                        resolve_slot_array(*array, frame.slot_array_params).index() as u64
                    }
                    Op::Call { func, args } => {
                        let vals = eval_call(st, *func, args, None, frame)?;
                        vals.first().copied().unwrap_or(0)
                    }
                };
                frame.values[val.index()] = result;
            }
            Stmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                charge_heap(st, (elements.len() as u64) * u64::from(elem_ty.byte_size()))
                    .map_err(Stop::Trap)?;
                st.arrays[id.index()] = elements.iter().map(|v| frame.values[v.index()]).collect();
            }
            Stmt::ArraySet {
                array,
                elem_ty: _,
                index,
                value,
                bounds: _,
            } => {
                let idx = frame.values[index.index()] as i64;
                let val = frame.values[value.index()];
                let arr = &mut st.arrays[resolve_array(*array, frame.array_params).index()];
                let Ok(i) = usize::try_from(idx) else {
                    return Err(Stop::Trap(Trap::IndexOutOfBounds));
                };
                if i >= arr.len() {
                    return Err(Stop::Trap(Trap::IndexOutOfBounds));
                }
                arr[i] = val;
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                charge_heap(st, u64::from(elem_ty.byte_size())).map_err(Stop::Trap)?;
                let val = frame.values[value.index()];
                st.arrays[resolve_array(*array, frame.array_params).index()].push(val);
            }
            Stmt::ArrayPop {
                array,
                elem_ty,
                bounds: _,
            } => {
                let arr = &mut st.arrays[resolve_array(*array, frame.array_params).index()];
                if arr.pop().is_none() {
                    return Err(Stop::Trap(Trap::IndexOutOfBounds));
                }
                st.heap_used = st.heap_used.saturating_sub(u64::from(elem_ty.byte_size()));
            }
            Stmt::ArrayClear { array, elem_ty } => {
                let arr = &mut st.arrays[resolve_array(*array, frame.array_params).index()];
                let refund = (arr.len() as u64).saturating_mul(u64::from(elem_ty.byte_size()));
                arr.clear();
                st.heap_used = st.heap_used.saturating_sub(refund);
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                if eval_cond(cond, frame, &st.strings)? {
                    exec_stmts(st, then_stmts, frame)?;
                    frame.values[dst.index()] = frame.values[then_result.index()];
                } else {
                    exec_stmts(st, else_stmts, frame)?;
                    frame.values[dst.index()] = frame.values[else_result.index()];
                }
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                if eval_cond(cond, frame, &st.strings)? {
                    exec_stmts(st, then_stmts, frame)?;
                } else {
                    exec_stmts(st, else_stmts, frame)?;
                }
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts: _,
            } => loop {
                exec_stmts(st, cond_stmts, frame)?;
                if !eval_cond(cond, frame, &st.strings)? {
                    break;
                }
                match exec_stmts(st, body, frame) {
                    Ok(()) | Err(Stop::Continue) => {}
                    Err(Stop::Break) => break,
                    Err(other) => return Err(other),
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
                let l = frame.values[left.index()];
                let r = frame.values[right.index()];
                let ok = match *fmt {
                    ValueFmt::String => {
                        let eq = string_at(&st.strings, l)? == string_at(&st.strings, r)?;
                        if *rel == Relation::Equal { eq } else { !eq }
                    }
                    ValueFmt::Scalar(_) | ValueFmt::Enum(_) => {
                        eval_relation(*rel, fmt.scalar_type(), l, r)
                    }
                };
                if !ok {
                    return Err(Stop::ExpectFailed(format!(
                        "{}{}{}{}\n",
                        expect_prefix(*line, *column),
                        format_fmt(*fmt, l, st.enum_tables, &st.strings)?,
                        rel.expect_middle(),
                        format_fmt(*fmt, r, st.enum_tables, &st.strings)?
                    )));
                }
            }
            Stmt::Fail {
                kind,
                msg,
                line,
                column,
            } => {
                let h = frame.values[msg.index()];
                let text = string_at(&st.strings, h)?;
                return Err(Stop::ExpectFailed(format!(
                    "{}{text}\n",
                    kind.prefix(*line, *column)
                )));
            }
            Stmt::StoreVar(Var::Global(id), val) => {
                st.globals[id.index()] = frame.values[val.index()];
            }
            Stmt::StoreVar(Var::Local(id), val) => {
                frame.locals[id.index()] = frame.values[val.index()];
            }
            Stmt::Return(vals) => {
                return Err(Stop::Returned(
                    vals.iter().map(|v| frame.values[v.index()]).collect(),
                ));
            }
            Stmt::Break => return Err(Stop::Break),
            Stmt::Continue => return Err(Stop::Continue),
            Stmt::CallVoid { func, args } => {
                let _ = eval_call(st, *func, args, None, frame)?;
            }
            Stmt::CallMulti { dsts, func, args } => {
                let vals = eval_call(st, *func, args, None, frame)?;
                if vals.len() != dsts.len() {
                    return Err(Stop::Broken(format!(
                        "multi-value call expected {} results, got {}",
                        dsts.len(),
                        vals.len()
                    )));
                }
                for (dst, val) in dsts.iter().zip(vals) {
                    frame.values[dst.index()] = val;
                }
            }
            Stmt::Print {
                fmt,
                value,
                newline,
            } => {
                let text =
                    format_fmt(*fmt, frame.values[value.index()], st.enum_tables, &st.strings)?;
                if *newline {
                    (st.emit)(format!("{text}\n").as_bytes());
                } else {
                    (st.emit)(text.as_bytes());
                }
            }
            Stmt::Line { x1, y1, x2, y2 } => {
                (st.emit)(format_line(frame.values, *x1, *y1, *x2, *y2).as_bytes());
            }
            Stmt::WriteBin { kind, value } => {
                let bits = frame.values[value.index()];
                match kind {
                    kava_vocab::BinWriteKind::U8 => {
                        (st.emit)(&[bits as u8]);
                    }
                    kava_vocab::BinWriteKind::U32 => {
                        (st.emit)(&(bits as u32).to_le_bytes());
                    }
                    kava_vocab::BinWriteKind::F32 => {
                        let f = f64::from_bits(bits) as f32;
                        (st.emit)(&f.to_le_bytes());
                    }
                }
            }
            Stmt::WriteFlush => {}
            Stmt::SlotCopy {
                dst,
                dst_off,
                src,
                src_off,
                len,
            } => {
                let d_addr = resolve_slot(*dst, frame, st)?;
                let s_addr = resolve_slot(*src, frame, st)?;
                copy_slot_words(st, d_addr, *dst_off, s_addr, *src_off, *len);
            }
            Stmt::SlotSetWord { dst, offset, value } => {
                let d_addr = resolve_slot(*dst, frame, st)?;
                let bits = frame.values[value.index()];
                write_slot_word(st, d_addr, *offset, bits);
            }
            Stmt::SlotZero { dst, offset, len } => {
                let d_addr = resolve_slot(*dst, frame, st)?;
                zero_slot_words(st, d_addr, *offset, *len);
            }
            Stmt::InitSlotArray { id, layout } => exec_init_slot_array(st, *id, *layout),
            Stmt::SlotArrayGet {
                array,
                layout,
                index,
                src_off,
                dst,
                dst_off,
                len,
                ..
            } => exec_slot_array_get(
                st,
                frame,
                SlotArrayGetOp {
                    array: *array,
                    layout: *layout,
                    index: *index,
                    src_off: *src_off,
                    dst: *dst,
                    dst_off: *dst_off,
                    len: *len,
                },
            )?,
            Stmt::SlotArraySet {
                array,
                layout,
                index,
                src,
                src_off,
                ..
            } => exec_slot_array_set(
                st,
                frame,
                SlotArraySetOp {
                    array: *array,
                    layout: *layout,
                    index: *index,
                    src: *src,
                    src_off: *src_off,
                },
            )?,
            Stmt::SlotArrayPush {
                array,
                layout,
                src,
                src_off,
            } => exec_slot_array_push(st, frame, *array, *layout, *src, *src_off)?,
            Stmt::SlotArrayPop { array, layout, .. } => {
                exec_slot_array_pop(st, frame, *array, *layout)?;
            }
            Stmt::SlotArrayClear { array, layout } => {
                exec_slot_array_clear(st, frame, *array, *layout);
            }
            Stmt::CallSlot {
                func,
                args,
                ret_dst,
                ret_dst_off,
            } => {
                let base = resolve_slot(*ret_dst, frame, st)?;
                let ret_addr = SlotAddr {
                    origin: base.origin,
                    word_base: base.word_base + (*ret_dst_off as usize),
                };
                let _ = eval_call(st, *func, args, Some(ret_addr), frame)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn execute(bytes: &[u8], emit: &mut dyn FnMut(&[u8])) -> Result<Outcome, DecodeError> {
    let program = decode(bytes)?;
    let mut strings = program.strings.clone();
    let mut enum_string_handles = Vec::with_capacity(program.enum_tables.len());
    for table in &program.enum_tables {
        let mut handles = Vec::with_capacity(table.len());
        for name in table {
            let h = strings.len() as u64;
            strings.push(name.clone());
            handles.push(h);
        }
        enum_string_handles.push(handles);
    }
    let mut slot_global_offsets: PrimaryMap<SlotGlobalId, usize> = PrimaryMap::new();
    let mut total_slot_global_words = 0usize;
    for (_, &words) in program.slot_global_words.iter() {
        slot_global_offsets.push(total_slot_global_words);
        total_slot_global_words += words as usize;
    }
    let mut func_slot_local_offsets = Vec::with_capacity(program.funcs.len());
    let mut func_slot_frame_words = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let mut offsets: PrimaryMap<SlotLocalId, usize> = PrimaryMap::new();
        let mut cur = 0usize;
        for (_, &words) in func.slot_local_words.iter() {
            offsets.push(cur);
            cur += words as usize;
        }
        func_slot_local_offsets.push(offsets);
        func_slot_frame_words.push(cur);
    }
    let slot_arrays = program
        .slot_array_layouts
        .iter()
        .map(|(_, &layout)| SlotArrayData {
            layout,
            words: Vec::new(),
        })
        .collect();
    let mut st = State {
        enum_tables: &program.enum_tables,
        enum_string_handles,
        strings,
        funcs: &program.funcs,
        globals: vec![0u64; program.global_count()],
        arrays: vec![Vec::new(); program.array_count],
        slot_globals: vec![0u64; total_slot_global_words],
        slot_global_offsets,
        func_slot_local_offsets,
        func_slot_frame_words,
        slot_stack: Vec::new(),
        slot_arrays,
        heap_used: 0,
        emit,
    };
    let mut main_values = vec![0u64; program.main_value_count()];
    let mut frame = Frame {
        locals: &mut [],
        values: &mut main_values,
        array_params: &[],
        slot_frame_base: 0,
        slot_local_offsets: None,
        slot_params: &[],
        slot_array_params: &[],
        ret_slot: None,
        depth: 0,
    };
    match exec_stmts(&mut st, &program.stmts, &mut frame) {
        Ok(()) | Err(Stop::Returned(_)) => Ok(Outcome::Finished),
        Err(Stop::Trap(trap)) => Ok(Outcome::Trapped(trap)),
        Err(Stop::ExpectFailed(msg)) => Ok(Outcome::Failed(msg)),
        Err(Stop::Broken(msg)) => Ok(Outcome::Broken(msg)),
        Err(Stop::Break | Stop::Continue) => {
            Ok(Outcome::Broken("break/continue escaped loop".to_owned()))
        }
    }
}
