#![deny(dead_code, unused, unreachable_patterns)]

use kava_check::{BoolExpr, CheckedProgram, FuncDef, IntExpr, Stmt};
use kava_vocab::{expect_prefix, BinOp, Id, IntegerType, Relation, Trap, DEPTH_LIMIT};

const MAGIC: &[u8; 4] = b"KRVM";
const VERSION: u8 = 5;

const TAG_INT_LIT: u8 = 1;
const TAG_INT_GLOBAL: u8 = 2;
const TAG_INT_LOCAL: u8 = 3;
const TAG_INT_BINARY: u8 = 4;
const TAG_INT_IF: u8 = 5;
const TAG_INT_CALL: u8 = 6;

const TAG_BOOL_COMPARE: u8 = 1;

const TAG_STMT_BIND: u8 = 1;
const TAG_STMT_PRINT_LINE: u8 = 2;
const TAG_STMT_ASSIGN: u8 = 3;
const TAG_STMT_WHILE: u8 = 4;
const TAG_STMT_EXPECT: u8 = 5;
const TAG_STMT_IF: u8 = 6;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct DecodeError {
    pub at_byte: usize,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Outcome {
    Finished,
    Trapped(Trap),
    Failed(String),
}

fn write_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_bool(out: &mut Vec<u8>, expr: &BoolExpr) {
    match expr {
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            out.push(TAG_BOOL_COMPARE);
            out.push(rel.tag());
            out.push(ty.tag());
            write_int(out, left);
            write_int(out, right);
        }
    }
}

fn write_int(out: &mut Vec<u8>, expr: &IntExpr) {
    match expr {
        IntExpr::Literal { ty, bits } => {
            out.push(TAG_INT_LIT);
            out.push(ty.tag());
            write_u64(out, *bits);
        }
        IntExpr::Global { id, ty } => {
            out.push(TAG_INT_GLOBAL);
            out.push(ty.tag());
            write_u32(out, u32::try_from(id.index()).expect("global id fits u32"));
        }
        IntExpr::Local { id, ty } => {
            out.push(TAG_INT_LOCAL);
            out.push(ty.tag());
            write_u32(out, u32::try_from(id.index()).expect("local id fits u32"));
        }
        IntExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            out.push(TAG_INT_BINARY);
            out.push(op.tag());
            out.push(ty.tag());
            write_int(out, left);
            write_int(out, right);
        }
        IntExpr::If {
            ty,
            cond,
            then_expr,
            else_expr,
        } => {
            out.push(TAG_INT_IF);
            out.push(ty.tag());
            write_bool(out, cond);
            write_int(out, then_expr);
            write_int(out, else_expr);
        }
        IntExpr::Call { func, ty, arg } => {
            out.push(TAG_INT_CALL);
            out.push(ty.tag());
            write_u32(out, u32::try_from(func.index()).expect("func id fits u32"));
            write_int(out, arg);
        }
    }
}

fn write_stmts(out: &mut Vec<u8>, stmts: &[Stmt]) {
    for stmt in stmts {
        match stmt {
            Stmt::Bind(id, expr) => {
                out.push(TAG_STMT_BIND);
                write_u32(out, u32::try_from(id.index()).expect("global id fits u32"));
                write_int(out, expr);
            }
            Stmt::Assign(id, expr) => {
                out.push(TAG_STMT_ASSIGN);
                write_u32(out, u32::try_from(id.index()).expect("global id fits u32"));
                write_int(out, expr);
            }
            Stmt::While { cond, body } => {
                out.push(TAG_STMT_WHILE);
                write_bool(out, cond);
                write_u32(out, u32::try_from(body.len()).expect("body len fits u32"));
                write_stmts(out, body);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                out.push(TAG_STMT_IF);
                write_bool(out, cond);
                write_u32(out, u32::try_from(then_body.len()).expect("then len fits u32"));
                write_stmts(out, then_body);
                write_u32(out, u32::try_from(else_body.len()).expect("else len fits u32"));
                write_stmts(out, else_body);
            }
            Stmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                out.push(TAG_STMT_EXPECT);
                out.push(rel.tag());
                out.push(ty.tag());
                write_u32(out, u32::try_from(*line).expect("line fits u32"));
                write_u32(out, u32::try_from(*column).expect("column fits u32"));
                write_int(out, left);
                write_int(out, right);
            }
            Stmt::PrintLine(expr) => {
                out.push(TAG_STMT_PRINT_LINE);
                write_int(out, expr);
            }
        }
    }
}

pub fn emit(program: &CheckedProgram) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    write_u32(
        &mut out,
        u32::try_from(program.global_count).expect("global count fits u32"),
    );
    write_u32(
        &mut out,
        u32::try_from(program.funcs.len()).expect("func count fits u32"),
    );
    for func in &program.funcs {
        write_u32(
            &mut out,
            u32::try_from(func.param.index()).expect("param id fits u32"),
        );
        out.push(func.param_ty.tag());
        out.push(func.ret_ty.tag());
        write_int(&mut out, &func.body);
    }
    write_u32(
        &mut out,
        u32::try_from(program.stmts.len()).expect("stmt count fits u32"),
    );
    write_stmts(&mut out, &program.stmts);
    out
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, DecodeError> {
        let b = *self.bytes.get(self.pos).ok_or(DecodeError { at_byte: self.pos })?;
        self.pos += 1;
        Ok(b)
    }

    fn int_type(&mut self) -> Result<IntegerType, DecodeError> {
        let at = self.pos;
        IntegerType::from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
    }

    fn binop(&mut self) -> Result<BinOp, DecodeError> {
        let at = self.pos;
        BinOp::from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
    }

    fn u32(&mut self) -> Result<u32, DecodeError> {
        let start = self.pos;
        let end = start.checked_add(4).ok_or(DecodeError { at_byte: start })?;
        let slice = self.bytes.get(start..end).ok_or(DecodeError { at_byte: start })?;
        let arr: [u8; 4] = slice.try_into().expect("4 bytes");
        self.pos = end;
        Ok(u32::from_le_bytes(arr))
    }

    fn u64(&mut self) -> Result<u64, DecodeError> {
        let start = self.pos;
        let end = start.checked_add(8).ok_or(DecodeError { at_byte: start })?;
        let slice = self.bytes.get(start..end).ok_or(DecodeError { at_byte: start })?;
        let arr: [u8; 8] = slice.try_into().expect("8 bytes");
        self.pos = end;
        Ok(u64::from_le_bytes(arr))
    }

    fn relation(&mut self) -> Result<Relation, DecodeError> {
        let at = self.pos;
        Relation::from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
    }

    fn read_bool(
        &mut self,
        global_count: usize,
        func_count: usize,
        param: Option<kava_check::LocalId>,
    ) -> Result<BoolExpr, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_BOOL_COMPARE => {
                let rel = self.relation()?;
                let ty = self.int_type()?;
                let left = self.read_int(global_count, func_count, param)?;
                let right = self.read_int(global_count, func_count, param)?;
                Ok(BoolExpr::Compare {
                    rel,
                    ty,
                    left: Box::new(left),
                    right: Box::new(right),
                })
            }
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_int(
        &mut self,
        global_count: usize,
        func_count: usize,
        param: Option<kava_check::LocalId>,
    ) -> Result<IntExpr, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_INT_LIT => {
                let ty = self.int_type()?;
                Ok(IntExpr::Literal {
                    ty,
                    bits: self.u64()?,
                })
            }
            TAG_INT_GLOBAL => {
                let ty = self.int_type()?;
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= global_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(IntExpr::Global {
                    id: kava_check::GlobalId::from_index(idx),
                    ty,
                })
            }
            TAG_INT_LOCAL => {
                let ty = self.int_type()?;
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                let id = kava_check::LocalId::from_index(idx);
                if param != Some(id) {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(IntExpr::Local { id, ty })
            }
            TAG_INT_BINARY => {
                let op = self.binop()?;
                let ty = self.int_type()?;
                let left = self.read_int(global_count, func_count, param)?;
                let right = self.read_int(global_count, func_count, param)?;
                Ok(IntExpr::Binary {
                    op,
                    ty,
                    left: Box::new(left),
                    right: Box::new(right),
                })
            }
            TAG_INT_IF => {
                let ty = self.int_type()?;
                let cond = self.read_bool(global_count, func_count, param)?;
                let then_expr = self.read_int(global_count, func_count, param)?;
                let else_expr = self.read_int(global_count, func_count, param)?;
                Ok(IntExpr::If {
                    ty,
                    cond,
                    then_expr: Box::new(then_expr),
                    else_expr: Box::new(else_expr),
                })
            }
            TAG_INT_CALL => {
                let ty = self.int_type()?;
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= func_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                let arg = self.read_int(global_count, func_count, param)?;
                Ok(IntExpr::Call {
                    func: kava_check::FuncId::from_index(idx),
                    ty,
                    arg: Box::new(arg),
                })
            }
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_stmt(&mut self, global_count: usize, func_count: usize) -> Result<Stmt, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_STMT_BIND => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= global_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                let expr = self.read_int(global_count, func_count, None)?;
                Ok(Stmt::Bind(kava_check::GlobalId::from_index(idx), expr))
            }
            TAG_STMT_ASSIGN => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= global_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                let expr = self.read_int(global_count, func_count, None)?;
                Ok(Stmt::Assign(kava_check::GlobalId::from_index(idx), expr))
            }
            TAG_STMT_WHILE => {
                let cond = self.read_bool(global_count, func_count, None)?;
                let body_len = self.u32()? as usize;
                let mut body = Vec::with_capacity(body_len);
                for _ in 0..body_len {
                    body.push(self.read_stmt(global_count, func_count)?);
                }
                Ok(Stmt::While { cond, body })
            }
            TAG_STMT_IF => {
                let cond = self.read_bool(global_count, func_count, None)?;
                let then_len = self.u32()? as usize;
                let mut then_body = Vec::with_capacity(then_len);
                for _ in 0..then_len {
                    then_body.push(self.read_stmt(global_count, func_count)?);
                }
                let else_len = self.u32()? as usize;
                let mut else_body = Vec::with_capacity(else_len);
                for _ in 0..else_len {
                    else_body.push(self.read_stmt(global_count, func_count)?);
                }
                Ok(Stmt::If {
                    cond,
                    then_body,
                    else_body,
                })
            }
            TAG_STMT_EXPECT => {
                let rel = self.relation()?;
                let ty = self.int_type()?;
                let line = self.u32()? as usize;
                let column = self.u32()? as usize;
                let left = self.read_int(global_count, func_count, None)?;
                let right = self.read_int(global_count, func_count, None)?;
                Ok(Stmt::Expect {
                    rel,
                    ty,
                    left,
                    right,
                    line,
                    column,
                })
            }
            TAG_STMT_PRINT_LINE => Ok(Stmt::PrintLine(
                self.read_int(global_count, func_count, None)?,
            )),
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }
}

fn decode(bytes: &[u8]) -> Result<CheckedProgram, DecodeError> {
    if bytes.len() < 4 || &bytes[0..4] != MAGIC {
        return Err(DecodeError { at_byte: 0 });
    }
    let mut reader = Reader { bytes, pos: 4 };
    if reader.byte()? != VERSION {
        return Err(DecodeError { at_byte: 4 });
    }
    let global_count = reader.u32()? as usize;
    let func_count = reader.u32()? as usize;
    let mut funcs = Vec::with_capacity(func_count);
    for _ in 0..func_count {
        let param = kava_check::LocalId::from_index(reader.u32()? as usize);
        let param_ty = reader.int_type()?;
        let ret_ty = reader.int_type()?;
        let body = reader.read_int(global_count, func_count, Some(param))?;
        funcs.push(FuncDef {
            param,
            param_ty,
            ret_ty,
            body,
        });
    }
    let stmt_count = reader.u32()? as usize;
    let mut stmts = Vec::with_capacity(stmt_count);
    for _ in 0..stmt_count {
        stmts.push(reader.read_stmt(global_count, func_count)?);
    }
    if reader.pos != bytes.len() {
        return Err(DecodeError { at_byte: reader.pos });
    }
    Ok(CheckedProgram {
        global_count,
        funcs,
        stmts,
    })
}

fn format_value(ty: IntegerType, bits: u64) -> String {
    if ty.is_signed() {
        format!("{}", bits as i64)
    } else {
        format!("{bits}")
    }
}

fn eval_binary(op: BinOp, ty: IntegerType, l: u64, r: u64) -> Result<u64, Trap> {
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

enum Stop {
    Trap(Trap),
    ExpectFailed(String),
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

fn eval_bool(
    expr: &BoolExpr,
    funcs: &[FuncDef],
    globals: &[u64],
    local: Option<u64>,
    depth: u32,
) -> Result<bool, Trap> {
    match expr {
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            let l = eval_int(left, funcs, globals, local, depth)?;
            let r = eval_int(right, funcs, globals, local, depth)?;
            Ok(eval_relation(*rel, *ty, l, r))
        }
    }
}

fn eval_int(
    expr: &IntExpr,
    funcs: &[FuncDef],
    globals: &[u64],
    local: Option<u64>,
    depth: u32,
) -> Result<u64, Trap> {
    match expr {
        IntExpr::Literal { ty: _, bits } => Ok(*bits),
        IntExpr::Global { id, ty: _ } => Ok(globals[id.index()]),
        IntExpr::Local { .. } => Ok(local.expect("local validated at decode")),
        IntExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            let l = eval_int(left, funcs, globals, local, depth)?;
            let r = eval_int(right, funcs, globals, local, depth)?;
            eval_binary(*op, *ty, l, r)
        }
        IntExpr::If {
            ty: _,
            cond,
            then_expr,
            else_expr,
        } => {
            if eval_bool(cond, funcs, globals, local, depth)? {
                eval_int(then_expr, funcs, globals, local, depth)
            } else {
                eval_int(else_expr, funcs, globals, local, depth)
            }
        }
        IntExpr::Call { func, ty: _, arg } => {
            let next_depth = depth + 1;
            if next_depth >= DEPTH_LIMIT {
                return Err(Trap::CallTooDeep);
            }
            let arg_val = eval_int(arg, funcs, globals, local, depth)?;
            eval_int(&funcs[func.index()].body, funcs, globals, Some(arg_val), next_depth)
        }
    }
}

fn exec_stmts(
    stmts: &[Stmt],
    funcs: &[FuncDef],
    globals: &mut [u64],
    emit: &mut dyn FnMut(&str),
) -> Result<(), Stop> {
    for stmt in stmts {
        match stmt {
            Stmt::Bind(id, expr) | Stmt::Assign(id, expr) => {
                let value = eval_int(expr, funcs, globals, None, 0).map_err(Stop::Trap)?;
                globals[id.index()] = value;
            }
            Stmt::While { cond, body } => {
                while eval_bool(cond, funcs, globals, None, 0).map_err(Stop::Trap)? {
                    exec_stmts(body, funcs, globals, emit)?;
                }
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                if eval_bool(cond, funcs, globals, None, 0).map_err(Stop::Trap)? {
                    exec_stmts(then_body, funcs, globals, emit)?;
                } else {
                    exec_stmts(else_body, funcs, globals, emit)?;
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
                let l = eval_int(left, funcs, globals, None, 0).map_err(Stop::Trap)?;
                let r = eval_int(right, funcs, globals, None, 0).map_err(Stop::Trap)?;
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
            Stmt::PrintLine(expr) => {
                let ty = expr.ty();
                let value = eval_int(expr, funcs, globals, None, 0).map_err(Stop::Trap)?;
                emit(&format!("{}\n", format_value(ty, value)));
            }
        }
    }
    Ok(())
}

pub fn execute(bytes: &[u8], emit: &mut dyn FnMut(&str)) -> Result<Outcome, DecodeError> {
    let program = decode(bytes)?;
    let mut globals = vec![0u64; program.global_count];
    match exec_stmts(&program.stmts, &program.funcs, &mut globals, emit) {
        Ok(()) => Ok(Outcome::Finished),
        Err(Stop::Trap(trap)) => Ok(Outcome::Trapped(trap)),
        Err(Stop::ExpectFailed(msg)) => Ok(Outcome::Failed(msg)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_corrupt_header() {
        assert_eq!(execute(b"NOPE", &mut |_| {}), Err(DecodeError { at_byte: 0 }));
    }

    #[test]
    fn handles_signed_least_rem_and_div_by_zero() {
        assert_eq!(
            eval_binary(BinOp::Rem, IntegerType::I64, i64::MIN as u64, (-1i64) as u64),
            Ok(0)
        );
        assert_eq!(
            eval_binary(BinOp::Div, IntegerType::I64, i64::MIN as u64, (-1i64) as u64),
            Err(Trap::Overflow(IntegerType::I64))
        );
        assert_eq!(
            eval_binary(BinOp::Div, IntegerType::U64, 7, 0),
            Err(Trap::DivisionByZero)
        );
    }
}
