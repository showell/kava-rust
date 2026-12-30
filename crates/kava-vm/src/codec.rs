use kava_check::{
    ArgExpr, ArrayGlobalId, ArrayParamId, ArrayRef, BoolExpr, CheckedProgram, FuncDef, IntExpr,
    ParamSlot, Stmt, Var,
};
use kava_vocab::{BinOp, Id, IntegerType, Relation};

const MAGIC: &[u8; 4] = b"KRVM";
const VERSION: u8 = 7;

const TAG_VAR_GLOBAL: u8 = 1;
const TAG_VAR_LOCAL: u8 = 2;

const TAG_ARR_GLOBAL: u8 = 1;
const TAG_ARR_PARAM: u8 = 2;

const TAG_ARG_INT: u8 = 1;
const TAG_ARG_ARRAY: u8 = 2;

const TAG_INT_LIT: u8 = 1;
const TAG_INT_VAR: u8 = 2;
const TAG_INT_BINARY: u8 = 3;
const TAG_INT_IF: u8 = 4;
const TAG_INT_CALL: u8 = 5;
const TAG_INT_ARRAY_GET: u8 = 6;
const TAG_INT_ARRAY_LEN: u8 = 7;

const TAG_BOOL_COMPARE: u8 = 1;

const TAG_STMT_BIND: u8 = 1;
const TAG_STMT_PRINT_LINE: u8 = 2;
const TAG_STMT_ASSIGN: u8 = 3;
const TAG_STMT_WHILE: u8 = 4;
const TAG_STMT_EXPECT: u8 = 5;
const TAG_STMT_IF: u8 = 6;
const TAG_STMT_RETURN: u8 = 7;
const TAG_STMT_CALL_VOID: u8 = 8;
const TAG_STMT_INIT_ARRAY: u8 = 9;
const TAG_STMT_ARRAY_SET: u8 = 10;
const TAG_STMT_ARRAY_PUSH: u8 = 11;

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

fn write_array_ref(out: &mut Vec<u8>, r: ArrayRef) {
    match r {
        ArrayRef::Global(id) => {
            out.push(TAG_ARR_GLOBAL);
            write_u32(out, u32::try_from(id.index()).expect("array global id fits u32"));
        }
        ArrayRef::Param(id) => {
            out.push(TAG_ARR_PARAM);
            write_u32(out, u32::try_from(id.index()).expect("array param id fits u32"));
        }
    }
}

fn write_args(out: &mut Vec<u8>, args: &[ArgExpr]) {
    write_u32(out, u32::try_from(args.len()).expect("args fit u32"));
    for arg in args {
        match arg {
            ArgExpr::Int(expr) => {
                out.push(TAG_ARG_INT);
                write_int(out, expr);
            }
            ArgExpr::Array(r) => {
                out.push(TAG_ARG_ARRAY);
                write_array_ref(out, *r);
            }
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
            write_args(out, args);
        }
        IntExpr::ArrayGet {
            array,
            elem_ty,
            index,
        } => {
            out.push(TAG_INT_ARRAY_GET);
            out.push(elem_ty.tag());
            write_array_ref(out, *array);
            write_int(out, index);
        }
        IntExpr::ArrayLen { array } => {
            out.push(TAG_INT_ARRAY_LEN);
            write_array_ref(out, *array);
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
            Stmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                out.push(TAG_STMT_INIT_ARRAY);
                write_u32(out, u32::try_from(id.index()).expect("array id fits u32"));
                out.push(elem_ty.tag());
                write_u32(out, u32::try_from(elements.len()).expect("elems fit u32"));
                for e in elements {
                    write_int(out, e);
                }
            }
            Stmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
            } => {
                out.push(TAG_STMT_ARRAY_SET);
                out.push(elem_ty.tag());
                write_array_ref(out, *array);
                write_int(out, index);
                write_int(out, value);
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                out.push(TAG_STMT_ARRAY_PUSH);
                out.push(elem_ty.tag());
                write_array_ref(out, *array);
                write_int(out, value);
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
                write_args(out, args);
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
    write_u32(&mut out, u32::try_from(program.array_count).expect("arrays fit u32"));
    write_u32(&mut out, u32::try_from(program.funcs.len()).expect("funcs fit u32"));
    for func in &program.funcs {
        write_u32(&mut out, u32::try_from(func.local_count).expect("locals fit u32"));
        write_u32(&mut out, u32::try_from(func.array_param_count).expect("arr params fit u32"));
        write_u32(&mut out, u32::try_from(func.params.len()).expect("params fit u32"));
        for p in &func.params {
            match p {
                ParamSlot::Int(id) => {
                    out.push(TAG_ARG_INT);
                    write_u32(&mut out, u32::try_from(id.index()).expect("param id fits u32"));
                }
                ParamSlot::Array(id) => {
                    out.push(TAG_ARG_ARRAY);
                    write_u32(&mut out, u32::try_from(id.index()).expect("arr param id fits u32"));
                }
            }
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

#[derive(Copy, Clone)]
struct Counts {
    globals: usize,
    arrays: usize,
    funcs: usize,
    locals: usize,
    array_params: usize,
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

    fn read_var(&mut self, c: Counts) -> Result<Var, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_VAR_GLOBAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= c.globals {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(Var::Global(kava_check::GlobalId::from_index(idx)))
            }
            TAG_VAR_LOCAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= c.locals {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(Var::Local(kava_check::LocalId::from_index(idx)))
            }
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_array_ref(&mut self, c: Counts) -> Result<ArrayRef, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_ARR_GLOBAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= c.arrays {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(ArrayRef::Global(ArrayGlobalId::from_index(idx)))
            }
            TAG_ARR_PARAM => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= c.array_params {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(ArrayRef::Param(ArrayParamId::from_index(idx)))
            }
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_args(&mut self, c: Counts) -> Result<Vec<ArgExpr>, DecodeError> {
        let argc = self.u32()? as usize;
        let mut args = Vec::with_capacity(argc);
        for _ in 0..argc {
            let tag_at = self.pos;
            match self.byte()? {
                TAG_ARG_INT => args.push(ArgExpr::Int(self.read_int(c)?)),
                TAG_ARG_ARRAY => args.push(ArgExpr::Array(self.read_array_ref(c)?)),
                _ => return Err(DecodeError { at_byte: tag_at }),
            }
        }
        Ok(args)
    }

    fn read_bool(&mut self, c: Counts) -> Result<BoolExpr, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_BOOL_COMPARE => {
                let rel = self.relation()?;
                let ty = self.int_type()?;
                let left = self.read_int(c)?;
                let right = self.read_int(c)?;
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

    fn read_int(&mut self, c: Counts) -> Result<IntExpr, DecodeError> {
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
                Ok(IntExpr::Var {
                    var: self.read_var(c)?,
                    ty,
                })
            }
            TAG_INT_BINARY => {
                let op = self.binop()?;
                let ty = self.int_type()?;
                let left = self.read_int(c)?;
                let right = self.read_int(c)?;
                Ok(IntExpr::Binary {
                    op,
                    ty,
                    left: Box::new(left),
                    right: Box::new(right),
                })
            }
            TAG_INT_IF => {
                let ty = self.int_type()?;
                let cond = self.read_bool(c)?;
                let then_expr = self.read_int(c)?;
                let else_expr = self.read_int(c)?;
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
                if idx >= c.funcs {
                    return Err(DecodeError { at_byte: id_at });
                }
                let args = self.read_args(c)?;
                Ok(IntExpr::Call {
                    func: kava_check::FuncId::from_index(idx),
                    ty,
                    args,
                })
            }
            TAG_INT_ARRAY_GET => {
                let elem_ty = self.int_type()?;
                let array = self.read_array_ref(c)?;
                let index = self.read_int(c)?;
                Ok(IntExpr::ArrayGet {
                    array,
                    elem_ty,
                    index: Box::new(index),
                })
            }
            TAG_INT_ARRAY_LEN => Ok(IntExpr::ArrayLen {
                array: self.read_array_ref(c)?,
            }),
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_stmts(&mut self, c: Counts) -> Result<Vec<Stmt>, DecodeError> {
        let count = self.u32()? as usize;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            let tag_at = self.pos;
            let stmt = match self.byte()? {
                TAG_STMT_BIND => Stmt::Bind(self.read_var(c)?, self.read_int(c)?),
                TAG_STMT_ASSIGN => Stmt::Assign(self.read_var(c)?, self.read_int(c)?),
                TAG_STMT_INIT_ARRAY => {
                    let id_at = self.pos;
                    let idx = self.u32()? as usize;
                    if idx >= c.arrays {
                        return Err(DecodeError { at_byte: id_at });
                    }
                    let elem_ty = self.int_type()?;
                    let len = self.u32()? as usize;
                    let mut elements = Vec::with_capacity(len);
                    for _ in 0..len {
                        elements.push(self.read_int(c)?);
                    }
                    Stmt::InitArray {
                        id: ArrayGlobalId::from_index(idx),
                        elem_ty,
                        elements,
                    }
                }
                TAG_STMT_ARRAY_SET => {
                    let elem_ty = self.int_type()?;
                    let array = self.read_array_ref(c)?;
                    let index = self.read_int(c)?;
                    let value = self.read_int(c)?;
                    Stmt::ArraySet {
                        array,
                        elem_ty,
                        index,
                        value,
                    }
                }
                TAG_STMT_ARRAY_PUSH => {
                    let elem_ty = self.int_type()?;
                    let array = self.read_array_ref(c)?;
                    let value = self.read_int(c)?;
                    Stmt::ArrayPush {
                        array,
                        elem_ty,
                        value,
                    }
                }
                TAG_STMT_WHILE => Stmt::While {
                    cond: self.read_bool(c)?,
                    body: self.read_stmts(c)?,
                },
                TAG_STMT_IF => Stmt::If {
                    cond: self.read_bool(c)?,
                    then_body: self.read_stmts(c)?,
                    else_body: self.read_stmts(c)?,
                },
                TAG_STMT_EXPECT => {
                    let rel = self.relation()?;
                    let ty = self.int_type()?;
                    let line = self.u32()? as usize;
                    let column = self.u32()? as usize;
                    let left = self.read_int(c)?;
                    let right = self.read_int(c)?;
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
                    let at = self.pos;
                    match self.byte()? {
                        0 => Stmt::Return(None),
                        1 => Stmt::Return(Some(self.read_int(c)?)),
                        _ => return Err(DecodeError { at_byte: at }),
                    }
                }
                TAG_STMT_CALL_VOID => {
                    let id_at = self.pos;
                    let idx = self.u32()? as usize;
                    if idx >= c.funcs {
                        return Err(DecodeError { at_byte: id_at });
                    }
                    Stmt::CallVoid {
                        func: kava_check::FuncId::from_index(idx),
                        args: self.read_args(c)?,
                    }
                }
                TAG_STMT_PRINT_LINE => Stmt::PrintLine(self.read_int(c)?),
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
    let globals = reader.u32()? as usize;
    let arrays = reader.u32()? as usize;
    let func_count = reader.u32()? as usize;
    let mut funcs = Vec::with_capacity(func_count);
    for _ in 0..func_count {
        let locals = reader.u32()? as usize;
        let array_params = reader.u32()? as usize;
        let param_count = reader.u32()? as usize;
        let mut params = Vec::with_capacity(param_count);
        for _ in 0..param_count {
            let tag_at = reader.pos;
            match reader.byte()? {
                TAG_ARG_INT => {
                    let at = reader.pos;
                    let idx = reader.u32()? as usize;
                    if idx >= locals {
                        return Err(DecodeError { at_byte: at });
                    }
                    params.push(ParamSlot::Int(kava_check::LocalId::from_index(idx)));
                }
                TAG_ARG_ARRAY => {
                    let at = reader.pos;
                    let idx = reader.u32()? as usize;
                    if idx >= array_params {
                        return Err(DecodeError { at_byte: at });
                    }
                    params.push(ParamSlot::Array(ArrayParamId::from_index(idx)));
                }
                _ => return Err(DecodeError { at_byte: tag_at }),
            }
        }
        let ret_at = reader.pos;
        let ret_ty = match reader.byte()? {
            0 => None,
            t => Some(IntegerType::from_tag(t).ok_or(DecodeError { at_byte: ret_at })?),
        };
        let c = Counts {
            globals,
            arrays,
            funcs: func_count,
            locals,
            array_params,
        };
        let body = reader.read_stmts(c)?;
        funcs.push(FuncDef {
            params,
            local_count: locals,
            array_param_count: array_params,
            ret_ty,
            body,
        });
    }
    let main_c = Counts {
        globals,
        arrays,
        funcs: func_count,
        locals: 0,
        array_params: 0,
    };
    let stmts = reader.read_stmts(main_c)?;
    if reader.pos != bytes.len() {
        return Err(DecodeError { at_byte: reader.pos });
    }
    Ok(CheckedProgram {
        global_count: globals,
        array_count: arrays,
        funcs,
        stmts,
    })
}
