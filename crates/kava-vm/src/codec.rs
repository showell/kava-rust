use kava_check::{BoolExpr, CheckedProgram, FuncDef, IntExpr, Stmt, Var};
use kava_vocab::{BinOp, Id, IntegerType, Relation};

const MAGIC: &[u8; 4] = b"KRVM";
const VERSION: u8 = 6;

const TAG_VAR_GLOBAL: u8 = 1;
const TAG_VAR_LOCAL: u8 = 2;

const TAG_INT_LIT: u8 = 1;
const TAG_INT_VAR: u8 = 2;
const TAG_INT_BINARY: u8 = 3;
const TAG_INT_IF: u8 = 4;
const TAG_INT_CALL: u8 = 5;

const TAG_BOOL_COMPARE: u8 = 1;

const TAG_STMT_BIND: u8 = 1;
const TAG_STMT_PRINT_LINE: u8 = 2;
const TAG_STMT_ASSIGN: u8 = 3;
const TAG_STMT_WHILE: u8 = 4;
const TAG_STMT_EXPECT: u8 = 5;
const TAG_STMT_IF: u8 = 6;
const TAG_STMT_RETURN: u8 = 7;
const TAG_STMT_CALL_VOID: u8 = 8;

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

fn write_var(out: &mut Vec<u8>, var: Var) {
    match var {
        Var::Global(id) => {
            out.push(TAG_VAR_GLOBAL);
            write_u32(out, u32::try_from(id.index()).expect("global id fits u32"));
        }
        Var::Local(id) => {
            out.push(TAG_VAR_LOCAL);
            write_u32(out, u32::try_from(id.index()).expect("local id fits u32"));
        }
    }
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
        IntExpr::Var { var, ty } => {
            out.push(TAG_INT_VAR);
            out.push(ty.tag());
            write_var(out, *var);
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
        IntExpr::Call { func, ty, args } => {
            out.push(TAG_INT_CALL);
            out.push(ty.tag());
            write_u32(out, u32::try_from(func.index()).expect("func id fits u32"));
            write_u32(out, u32::try_from(args.len()).expect("args fit u32"));
            for arg in args {
                write_int(out, arg);
            }
        }
    }
}

fn write_stmts(out: &mut Vec<u8>, stmts: &[Stmt]) {
    write_u32(out, u32::try_from(stmts.len()).expect("stmt count fits u32"));
    for stmt in stmts {
        match stmt {
            Stmt::Bind(var, expr) => {
                out.push(TAG_STMT_BIND);
                write_var(out, *var);
                write_int(out, expr);
            }
            Stmt::Assign(var, expr) => {
                out.push(TAG_STMT_ASSIGN);
                write_var(out, *var);
                write_int(out, expr);
            }
            Stmt::While { cond, body } => {
                out.push(TAG_STMT_WHILE);
                write_bool(out, cond);
                write_stmts(out, body);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                out.push(TAG_STMT_IF);
                write_bool(out, cond);
                write_stmts(out, then_body);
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
            Stmt::Return(val) => {
                out.push(TAG_STMT_RETURN);
                match val {
                    None => out.push(0),
                    Some(expr) => {
                        out.push(1);
                        write_int(out, expr);
                    }
                }
            }
            Stmt::CallVoid { func, args } => {
                out.push(TAG_STMT_CALL_VOID);
                write_u32(out, u32::try_from(func.index()).expect("func id fits u32"));
                write_u32(out, u32::try_from(args.len()).expect("args fit u32"));
                for arg in args {
                    write_int(out, arg);
                }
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
    write_u32(&mut out, u32::try_from(program.global_count).expect("globals fit u32"));
    write_u32(&mut out, u32::try_from(program.funcs.len()).expect("funcs fit u32"));
    for func in &program.funcs {
        write_u32(&mut out, u32::try_from(func.local_count).expect("locals fit u32"));
        write_u32(&mut out, u32::try_from(func.params.len()).expect("params fit u32"));
        for p in &func.params {
            write_u32(&mut out, u32::try_from(p.index()).expect("param id fits u32"));
        }
        match func.ret_ty {
            None => out.push(0),
            Some(ty) => out.push(ty.tag()),
        }
        write_stmts(&mut out, &func.body);
    }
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

    fn read_var(&mut self, global_count: usize, local_count: usize) -> Result<Var, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_VAR_GLOBAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= global_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(Var::Global(kava_check::GlobalId::from_index(idx)))
            }
            TAG_VAR_LOCAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= local_count {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(Var::Local(kava_check::LocalId::from_index(idx)))
            }
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_bool(
        &mut self,
        global_count: usize,
        func_count: usize,
        local_count: usize,
    ) -> Result<BoolExpr, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_BOOL_COMPARE => {
                let rel = self.relation()?;
                let ty = self.int_type()?;
                let left = self.read_int(global_count, func_count, local_count)?;
                let right = self.read_int(global_count, func_count, local_count)?;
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
        local_count: usize,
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
            TAG_INT_VAR => {
                let ty = self.int_type()?;
                let var = self.read_var(global_count, local_count)?;
                Ok(IntExpr::Var { var, ty })
            }
            TAG_INT_BINARY => {
                let op = self.binop()?;
                let ty = self.int_type()?;
                let left = self.read_int(global_count, func_count, local_count)?;
                let right = self.read_int(global_count, func_count, local_count)?;
                Ok(IntExpr::Binary {
                    op,
                    ty,
                    left: Box::new(left),
                    right: Box::new(right),
                })
            }
            TAG_INT_IF => {
                let ty = self.int_type()?;
                let cond = self.read_bool(global_count, func_count, local_count)?;
                let then_expr = self.read_int(global_count, func_count, local_count)?;
                let else_expr = self.read_int(global_count, func_count, local_count)?;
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
                let argc = self.u32()? as usize;
                let mut args = Vec::with_capacity(argc);
                for _ in 0..argc {
                    args.push(self.read_int(global_count, func_count, local_count)?);
                }
                Ok(IntExpr::Call {
                    func: kava_check::FuncId::from_index(idx),
                    ty,
                    args,
                })
            }
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_stmts(
        &mut self,
        global_count: usize,
        func_count: usize,
        local_count: usize,
    ) -> Result<Vec<Stmt>, DecodeError> {
        let count = self.u32()? as usize;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            let tag_at = self.pos;
            let stmt = match self.byte()? {
                TAG_STMT_BIND => {
                    let var = self.read_var(global_count, local_count)?;
                    let expr = self.read_int(global_count, func_count, local_count)?;
                    Stmt::Bind(var, expr)
                }
                TAG_STMT_ASSIGN => {
                    let var = self.read_var(global_count, local_count)?;
                    let expr = self.read_int(global_count, func_count, local_count)?;
                    Stmt::Assign(var, expr)
                }
                TAG_STMT_WHILE => {
                    let cond = self.read_bool(global_count, func_count, local_count)?;
                    let body = self.read_stmts(global_count, func_count, local_count)?;
                    Stmt::While { cond, body }
                }
                TAG_STMT_IF => {
                    let cond = self.read_bool(global_count, func_count, local_count)?;
                    let then_body = self.read_stmts(global_count, func_count, local_count)?;
                    let else_body = self.read_stmts(global_count, func_count, local_count)?;
                    Stmt::If {
                        cond,
                        then_body,
                        else_body,
                    }
                }
                TAG_STMT_EXPECT => {
                    let rel = self.relation()?;
                    let ty = self.int_type()?;
                    let line = self.u32()? as usize;
                    let column = self.u32()? as usize;
                    let left = self.read_int(global_count, func_count, local_count)?;
                    let right = self.read_int(global_count, func_count, local_count)?;
                    Stmt::Expect {
                        rel,
                        ty,
                        left,
                        right,
                        line,
                        column,
                    }
                }
                TAG_STMT_RETURN => {
                    let tag_at = self.pos;
                    match self.byte()? {
                        0 => Stmt::Return(None),
                        1 => Stmt::Return(Some(self.read_int(global_count, func_count, local_count)?)),
                        _ => return Err(DecodeError { at_byte: tag_at }),
                    }
                }
                TAG_STMT_CALL_VOID => {
                    let id_at = self.pos;
                    let idx = self.u32()? as usize;
                    if idx >= func_count {
                        return Err(DecodeError { at_byte: id_at });
                    }
                    let argc = self.u32()? as usize;
                    let mut args = Vec::with_capacity(argc);
                    for _ in 0..argc {
                        args.push(self.read_int(global_count, func_count, local_count)?);
                    }
                    Stmt::CallVoid {
                        func: kava_check::FuncId::from_index(idx),
                        args,
                    }
                }
                TAG_STMT_PRINT_LINE => {
                    Stmt::PrintLine(self.read_int(global_count, func_count, local_count)?)
                }
                _ => return Err(DecodeError { at_byte: tag_at }),
            };
            out.push(stmt);
        }
        Ok(out)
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
        let local_count = reader.u32()? as usize;
        let param_count = reader.u32()? as usize;
        let mut params = Vec::with_capacity(param_count);
        for _ in 0..param_count {
            let at = reader.pos;
            let idx = reader.u32()? as usize;
            if idx >= local_count {
                return Err(DecodeError { at_byte: at });
            }
            params.push(kava_check::LocalId::from_index(idx));
        }
        let ret_at = reader.pos;
        let ret_ty = match reader.byte()? {
            0 => None,
            t => Some(IntegerType::from_tag(t).ok_or(DecodeError { at_byte: ret_at })?),
        };
        let body = reader.read_stmts(global_count, func_count, local_count)?;
        funcs.push(FuncDef {
            params,
            local_count,
            ret_ty,
            body,
        });
    }
    let stmts = reader.read_stmts(global_count, func_count, 0)?;
    if reader.pos != bytes.len() {
        return Err(DecodeError { at_byte: reader.pos });
    }
    Ok(CheckedProgram {
        global_count,
        funcs,
        stmts,
    })
}
