use kava_lower::{
    ArrayGlobalId, ArrayParamId, ArrayRef, Cond, FuncId, ValueId, LowerArg, LowerFunc,
    LowerProgram, Op, ParamSlot, Stmt, Var,
};
use kava_vocab::{BinOp, F64Op, Id, IntegerType, Relation, Rounding, ScalarType};

const MAGIC: &[u8; 4] = b"KRVM";
const VERSION: u8 = 12;

const TAG_VAR_GLOBAL: u8 = 1;
const TAG_VAR_LOCAL: u8 = 2;

const TAG_ARR_GLOBAL: u8 = 1;
const TAG_ARR_PARAM: u8 = 2;

const TAG_ARG_INT: u8 = 1;
const TAG_ARG_ARRAY: u8 = 2;

const TAG_OP_CONST: u8 = 1;
const TAG_OP_LOAD_VAR: u8 = 2;
const TAG_OP_BINARY: u8 = 3;
const TAG_OP_ARRAY_GET: u8 = 4;
const TAG_OP_ARRAY_LEN: u8 = 5;
const TAG_OP_CALL: u8 = 6;
const TAG_OP_F64_BINARY: u8 = 7;
const TAG_OP_F64_NEGATE: u8 = 8;
const TAG_OP_SQRT: u8 = 9;
const TAG_OP_TO_F64: u8 = 10;
const TAG_OP_ARRAY_HANDLE: u8 = 11;
const TAG_OP_ROUND_TO_I64: u8 = 12;

const TAG_STMT_DEF: u8 = 1;
const TAG_STMT_INIT_ARRAY: u8 = 2;
const TAG_STMT_ARRAY_SET: u8 = 3;
const TAG_STMT_ARRAY_PUSH: u8 = 4;
const TAG_STMT_IF_ELSE: u8 = 5;
const TAG_STMT_IF_STMT: u8 = 6;
const TAG_STMT_WHILE: u8 = 7;
const TAG_STMT_EXPECT: u8 = 8;
const TAG_STMT_STORE_VAR: u8 = 9;
const TAG_STMT_RETURN: u8 = 10;
const TAG_STMT_CALL_VOID: u8 = 11;
const TAG_STMT_PRINT: u8 = 12;
const TAG_STMT_LINE: u8 = 13;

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

fn write_val(out: &mut Vec<u8>, v: ValueId) {
    write_u32(out, u32::try_from(v.index()).expect("value id fits u32"));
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

fn write_args(out: &mut Vec<u8>, args: &[LowerArg]) {
    write_u32(out, u32::try_from(args.len()).expect("args fit u32"));
    for arg in args {
        match arg {
            LowerArg::Scalar(v) => {
                out.push(TAG_ARG_INT);
                write_val(out, *v);
            }
            LowerArg::ArrayHandle(v) => {
                out.push(TAG_ARG_ARRAY);
                write_val(out, *v);
            }
        }
    }
}

fn write_cond(out: &mut Vec<u8>, cond: &Cond) {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            out.push(rel.tag());
            out.push(ty.tag());
            write_val(out, *left);
            write_val(out, *right);
        }
    }
}

fn write_op(out: &mut Vec<u8>, op: &Op) {
    match op {
        Op::ConstBits(bits) => {
            out.push(TAG_OP_CONST);
            write_u64(out, *bits);
        }
        Op::LoadVar(var) => {
            out.push(TAG_OP_LOAD_VAR);
            write_var(out, *var);
        }
        Op::Binary {
            op,
            ty,
            left,
            right,
            overflow: _,
        } => {
            out.push(TAG_OP_BINARY);
            out.push(op.tag());
            out.push(ty.tag());
            write_val(out, *left);
            write_val(out, *right);
        }
        Op::ArrayGet {
            array,
            elem_ty,
            index,
            bounds: _,
        } => {
            out.push(TAG_OP_ARRAY_GET);
            out.push(elem_ty.tag());
            write_array_ref(out, *array);
            write_val(out, *index);
        }
        Op::ArrayLen(array) => {
            out.push(TAG_OP_ARRAY_LEN);
            write_array_ref(out, *array);
        }
        Op::ArrayHandle(array) => {
            out.push(TAG_OP_ARRAY_HANDLE);
            write_array_ref(out, *array);
        }
        Op::Call { func, args } => {
            out.push(TAG_OP_CALL);
            write_u32(out, u32::try_from(func.index()).expect("func id fits u32"));
            write_args(out, args);
        }
        Op::F64Binary { op, left, right } => {
            out.push(TAG_OP_F64_BINARY);
            out.push(op.tag());
            write_val(out, *left);
            write_val(out, *right);
        }
        Op::F64Negate(v) => {
            out.push(TAG_OP_F64_NEGATE);
            write_val(out, *v);
        }
        Op::Sqrt(v) => {
            out.push(TAG_OP_SQRT);
            write_val(out, *v);
        }
        Op::ToF64 { from, value } => {
            out.push(TAG_OP_TO_F64);
            out.push(from.tag());
            write_val(out, *value);
        }
        Op::RoundToI64 { rounding, value } => {
            out.push(TAG_OP_ROUND_TO_I64);
            out.push(rounding.tag());
            write_val(out, *value);
        }
    }
}

fn write_stmts(out: &mut Vec<u8>, stmts: &[Stmt]) {
    write_u32(out, u32::try_from(stmts.len()).expect("stmt count fits u32"));
    for stmt in stmts {
        match stmt {
            Stmt::Def(val, op) => {
                out.push(TAG_STMT_DEF);
                write_val(out, *val);
                write_op(out, op);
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
                    write_val(out, *e);
                }
            }
            Stmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
                bounds: _,
            } => {
                out.push(TAG_STMT_ARRAY_SET);
                out.push(elem_ty.tag());
                write_array_ref(out, *array);
                write_val(out, *index);
                write_val(out, *value);
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                out.push(TAG_STMT_ARRAY_PUSH);
                out.push(elem_ty.tag());
                write_array_ref(out, *array);
                write_val(out, *value);
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                out.push(TAG_STMT_IF_ELSE);
                write_cond(out, cond);
                write_stmts(out, then_stmts);
                write_val(out, *then_result);
                write_stmts(out, else_stmts);
                write_val(out, *else_result);
                write_val(out, *dst);
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                out.push(TAG_STMT_IF_STMT);
                write_cond(out, cond);
                write_stmts(out, then_stmts);
                write_stmts(out, else_stmts);
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts: _,
            } => {
                out.push(TAG_STMT_WHILE);
                write_stmts(out, cond_stmts);
                write_cond(out, cond);
                write_stmts(out, body);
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
                write_val(out, *left);
                write_val(out, *right);
            }
            Stmt::StoreVar(var, val) => {
                out.push(TAG_STMT_STORE_VAR);
                write_var(out, *var);
                write_val(out, *val);
            }
            Stmt::Return(val) => {
                out.push(TAG_STMT_RETURN);
                match val {
                    None => out.push(0),
                    Some(v) => {
                        out.push(1);
                        write_val(out, *v);
                    }
                }
            }
            Stmt::CallVoid { func, args } => {
                out.push(TAG_STMT_CALL_VOID);
                write_u32(out, u32::try_from(func.index()).expect("func id fits u32"));
                write_args(out, args);
            }
            Stmt::Print { ty, value, newline } => {
                out.push(TAG_STMT_PRINT);
                out.push(ty.tag());
                out.push(u8::from(*newline));
                write_val(out, *value);
            }
            Stmt::Line { x1, y1, x2, y2 } => {
                out.push(TAG_STMT_LINE);
                write_val(out, *x1);
                write_val(out, *y1);
                write_val(out, *x2);
                write_val(out, *y2);
            }
        }
    }
}

fn write_scalar_types(out: &mut Vec<u8>, types: &[ScalarType]) {
    write_u32(out, u32::try_from(types.len()).expect("type count fits u32"));
    for ty in types {
        out.push(ty.tag());
    }
}

pub(crate) fn emit(program: &LowerProgram) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    write_scalar_types(&mut out, &program.global_types);
    write_u32(&mut out, u32::try_from(program.array_count).expect("arrays fit u32"));
    write_u32(&mut out, u32::try_from(program.funcs.len()).expect("funcs fit u32"));
    for func in &program.funcs {
        write_scalar_types(&mut out, &func.local_types);
        write_u32(&mut out, u32::try_from(func.array_param_count).expect("arr params fit u32"));
        write_scalar_types(&mut out, &func.value_types);
        out.push(func.ret_ty.map_or(0, ScalarType::tag));
        write_u32(&mut out, u32::try_from(func.params.len()).expect("params fit u32"));
        for p in &func.params {
            match p {
                ParamSlot::Scalar(id) => {
                    out.push(TAG_ARG_INT);
                    write_u32(&mut out, u32::try_from(id.index()).expect("param id fits u32"));
                }
                ParamSlot::Array(id) => {
                    out.push(TAG_ARG_ARRAY);
                    write_u32(&mut out, u32::try_from(id.index()).expect("arr param id fits u32"));
                }
            }
        }
        write_stmts(&mut out, &func.body);
    }
    write_scalar_types(&mut out, &program.main_value_types);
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
    values: usize,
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

    fn scalar_type(&mut self) -> Result<ScalarType, DecodeError> {
        let at = self.pos;
        ScalarType::from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
    }

    fn read_scalar_types(&mut self, max_slots: usize) -> Result<Vec<ScalarType>, DecodeError> {
        let at = self.pos;
        let count = self.read_count(1)?;
        if count > max_slots {
            return Err(DecodeError { at_byte: at });
        }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(self.scalar_type()?);
        }
        Ok(out)
    }

    fn f64_op(&mut self) -> Result<F64Op, DecodeError> {
        let at = self.pos;
        F64Op::from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
    }

    fn rounding(&mut self) -> Result<Rounding, DecodeError> {
        let at = self.pos;
        Rounding::from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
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

    fn read_val(&mut self, c: Counts) -> Result<ValueId, DecodeError> {
        let at = self.pos;
        let idx = self.u32()? as usize;
        if idx >= c.values {
            return Err(DecodeError { at_byte: at });
        }
        Ok(ValueId::from_index(idx))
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
                Ok(Var::Global(kava_lower::GlobalId::from_index(idx)))
            }
            TAG_VAR_LOCAL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= c.locals {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(Var::Local(kava_lower::LocalId::from_index(idx)))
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

    fn read_count(&mut self, min_elem_bytes: usize) -> Result<usize, DecodeError> {
        let at = self.pos;
        let n = self.u32()? as usize;
        let rem = self.bytes.len().saturating_sub(self.pos);
        if n > rem / min_elem_bytes {
            return Err(DecodeError { at_byte: at });
        }
        Ok(n)
    }

    fn read_args(&mut self, c: Counts) -> Result<Vec<LowerArg>, DecodeError> {
        let argc = self.read_count(5)?;
        let mut args = Vec::with_capacity(argc);
        for _ in 0..argc {
            let tag_at = self.pos;
            match self.byte()? {
                TAG_ARG_INT => args.push(LowerArg::Scalar(self.read_val(c)?)),
                TAG_ARG_ARRAY => args.push(LowerArg::ArrayHandle(self.read_val(c)?)),
                _ => return Err(DecodeError { at_byte: tag_at }),
            }
        }
        Ok(args)
    }

    fn read_cond(&mut self, c: Counts) -> Result<Cond, DecodeError> {
        let rel = self.relation()?;
        let ty = self.scalar_type()?;
        let left = self.read_val(c)?;
        let right = self.read_val(c)?;
        Ok(Cond::Compare {
            rel,
            ty,
            left,
            right,
        })
    }

    fn read_op(&mut self, c: Counts) -> Result<Op, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_OP_CONST => Ok(Op::ConstBits(self.u64()?)),
            TAG_OP_LOAD_VAR => Ok(Op::LoadVar(self.read_var(c)?)),
            TAG_OP_BINARY => Ok(Op::Binary {
                op: self.binop()?,
                ty: self.int_type()?,
                left: self.read_val(c)?,
                right: self.read_val(c)?,
                overflow: kava_lower::OverflowCheck::Checked,
            }),
            TAG_OP_ARRAY_GET => Ok(Op::ArrayGet {
                elem_ty: self.scalar_type()?,
                array: self.read_array_ref(c)?,
                index: self.read_val(c)?,
                bounds: kava_lower::BoundsCheck::Checked,
            }),
            TAG_OP_ARRAY_LEN => Ok(Op::ArrayLen(self.read_array_ref(c)?)),
            TAG_OP_ARRAY_HANDLE => Ok(Op::ArrayHandle(self.read_array_ref(c)?)),
            TAG_OP_CALL => {
                let id_at = self.pos;
                let idx = self.u32()? as usize;
                if idx >= c.funcs {
                    return Err(DecodeError { at_byte: id_at });
                }
                Ok(Op::Call {
                    func: FuncId::from_index(idx),
                    args: self.read_args(c)?,
                })
            }
            TAG_OP_F64_BINARY => Ok(Op::F64Binary {
                op: self.f64_op()?,
                left: self.read_val(c)?,
                right: self.read_val(c)?,
            }),
            TAG_OP_F64_NEGATE => Ok(Op::F64Negate(self.read_val(c)?)),
            TAG_OP_SQRT => Ok(Op::Sqrt(self.read_val(c)?)),
            TAG_OP_TO_F64 => Ok(Op::ToF64 {
                from: self.int_type()?,
                value: self.read_val(c)?,
            }),
            TAG_OP_ROUND_TO_I64 => Ok(Op::RoundToI64 {
                rounding: self.rounding()?,
                value: self.read_val(c)?,
            }),
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_stmts(&mut self, c: Counts, depth: usize) -> Result<Vec<Stmt>, DecodeError> {
        const MAX_NESTING: usize = 256;
        if depth > MAX_NESTING {
            return Err(DecodeError { at_byte: self.pos });
        }
        let count = self.read_count(1)?;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            let tag_at = self.pos;
            let stmt = match self.byte()? {
                TAG_STMT_DEF => Stmt::Def(self.read_val(c)?, self.read_op(c)?),
                TAG_STMT_INIT_ARRAY => {
                    let id_at = self.pos;
                    let idx = self.u32()? as usize;
                    if idx >= c.arrays {
                        return Err(DecodeError { at_byte: id_at });
                    }
                    let elem_ty = self.scalar_type()?;
                    let len = self.read_count(4)?;
                    let mut elements = Vec::with_capacity(len);
                    for _ in 0..len {
                        elements.push(self.read_val(c)?);
                    }
                    Stmt::InitArray {
                        id: ArrayGlobalId::from_index(idx),
                        elem_ty,
                        elements,
                    }
                }
                TAG_STMT_ARRAY_SET => Stmt::ArraySet {
                    elem_ty: self.scalar_type()?,
                    array: self.read_array_ref(c)?,
                    index: self.read_val(c)?,
                    value: self.read_val(c)?,
                    bounds: kava_lower::BoundsCheck::Checked,
                },
                TAG_STMT_ARRAY_PUSH => Stmt::ArrayPush {
                    elem_ty: self.scalar_type()?,
                    array: self.read_array_ref(c)?,
                    value: self.read_val(c)?,
                },
                TAG_STMT_IF_ELSE => Stmt::IfElse {
                    cond: self.read_cond(c)?,
                    then_stmts: self.read_stmts(c, depth + 1)?,
                    then_result: self.read_val(c)?,
                    else_stmts: self.read_stmts(c, depth + 1)?,
                    else_result: self.read_val(c)?,
                    dst: self.read_val(c)?,
                },
                TAG_STMT_IF_STMT => Stmt::IfStmt {
                    cond: self.read_cond(c)?,
                    then_stmts: self.read_stmts(c, depth + 1)?,
                    else_stmts: self.read_stmts(c, depth + 1)?,
                },
                TAG_STMT_WHILE => Stmt::While {
                    cond_stmts: self.read_stmts(c, depth + 1)?,
                    cond: self.read_cond(c)?,
                    body: self.read_stmts(c, depth + 1)?,
                    facts: kava_lower::LoopFacts::empty(),
                },
                TAG_STMT_EXPECT => Stmt::Expect {
                    rel: self.relation()?,
                    ty: self.scalar_type()?,
                    line: self.u32()? as usize,
                    column: self.u32()? as usize,
                    left: self.read_val(c)?,
                    right: self.read_val(c)?,
                },
                TAG_STMT_STORE_VAR => Stmt::StoreVar(self.read_var(c)?, self.read_val(c)?),
                TAG_STMT_RETURN => {
                    let at = self.pos;
                    match self.byte()? {
                        0 => Stmt::Return(None),
                        1 => Stmt::Return(Some(self.read_val(c)?)),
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
                        func: FuncId::from_index(idx),
                        args: self.read_args(c)?,
                    }
                }
                TAG_STMT_PRINT => {
                    let ty = self.scalar_type()?;
                    let nl_at = self.pos;
                    let newline = match self.byte()? {
                        0 => false,
                        1 => true,
                        _ => return Err(DecodeError { at_byte: nl_at }),
                    };
                    Stmt::Print {
                        ty,
                        value: self.read_val(c)?,
                        newline,
                    }
                }
                TAG_STMT_LINE => Stmt::Line {
                    x1: self.read_val(c)?,
                    y1: self.read_val(c)?,
                    x2: self.read_val(c)?,
                    y2: self.read_val(c)?,
                },
                _ => return Err(DecodeError { at_byte: tag_at }),
            };
            out.push(stmt);
        }
        Ok(out)
    }
}

fn validate_calls_in_stmts(
    stmts: &[Stmt],
    funcs: &[LowerFunc],
    at_byte: usize,
) -> Result<(), DecodeError> {
    let check_call = |func: FuncId, args: &[LowerArg], need_value: bool| -> Result<(), DecodeError> {
        let f = &funcs[func.index()];
        if (need_value && f.ret_ty.is_none()) || args.len() != f.params.len() {
            return Err(DecodeError { at_byte });
        }
        for (slot, arg) in f.params.iter().zip(args) {
            let ok = matches!(
                (slot, arg),
                (ParamSlot::Scalar(_), LowerArg::Scalar(_))
                    | (ParamSlot::Array(_), LowerArg::ArrayHandle(_))
            );
            if !ok {
                return Err(DecodeError { at_byte });
            }
        }
        Ok(())
    };
    for s in stmts {
        match s {
            Stmt::Def(_, Op::Call { func, args }) => check_call(*func, args, true)?,
            Stmt::CallVoid { func, args } => check_call(*func, args, false)?,
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            }
            | Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                validate_calls_in_stmts(then_stmts, funcs, at_byte)?;
                validate_calls_in_stmts(else_stmts, funcs, at_byte)?;
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                validate_calls_in_stmts(cond_stmts, funcs, at_byte)?;
                validate_calls_in_stmts(body, funcs, at_byte)?;
            }
            _ => {}
        }
    }
    Ok(())
}

pub(crate) fn decode(bytes: &[u8]) -> Result<LowerProgram, DecodeError> {
    const MAX_SLOTS: usize = 1_000_000;
    if bytes.len() < 4 || &bytes[0..4] != MAGIC {
        return Err(DecodeError { at_byte: 0 });
    }
    let mut reader = Reader { bytes, pos: 4 };
    if reader.byte()? != VERSION {
        return Err(DecodeError { at_byte: 4 });
    }
    let global_types = reader.read_scalar_types(MAX_SLOTS)?;
    let globals = global_types.len();
    let a_at = reader.pos;
    let arrays = reader.u32()? as usize;
    if arrays > MAX_SLOTS {
        return Err(DecodeError { at_byte: a_at });
    }
    let func_count = reader.read_count(21)?;
    let mut funcs = Vec::with_capacity(func_count);
    for _ in 0..func_count {
        let l_at = reader.pos;
        let local_types = reader.read_scalar_types(MAX_SLOTS)?;
        let locals = local_types.len();
        let ap_at = reader.pos;
        let array_params = reader.u32()? as usize;
        if array_params > MAX_SLOTS {
            return Err(DecodeError { at_byte: ap_at });
        }
        let value_types = reader.read_scalar_types(MAX_SLOTS)?;
        let values = value_types.len();
        let ret_at = reader.pos;
        let ret_ty = match reader.byte()? {
            0 => None,
            tag => Some(ScalarType::from_tag(tag).ok_or(DecodeError { at_byte: ret_at })?),
        };
        let param_count = reader.read_count(5)?;
        let mut params = Vec::with_capacity(param_count);
        let mut bound_arrays = vec![false; array_params];
        for _ in 0..param_count {
            let tag_at = reader.pos;
            match reader.byte()? {
                TAG_ARG_INT => {
                    let at = reader.pos;
                    let idx = reader.u32()? as usize;
                    if idx >= locals {
                        return Err(DecodeError { at_byte: at });
                    }
                    params.push(ParamSlot::Scalar(kava_lower::LocalId::from_index(idx)));
                }
                TAG_ARG_ARRAY => {
                    let at = reader.pos;
                    let idx = reader.u32()? as usize;
                    if idx >= array_params {
                        return Err(DecodeError { at_byte: at });
                    }
                    bound_arrays[idx] = true;
                    params.push(ParamSlot::Array(ArrayParamId::from_index(idx)));
                }
                _ => return Err(DecodeError { at_byte: tag_at }),
            }
        }
        if bound_arrays.iter().any(|&b| !b) {
            return Err(DecodeError { at_byte: l_at });
        }
        let c = Counts {
            globals,
            arrays,
            funcs: func_count,
            locals,
            array_params,
            values,
        };
        let body = reader.read_stmts(c, 0)?;
        funcs.push(LowerFunc {
            params,
            local_types,
            array_param_count: array_params,
            ret_ty,
            value_types,
            body,
        });
    }
    let main_value_types = reader.read_scalar_types(MAX_SLOTS)?;
    let main_values = main_value_types.len();
    let main_c = Counts {
        globals,
        arrays,
        funcs: func_count,
        locals: 0,
        array_params: 0,
        values: main_values,
    };
    let stmts = reader.read_stmts(main_c, 0)?;
    if reader.pos != bytes.len() {
        return Err(DecodeError { at_byte: reader.pos });
    }
    for func in &funcs {
        validate_calls_in_stmts(&func.body, &funcs, bytes.len())?;
    }
    validate_calls_in_stmts(&stmts, &funcs, bytes.len())?;
    Ok(LowerProgram {
        global_types,
        array_count: arrays,
        funcs,
        main_value_types,
        stmts,
    })
}
