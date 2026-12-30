use kava_check::{BoolExpr, FuncDef, FuncId, IntExpr, Stmt, Var};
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

fn eval_call(
    func_id: FuncId,
    args: &[IntExpr],
    funcs: &[FuncDef],
    globals: &mut [u64],
    locals: &[u64],
    depth: u32,
    emit: &mut dyn FnMut(&str),
) -> Result<Option<u64>, Stop> {
    let next_depth = depth + 1;
    if next_depth >= DEPTH_LIMIT {
        return Err(Stop::Trap(Trap::CallTooDeep));
    }
    let func = &funcs[func_id.index()];
    let mut callee_locals = vec![0u64; func.local_count];
    for (param, arg) in func.params.iter().zip(args) {
        callee_locals[param.index()] = eval_int(arg, funcs, globals, locals, depth, emit)?;
    }
    match exec_stmts(&func.body, funcs, globals, &mut callee_locals, next_depth, emit) {
        Ok(()) => Ok(None),
        Err(Stop::Returned(val)) => Ok(val),
        Err(other) => Err(other),
    }
}

fn eval_bool(
    expr: &BoolExpr,
    funcs: &[FuncDef],
    globals: &mut [u64],
    locals: &[u64],
    depth: u32,
    emit: &mut dyn FnMut(&str),
) -> Result<bool, Stop> {
    match expr {
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            let l = eval_int(left, funcs, globals, locals, depth, emit)?;
            let r = eval_int(right, funcs, globals, locals, depth, emit)?;
            Ok(eval_relation(*rel, *ty, l, r))
        }
    }
}

fn eval_int(
    expr: &IntExpr,
    funcs: &[FuncDef],
    globals: &mut [u64],
    locals: &[u64],
    depth: u32,
    emit: &mut dyn FnMut(&str),
) -> Result<u64, Stop> {
    match expr {
        IntExpr::Literal { ty: _, bits } => Ok(*bits),
        IntExpr::Var { var: Var::Global(id), .. } => Ok(globals[id.index()]),
        IntExpr::Var { var: Var::Local(id), .. } => Ok(locals[id.index()]),
        IntExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            let l = eval_int(left, funcs, globals, locals, depth, emit)?;
            let r = eval_int(right, funcs, globals, locals, depth, emit)?;
            eval_binary(*op, *ty, l, r).map_err(Stop::Trap)
        }
        IntExpr::If {
            ty: _,
            cond,
            then_expr,
            else_expr,
        } => {
            if eval_bool(cond, funcs, globals, locals, depth, emit)? {
                eval_int(then_expr, funcs, globals, locals, depth, emit)
            } else {
                eval_int(else_expr, funcs, globals, locals, depth, emit)
            }
        }
        IntExpr::Call { func, ty: _, args } => Ok(eval_call(
            *func, args, funcs, globals, locals, depth, emit,
        )?
        .expect("value call returned a value")),
    }
}

fn exec_stmts(
    stmts: &[Stmt],
    funcs: &[FuncDef],
    globals: &mut [u64],
    locals: &mut [u64],
    depth: u32,
    emit: &mut dyn FnMut(&str),
) -> Result<(), Stop> {
    for stmt in stmts {
        match stmt {
            Stmt::Bind(var, expr) | Stmt::Assign(var, expr) => {
                let value = eval_int(expr, funcs, globals, locals, depth, emit)?;
                match var {
                    Var::Global(id) => globals[id.index()] = value,
                    Var::Local(id) => locals[id.index()] = value,
                }
            }
            Stmt::While { cond, body } => {
                while eval_bool(cond, funcs, globals, locals, depth, emit)? {
                    exec_stmts(body, funcs, globals, locals, depth, emit)?;
                }
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                if eval_bool(cond, funcs, globals, locals, depth, emit)? {
                    exec_stmts(then_body, funcs, globals, locals, depth, emit)?;
                } else {
                    exec_stmts(else_body, funcs, globals, locals, depth, emit)?;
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
                let l = eval_int(left, funcs, globals, locals, depth, emit)?;
                let r = eval_int(right, funcs, globals, locals, depth, emit)?;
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
                    Some(expr) => Some(eval_int(expr, funcs, globals, locals, depth, emit)?),
                };
                return Err(Stop::Returned(res));
            }
            Stmt::CallVoid { func, args } => {
                let _ = eval_call(*func, args, funcs, globals, locals, depth, emit)?;
            }
            Stmt::PrintLine(expr) => {
                let ty = expr.ty();
                let value = eval_int(expr, funcs, globals, locals, depth, emit)?;
                emit(&format!("{}\n", format_value(ty, value)));
            }
        }
    }
    Ok(())
}

pub(crate) fn execute(bytes: &[u8], emit: &mut dyn FnMut(&str)) -> Result<Outcome, DecodeError> {
    let program = decode(bytes)?;
    let mut globals = vec![0u64; program.global_count];
    match exec_stmts(&program.stmts, &program.funcs, &mut globals, &mut [], 0, emit) {
        Ok(()) | Err(Stop::Returned(_)) => Ok(Outcome::Finished),
        Err(Stop::Trap(trap)) => Ok(Outcome::Trapped(trap)),
        Err(Stop::ExpectFailed(msg)) => Ok(Outcome::Failed(msg)),
    }
}
