use kava_check::{ArgExpr, ArrayRef, BoolExpr, FuncDef, FuncId, IntExpr, ParamSlot, Stmt, Var};
use kava_vocab::{expect_prefix, BinOp, Id, IntegerType, Relation, Trap, DEPTH_LIMIT};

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
    funcs: &'a [FuncDef],
    globals: Vec<u64>,
    arrays: Vec<Vec<u64>>,
    emit: &'a mut dyn FnMut(&str),
}

fn format_value(ty: IntegerType, bits: u64) -> String {
    if ty.is_signed() {
        format!("{}", bits as i64)
    } else {
        format!("{bits}")
    }
}

pub(crate) fn eval_binary(op: BinOp, ty: IntegerType, l: u64, r: u64) -> Result<u64, Trap> {
    if ty.is_signed() {
        let li = l as i64;
        let ri = r as i64;
        let (min_v, max_v) = match ty {
            IntegerType::I32 => (i64::from(i32::MIN), i64::from(i32::MAX)),
            IntegerType::I64 => (i64::MIN, i64::MAX),
            IntegerType::U8 | IntegerType::U32 | IntegerType::U64 => unreachable!(),
        };
        let res = match op {
            BinOp::Add => li.checked_add(ri).ok_or(Trap::Overflow(ty))?,
            BinOp::Sub => li.checked_sub(ri).ok_or(Trap::Overflow(ty))?,
            BinOp::Mul => li.checked_mul(ri).ok_or(Trap::Overflow(ty))?,
            BinOp::Div => {
                if ri == 0 {
                    return Err(Trap::DivisionByZero);
                }
                if li == min_v && ri == -1 {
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

fn eval_relation(rel: Relation, ty: IntegerType, l: u64, r: u64) -> bool {
    if ty.is_signed() {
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
    } else {
        match rel {
            Relation::Less => l < r,
            Relation::LessEqual => l <= r,
            Relation::Greater => l > r,
            Relation::GreaterEqual => l >= r,
            Relation::Equal => l == r,
            Relation::NotEqual => l != r,
        }
    }
}

fn resolve_array(r: ArrayRef, array_params: &[usize]) -> usize {
    match r {
        ArrayRef::Global(id) => id.index(),
        ArrayRef::Param(id) => array_params[id.index()],
    }
}

fn eval_call(
    st: &mut State<'_>,
    func_id: FuncId,
    args: &[ArgExpr],
    locals: &[u64],
    array_params: &[usize],
    depth: u32,
) -> Result<Option<u64>, Stop> {
    let next_depth = depth + 1;
    if next_depth >= DEPTH_LIMIT {
        return Err(Stop::Trap(Trap::CallTooDeep));
    }
    let func = &st.funcs[func_id.index()];
    let mut callee_locals = vec![0u64; func.local_count];
    let mut callee_arrays = vec![0usize; func.array_param_count];
    for (slot, arg) in func.params.iter().zip(args) {
        match (slot, arg) {
            (ParamSlot::Int(id), ArgExpr::Int(expr)) => {
                callee_locals[id.index()] = eval_int(st, expr, locals, array_params, depth)?;
            }
            (ParamSlot::Array(id), ArgExpr::Array(r)) => {
                callee_arrays[id.index()] = resolve_array(*r, array_params);
            }
            _ => unreachable!("checker guarantees matching param/arg kinds"),
        }
    }
    match exec_stmts(st, &func.body, &mut callee_locals, &callee_arrays, next_depth) {
        Ok(()) => Ok(None),
        Err(Stop::Returned(val)) => Ok(val),
        Err(other) => Err(other),
    }
}

fn eval_bool(
    st: &mut State<'_>,
    expr: &BoolExpr,
    locals: &[u64],
    array_params: &[usize],
    depth: u32,
) -> Result<bool, Stop> {
    match expr {
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            let l = eval_int(st, left, locals, array_params, depth)?;
            let r = eval_int(st, right, locals, array_params, depth)?;
            Ok(eval_relation(*rel, *ty, l, r))
        }
    }
}

fn eval_int(
    st: &mut State<'_>,
    expr: &IntExpr,
    locals: &[u64],
    array_params: &[usize],
    depth: u32,
) -> Result<u64, Stop> {
    match expr {
        IntExpr::Literal { ty: _, bits } => Ok(*bits),
        IntExpr::Var { var: Var::Global(id), .. } => Ok(st.globals[id.index()]),
        IntExpr::Var { var: Var::Local(id), .. } => Ok(locals[id.index()]),
        IntExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            let l = eval_int(st, left, locals, array_params, depth)?;
            let r = eval_int(st, right, locals, array_params, depth)?;
            eval_binary(*op, *ty, l, r).map_err(Stop::Trap)
        }
        IntExpr::If {
            ty: _,
            cond,
            then_expr,
            else_expr,
        } => {
            if eval_bool(st, cond, locals, array_params, depth)? {
                eval_int(st, then_expr, locals, array_params, depth)
            } else {
                eval_int(st, else_expr, locals, array_params, depth)
            }
        }
        IntExpr::Call { func, ty: _, args } => Ok(eval_call(
            st, *func, args, locals, array_params, depth,
        )?
        .expect("value call returned a value")),
        IntExpr::ArrayGet {
            array,
            elem_ty: _,
            index,
        } => {
            let idx = eval_int(st, index, locals, array_params, depth)? as i64;
            let arr = &st.arrays[resolve_array(*array, array_params)];
            if idx < 0 || (idx as usize) >= arr.len() {
                return Err(Stop::Trap(Trap::IndexOutOfBounds));
            }
            Ok(arr[idx as usize])
        }
        IntExpr::ArrayLen { array } => Ok(st.arrays[resolve_array(*array, array_params)].len() as u64),
    }
}

fn exec_stmts(
    st: &mut State<'_>,
    stmts: &[Stmt],
    locals: &mut [u64],
    array_params: &[usize],
    depth: u32,
) -> Result<(), Stop> {
    for stmt in stmts {
        match stmt {
            Stmt::Bind(var, expr) | Stmt::Assign(var, expr) => {
                let value = eval_int(st, expr, locals, array_params, depth)?;
                match var {
                    Var::Global(id) => st.globals[id.index()] = value,
                    Var::Local(id) => locals[id.index()] = value,
                }
            }
            Stmt::InitArray {
                id,
                elem_ty: _,
                elements,
            } => {
                let mut vals = Vec::with_capacity(elements.len());
                for e in elements {
                    vals.push(eval_int(st, e, locals, array_params, depth)?);
                }
                st.arrays[id.index()] = vals;
            }
            Stmt::ArraySet {
                array,
                elem_ty: _,
                index,
                value,
            } => {
                let idx = eval_int(st, index, locals, array_params, depth)? as i64;
                let val = eval_int(st, value, locals, array_params, depth)?;
                let arr = &mut st.arrays[resolve_array(*array, array_params)];
                if idx < 0 || (idx as usize) >= arr.len() {
                    return Err(Stop::Trap(Trap::IndexOutOfBounds));
                }
                arr[idx as usize] = val;
            }
            Stmt::ArrayPush {
                array,
                elem_ty: _,
                value,
            } => {
                let val = eval_int(st, value, locals, array_params, depth)?;
                st.arrays[resolve_array(*array, array_params)].push(val);
            }
            Stmt::While { cond, body } => {
                while eval_bool(st, cond, locals, array_params, depth)? {
                    exec_stmts(st, body, locals, array_params, depth)?;
                }
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                if eval_bool(st, cond, locals, array_params, depth)? {
                    exec_stmts(st, then_body, locals, array_params, depth)?;
                } else {
                    exec_stmts(st, else_body, locals, array_params, depth)?;
                }
            }
            Stmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                let l = eval_int(st, left, locals, array_params, depth)?;
                let r = eval_int(st, right, locals, array_params, depth)?;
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
            Stmt::Return(val) => {
                let res = match val {
                    None => None,
                    Some(expr) => Some(eval_int(st, expr, locals, array_params, depth)?),
                };
                return Err(Stop::Returned(res));
            }
            Stmt::CallVoid { func, args } => {
                let _ = eval_call(st, *func, args, locals, array_params, depth)?;
            }
            Stmt::PrintLine(expr) => {
                let ty = expr.ty();
                let value = eval_int(st, expr, locals, array_params, depth)?;
                (st.emit)(&format!("{}\n", format_value(ty, value)));
            }
        }
    }
    Ok(())
}

pub(crate) fn execute(bytes: &[u8], emit: &mut dyn FnMut(&str)) -> Result<Outcome, DecodeError> {
    let program = decode(bytes)?;
    let mut st = State {
        funcs: &program.funcs,
        globals: vec![0u64; program.global_count],
        arrays: vec![Vec::new(); program.array_count],
        emit,
    };
    match exec_stmts(&mut st, &program.stmts, &mut [], &[], 0) {
        Ok(()) | Err(Stop::Returned(_)) => Ok(Outcome::Finished),
        Err(Stop::Trap(trap)) => Ok(Outcome::Trapped(trap)),
        Err(Stop::ExpectFailed(msg)) => Ok(Outcome::Failed(msg)),
    }
}
