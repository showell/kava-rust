use kava_lower::{
    ArrayRef, Cond, LowerArg, LowerParam, LowerProgram, Op, SlotArrayLayout, SlotArrayRef, SlotRef,
    Stmt, ToStringFmt, ValueFmt, ValueId, Var,
};
use kava_vocab::{Id, ScalarType};

pub(crate) use crate::decode::decode;

pub(crate) const MAGIC: &[u8; 4] = b"KRVM";
pub(crate) const VERSION: u8 = 23;

pub(crate) const TAG_FMT_SCALAR: u8 = 1;
pub(crate) const TAG_FMT_ENUM: u8 = 2;
pub(crate) const TAG_FMT_STRING: u8 = 3;

pub(crate) const TAG_COND_COMPARE: u8 = 1;
pub(crate) const TAG_COND_STRING_EQ: u8 = 2;

pub(crate) const TAG_VAR_GLOBAL: u8 = 1;
pub(crate) const TAG_VAR_LOCAL: u8 = 2;

pub(crate) const TAG_ARR_GLOBAL: u8 = 1;
pub(crate) const TAG_ARR_PARAM: u8 = 2;

pub(crate) const TAG_ARG_INT: u8 = 1;
pub(crate) const TAG_ARG_ARRAY: u8 = 2;
pub(crate) const TAG_ARG_SLOT: u8 = 3;
pub(crate) const TAG_ARG_SLOT_ARRAY: u8 = 4;

pub(crate) const TAG_SLOT_GLOBAL: u8 = 1;
pub(crate) const TAG_SLOT_LOCAL: u8 = 2;
pub(crate) const TAG_SLOT_PARAM: u8 = 3;
pub(crate) const TAG_SLOT_RET: u8 = 4;

pub(crate) const TAG_SLOT_ARR_GLOBAL: u8 = 1;
pub(crate) const TAG_SLOT_ARR_PARAM: u8 = 2;

pub(crate) const TAG_OP_CONST: u8 = 1;
pub(crate) const TAG_OP_LOAD_VAR: u8 = 2;
pub(crate) const TAG_OP_BINARY: u8 = 3;
pub(crate) const TAG_OP_ARRAY_GET: u8 = 4;
pub(crate) const TAG_OP_ARRAY_LEN: u8 = 5;
pub(crate) const TAG_OP_CALL: u8 = 6;
pub(crate) const TAG_OP_F64_BINARY: u8 = 7;
pub(crate) const TAG_OP_F64_NEGATE: u8 = 8;
pub(crate) const TAG_OP_SQRT: u8 = 9;
pub(crate) const TAG_OP_TO_F64: u8 = 10;
pub(crate) const TAG_OP_ARRAY_HANDLE: u8 = 11;
pub(crate) const TAG_OP_ROUND_TO_I64: u8 = 12;
pub(crate) const TAG_OP_CONST_STRING: u8 = 13;
pub(crate) const TAG_OP_STRING_CONCAT: u8 = 14;
pub(crate) const TAG_OP_STRING_LEN: u8 = 15;
pub(crate) const TAG_OP_TO_STRING: u8 = 16;
pub(crate) const TAG_OP_ROUND_TO_U8: u8 = 17;
pub(crate) const TAG_OP_SLOT_GET_WORD: u8 = 18;
pub(crate) const TAG_OP_SLOT_ARRAY_GET_WORD: u8 = 19;
pub(crate) const TAG_OP_SLOT_ARRAY_LEN: u8 = 20;
pub(crate) const TAG_OP_SLOT_ARRAY_HANDLE: u8 = 21;

pub(crate) const TAG_STMT_DEF: u8 = 1;
pub(crate) const TAG_STMT_INIT_ARRAY: u8 = 2;
pub(crate) const TAG_STMT_ARRAY_SET: u8 = 3;
pub(crate) const TAG_STMT_ARRAY_PUSH: u8 = 4;
pub(crate) const TAG_STMT_IF_ELSE: u8 = 5;
pub(crate) const TAG_STMT_IF_STMT: u8 = 6;
pub(crate) const TAG_STMT_WHILE: u8 = 7;
pub(crate) const TAG_STMT_EXPECT: u8 = 8;
pub(crate) const TAG_STMT_STORE_VAR: u8 = 9;
pub(crate) const TAG_STMT_RETURN: u8 = 10;
pub(crate) const TAG_STMT_CALL_VOID: u8 = 11;
pub(crate) const TAG_STMT_PRINT: u8 = 12;
pub(crate) const TAG_STMT_LINE: u8 = 13;
pub(crate) const TAG_STMT_CALL_MULTI: u8 = 16;
pub(crate) const TAG_STMT_ARRAY_POP: u8 = 17;
pub(crate) const TAG_STMT_ARRAY_CLEAR: u8 = 18;
pub(crate) const TAG_STMT_BREAK: u8 = 19;
pub(crate) const TAG_STMT_CONTINUE: u8 = 20;
pub(crate) const TAG_STMT_FAIL: u8 = 25;
pub(crate) const TAG_STMT_WRITE_BIN: u8 = 26;
pub(crate) const TAG_STMT_WRITE_FLUSH: u8 = 27;
pub(crate) const TAG_STMT_SLOT_COPY: u8 = 28;
pub(crate) const TAG_STMT_SLOT_SET_WORD: u8 = 29;
pub(crate) const TAG_STMT_SLOT_ZERO: u8 = 30;
pub(crate) const TAG_STMT_INIT_SLOT_ARRAY: u8 = 31;
pub(crate) const TAG_STMT_SLOT_ARRAY_GET: u8 = 32;
pub(crate) const TAG_STMT_SLOT_ARRAY_SET: u8 = 33;
pub(crate) const TAG_STMT_SLOT_ARRAY_PUSH: u8 = 34;
pub(crate) const TAG_STMT_SLOT_ARRAY_POP: u8 = 35;
pub(crate) const TAG_STMT_SLOT_ARRAY_CLEAR: u8 = 36;
pub(crate) const TAG_STMT_CALL_SLOT: u8 = 37;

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

fn write_id<I: Id>(out: &mut Vec<u8>, id: I) {
    write_u32(out, u32::try_from(id.index()).expect("id fits u32"));
}

fn write_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_val(out: &mut Vec<u8>, v: ValueId) {
    write_id(out, v);
}

fn write_var(out: &mut Vec<u8>, var: Var) {
    match var {
        Var::Global(id) => {
            out.push(TAG_VAR_GLOBAL);
            write_id(out, id);
        }
        Var::Local(id) => {
            out.push(TAG_VAR_LOCAL);
            write_id(out, id);
        }
    }
}

fn write_array_ref(out: &mut Vec<u8>, r: ArrayRef) {
    match r {
        ArrayRef::Global(id) => {
            out.push(TAG_ARR_GLOBAL);
            write_id(out, id);
        }
        ArrayRef::Param(id) => {
            out.push(TAG_ARR_PARAM);
            write_id(out, id);
        }
    }
}

fn write_slot_ref(out: &mut Vec<u8>, slot: SlotRef) {
    match slot {
        SlotRef::Global(id) => {
            out.push(TAG_SLOT_GLOBAL);
            write_id(out, id);
        }
        SlotRef::Local(id) => {
            out.push(TAG_SLOT_LOCAL);
            write_id(out, id);
        }
        SlotRef::Param(id) => {
            out.push(TAG_SLOT_PARAM);
            write_id(out, id);
        }
        SlotRef::Ret => {
            out.push(TAG_SLOT_RET);
        }
    }
}

fn write_slot_array_ref(out: &mut Vec<u8>, r: SlotArrayRef) {
    match r {
        SlotArrayRef::Global(id) => {
            out.push(TAG_SLOT_ARR_GLOBAL);
            write_id(out, id);
        }
        SlotArrayRef::Param(id) => {
            out.push(TAG_SLOT_ARR_PARAM);
            write_id(out, id);
        }
    }
}

fn write_slot_layout(out: &mut Vec<u8>, layout: SlotArrayLayout) {
    write_u32(out, layout.elem_words);
    write_u32(out, layout.elem_byte_size);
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
            LowerArg::Slot { slot, offset } => {
                out.push(TAG_ARG_SLOT);
                write_slot_ref(out, *slot);
                write_u32(out, *offset);
            }
            LowerArg::SlotArrayHandle(v) => {
                out.push(TAG_ARG_SLOT_ARRAY);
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
            write_id(out, *func);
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
        Op::RoundToU8 { value } => {
            out.push(TAG_OP_ROUND_TO_U8);
            write_val(out, *value);
        }
        Op::SlotGetWord { src, offset, ty } => {
            out.push(TAG_OP_SLOT_GET_WORD);
            write_slot_ref(out, *src);
            write_u32(out, *offset);
            out.push(ty.tag());
        }
        Op::SlotArrayGetWord {
            array,
            layout,
            index,
            word_offset,
            ty,
            bounds: _,
        } => {
            out.push(TAG_OP_SLOT_ARRAY_GET_WORD);
            write_slot_array_ref(out, *array);
            write_slot_layout(out, *layout);
            write_val(out, *index);
            write_u32(out, *word_offset);
            out.push(ty.tag());
        }
        Op::SlotArrayLen(array) => {
            out.push(TAG_OP_SLOT_ARRAY_LEN);
            write_slot_array_ref(out, *array);
        }
        Op::SlotArrayHandle(array) => {
            out.push(TAG_OP_SLOT_ARRAY_HANDLE);
            write_slot_array_ref(out, *array);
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
                write_id(out, *id);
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
            Stmt::Fail {
                kind,
                msg,
                line,
                column,
            } => {
                out.push(TAG_STMT_FAIL);
                out.push(kind.tag());
                write_usize(out, *line);
                write_usize(out, *column);
                write_val(out, *msg);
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
                write_id(out, *func);
                write_args(out, args);
            }
            Stmt::CallMulti { dsts, func, args } => {
                out.push(TAG_STMT_CALL_MULTI);
                write_usize(out, dsts.len());
                for d in dsts {
                    write_val(out, *d);
                }
                write_id(out, *func);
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
            Stmt::WriteBin { kind, value } => {
                out.push(TAG_STMT_WRITE_BIN);
                out.push(kind.tag());
                write_val(out, *value);
            }
            Stmt::WriteFlush => {
                out.push(TAG_STMT_WRITE_FLUSH);
            }
            Stmt::SlotCopy {
                dst,
                dst_off,
                src,
                src_off,
                len,
            } => {
                out.push(TAG_STMT_SLOT_COPY);
                write_slot_ref(out, *dst);
                write_u32(out, *dst_off);
                write_slot_ref(out, *src);
                write_u32(out, *src_off);
                write_u32(out, *len);
            }
            Stmt::SlotSetWord { dst, offset, value } => {
                out.push(TAG_STMT_SLOT_SET_WORD);
                write_slot_ref(out, *dst);
                write_u32(out, *offset);
                write_val(out, *value);
            }
            Stmt::SlotZero { dst, offset, len } => {
                out.push(TAG_STMT_SLOT_ZERO);
                write_slot_ref(out, *dst);
                write_u32(out, *offset);
                write_u32(out, *len);
            }
            Stmt::InitSlotArray { id, layout } => {
                out.push(TAG_STMT_INIT_SLOT_ARRAY);
                write_id(out, *id);
                write_slot_layout(out, *layout);
            }
            Stmt::SlotArrayGet {
                array,
                layout,
                index,
                src_off,
                dst,
                dst_off,
                len,
                bounds: _,
            } => {
                out.push(TAG_STMT_SLOT_ARRAY_GET);
                write_slot_array_ref(out, *array);
                write_slot_layout(out, *layout);
                write_val(out, *index);
                write_u32(out, *src_off);
                write_slot_ref(out, *dst);
                write_u32(out, *dst_off);
                write_u32(out, *len);
            }
            Stmt::SlotArraySet {
                array,
                layout,
                index,
                src,
                src_off,
                bounds: _,
            } => {
                out.push(TAG_STMT_SLOT_ARRAY_SET);
                write_slot_array_ref(out, *array);
                write_slot_layout(out, *layout);
                write_val(out, *index);
                write_slot_ref(out, *src);
                write_u32(out, *src_off);
            }
            Stmt::SlotArrayPush {
                array,
                layout,
                src,
                src_off,
            } => {
                out.push(TAG_STMT_SLOT_ARRAY_PUSH);
                write_slot_array_ref(out, *array);
                write_slot_layout(out, *layout);
                write_slot_ref(out, *src);
                write_u32(out, *src_off);
            }
            Stmt::SlotArrayPop {
                array,
                layout,
                bounds: _,
            } => {
                out.push(TAG_STMT_SLOT_ARRAY_POP);
                write_slot_array_ref(out, *array);
                write_slot_layout(out, *layout);
            }
            Stmt::SlotArrayClear { array, layout } => {
                out.push(TAG_STMT_SLOT_ARRAY_CLEAR);
                write_slot_array_ref(out, *array);
                write_slot_layout(out, *layout);
            }
            Stmt::CallSlot {
                func,
                args,
                ret_dst,
                ret_dst_off,
            } => {
                out.push(TAG_STMT_CALL_SLOT);
                write_id(out, *func);
                write_args(out, args);
                write_slot_ref(out, *ret_dst);
                write_u32(out, *ret_dst_off);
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
    write_usize(&mut out, program.slot_global_words.len());
    for (_, &words) in program.slot_global_words.iter() {
        write_u32(&mut out, words);
    }
    write_usize(&mut out, program.slot_array_layouts.len());
    for (_, &layout) in program.slot_array_layouts.iter() {
        write_slot_layout(&mut out, layout);
    }
    write_usize(&mut out, program.funcs.len());
    for func in &program.funcs {
        write_scalar_types(&mut out, &func.local_types);
        write_usize(&mut out, func.array_param_count);
        write_scalar_types(&mut out, &func.value_types);
        write_scalar_types(&mut out, &func.ret_tys);
        write_usize(&mut out, func.slot_local_words.len());
        for (_, &words) in func.slot_local_words.iter() {
            write_u32(&mut out, words);
        }
        write_usize(&mut out, func.slot_param_words.len());
        for (_, &words) in func.slot_param_words.iter() {
            write_u32(&mut out, words);
        }
        write_usize(&mut out, func.slot_array_param_layouts.len());
        for (_, &layout) in func.slot_array_param_layouts.iter() {
            write_slot_layout(&mut out, layout);
        }
        write_u32(&mut out, func.ret_slot_words.unwrap_or(0));
        write_usize(&mut out, func.params.len());
        for p in &func.params {
            match p {
                LowerParam::Scalar(id) => {
                    out.push(TAG_ARG_INT);
                    write_id(&mut out, *id);
                }
                LowerParam::Array(id) => {
                    out.push(TAG_ARG_ARRAY);
                    write_id(&mut out, *id);
                }
                LowerParam::Slot(id) => {
                    out.push(TAG_ARG_SLOT);
                    write_id(&mut out, *id);
                }
                LowerParam::SlotArray(id) => {
                    out.push(TAG_ARG_SLOT_ARRAY);
                    write_id(&mut out, *id);
                }
            }
        }
        write_stmts(&mut out, &func.body);
    }
    write_scalar_types(&mut out, &program.main_value_types);
    write_stmts(&mut out, &program.stmts);
    out
}
