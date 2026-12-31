use kava_lower::{
    ArrayGlobalId, ArrayParamId, ArrayRef, Cond, FuncId, LocalId, LowerArg, LowerFunc,
    LowerProgram, Op, ParamSlot, Stmt, ValueFmt, ValueId, Var,
};
use kava_vocab::{BinOp, F64Op, Id, IntegerType, Relation, Rounding, ScalarType};

const MAGIC: &[u8; 4] = b"KRVM";
const VERSION: u8 = 13;

const TAG_FMT_SCALAR: u8 = 1;
const TAG_FMT_ENUM: u8 = 2;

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

fn write_usize(out: &mut Vec<u8>, value: usize) {
    write_u32(out, u32::try_from(value).expect("count/id fits u32"));
}

fn write_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_val(out: &mut Vec<u8>, v: ValueId) {
    write_usize(out, v.index());
}

fn write_var(out: &mut Vec<u8>, var: Var) {
    match var {
        Var::Global(id) => {
            out.push(TAG_VAR_GLOBAL);
            write_usize(out, id.index());
        }
        Var::Local(id) => {
            out.push(TAG_VAR_LOCAL);
            write_usize(out, id.index());
        }
    }
}

fn write_array_ref(out: &mut Vec<u8>, r: ArrayRef) {
    match r {
        ArrayRef::Global(id) => {
            out.push(TAG_ARR_GLOBAL);
            write_usize(out, id.index());
        }
        ArrayRef::Param(id) => {
            out.push(TAG_ARR_PARAM);
            write_usize(out, id.index());
        }
    }
}

fn write_args(out: &mut Vec<u8>, args: &[LowerArg]) {
    write_usize(out, args.len());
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
            write_usize(out, func.index());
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

fn write_value_fmt(out: &mut Vec<u8>, fmt: ValueFmt) {
    match fmt {
        ValueFmt::Scalar(ty) => {
            out.push(TAG_FMT_SCALAR);
            out.push(ty.tag());
        }
        ValueFmt::Enum(idx) => {
            out.push(TAG_FMT_ENUM);
            write_u32(out, idx);
        }
    }
}

fn write_stmts(out: &mut Vec<u8>, stmts: &[Stmt]) {
    write_usize(out, stmts.len());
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
                out.push(elem_ty.tag());
                write_usize(out, id.index());
                write_usize(out, elements.len());
                for elem in elements {
                    write_val(out, *elem);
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
                fmt,
                left,
                right,
                line,
                column,
            } => {
                out.push(TAG_STMT_EXPECT);
                out.push(rel.tag());
                write_value_fmt(out, *fmt);
                write_usize(out, *line);
                write_usize(out, *column);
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
                write_usize(out, func.index());
                write_args(out, args);
            }
            Stmt::Print {
                fmt,
                value,
                newline,
            } => {
                out.push(TAG_STMT_PRINT);
                write_value_fmt(out, *fmt);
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
    write_usize(out, types.len());
    for ty in types {
        out.push(ty.tag());
    }
}

pub(crate) fn emit(program: &LowerProgram) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    write_usize(&mut out, program.enum_tables.len());
    for table in &program.enum_tables {
        write_usize(&mut out, table.len());
        for name in table {
            write_usize(&mut out, name.len());
            out.extend_from_slice(name.as_bytes());
        }
    }
    write_scalar_types(&mut out, &program.global_types);
    write_usize(&mut out, program.array_count);
    write_usize(&mut out, program.funcs.len());
    for func in &program.funcs {
        write_scalar_types(&mut out, &func.local_types);
        write_usize(&mut out, func.array_param_count);
        write_scalar_types(&mut out, &func.value_types);
        out.push(func.ret_ty.map_or(0, ScalarType::tag));
        write_usize(&mut out, func.params.len());
        for p in &func.params {
            match p {
                ParamSlot::Scalar(id) => {
                    out.push(TAG_ARG_INT);
                    write_usize(&mut out, id.index());
                }
                ParamSlot::Array(id) => {
                    out.push(TAG_ARG_ARRAY);
                    write_usize(&mut out, id.index());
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
    enums: usize,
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

    fn slice(&mut self, len: usize) -> Result<&'a [u8], DecodeError> {
        let end = self.pos.checked_add(len).ok_or(DecodeError { at_byte: self.pos })?;
        let out = self.bytes.get(self.pos..end).ok_or(DecodeError { at_byte: self.pos })?;
        self.pos = end;
        Ok(out)
    }

    fn read_value_fmt(&mut self, enum_count: usize) -> Result<ValueFmt, DecodeError> {
        let at = self.pos;
        match self.byte()? {
            TAG_FMT_SCALAR => Ok(ValueFmt::Scalar(self.read_tag(ScalarType::from_tag)?)),
            TAG_FMT_ENUM => {
                let idx = self.read_index(enum_count)?;
                Ok(ValueFmt::Enum(u32::try_from(idx).expect("enum idx fits u32")))
            }
            _ => Err(DecodeError { at_byte: at }),
        }
    }

    fn read_bool(&mut self) -> Result<bool, DecodeError> {
        let at = self.pos;
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError { at_byte: at }),
        }
    }

    fn read_tag<T>(&mut self, from_tag: fn(u8) -> Option<T>) -> Result<T, DecodeError> {
        let at = self.pos;
        from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
    }

    fn read_scalar_types(&mut self, max_slots: usize) -> Result<Vec<ScalarType>, DecodeError> {
        let at = self.pos;
        let count = self.read_count(1)?;
        if count > max_slots {
            return Err(DecodeError { at_byte: at });
        }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(self.read_tag(ScalarType::from_tag)?);
        }
        Ok(out)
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

    fn read_index(&mut self, limit: usize) -> Result<usize, DecodeError> {
        let at = self.pos;
        let idx = self.u32()? as usize;
        if idx >= limit {
            return Err(DecodeError { at_byte: at });
        }
        Ok(idx)
    }

    fn read_val(&mut self, c: Counts) -> Result<ValueId, DecodeError> {
        Ok(ValueId::from_index(self.read_index(c.values)?))
    }

    fn read_var(&mut self, c: Counts) -> Result<Var, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_VAR_GLOBAL => Ok(Var::Global(kava_lower::GlobalId::from_index(
                self.read_index(c.globals)?,
            ))),
            TAG_VAR_LOCAL => Ok(Var::Local(LocalId::from_index(self.read_index(c.locals)?))),
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_array_ref(&mut self, c: Counts) -> Result<ArrayRef, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_ARR_GLOBAL => Ok(ArrayRef::Global(ArrayGlobalId::from_index(
                self.read_index(c.arrays)?,
            ))),
            TAG_ARR_PARAM => Ok(ArrayRef::Param(ArrayParamId::from_index(
                self.read_index(c.array_params)?,
            ))),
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
        let rel = self.read_tag(Relation::from_tag)?;
        let ty = self.read_tag(ScalarType::from_tag)?;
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
                op: self.read_tag(BinOp::from_tag)?,
                ty: self.read_tag(IntegerType::from_tag)?,
                left: self.read_val(c)?,
                right: self.read_val(c)?,
                overflow: kava_lower::OverflowCheck::Checked,
            }),
            TAG_OP_ARRAY_GET => Ok(Op::ArrayGet {
                elem_ty: self.read_tag(ScalarType::from_tag)?,
                array: self.read_array_ref(c)?,
                index: self.read_val(c)?,
                bounds: kava_lower::BoundsCheck::Checked,
            }),
            TAG_OP_ARRAY_LEN => Ok(Op::ArrayLen(self.read_array_ref(c)?)),
            TAG_OP_ARRAY_HANDLE => Ok(Op::ArrayHandle(self.read_array_ref(c)?)),
            TAG_OP_CALL => Ok(Op::Call {
                func: FuncId::from_index(self.read_index(c.funcs)?),
                args: self.read_args(c)?,
            }),
            TAG_OP_F64_BINARY => Ok(Op::F64Binary {
                op: self.read_tag(F64Op::from_tag)?,
                left: self.read_val(c)?,
                right: self.read_val(c)?,
            }),
            TAG_OP_F64_NEGATE => Ok(Op::F64Negate(self.read_val(c)?)),
            TAG_OP_SQRT => Ok(Op::Sqrt(self.read_val(c)?)),
            TAG_OP_TO_F64 => Ok(Op::ToF64 {
                from: self.read_tag(IntegerType::from_tag)?,
                value: self.read_val(c)?,
            }),
            TAG_OP_ROUND_TO_I64 => Ok(Op::RoundToI64 {
                rounding: self.read_tag(Rounding::from_tag)?,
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
                    let elem_ty = self.read_tag(ScalarType::from_tag)?;
                    let id = ArrayGlobalId::from_index(self.read_index(c.arrays)?);
                    let len = self.read_count(4)?;
                    let mut elements = Vec::with_capacity(len);
                    for _ in 0..len {
                        elements.push(self.read_val(c)?);
                    }
                    Stmt::InitArray {
                        id,
                        elem_ty,
                        elements,
                    }
                }
                TAG_STMT_ARRAY_SET => Stmt::ArraySet {
                    elem_ty: self.read_tag(ScalarType::from_tag)?,
                    array: self.read_array_ref(c)?,
                    index: self.read_val(c)?,
                    value: self.read_val(c)?,
                    bounds: kava_lower::BoundsCheck::Checked,
                },
                TAG_STMT_ARRAY_PUSH => Stmt::ArrayPush {
                    elem_ty: self.read_tag(ScalarType::from_tag)?,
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
                    rel: self.read_tag(Relation::from_tag)?,
                    fmt: self.read_value_fmt(c.enums)?,
                    line: self.u32()? as usize,
                    column: self.u32()? as usize,
                    left: self.read_val(c)?,
                    right: self.read_val(c)?,
                },
                TAG_STMT_STORE_VAR => Stmt::StoreVar(self.read_var(c)?, self.read_val(c)?),
                TAG_STMT_RETURN => {
                    if self.read_bool()? {
                        Stmt::Return(Some(self.read_val(c)?))
                    } else {
                        Stmt::Return(None)
                    }
                }
                TAG_STMT_CALL_VOID => Stmt::CallVoid {
                    func: FuncId::from_index(self.read_index(c.funcs)?),
                    args: self.read_args(c)?,
                },
                TAG_STMT_PRINT => {
                    let fmt = self.read_value_fmt(c.enums)?;
                    let newline = self.read_bool()?;
                    Stmt::Print {
                        fmt,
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

/// True when a `ValueId` of type `from` can flow into a slot/operand of type `to`
/// (exact match or kava's zero-cost integer widening).
fn can_assign(from: ScalarType, to: ScalarType) -> bool {
    if from == to {
        return true;
    }
    matches!(
        (from, to),
        (
            ScalarType::Int(IntegerType::U8),
            ScalarType::Int(
                IntegerType::U32 | IntegerType::I32 | IntegerType::U64 | IntegerType::I64
            )
        ) | (
            ScalarType::Int(IntegerType::U32),
            ScalarType::Int(IntegerType::U64 | IntegerType::I64)
        ) | (
            ScalarType::Int(IntegerType::I32),
            ScalarType::Int(IntegerType::I64)
        )
    )
}

struct ValidateCtx<'a> {
    global_types: &'a [ScalarType],
    local_types: &'a [ScalarType],
    value_types: &'a [ScalarType],
    funcs: &'a [LowerFunc],
    /// `None` in `main` (returns forbidden); `Some(ret_ty)` inside a function.
    func_ret_ty: Option<Option<ScalarType>>,
    at_byte: usize,
}

impl<'a> ValidateCtx<'a> {
    fn err(&self) -> DecodeError {
        DecodeError {
            at_byte: self.at_byte,
        }
    }

    fn val_ty(&self, v: ValueId) -> ScalarType {
        self.value_types[v.index()]
    }

    fn var_ty(&self, var: Var) -> ScalarType {
        match var {
            Var::Global(g) => self.global_types[g.index()],
            Var::Local(l) => self.local_types[l.index()],
        }
    }

    fn check_val(&self, v: ValueId, want: ScalarType) -> Result<(), DecodeError> {
        if can_assign(self.val_ty(v), want) {
            Ok(())
        } else {
            Err(self.err())
        }
    }

    fn check_cond(&self, cond: &Cond) -> Result<(), DecodeError> {
        let Cond::Compare {
            ty, left, right, ..
        } = *cond;
        self.check_val(left, ty)?;
        self.check_val(right, ty)
    }

    fn check_call(
        &self,
        func: FuncId,
        args: &[LowerArg],
        dst: Option<ValueId>,
    ) -> Result<(), DecodeError> {
        let f = &self.funcs[func.index()];
        match (dst, f.ret_ty) {
            (Some(v), Some(rt)) => self.check_val(v, rt)?,
            (None, None) => {}
            _ => return Err(self.err()),
        }
        if args.len() != f.params.len() {
            return Err(self.err());
        }
        for (slot, arg) in f.params.iter().zip(args) {
            match (slot, arg) {
                (ParamSlot::Scalar(local), LowerArg::Scalar(v)) => {
                    self.check_val(*v, f.local_types[local.index()])?;
                }
                (ParamSlot::Array(_), LowerArg::ArrayHandle(v)) => {
                    self.check_val(*v, ScalarType::Int(IntegerType::U64))?;
                }
                _ => return Err(self.err()),
            }
        }
        Ok(())
    }

    fn validate_stmts(&self, stmts: &[Stmt]) -> Result<(), DecodeError> {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u64_ty = ScalarType::Int(IntegerType::U64);
        for s in stmts {
            match s {
                Stmt::Def(v, op) => match op {
                    Op::ConstBits(_) => {}
                    Op::LoadVar(var) => {
                        if !can_assign(self.var_ty(*var), self.val_ty(*v)) {
                            return Err(self.err());
                        }
                    }
                    Op::Binary {
                        ty, left, right, ..
                    } => {
                        let it = ScalarType::Int(*ty);
                        if self.val_ty(*v) != it {
                            return Err(self.err());
                        }
                        self.check_val(*left, it)?;
                        self.check_val(*right, it)?;
                    }
                    Op::F64Binary { left, right, .. } => {
                        if self.val_ty(*v) != ScalarType::F64 {
                            return Err(self.err());
                        }
                        self.check_val(*left, ScalarType::F64)?;
                        self.check_val(*right, ScalarType::F64)?;
                    }
                    Op::F64Negate(x) | Op::Sqrt(x) => {
                        if self.val_ty(*v) != ScalarType::F64 {
                            return Err(self.err());
                        }
                        self.check_val(*x, ScalarType::F64)?;
                    }
                    Op::ToF64 { from, value } => {
                        if self.val_ty(*v) != ScalarType::F64 {
                            return Err(self.err());
                        }
                        self.check_val(*value, ScalarType::Int(*from))?;
                    }
                    Op::RoundToI64 { value, .. } => {
                        if self.val_ty(*v) != i64_ty {
                            return Err(self.err());
                        }
                        self.check_val(*value, ScalarType::F64)?;
                    }
                    Op::ArrayGet { elem_ty, index, .. } => {
                        if self.val_ty(*v) != *elem_ty {
                            return Err(self.err());
                        }
                        self.check_val(*index, i64_ty)?;
                    }
                    Op::ArrayLen(_) => {
                        if self.val_ty(*v) != i64_ty {
                            return Err(self.err());
                        }
                    }
                    Op::ArrayHandle(_) => {
                        if self.val_ty(*v) != u64_ty {
                            return Err(self.err());
                        }
                    }
                    Op::Call { func, args } => self.check_call(*func, args, Some(*v))?,
                },
                Stmt::InitArray {
                    elem_ty, elements, ..
                } => {
                    for &e in elements {
                        self.check_val(e, *elem_ty)?;
                    }
                }
                Stmt::ArraySet {
                    elem_ty,
                    index,
                    value,
                    ..
                } => {
                    self.check_val(*index, i64_ty)?;
                    self.check_val(*value, *elem_ty)?;
                }
                Stmt::ArrayPush { elem_ty, value, .. } => {
                    self.check_val(*value, *elem_ty)?;
                }
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    self.check_cond(cond)?;
                    self.validate_stmts(then_stmts)?;
                    self.validate_stmts(else_stmts)?;
                    let dst_ty = self.val_ty(*dst);
                    self.check_val(*then_result, dst_ty)?;
                    self.check_val(*else_result, dst_ty)?;
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    self.check_cond(cond)?;
                    self.validate_stmts(then_stmts)?;
                    self.validate_stmts(else_stmts)?;
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    ..
                } => {
                    self.validate_stmts(cond_stmts)?;
                    self.check_cond(cond)?;
                    self.validate_stmts(body)?;
                }
                Stmt::Expect {
                    fmt, left, right, ..
                } => {
                    let ty = fmt.scalar_type();
                    self.check_val(*left, ty)?;
                    self.check_val(*right, ty)?;
                }
                Stmt::StoreVar(var, val) => {
                    self.check_val(*val, self.var_ty(*var))?;
                }
                Stmt::Return(val) => match (self.func_ret_ty, *val) {
                    (Some(Some(rt)), Some(v)) => self.check_val(v, rt)?,
                    (Some(None), None) => {}
                    _ => return Err(self.err()),
                },
                Stmt::CallVoid { func, args } => self.check_call(*func, args, None)?,
                Stmt::Print { fmt, value, .. } => self.check_val(*value, fmt.scalar_type())?,
                Stmt::Line { x1, y1, x2, y2 } => {
                    for &v in [x1, y1, x2, y2].iter() {
                        self.check_val(*v, ScalarType::F64)?;
                    }
                }
            }
        }
        Ok(())
    }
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
    let enum_count = reader.read_count(4)?;
    let mut enum_tables = Vec::with_capacity(enum_count);
    for _ in 0..enum_count {
        let v_at = reader.pos;
        let vcount = reader.read_count(4)?;
        if vcount == 0 || vcount > 256 {
            return Err(DecodeError { at_byte: v_at });
        }
        let mut variants = Vec::with_capacity(vcount);
        for _ in 0..vcount {
            let s_at = reader.pos;
            let slen = reader.read_count(1)?;
            let slice = reader.slice(slen)?;
            let name = String::from_utf8(slice.to_vec()).map_err(|_| DecodeError { at_byte: s_at })?;
            variants.push(name);
        }
        enum_tables.push(variants);
    }
    let global_types = reader.read_scalar_types(MAX_SLOTS)?;
    let globals = global_types.len();
    let a_at = reader.pos;
    let arrays = reader.u32()? as usize;
    // Bound global array headers by input length so a tiny crafted .kvm
    // cannot force multi-megabyte allocations in `exec.rs`.
    if arrays > MAX_SLOTS || arrays > bytes.len() {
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
        if array_params > param_count {
            return Err(DecodeError { at_byte: ap_at });
        }
        let mut params = Vec::with_capacity(param_count);
        let mut seen_locals = vec![false; locals];
        let mut bound_arrays = vec![false; array_params];
        for _ in 0..param_count {
            let tag_at = reader.pos;
            match reader.byte()? {
                TAG_ARG_INT => {
                    let at = reader.pos;
                    let idx = reader.read_index(locals)?;
                    if seen_locals[idx] {
                        return Err(DecodeError { at_byte: at });
                    }
                    seen_locals[idx] = true;
                    params.push(ParamSlot::Scalar(LocalId::from_index(idx)));
                }
                TAG_ARG_ARRAY => {
                    let at = reader.pos;
                    let idx = reader.read_index(array_params)?;
                    if bound_arrays[idx] {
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
            enums: enum_count,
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
        enums: enum_count,
        globals,
        arrays,
        funcs: func_count,
        locals: 0,
        array_params: 0,
        values: main_values,
    };
    let stmts = reader.read_stmts(main_c, 0)?;
    if reader.pos != bytes.len() {
        return Err(DecodeError {
            at_byte: reader.pos,
        });
    }
    for func in &funcs {
        let vctx = ValidateCtx {
            global_types: &global_types,
            local_types: &func.local_types,
            value_types: &func.value_types,
            funcs: &funcs,
            func_ret_ty: Some(func.ret_ty),
            at_byte: bytes.len(),
        };
        vctx.validate_stmts(&func.body)?;
    }
    let main_vctx = ValidateCtx {
        global_types: &global_types,
        local_types: &[],
        value_types: &main_value_types,
        funcs: &funcs,
        func_ret_ty: None,
        at_byte: bytes.len(),
    };
    main_vctx.validate_stmts(&stmts)?;
    Ok(LowerProgram {
        enum_tables,
        global_types,
        array_count: arrays,
        funcs,
        main_value_types,
        stmts,
    })
}
