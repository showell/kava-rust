use std::collections::BTreeSet;

use kava_lower::{
    ArrayGlobalId, ArrayParamId, ArrayRef, Cond, FuncId, LocalId, LowerArg, LowerFunc,
    LowerProgram, Op, ParamSlot, Stmt, ToStringFmt, ValueFmt, ValueId, Var,
};
use kava_vocab::{BinOp, F64Op, Id, IntegerType, Relation, Rounding, ScalarType};

use crate::validate::validate_program;

pub(crate) const MAGIC: &[u8; 4] = b"KRVM";
pub(crate) const VERSION: u8 = 18;

const TAG_FMT_SCALAR: u8 = 1;
const TAG_FMT_ENUM: u8 = 2;
const TAG_FMT_STRING: u8 = 3;

const TAG_COND_COMPARE: u8 = 1;
const TAG_COND_STRING_EQ: u8 = 2;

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
const TAG_OP_CONST_STRING: u8 = 13;
const TAG_OP_STRING_CONCAT: u8 = 14;
const TAG_OP_STRING_LEN: u8 = 15;
const TAG_OP_TO_STRING: u8 = 16;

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
const TAG_STMT_BACKGROUND: u8 = 14;
const TAG_STMT_STROKE: u8 = 15;
const TAG_STMT_CALL_MULTI: u8 = 16;
const TAG_STMT_ARRAY_POP: u8 = 17;
const TAG_STMT_ARRAY_CLEAR: u8 = 18;
const TAG_STMT_BREAK: u8 = 19;
const TAG_STMT_CONTINUE: u8 = 20;
const TAG_STMT_FILL: u8 = 21;
const TAG_STMT_CIRCLE: u8 = 22;
const TAG_STMT_POLYGON: u8 = 23;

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
            out.push(TAG_COND_COMPARE);
            out.push(rel.tag());
            out.push(ty.tag());
            write_val(out, *left);
            write_val(out, *right);
        }
        Cond::StringEq { equal, left, right } => {
            out.push(TAG_COND_STRING_EQ);
            out.push(u8::from(*equal));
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
        Op::ConstString(idx) => {
            out.push(TAG_OP_CONST_STRING);
            write_u32(out, *idx);
        }
        Op::StringConcat { left, right } => {
            out.push(TAG_OP_STRING_CONCAT);
            write_val(out, *left);
            write_val(out, *right);
        }
        Op::StringLen(s) => {
            out.push(TAG_OP_STRING_LEN);
            write_val(out, *s);
        }
        Op::ToString { fmt, value } => {
            out.push(TAG_OP_TO_STRING);
            write_to_string_fmt(out, *fmt);
            write_val(out, *value);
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

fn write_to_string_fmt(out: &mut Vec<u8>, fmt: ToStringFmt) {
    match fmt {
        ToStringFmt::Scalar(ty) => write_value_fmt(out, ValueFmt::Scalar(ty)),
        ToStringFmt::Enum(idx) => write_value_fmt(out, ValueFmt::Enum(idx)),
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
        ValueFmt::String => {
            out.push(TAG_FMT_STRING);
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
            Stmt::ArrayPop {
                array,
                elem_ty,
                bounds: _,
            } => {
                out.push(TAG_STMT_ARRAY_POP);
                out.push(elem_ty.tag());
                write_array_ref(out, *array);
            }
            Stmt::ArrayClear { array, elem_ty } => {
                out.push(TAG_STMT_ARRAY_CLEAR);
                out.push(elem_ty.tag());
                write_array_ref(out, *array);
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
            Stmt::Return(vals) => {
                out.push(TAG_STMT_RETURN);
                write_usize(out, vals.len());
                for v in vals {
                    write_val(out, *v);
                }
            }
            Stmt::Break => out.push(TAG_STMT_BREAK),
            Stmt::Continue => out.push(TAG_STMT_CONTINUE),
            Stmt::CallVoid { func, args } => {
                out.push(TAG_STMT_CALL_VOID);
                write_usize(out, func.index());
                write_args(out, args);
            }
            Stmt::CallMulti { dsts, func, args } => {
                out.push(TAG_STMT_CALL_MULTI);
                write_usize(out, dsts.len());
                for d in dsts {
                    write_val(out, *d);
                }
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
            Stmt::Background { color } => {
                out.push(TAG_STMT_BACKGROUND);
                write_val(out, *color);
            }
            Stmt::Stroke { color, width } => {
                out.push(TAG_STMT_STROKE);
                write_val(out, *color);
                write_val(out, *width);
            }
            Stmt::Fill { color } => {
                out.push(TAG_STMT_FILL);
                write_val(out, *color);
            }
            Stmt::Circle { cx, cy, r } => {
                out.push(TAG_STMT_CIRCLE);
                write_val(out, *cx);
                write_val(out, *cy);
                write_val(out, *r);
            }
            Stmt::Polygon { xs, ys } => {
                out.push(TAG_STMT_POLYGON);
                write_array_ref(out, *xs);
                write_array_ref(out, *ys);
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
    write_usize(&mut out, program.strings.len());
    for s in &program.strings {
        write_usize(&mut out, s.len());
        out.extend_from_slice(s.as_bytes());
    }
    write_scalar_types(&mut out, &program.global_types);
    write_usize(&mut out, program.array_count);
    write_usize(&mut out, program.funcs.len());
    for func in &program.funcs {
        write_scalar_types(&mut out, &func.local_types);
        write_usize(&mut out, func.array_param_count);
        write_scalar_types(&mut out, &func.value_types);
        write_scalar_types(&mut out, &func.ret_tys);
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
    strings: usize,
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
            TAG_FMT_STRING => Ok(ValueFmt::String),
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
        let at = self.pos;
        match self.byte()? {
            TAG_COND_COMPARE => {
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
            TAG_COND_STRING_EQ => {
                let equal = self.read_bool()?;
                let left = self.read_val(c)?;
                let right = self.read_val(c)?;
                Ok(Cond::StringEq { equal, left, right })
            }
            _ => Err(DecodeError { at_byte: at }),
        }
    }

    fn read_op(&mut self, c: Counts) -> Result<Op, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_OP_CONST => Ok(Op::ConstBits(self.u64()?)),
            TAG_OP_CONST_STRING => {
                let idx = self.read_index(c.strings)?;
                Ok(Op::ConstString(u32::try_from(idx).expect("string idx fits u32")))
            }
            TAG_OP_STRING_CONCAT => Ok(Op::StringConcat {
                left: self.read_val(c)?,
                right: self.read_val(c)?,
            }),
            TAG_OP_STRING_LEN => Ok(Op::StringLen(self.read_val(c)?)),
            TAG_OP_TO_STRING => {
                let fmt_at = self.pos;
                let fmt = match self.read_value_fmt(c.enums)? {
                    ValueFmt::Scalar(ty) => ToStringFmt::Scalar(ty),
                    ValueFmt::Enum(idx) => ToStringFmt::Enum(idx),
                    ValueFmt::String => return Err(DecodeError { at_byte: fmt_at }),
                };
                Ok(Op::ToString {
                    fmt,
                    value: self.read_val(c)?,
                })
            }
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
        // `Stmt::Break` and `Stmt::Continue` encode as a single tag byte.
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
                TAG_STMT_ARRAY_POP => Stmt::ArrayPop {
                    elem_ty: self.read_tag(ScalarType::from_tag)?,
                    array: self.read_array_ref(c)?,
                    bounds: kava_lower::BoundsCheck::Checked,
                },
                TAG_STMT_ARRAY_CLEAR => Stmt::ArrayClear {
                    elem_ty: self.read_tag(ScalarType::from_tag)?,
                    array: self.read_array_ref(c)?,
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
                    let len = self.read_count(4)?;
                    let mut vals = Vec::with_capacity(len);
                    for _ in 0..len {
                        vals.push(self.read_val(c)?);
                    }
                    Stmt::Return(vals)
                }
                TAG_STMT_BREAK => Stmt::Break,
                TAG_STMT_CONTINUE => Stmt::Continue,
                TAG_STMT_CALL_VOID => Stmt::CallVoid {
                    func: FuncId::from_index(self.read_index(c.funcs)?),
                    args: self.read_args(c)?,
                },
                TAG_STMT_CALL_MULTI => {
                    let len = self.read_count(4)?;
                    let mut dsts = Vec::with_capacity(len);
                    for _ in 0..len {
                        dsts.push(self.read_val(c)?);
                    }
                    Stmt::CallMulti {
                        dsts,
                        func: FuncId::from_index(self.read_index(c.funcs)?),
                        args: self.read_args(c)?,
                    }
                }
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
                TAG_STMT_BACKGROUND => Stmt::Background {
                    color: self.read_val(c)?,
                },
                TAG_STMT_STROKE => Stmt::Stroke {
                    color: self.read_val(c)?,
                    width: self.read_val(c)?,
                },
                TAG_STMT_FILL => Stmt::Fill {
                    color: self.read_val(c)?,
                },
                TAG_STMT_CIRCLE => Stmt::Circle {
                    cx: self.read_val(c)?,
                    cy: self.read_val(c)?,
                    r: self.read_val(c)?,
                },
                TAG_STMT_POLYGON => Stmt::Polygon {
                    xs: self.read_array_ref(c)?,
                    ys: self.read_array_ref(c)?,
                },
                _ => return Err(DecodeError { at_byte: tag_at }),
            };
            out.push(stmt);
        }
        Ok(out)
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
    let e_at = reader.pos;
    let enum_count = reader.read_count(8)?;
    if enum_count > MAX_SLOTS {
        return Err(DecodeError { at_byte: e_at });
    }
    let mut enum_tables = Vec::with_capacity(enum_count);
    for _ in 0..enum_count {
        let v_at = reader.pos;
        let vcount = reader.read_count(4)?;
        if vcount == 0 || vcount > 256 {
            return Err(DecodeError { at_byte: v_at });
        }
        let mut variants = Vec::with_capacity(vcount);
        let mut seen = BTreeSet::new();
        for _ in 0..vcount {
            let s_at = reader.pos;
            let slen = reader.read_count(1)?;
            if slen == 0 {
                return Err(DecodeError { at_byte: s_at });
            }
            let slice = reader.slice(slen)?;
            let name =
                String::from_utf8(slice.to_vec()).map_err(|_| DecodeError { at_byte: s_at })?;
            if !seen.insert(name.clone()) {
                return Err(DecodeError { at_byte: s_at });
            }
            variants.push(name);
        }
        enum_tables.push(variants);
    }
    let s_at = reader.pos;
    let string_count = reader.read_count(4)?;
    if string_count > MAX_SLOTS {
        return Err(DecodeError { at_byte: s_at });
    }
    let mut strings = Vec::with_capacity(string_count);
    for _ in 0..string_count {
        let lit_at = reader.pos;
        let slen = reader.read_count(1)?;
        let slice = reader.slice(slen)?;
        let text =
            String::from_utf8(slice.to_vec()).map_err(|_| DecodeError { at_byte: lit_at })?;
        strings.push(text);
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
    let func_count = reader.read_count(24)?;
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
        let ret_tys = reader.read_scalar_types(MAX_SLOTS)?;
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
            strings: string_count,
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
            ret_tys,
            value_types,
            body,
        });
    }
    let main_value_types = reader.read_scalar_types(MAX_SLOTS)?;
    let main_values = main_value_types.len();
    let main_c = Counts {
        enums: enum_count,
        strings: string_count,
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
    let program = LowerProgram {
        enum_tables,
        strings,
        global_types,
        array_count: arrays,
        funcs,
        main_value_types,
        stmts,
    };
    validate_program(&program, bytes.len())?;
    Ok(program)
}
