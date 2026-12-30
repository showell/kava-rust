use kava_check::{BoolExpr, CheckedProgram, FuncDef, IntExpr, Stmt};
use kava_vocab::{BinOp, Id, IntegerType, Relation};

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

pub(crate) fn emit(program: &CheckedProgram) -> Vec<u8> {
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

    fn relation(&mut self) -> Result<Relation, DecodeError> {
        let at = self.pos;
        Relation::from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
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

pub(crate) fn decode(bytes: &[u8]) -> Result<CheckedProgram, DecodeError> {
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
