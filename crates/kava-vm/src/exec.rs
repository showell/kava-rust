use kava_lower::{ArrayRef, Cond, FuncId, LowerArg, LowerFunc, Op, ParamSlot, Stmt, Var};
use kava_vocab::{
    expect_prefix, f64_text, BinOp, F64Op, Id, IntegerType, Relation, Rounding, ScalarType, Trap,
    DEPTH_LIMIT, HEAP_BUDGET,
};

use crate::codec::{decode, DecodeError};

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Outcome {
    Finished,
    Trapped(Trap),
    Failed(String),
}

enum Stop {
    Trap(Trap),
    ExpectFailed(String),
    Returned(Option<u64>),
}

struct State<'a> {
    funcs: &'a [LowerFunc],
    globals: Vec<u64>,
    arrays: Vec<Vec<u64>>,
    heap_used: u64,
    emit: &'a mut dyn FnMut(&str),
}

struct Frame<'a> {
    locals: &'a mut [u64],
    values: &'a mut [u64],
    array_params: &'a [usize],
    depth: u32,
}

fn charge_heap(st: &mut State<'_>, bytes: u64) -> Result<(), Trap> {
    if bytes > HEAP_BUDGET || st.heap_used > HEAP_BUDGET - bytes {
        return Err(Trap::OutOfMemory);
    }
    st.heap_used += bytes;
    Ok(())
}

fn format_line(values: &[u64], x1: kava_lower::IntValue, y1: kava_lower::IntValue, x2: kava_lower::IntValue, y2: kava_lower::IntValue) -> String {
    let f = |v: kava_lower::IntValue| format_value(ScalarType::F64, values[v.index()]);
    format!("line {} {} {} {}\n", f(x1), f(y1), f(x2), f(y2))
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

pub(crate) fn eval_binary(op: BinOp, ty: IntegerType, l: u64, r: u64) -> Result<u64, Trap> {
    if ty.is_signed() {
        let li = l as i64;
        let ri = r as i64;
        let min_v = ty.min_bits() as i64;
        let max_v = ty.max_unsigned() as i64;
        let res = match op {
            BinOp::Add => li.checked_add(ri).ok_or(Trap::Overflow(ty))?,
            BinOp::Sub => li.checked_sub(ri).ok_or(Trap::Overflow(ty))?,
            BinOp::Mul => li.checked_mul(ri).ok_or(Trap::Overflow(ty))?,
            BinOp::Div => {
                if ri == 0 {
                    return Err(Trap::DivisionByZero);
                }
                if (li == min_v || li == i64::MIN) && ri == -1 {
                    return Err(Trap::Overflow(ty));
                }
                li / ri
            }
            BinOp::Rem => {
                if ri == 0 {
                    return Err(Trap::DivisionByZero);
                }
                if ri == -1 {
                    0
                } else {
                    li % ri
                }
            }
        };
        if res < min_v || res > max_v {
            return Err(Trap::Overflow(ty));
        }
        Ok(res as u64)
    } else {
        let res = match op {
            BinOp::Add => l.checked_add(r).ok_or(Trap::Overflow(ty))?,
            BinOp::Sub => l.checked_sub(r).ok_or(Trap::Overflow(ty))?,
            BinOp::Mul => l.checked_mul(r).ok_or(Trap::Overflow(ty))?,
            BinOp::Div => {
                if r == 0 {
                    return Err(Trap::DivisionByZero);
                }
                l / r
            }
            BinOp::Rem => {
                if r == 0 {
                    return Err(Trap::DivisionByZero);
                }
                l % r
            }
        };
        if res > ty.max_unsigned() {
            return Err(Trap::Overflow(ty));
        }
        Ok(res)
    }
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

fn resolve_array(r: ArrayRef, array_params: &[usize]) -> usize {
    match r {
        ArrayRef::Global(id) => id.index(),
        ArrayRef::Param(id) => array_params[id.index()],
    }
}

fn eval_cond(cond: &Cond, frame: &Frame<'_>) -> bool {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => eval_relation(*rel, *ty, frame.values[left.index()], frame.values[right.index()]),
    }
}

fn eval_call(
    st: &mut State<'_>,
    func_id: FuncId,
    args: &[LowerArg],
    caller: &Frame<'_>,
) -> Result<Option<u64>, Stop> {
    let next_depth = caller.depth + 1;
    if next_depth > DEPTH_LIMIT {
        return Err(Stop::Trap(Trap::CallTooDeep));
    }
    let func = &st.funcs[func_id.index()];
    let mut callee_locals = vec![0u64; func.local_count()];
    let mut callee_values = vec![0u64; func.value_count()];
    let mut callee_arrays = vec![0usize; func.array_param_count];
    for (slot, arg) in func.params.iter().zip(args) {
        match (slot, arg) {
            (ParamSlot::Scalar(id), LowerArg::Scalar(v)) => {
                callee_locals[id.index()] = caller.values[v.index()];
            }
            (ParamSlot::Array(id), LowerArg::ArrayHandle(v)) => {
                let handle = usize::try_from(caller.values[v.index()])
                    .ok()
                    .filter(|&h| h < st.arrays.len())
                    .ok_or(Stop::Trap(Trap::IndexOutOfBounds))?;
                callee_arrays[id.index()] = handle;
            }
            _ => unreachable!("lower guarantees matching param/arg kinds"),
        }
    }
    let mut callee_frame = Frame {
        locals: &mut callee_locals,
        values: &mut callee_values,
        array_params: &callee_arrays,
        depth: next_depth,
    };
    match exec_stmts(st, &func.body, &mut callee_frame) {
        Ok(()) => Ok(None),
        Err(Stop::Returned(val)) => Ok(val),
        Err(other) => Err(other),
    }
}

fn exec_stmts(st: &mut State<'_>, stmts: &[Stmt], frame: &mut Frame<'_>) -> Result<(), Stop> {
    for stmt in stmts {
        match stmt {
            Stmt::Def(val, op) => {
                let result = match op {
                    Op::ConstBits(bits) => *bits,
                    Op::LoadVar(Var::Global(id)) => st.globals[id.index()],
                    Op::LoadVar(Var::Local(id)) => frame.locals[id.index()],
                    Op::Binary {
                        op,
                        ty,
                        left,
                        right,
                        overflow: _,
                    } => eval_binary(
                        *op,
                        *ty,
                        frame.values[left.index()],
                        frame.values[right.index()],
                    )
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
                        if !((x >= -9223372036854775808.0) && (x < 9223372036854775808.0)) {
                            return Err(Stop::Trap(Trap::NoI64));
                        }
                        let rounded = match rounding {
                            Rounding::TiesToEven => x.round_ties_even(),
                            Rounding::TowardZero => x.trunc(),
                        };
                        (rounded as i64) as u64
                    }
                    Op::ArrayGet {
                        array,
                        elem_ty: _,
                        index,
                        bounds: _,
                    } => {
                        let idx = frame.values[index.index()] as i64;
                        let arr = &st.arrays[resolve_array(*array, frame.array_params)];
                        let Ok(i) = usize::try_from(idx) else {
                            return Err(Stop::Trap(Trap::IndexOutOfBounds));
                        };
                        if i >= arr.len() {
                            return Err(Stop::Trap(Trap::IndexOutOfBounds));
                        }
                        arr[i]
                    }
                    Op::ArrayLen(array) => {
                        st.arrays[resolve_array(*array, frame.array_params)].len() as u64
                    }
                    Op::ArrayHandle(array) => resolve_array(*array, frame.array_params) as u64,
                    Op::Call { func, args } => eval_call(st, *func, args, frame)?.unwrap_or(0),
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
                let arr = &mut st.arrays[resolve_array(*array, frame.array_params)];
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
                st.arrays[resolve_array(*array, frame.array_params)].push(val);
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                if eval_cond(cond, frame) {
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
                if eval_cond(cond, frame) {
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
                if !eval_cond(cond, frame) {
                    break;
                }
                exec_stmts(st, body, frame)?;
            },
            Stmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                let l = frame.values[left.index()];
                let r = frame.values[right.index()];
                if !eval_relation(*rel, *ty, l, r) {
                    return Err(Stop::ExpectFailed(format!(
                        "{}{}{}{}\n",
                        expect_prefix(*line, *column),
                        format_value(*ty, l),
                        rel.expect_middle(),
                        format_value(*ty, r)
                    )));
                }
            }
            Stmt::StoreVar(Var::Global(id), val) => {
                st.globals[id.index()] = frame.values[val.index()];
            }
            Stmt::StoreVar(Var::Local(id), val) => {
                frame.locals[id.index()] = frame.values[val.index()];
            }
            Stmt::Return(val) => {
                return Err(Stop::Returned(val.map(|v| frame.values[v.index()])));
            }
            Stmt::CallVoid { func, args } => {
                let _ = eval_call(st, *func, args, frame)?;
            }
            Stmt::Print { ty, value, newline } => {
                let text = format_value(*ty, frame.values[value.index()]);
                if *newline {
                    (st.emit)(&format!("{text}\n"));
                } else {
                    (st.emit)(&text);
                }
            }
            Stmt::Line { x1, y1, x2, y2 } => {
                (st.emit)(&format_line(frame.values, *x1, *y1, *x2, *y2));
            }
        }
    }
    Ok(())
}

pub(crate) fn execute(bytes: &[u8], emit: &mut dyn FnMut(&str)) -> Result<Outcome, DecodeError> {
    let program = decode(bytes)?;
    let mut st = State {
        funcs: &program.funcs,
        globals: vec![0u64; program.global_count()],
        arrays: vec![Vec::new(); program.array_count],
        heap_used: 0,
        emit,
    };
    let mut main_values = vec![0u64; program.main_value_count()];
    let mut frame = Frame {
        locals: &mut [],
        values: &mut main_values,
        array_params: &[],
        depth: 0,
    };
    match exec_stmts(&mut st, &program.stmts, &mut frame) {
        Ok(()) | Err(Stop::Returned(_)) => Ok(Outcome::Finished),
        Err(Stop::Trap(trap)) => Ok(Outcome::Trapped(trap)),
        Err(Stop::ExpectFailed(msg)) => Ok(Outcome::Failed(msg)),
    }
}
