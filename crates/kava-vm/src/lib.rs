#![deny(dead_code, unused, unreachable_patterns)]

use kava_check::{BoolExpr, CheckedProgram, FuncDef, IntExpr, Stmt};
use kava_vocab::{Id, Trap, DEPTH_LIMIT};

const MAGIC: &[u8; 4] = b"KRVM";
const VERSION: u8 = 3;

const TAG_INT_I64: u8 = 1;
const TAG_INT_GLOBAL: u8 = 2;
const TAG_INT_LOCAL: u8 = 3;
const TAG_INT_ADD: u8 = 4;
const TAG_INT_SUB: u8 = 5;
const TAG_INT_IF: u8 = 6;
const TAG_INT_CALL: u8 = 7;

const TAG_BOOL_LESS: u8 = 1;

const TAG_STMT_BIND: u8 = 1;
const TAG_STMT_PRINT_LINE: u8 = 2;
const TAG_STMT_ASSIGN: u8 = 3;
const TAG_STMT_WHILE: u8 = 4;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct DecodeError {
    pub at_byte: usize,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Outcome {
    Finished,
    Trapped(Trap),
}

fn write_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_i64(out: &mut Vec<u8>, value: i64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_bool(out: &mut Vec<u8>, expr: &BoolExpr) {
    match expr {
        BoolExpr::Less(left, right) => {
            out.push(TAG_BOOL_LESS);
            write_int(out, left);
            write_int(out, right);
        }
    }
}

fn write_int(out: &mut Vec<u8>, expr: &IntExpr) {
    match expr {
        IntExpr::I64(n) => {
            out.push(TAG_INT_I64);
            write_i64(out, *n);
        }
        IntExpr::Global(id) => {
            out.push(TAG_INT_GLOBAL);
            write_u32(out, u32::try_from(id.index()).expect("global id fits u32"));
        }
        IntExpr::Local(id) => {
            out.push(TAG_INT_LOCAL);
            write_u32(out, u32::try_from(id.index()).expect("local id fits u32"));
        }
        IntExpr::Add(left, right) => {
            out.push(TAG_INT_ADD);
            write_int(out, left);
            write_int(out, right);
        }
        IntExpr::Sub(left, right) => {
            out.push(TAG_INT_SUB);
            write_int(out, left);
            write_int(out, right);
        }
        IntExpr::If {
            cond,
            then_expr,
            else_expr,
        } => {
            out.push(TAG_INT_IF);
            write_bool(out, cond);
            write_int(out, then_expr);
            write_int(out, else_expr);
        }
        IntExpr::Call { func, arg } => {
            out.push(TAG_INT_CALL);
            write_u32(out, u32::try_from(func.index()).expect("func id fits u32"));
            write_int(out, arg);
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
        write_int(&mut out, &func.body);
    }
    write_u32(
        &mut out,
        u32::try_from(program.stmts.len()).expect("stmt count fits u32"),
    );
    write_stmts(&mut out, &program.stmts);
    out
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
            Stmt::PrintLine(expr) => {
                out.push(TAG_STMT_PRINT_LINE);
                write_int(out, expr);
            }
        }
    }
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

    fn u32(&mut self) -> Result<u32, DecodeError> {
        let start = self.pos;
        let end = start.checked_add(4).ok_or(DecodeError { at_byte: start })?;
        let slice = self.bytes.get(start..end).ok_or(DecodeError { at_byte: start })?;
        let arr: [u8; 4] = slice.try_into().expect("4 bytes");
        self.pos = end;
        Ok(u32::from_le_bytes(arr))
    }

    fn i64(&mut self) -> Result<i64, DecodeError> {
        let start = self.pos;
        let end = start.checked_add(8).ok_or(DecodeError { at_byte: start })?;
        let slice = self.bytes.get(start..end).ok_or(DecodeError { at_byte: start })?;
        let arr: [u8; 8] = slice.try_into().expect("8 bytes");
        self.pos = end;
        Ok(i64::from_le_bytes(arr))
    }

    fn read_bool(
        &mut self,
        global_count: usize,
        func_count: usize,
        param: Option<kava_check::LocalId>,
    ) -> Result<BoolExpr, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_BOOL_LESS => {
                let left = self.read_int(global_count, func_count, param)?;
                let right = self.read_int(global_count, func_count, param)?;
                Ok(BoolExpr::Less(Box::new(left), Box::new(right)))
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
            TAG_INT_I64 => Ok(IntExpr::I64(self.i64()?)),
            TAG_INT_GLOBAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= global_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(IntExpr::Global(kava_check::GlobalId::from_index(idx)))
            }
            TAG_INT_LOCAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                let id = kava_check::LocalId::from_index(idx);
                if param != Some(id) {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(IntExpr::Local(id))
            }
            TAG_INT_ADD => {
                let left = self.read_int(global_count, func_count, param)?;
                let right = self.read_int(global_count, func_count, param)?;
                Ok(IntExpr::Add(Box::new(left), Box::new(right)))
            }
            TAG_INT_SUB => {
                let left = self.read_int(global_count, func_count, param)?;
                let right = self.read_int(global_count, func_count, param)?;
                Ok(IntExpr::Sub(Box::new(left), Box::new(right)))
            }
            TAG_INT_IF => {
                let cond = self.read_bool(global_count, func_count, param)?;
                let then_expr = self.read_int(global_count, func_count, param)?;
                let else_expr = self.read_int(global_count, func_count, param)?;
                Ok(IntExpr::If {
                    cond,
                    then_expr: Box::new(then_expr),
                    else_expr: Box::new(else_expr),
                })
            }
            TAG_INT_CALL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= func_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                let arg = self.read_int(global_count, func_count, param)?;
                Ok(IntExpr::Call {
                    func: kava_check::FuncId::from_index(idx),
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
        let body = reader.read_int(global_count, func_count, Some(param))?;
        funcs.push(FuncDef { param, body });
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

fn eval_bool(
    expr: &BoolExpr,
    funcs: &[FuncDef],
    globals: &[i64],
    local: Option<i64>,
    depth: u32,
) -> Result<bool, Trap> {
    match expr {
        BoolExpr::Less(left, right) => {
            let l = eval_int(left, funcs, globals, local, depth)?;
            let r = eval_int(right, funcs, globals, local, depth)?;
            Ok(l < r)
        }
    }
}

fn eval_int(
    expr: &IntExpr,
    funcs: &[FuncDef],
    globals: &[i64],
    local: Option<i64>,
    depth: u32,
) -> Result<i64, Trap> {
    match expr {
        IntExpr::I64(n) => Ok(*n),
        IntExpr::Global(id) => Ok(globals[id.index()]),
        IntExpr::Local(_) => Ok(local.expect("local validated at decode")),
        IntExpr::Add(left, right) => {
            let l = eval_int(left, funcs, globals, local, depth)?;
            let r = eval_int(right, funcs, globals, local, depth)?;
            l.checked_add(r).ok_or(Trap::I64Overflow)
        }
        IntExpr::Sub(left, right) => {
            let l = eval_int(left, funcs, globals, local, depth)?;
            let r = eval_int(right, funcs, globals, local, depth)?;
            l.checked_sub(r).ok_or(Trap::I64Overflow)
        }
        IntExpr::If {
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
        IntExpr::Call { func, arg } => {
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
    globals: &mut [i64],
    emit: &mut dyn FnMut(&str),
) -> Result<(), Trap> {
    for stmt in stmts {
        match stmt {
            Stmt::Bind(id, expr) | Stmt::Assign(id, expr) => {
                let value = eval_int(expr, funcs, globals, None, 0)?;
                globals[id.index()] = value;
            }
            Stmt::While { cond, body } => {
                while eval_bool(cond, funcs, globals, None, 0)? {
                    exec_stmts(body, funcs, globals, emit)?;
                }
            }
            Stmt::PrintLine(expr) => {
                let value = eval_int(expr, funcs, globals, None, 0)?;
                emit(&format!("{value}\n"));
            }
        }
    }
    Ok(())
}

pub fn execute(bytes: &[u8], emit: &mut dyn FnMut(&str)) -> Result<Outcome, DecodeError> {
    let program = decode(bytes)?;
    let mut globals = vec![0i64; program.global_count];
    match exec_stmts(&program.stmts, &program.funcs, &mut globals, emit) {
        Ok(()) => Ok(Outcome::Finished),
        Err(trap) => Ok(Outcome::Trapped(trap)),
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
    fn traps_on_sub_underflow_and_deep_recursion() {
        let underflow = CheckedProgram {
            global_count: 0,
            funcs: vec![],
            stmts: vec![Stmt::PrintLine(IntExpr::Sub(
                Box::new(IntExpr::I64(i64::MIN)),
                Box::new(IntExpr::I64(1)),
            ))],
        };
        assert_eq!(
            execute(&emit(&underflow), &mut |_| {}).unwrap(),
            Outcome::Trapped(Trap::I64Overflow)
        );

        let recurse = CheckedProgram {
            global_count: 0,
            funcs: vec![FuncDef {
                param: kava_check::LocalId::from_index(0),
                body: IntExpr::Call {
                    func: kava_check::FuncId::from_index(0),
                    arg: Box::new(IntExpr::Local(kava_check::LocalId::from_index(0))),
                },
            }],
            stmts: vec![Stmt::PrintLine(IntExpr::Call {
                func: kava_check::FuncId::from_index(0),
                arg: Box::new(IntExpr::I64(0)),
            })],
        };
        assert_eq!(
            execute(&emit(&recurse), &mut |_| {}).unwrap(),
            Outcome::Trapped(Trap::CallTooDeep)
        );
    }
}
