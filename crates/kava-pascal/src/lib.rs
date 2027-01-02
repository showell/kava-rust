#![deny(dead_code, unused, unreachable_patterns)]

mod slot;

use std::fmt::Write as _;

use kava_lower::{
    visit_stmts, ArrayRef, Cond, LowerFunc, LowerParam, LowerProgram, Op, Stmt, ToStringFmt,
    ValueFmt, ValueId, Var,
};
use kava_vocab::{
    expect_prefix, BinOp, F64Op, Id, IntegerType, Relation, Rounding, ScalarType, Trap,
    DEPTH_LIMIT, FAILURE_STATUS, HEAP_BUDGET, LIMBS_OF_ANY_F64, SLOT_STACK_BYTES,
};

use crate::slot::{arg_text, emit_slot_stmt, slot_arr_and_off, slot_array_ref};

fn pascal_string_chunk(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() + 8);
    let mut quoted = false;
    for &b in bytes {
        if (32..127).contains(&b) {
            if !quoted {
                out.push('\'');
                quoted = true;
            }
            if b == b'\'' {
                out.push_str("''");
            } else {
                out.push(b as char);
            }
        } else {
            if quoted {
                out.push('\'');
                quoted = false;
            }
            write!(out, "#{b}").expect("string write");
        }
    }
    if quoted {
        out.push('\'');
    }
    out
}

fn pascal_string(s: &str) -> String {
    if s.is_empty() {
        return "''".to_owned();
    }
    // Free Pascal caps individual string literal tokens at 255 characters.
    const MAX_CHUNK: usize = 200;
    let bytes = s.as_bytes();
    if bytes.len() <= MAX_CHUNK {
        return pascal_string_chunk(bytes);
    }
    bytes
        .chunks(MAX_CHUNK)
        .map(pascal_string_chunk)
        .collect::<Vec<_>>()
        .join(" + ")
}

pub(crate) fn bits(v: u64) -> String {
    format!("Int64(${v:016X})")
}

pub(crate) fn temp_name(v: ValueId) -> String {
    format!("t{}", v.index())
}

fn var_name(v: Var) -> String {
    match v {
        Var::Global(g) => format!("g{}", g.index()),
        Var::Local(l) => format!("l{}", l.index()),
    }
}

fn array_ref(r: ArrayRef) -> String {
    match r {
        ArrayRef::Global(id) => bits(id.index() as u64),
        ArrayRef::Param(id) => format!("a{}", id.index()),
    }
}

pub(crate) fn func_name(index: usize) -> String {
    format!("f{index}")
}

pub(crate) fn trap_args(trap: Trap) -> String {
    format!("{}, {}", pascal_string(trap.text()), trap.status())
}

fn op_name(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "Add",
        BinOp::Sub => "Subtract",
        BinOp::Mul => "Multiply",
        BinOp::Div => "Divide",
        BinOp::Rem => "Remainder",
    }
}

fn signedness(ty: IntegerType) -> &'static str {
    if ty.is_signed() {
        "signed"
    } else {
        "unsigned"
    }
}

fn scalar_kind(ty: ScalarType) -> &'static str {
    match ty {
        ScalarType::F64 => "f64",
        ScalarType::Int(it) => signedness(it),
    }
}

fn f64_op_name(op: F64Op) -> &'static str {
    match op {
        F64Op::Add => "Add",
        F64Op::Sub => "Subtract",
        F64Op::Mul => "Multiply",
        F64Op::Div => "Divide",
    }
}

fn relation_fn(rel: Relation, ty: ScalarType) -> String {
    let base = match rel {
        Relation::Less => "Less",
        Relation::LessEqual => "Less_equal",
        Relation::Greater => "Greater",
        Relation::GreaterEqual => "Greater_equal",
        Relation::Equal => "Equal",
        Relation::NotEqual => "Not_equal",
    };
    let suffix = match (rel, ty) {
        (_, ScalarType::F64) => "f64",
        (Relation::Equal | Relation::NotEqual, ScalarType::Int(_)) => "integer",
        (
            Relation::Less | Relation::LessEqual | Relation::Greater | Relation::GreaterEqual,
            ScalarType::Int(it),
        ) => signedness(it),
    };
    format!("{base}_{suffix}")
}

fn cond_text(cond: &Cond) -> String {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => format!(
            "{}({}, {})",
            relation_fn(*rel, *ty),
            temp_name(*left),
            temp_name(*right)
        ),
        Cond::StringEq { equal, left, right } => format!(
            "{}({}, {})",
            if *equal { "Equal_string" } else { "Not_equal_string" },
            temp_name(*left),
            temp_name(*right)
        ),
    }
}

fn binary_text(op: BinOp, ty: IntegerType, left: ValueId, right: ValueId) -> String {
    let l = temp_name(left);
    let r = temp_name(right);
    let overflow = trap_args(Trap::Overflow(ty));
    let by_zero = trap_args(Trap::DivisionByZero);
    match op {
        BinOp::Add | BinOp::Sub | BinOp::Mul => {
            let name = op_name(op);
            match ty {
                IntegerType::U8 | IntegerType::U32 | IntegerType::I32 => format!(
                    "{name}_narrow({l}, {r}, {}, {}, {overflow})",
                    bits(ty.min_bits()),
                    bits(ty.max_unsigned()),
                ),
                IntegerType::I64 => format!("{name}_i64({l}, {r}, {overflow})"),
                IntegerType::U64 => format!("{name}_u64({l}, {r}, {overflow})"),
            }
        }
        BinOp::Div => {
            if ty.is_signed() {
                format!(
                    "Divide_signed({l}, {r}, {}, {overflow}, {by_zero})",
                    bits(ty.min_bits()),
                )
            } else {
                format!("Divide_unsigned({l}, {r}, {by_zero})")
            }
        }
        BinOp::Rem => format!("Remainder_{}({l}, {r}, {by_zero})", signedness(ty)),
    }
}

fn collect_enum_to_strings(stmts: &[Stmt], used: &mut [bool]) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::Def(
            _,
            Op::ToString {
                fmt: ToStringFmt::Enum(idx),
                ..
            },
        ) = stmt
        {
            used[*idx as usize] = true;
        }
    });
}

fn op_text(op: &Op, enum_str_bases: &[usize]) -> String {
    match op {
        Op::ConstBits(b) => bits(*b),
        Op::ConstString(idx) => bits(u64::from(*idx)),
        Op::StringConcat { left, right } => format!(
            "Concat_string({}, {}, {})",
            temp_name(*left),
            temp_name(*right),
            trap_args(Trap::OutOfMemory)
        ),
        Op::StringLen(s) => format!("String_length({})", temp_name(*s)),
        Op::ToString { fmt, value } => match *fmt {
            ToStringFmt::Scalar(ty) => format!(
                "To_string_{}({}, {})",
                scalar_kind(ty),
                temp_name(*value),
                trap_args(Trap::OutOfMemory)
            ),
            ToStringFmt::Enum(idx) => {
                let base = enum_str_bases[idx as usize];
                format!("({} + {})", bits(base as u64), temp_name(*value))
            }
        },
        Op::LoadVar(v) => var_name(*v),
        Op::Binary {
            op,
            ty,
            left,
            right,
            overflow: _,
        } => binary_text(*op, *ty, *left, *right),
        Op::F64Binary { op, left, right } => format!(
            "{}_f64({}, {})",
            f64_op_name(*op),
            temp_name(*left),
            temp_name(*right)
        ),
        Op::F64Negate(v) => format!("Negate_f64({})", temp_name(*v)),
        Op::Sqrt(v) => format!("Sqrt_f64({})", temp_name(*v)),
        Op::ToF64 { from, value } => {
            format!("To_f64_{}({})", signedness(*from), temp_name(*value))
        }
        Op::RoundToI64 { rounding, value } => {
            let fn_name = match rounding {
                Rounding::TiesToEven => "Round_to_i64",
                Rounding::TowardZero => "Truncate_to_i64",
            };
            format!("{fn_name}({}, {})", temp_name(*value), trap_args(Trap::NoI64))
        }
        Op::RoundToU8 { value } => {
            format!("Round_to_u8({}, {})", temp_name(*value), trap_args(Trap::NoU8))
        }
        Op::ArrayGet {
            array,
            elem_ty: _,
            index,
            bounds: _,
        } => format!(
            "Index({}, {}, {})",
            array_ref(*array),
            temp_name(*index),
            trap_args(Trap::IndexOutOfBounds)
        ),
        Op::ArrayLen(array) => format!("Length({})", array_ref(*array)),
        Op::ArrayHandle(array) => array_ref(*array),
        Op::SlotGetWord { src, offset, .. } => {
            let (arr, off) = slot_arr_and_off(*src, *offset);
            format!("{arr}[{off}]")
        }
        Op::SlotArrayGetWord {
            array,
            index,
            word_offset,
            ..
        } => format!(
            "Slot_array_get_word({}, {}, {word_offset}, {})",
            slot_array_ref(*array),
            temp_name(*index),
            trap_args(Trap::IndexOutOfBounds)
        ),
        Op::SlotArrayLen(array) => format!("Slot_array_length({})", slot_array_ref(*array)),
        Op::SlotArrayHandle(array) => slot_array_ref(*array),
        Op::Call { func, args } => {
            let rendered: Vec<String> = args.iter().map(arg_text).collect();
            format!("{}({})", func_name(func.index()), rendered.join(", "))
        }
    }
}

#[derive(Copy, Clone)]
enum EnumPrintMode {
    Diagnostic,
    Write,
    WriteLn,
}

fn emit_enum_text(
    out: &mut String,
    indent: &str,
    val: ValueId,
    table: &[String],
    mode: EnumPrintMode,
) {
    assert!(!table.is_empty(), "enum table must have at least one variant");
    let inner = format!("{indent}  ");
    writeln!(out, "{indent}case {} of", temp_name(val)).expect("write");
    for (tag, name) in table.iter().enumerate() {
        let lit = pascal_string(name);
        match mode {
            EnumPrintMode::Diagnostic => {
                writeln!(out, "{inner}{tag}: Diagnostic_text({lit});").expect("write");
            }
            EnumPrintMode::WriteLn => {
                writeln!(out, "{inner}{tag}: WriteLn({lit});").expect("write");
            }
            EnumPrintMode::Write => {
                writeln!(out, "{inner}{tag}: Write({lit});").expect("write");
            }
        }
    }
    writeln!(out, "{indent}end;").expect("write");
}

fn emit_leave_call(out: &mut String, indent: &str, slot_frame_bytes: u64) {
    if slot_frame_bytes > 0 {
        writeln!(out, "{indent}Leave_slot_call({slot_frame_bytes});").expect("write");
    } else {
        writeln!(out, "{indent}Leave_call;").expect("write");
    }
}

fn emit_stmts(
    out: &mut String,
    indent: &str,
    stmts: &[Stmt],
    enum_tables: &[Vec<String>],
    enum_str_bases: &[usize],
    slot_frame_bytes: u64,
) {
    let inner = format!("{indent}  ");
    for stmt in stmts {
        match stmt {
            Stmt::Def(val, op) => {
                writeln!(
                    out,
                    "{indent}{} := {};",
                    temp_name(*val),
                    op_text(op, enum_str_bases)
                )
                .expect("write");
            }
            Stmt::StoreVar(var, val) => {
                writeln!(out, "{indent}{} := {};", var_name(*var), temp_name(*val)).expect("write");
            }
            Stmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                let items: Vec<String> = elements.iter().map(|v| temp_name(*v)).collect();
                writeln!(
                    out,
                    "{indent}Make_array({}, {}, [{}], {});",
                    id.index(),
                    elem_ty.byte_size(),
                    items.join(", "),
                    trap_args(Trap::OutOfMemory)
                )
                .expect("write");
            }
            Stmt::ArraySet {
                array,
                elem_ty: _,
                index,
                value,
                bounds: _,
            } => {
                writeln!(
                    out,
                    "{indent}Assign_index({}, {}, {}, {});",
                    array_ref(*array),
                    temp_name(*index),
                    temp_name(*value),
                    trap_args(Trap::IndexOutOfBounds)
                )
                .expect("write");
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                writeln!(
                    out,
                    "{indent}Push({}, {}, {}, {});",
                    array_ref(*array),
                    elem_ty.byte_size(),
                    temp_name(*value),
                    trap_args(Trap::OutOfMemory)
                )
                .expect("write");
            }
            Stmt::ArrayPop {
                array,
                elem_ty,
                bounds: _,
            } => {
                writeln!(
                    out,
                    "{indent}Pop({}, {}, {});",
                    array_ref(*array),
                    elem_ty.byte_size(),
                    trap_args(Trap::IndexOutOfBounds)
                )
                .expect("write");
            }
            Stmt::ArrayClear { array, elem_ty } => {
                writeln!(
                    out,
                    "{indent}Clear({}, {});",
                    array_ref(*array),
                    elem_ty.byte_size()
                )
                .expect("write");
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                writeln!(out, "{indent}if {} then begin", cond_text(cond)).expect("write");
                emit_stmts(out, &inner, then_stmts, enum_tables, enum_str_bases, slot_frame_bytes);
                writeln!(out, "{inner}{} := {};", temp_name(*dst), temp_name(*then_result)).expect("write");
                writeln!(out, "{indent}end else begin").expect("write");
                emit_stmts(out, &inner, else_stmts, enum_tables, enum_str_bases, slot_frame_bytes);
                writeln!(out, "{inner}{} := {};", temp_name(*dst), temp_name(*else_result)).expect("write");
                writeln!(out, "{indent}end;").expect("write");
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                writeln!(out, "{indent}if {} then begin", cond_text(cond)).expect("write");
                emit_stmts(out, &inner, then_stmts, enum_tables, enum_str_bases, slot_frame_bytes);
                writeln!(out, "{indent}end else begin").expect("write");
                emit_stmts(out, &inner, else_stmts, enum_tables, enum_str_bases, slot_frame_bytes);
                writeln!(out, "{indent}end;").expect("write");
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts: _,
            } => {
                writeln!(out, "{indent}while True do begin").expect("write");
                emit_stmts(out, &inner, cond_stmts, enum_tables, enum_str_bases, slot_frame_bytes);
                writeln!(out, "{inner}if not ({}) then Break;", cond_text(cond)).expect("write");
                emit_stmts(out, &inner, body, enum_tables, enum_str_bases, slot_frame_bytes);
                writeln!(out, "{indent}end;").expect("write");
            }
            Stmt::Expect {
                rel,
                fmt,
                left,
                right,
                line,
                column,
            } => {
                let cmp = match *fmt {
                    ValueFmt::String => format!(
                        "{}({}, {})",
                        if *rel == Relation::Equal {
                            "Equal_string"
                        } else {
                            "Not_equal_string"
                        },
                        temp_name(*left),
                        temp_name(*right)
                    ),
                    ValueFmt::Scalar(_) | ValueFmt::Enum(_) => format!(
                        "{}({}, {})",
                        relation_fn(*rel, fmt.scalar_type()),
                        temp_name(*left),
                        temp_name(*right)
                    ),
                };
                writeln!(out, "{indent}if not ({cmp}) then begin").expect("write");
                writeln!(out, "{inner}Diagnostic_text({});", pascal_string(&expect_prefix(*line, *column))).expect("write");
                match *fmt {
                    ValueFmt::Scalar(s) => {
                        let diag = format!("Diagnostic_{}", scalar_kind(s));
                        writeln!(out, "{inner}{diag}({});", temp_name(*left)).expect("write");
                        writeln!(out, "{inner}Diagnostic_text({});", pascal_string(rel.expect_middle())).expect("write");
                        writeln!(out, "{inner}{diag}({});", temp_name(*right)).expect("write");
                    }
                    ValueFmt::Enum(idx) => {
                        emit_enum_text(
                            out,
                            &inner,
                            *left,
                            &enum_tables[idx as usize],
                            EnumPrintMode::Diagnostic,
                        );
                        writeln!(out, "{inner}Diagnostic_text({});", pascal_string(rel.expect_middle())).expect("write");
                        emit_enum_text(
                            out,
                            &inner,
                            *right,
                            &enum_tables[idx as usize],
                            EnumPrintMode::Diagnostic,
                        );
                    }
                    ValueFmt::String => {
                        writeln!(out, "{inner}Diagnostic_string({});", temp_name(*left)).expect("write");
                        writeln!(out, "{inner}Diagnostic_text({});", pascal_string(rel.expect_middle())).expect("write");
                        writeln!(out, "{inner}Diagnostic_string({});", temp_name(*right)).expect("write");
                    }
                }
                writeln!(out, "{inner}Diagnostic_text(#10);").expect("write");
                writeln!(out, "{inner}Diagnostic_end({FAILURE_STATUS});").expect("write");
                writeln!(out, "{indent}end;").expect("write");
            }
            Stmt::Fail {
                kind,
                msg,
                line,
                column,
            } => {
                writeln!(
                    out,
                    "{indent}Diagnostic_text({});",
                    pascal_string(&kind.prefix(*line, *column))
                )
                .expect("write");
                writeln!(out, "{indent}Diagnostic_string({});", temp_name(*msg)).expect("write");
                writeln!(out, "{indent}Diagnostic_text(#10);").expect("write");
                writeln!(out, "{indent}Diagnostic_end({FAILURE_STATUS});").expect("write");
            }
            Stmt::Return(vals) => {
                if vals.len() >= 2 {
                    for (i, v) in vals.iter().enumerate() {
                        writeln!(out, "{indent}r{i} := {};", temp_name(*v)).expect("write");
                    }
                    emit_leave_call(out, indent, slot_frame_bytes);
                    writeln!(out, "{indent}Exit;").expect("write");
                } else {
                    emit_leave_call(out, indent, slot_frame_bytes);
                    if let Some(&v) = vals.first() {
                        writeln!(out, "{indent}Result := {};", temp_name(v)).expect("write");
                    }
                    writeln!(out, "{indent}Exit;").expect("write");
                }
            }
            Stmt::Break => {
                writeln!(out, "{indent}Break;").expect("write");
            }
            Stmt::Continue => {
                writeln!(out, "{indent}Continue;").expect("write");
            }
            Stmt::CallVoid { func, args } => {
                let rendered: Vec<String> = args.iter().map(arg_text).collect();
                writeln!(out, "{indent}{}({});", func_name(func.index()), rendered.join(", ")).expect("write");
            }
            Stmt::CallMulti { dsts, func, args } => {
                let mut rendered: Vec<String> = args.iter().map(arg_text).collect();
                for d in dsts {
                    rendered.push(temp_name(*d));
                }
                writeln!(out, "{indent}{}({});", func_name(func.index()), rendered.join(", ")).expect("write");
            }
            Stmt::Print {
                fmt,
                value,
                newline,
            } => match *fmt {
                ValueFmt::Scalar(ty) => {
                    let suffix = if *newline { "_newline" } else { "" };
                    writeln!(
                        out,
                        "{indent}Print_{}{suffix}({});",
                        scalar_kind(ty),
                        temp_name(*value)
                    )
                    .expect("write");
                }
                ValueFmt::Enum(idx) => {
                    let mode = if *newline {
                        EnumPrintMode::WriteLn
                    } else {
                        EnumPrintMode::Write
                    };
                    emit_enum_text(out, indent, *value, &enum_tables[idx as usize], mode);
                }
                ValueFmt::String => {
                    let suffix = if *newline { "_newline" } else { "" };
                    writeln!(out, "{indent}Print_string{suffix}({});", temp_name(*value))
                        .expect("write");
                }
            },
            Stmt::Line { x1, y1, x2, y2 } => {
                writeln!(out, "{indent}Write('line ');").expect("write");
                writeln!(out, "{indent}Print_f64({});", temp_name(*x1)).expect("write");
                writeln!(out, "{indent}Write(' ');").expect("write");
                writeln!(out, "{indent}Print_f64({});", temp_name(*y1)).expect("write");
                writeln!(out, "{indent}Write(' ');").expect("write");
                writeln!(out, "{indent}Print_f64({});", temp_name(*x2)).expect("write");
                writeln!(out, "{indent}Write(' ');").expect("write");
                writeln!(out, "{indent}Print_f64_newline({});", temp_name(*y2)).expect("write");
            }
            Stmt::WriteBin { kind, value } => {
                let proc_name = match kind {
                    kava_vocab::BinWriteKind::U8 => "Write_u8",
                    kava_vocab::BinWriteKind::U32 => "Write_u32",
                    kava_vocab::BinWriteKind::F32 => "Write_f32",
                };
                writeln!(out, "{indent}{proc_name}({});", temp_name(*value)).expect("write");
            }
            Stmt::WriteFlush => {
                writeln!(out, "{indent}Write_flush;").expect("write");
            }
            Stmt::SlotCopy { dst, dst_off, src, src_off, len } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::Copy { dst: *dst, dst_off: *dst_off, src: *src, src_off: *src_off, len: *len });
            }
            Stmt::SlotSetWord { dst, offset, value } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::SetWord { dst: *dst, offset: *offset, value: *value });
            }
            Stmt::SlotZero { dst, offset, len } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::Zero { dst: *dst, offset: *offset, len: *len });
            }
            Stmt::InitSlotArray { id, layout } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::InitArray { id: *id, layout: *layout });
            }
            Stmt::SlotArrayGet { array, index, src_off, dst, dst_off, len, .. } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::ArrayGet { array: *array, index: *index, src_off: *src_off, dst: *dst, dst_off: *dst_off, len: *len });
            }
            Stmt::SlotArraySet { array, index, src, src_off, .. } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::ArraySet { array: *array, index: *index, src: *src, src_off: *src_off });
            }
            Stmt::SlotArrayPush { array, src, src_off, .. } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::ArrayPush { array: *array, src: *src, src_off: *src_off });
            }
            Stmt::SlotArrayPop { array, .. } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::ArrayPop { array: *array });
            }
            Stmt::SlotArrayClear { array, .. } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::ArrayClear { array: *array });
            }
            Stmt::CallSlot { func, args, ret_dst, ret_dst_off } => {
                emit_slot_stmt(out, indent, slot::SlotStmt::CallSlot { func: *func, args, ret_dst: *ret_dst, ret_dst_off: *ret_dst_off });
            }
        }
    }
}

fn func_heading(index: usize, func: &LowerFunc) -> String {
    let mut params: Vec<String> = func
        .params
        .iter()
        .map(|slot| match *slot {
            LowerParam::Scalar(id) => format!("l{}: Int64", id.index()),
            LowerParam::Array(id) => format!("a{}: Int64", id.index()),
            LowerParam::Slot(id) => format!(
                "constref sp{i}: array of Int64; sp{i}_off: Int64",
                i = id.index()
            ),
            LowerParam::SlotArray(id) => format!("sa{}: Int64", id.index()),
        })
        .collect();
    if func.ret_slot_words.is_some() {
        params.push("var sret: array of Int64; sret_off: Int64".to_owned());
        let param_list = params.join("; ");
        format!("procedure {}({param_list});", func_name(index))
    } else if func.ret_tys.len() == 1 {
        let param_list = params.join("; ");
        format!("function {}({param_list}): Int64;", func_name(index))
    } else {
        for r in 0..func.ret_tys.len() {
            params.push(format!("var r{r}: Int64"));
        }
        let param_list = params.join("; ");
        format!("procedure {}({param_list});", func_name(index))
    }
}

fn emit_var_decls(out: &mut String, scalars: &[String], slots: &[(String, u32)]) {
    if scalars.is_empty() && slots.is_empty() {
        return;
    }
    writeln!(out, "var").expect("write");
    for name in scalars {
        writeln!(out, "  {name}: Int64;").expect("write");
    }
    for (name, words) in slots {
        writeln!(out, "  {name}: array[0..{}] of Int64;", words - 1).expect("write");
    }
}

pub fn emit(program: &LowerProgram) -> String {
    let mut out = String::new();
    writeln!(out, "program kava_program;").expect("write");
    writeln!(out, "{{$mode objfpc}}{{$H+}}{{$Q-}}{{$R-}}").expect("write");
    writeln!(out, "uses kava_runtime;").expect("write");
    writeln!(out).expect("write");

    let globals: Vec<String> = (0..program.global_count()).map(|i| format!("g{i}")).collect();
    let slot_globals: Vec<(String, u32)> = program
        .slot_global_words
        .iter()
        .map(|(sg, &w)| (format!("sg{}", sg.index()), w))
        .collect();
    emit_var_decls(&mut out, &globals, &slot_globals);

    for (i, func) in program.funcs.iter().enumerate() {
        writeln!(out, "{} forward;", func_heading(i, func)).expect("write");
    }
    if !program.funcs.is_empty() {
        writeln!(out).expect("write");
    }

    let mut used_enum_to_str = vec![false; program.enum_tables.len()];
    for func in &program.funcs {
        collect_enum_to_strings(&func.body, &mut used_enum_to_str);
    }
    collect_enum_to_strings(&program.stmts, &mut used_enum_to_str);
    let mut static_string_count = program.strings.len();
    let mut enum_str_bases = vec![0usize; program.enum_tables.len()];
    for (idx, &used) in used_enum_to_str.iter().enumerate() {
        if used {
            enum_str_bases[idx] = static_string_count;
            static_string_count += program.enum_tables[idx].len();
        }
    }

    for (i, func) in program.funcs.iter().enumerate() {
        writeln!(out, "{}", func_heading(i, func)).expect("write");
        let mut locals = Vec::new();
        for l in 0..func.local_count() {
            let is_param = func
                .params
                .iter()
                .any(|p| matches!(p, LowerParam::Scalar(id) if id.index() == l));
            if !is_param {
                locals.push(format!("l{l}"));
            }
        }
        for t in 0..func.value_count() {
            locals.push(format!("t{t}"));
        }
        let slot_locals: Vec<(String, u32)> = func
            .slot_local_words
            .iter()
            .map(|(sl, &w)| (format!("sl{}", sl.index()), w))
            .collect();
        let slot_frame_bytes = func.slot_frame_words() * 8;
        emit_var_decls(&mut out, &locals, &slot_locals);
        writeln!(out, "begin").expect("write");
        if slot_frame_bytes > 0 {
            writeln!(
                out,
                "  Enter_slot_call({DEPTH_LIMIT}, {slot_frame_bytes}, {SLOT_STACK_BYTES}, {});",
                trap_args(Trap::CallTooDeep)
            )
            .expect("write");
            for (name, words) in &slot_locals {
                writeln!(out, "  Slot_zero({name}, 0, {words});").expect("write");
            }
        } else {
            writeln!(
                out,
                "  Enter_call({DEPTH_LIMIT}, {});",
                trap_args(Trap::CallTooDeep)
            )
            .expect("write");
        }
        emit_stmts(
            &mut out,
            "  ",
            &func.body,
            &program.enum_tables,
            &enum_str_bases,
            slot_frame_bytes,
        );
        if func.ret_tys.is_empty() && func.ret_slot_words.is_none() {
            emit_leave_call(&mut out, "  ", slot_frame_bytes);
        }
        writeln!(out, "end;").expect("write");
        writeln!(out).expect("write");
    }

    let main_temps: Vec<String> = (0..program.main_value_count()).map(|i| format!("t{i}")).collect();
    emit_var_decls(&mut out, &main_temps, &[]);
    writeln!(out, "begin").expect("write");
    writeln!(out, "  Size_array_table({}, {HEAP_BUDGET});", program.array_count).expect("write");
    slot::emit_slot_array_table_setup(&mut out, &program.slot_array_layouts);
    writeln!(out, "  Size_f64_limbs({LIMBS_OF_ANY_F64});").expect("write");
    if static_string_count > 0 {
        writeln!(out, "  Size_string_table({static_string_count});").expect("write");
        for (idx, s) in program.strings.iter().enumerate() {
            writeln!(out, "  Set_string_lit({idx}, {});", pascal_string(s)).expect("write");
        }
        for (enum_idx, &base) in enum_str_bases.iter().enumerate() {
            if used_enum_to_str[enum_idx] {
                for (tag, name) in program.enum_tables[enum_idx].iter().enumerate() {
                    writeln!(
                        out,
                        "  Set_string_lit({}, {});",
                        base + tag,
                        pascal_string(name)
                    )
                    .expect("write");
                }
            }
        }
    }
    emit_stmts(
        &mut out,
        "  ",
        &program.stmts,
        &program.enum_tables,
        &enum_str_bases,
        0,
    );
    writeln!(out, "end.").expect("write");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_pascal_program_header() {
        let program = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![],
            exports: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::I64)],
            stmts: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(11)),
                Stmt::Print {
                    fmt: ValueFmt::Scalar(ScalarType::Int(IntegerType::I64)),
                    value: ValueId::from_index(0),
                    newline: true,
                },
            ],
        };
        let pas = emit(&program);
        assert!(pas.starts_with("program kava_program;\n"));
        assert!(pas.contains("Print_signed_newline(t0);"));
        assert!(pas.ends_with("end.\n"));
    }

    #[test]
    fn escapes_pascal_strings_and_newlines() {
        assert_eq!(pascal_string("it's\n"), "'it''s'#10");
        assert_eq!(pascal_string(""), "''");
        let long = "a".repeat(260);
        let emitted = pascal_string(&long);
        assert!(emitted.contains(" + "), "long literal must split for FPC: {emitted}");
    }
}
