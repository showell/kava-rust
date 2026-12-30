#![deny(dead_code, unused, unreachable_patterns)]

use kava_check::{CheckedProgram, Expr, Stmt};
use kava_vocab::{Id, Trap};

const MAGIC: &[u8; 4] = b"KRVM";
const VERSION: u8 = 1;

const TAG_EXPR_I64: u8 = 1;
const TAG_EXPR_GLOBAL: u8 = 2;
const TAG_EXPR_ADD: u8 = 3;

const TAG_STMT_BIND: u8 = 1;
const TAG_STMT_PRINT_LINE: u8 = 2;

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

fn write_expr(out: &mut Vec<u8>, expr: &Expr) {
    match expr {
        Expr::I64(n) => {
            out.push(TAG_EXPR_I64);
            write_i64(out, *n);
        }
        Expr::Global(id) => {
            out.push(TAG_EXPR_GLOBAL);
            write_u32(out, u32::try_from(id.index()).expect("global id fits in u32"));
        }
        Expr::Add(left, right) => {
            out.push(TAG_EXPR_ADD);
            write_expr(out, left);
            write_expr(out, right);
        }
    }
}

pub fn emit(program: &CheckedProgram) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    write_u32(
        &mut out,
        u32::try_from(program.global_count).expect("global count fits in u32"),
    );
    write_u32(
        &mut out,
        u32::try_from(program.stmts.len()).expect("stmt count fits in u32"),
    );
    for stmt in &program.stmts {
        match stmt {
            Stmt::Bind(id, expr) => {
                out.push(TAG_STMT_BIND);
                write_u32(&mut out, u32::try_from(id.index()).expect("global id fits in u32"));
                write_expr(&mut out, expr);
            }
            Stmt::PrintLine(expr) => {
                out.push(TAG_STMT_PRINT_LINE);
                write_expr(&mut out, expr);
            }
        }
    }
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

    fn read_expr(&mut self, global_count: usize) -> Result<Expr, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_EXPR_I64 => Ok(Expr::I64(self.i64()?)),
            TAG_EXPR_GLOBAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= global_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(Expr::Global(kava_check::GlobalId::from_index(idx)))
            }
            TAG_EXPR_ADD => {
                let left = self.read_expr(global_count)?;
                let right = self.read_expr(global_count)?;
                Ok(Expr::Add(Box::new(left), Box::new(right)))
            }
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_stmt(&mut self, global_count: usize) -> Result<Stmt, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_STMT_BIND => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= global_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                let expr = self.read_expr(global_count)?;
                Ok(Stmt::Bind(kava_check::GlobalId::from_index(idx), expr))
            }
            TAG_STMT_PRINT_LINE => Ok(Stmt::PrintLine(self.read_expr(global_count)?)),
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
    let stmt_count = reader.u32()? as usize;
    let mut stmts = Vec::with_capacity(stmt_count);
    for _ in 0..stmt_count {
        stmts.push(reader.read_stmt(global_count)?);
    }
    if reader.pos != bytes.len() {
        return Err(DecodeError { at_byte: reader.pos });
    }
    Ok(CheckedProgram {
        global_count,
        stmts,
    })
}

fn eval_expr(expr: &Expr, globals: &[i64]) -> Result<i64, Trap> {
    match expr {
        Expr::I64(n) => Ok(*n),
        Expr::Global(id) => Ok(globals[id.index()]),
        Expr::Add(left, right) => {
            let l = eval_expr(left, globals)?;
            let r = eval_expr(right, globals)?;
            l.checked_add(r).ok_or(Trap::I64Overflow)
        }
    }
}

pub fn execute(bytes: &[u8], emit: &mut dyn FnMut(&str)) -> Result<Outcome, DecodeError> {
    let program = decode(bytes)?;
    let mut globals = vec![0i64; program.global_count];
    for stmt in &program.stmts {
        match stmt {
            Stmt::Bind(id, expr) => match eval_expr(expr, &globals) {
                Ok(value) => globals[id.index()] = value,
                Err(trap) => return Ok(Outcome::Trapped(trap)),
            },
            Stmt::PrintLine(expr) => match eval_expr(expr, &globals) {
                Ok(value) => emit(&format!("{value}\n")),
                Err(trap) => return Ok(Outcome::Trapped(trap)),
            },
        }
    }
    Ok(Outcome::Finished)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_j11_i64_and_traps_on_overflow() {
        let program = CheckedProgram {
            global_count: 3,
            stmts: vec![
                Stmt::Bind(kava_check::GlobalId::from_index(0), Expr::I64(1)),
                Stmt::Bind(kava_check::GlobalId::from_index(1), Expr::I64(10)),
                Stmt::Bind(
                    kava_check::GlobalId::from_index(2),
                    Expr::Add(
                        Box::new(Expr::Global(kava_check::GlobalId::from_index(1))),
                        Box::new(Expr::Global(kava_check::GlobalId::from_index(0))),
                    ),
                ),
                Stmt::PrintLine(Expr::Global(kava_check::GlobalId::from_index(2))),
            ],
        };
        let bytes = emit(&program);
        let mut out = String::new();
        assert_eq!(
            execute(&bytes, &mut |s| out.push_str(s)).unwrap(),
            Outcome::Finished
        );
        assert_eq!(out, "11\n");

        let overflow = CheckedProgram {
            global_count: 0,
            stmts: vec![Stmt::PrintLine(Expr::Add(
                Box::new(Expr::I64(i64::MAX)),
                Box::new(Expr::I64(1)),
            ))],
        };
        let bad_bytes = emit(&overflow);
        assert_eq!(
            execute(&bad_bytes, &mut |_| {}).unwrap(),
            Outcome::Trapped(Trap::I64Overflow)
        );
    }

    #[test]
    fn rejects_corrupt_header() {
        assert_eq!(execute(b"NOPE", &mut |_| {}), Err(DecodeError { at_byte: 0 }));
    }
}
