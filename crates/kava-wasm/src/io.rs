use kava_lower::{ArrayRef, ValueFmt, ValueId};
use kava_vocab::{expect_prefix, FailKind, Relation, ScalarType, FAILURE_STATUS};

use crate::arith::compare_opcode;
use crate::leb::{call, i32_const, i64_const, local_get, VOID};
use crate::routines::{
    fn_print, FN_DRAW_POLYGON, FN_FLUSH_STDOUT, FN_PRINT_STR, FN_PROC_EXIT, FN_STR_EQ,
    FN_WRITE_BYTES, FN_WRITE_U32, FN_WRITE_U8,
};
use crate::stmt::{push_header_addr, EmitCtx};

pub(crate) struct ExpectArgs {
    pub(crate) rel: Relation,
    pub(crate) fmt: ValueFmt,
    pub(crate) left: ValueId,
    pub(crate) right: ValueId,
    pub(crate) line: usize,
    pub(crate) column: usize,
}

pub(crate) fn emit_print_value(
    code: &mut Vec<u8>,
    fmt: ValueFmt,
    val_loc: u32,
    fd: u32,
    newline: bool,
    ctx: &mut EmitCtx<'_>,
) {
    match fmt {
        ValueFmt::Scalar(ty) => {
            local_get(code, val_loc);
            if ty.is_f64() {
                code.push(0xbd); // i64.reinterpret_f64
            }
            i32_const(code, fd);
            i32_const(code, u32::from(newline));
            call(code, fn_print(ty));
        }
        ValueFmt::Enum(idx) => {
            for (tag, name) in ctx.enum_tables[idx as usize].iter().enumerate() {
                let mut with_nl = name.as_bytes().to_vec();
                with_nl.push(b'\n');
                let (addr, full_len) = ctx.data.push(&with_nl);
                let len = if newline { full_len } else { full_len - 1 };
                local_get(code, val_loc);
                i64_const(code, tag as i64);
                code.push(0x51); // i64.eq
                code.push(0x04);
                code.push(VOID);
                i32_const(code, addr);
                i32_const(code, len);
                i32_const(code, fd);
                call(code, FN_WRITE_BYTES);
                code.push(0x0b);
            }
        }
        ValueFmt::String => {
            local_get(code, val_loc);
            i32_const(code, fd);
            i32_const(code, u32::from(newline));
            call(code, FN_PRINT_STR);
        }
    }
}

pub(crate) fn emit_expect(code: &mut Vec<u8>, args: ExpectArgs, ctx: &mut EmitCtx<'_>) {
    let li = ctx.val_loc(args.left);
    let ri = ctx.val_loc(args.right);
    match args.fmt {
        ValueFmt::String => {
            local_get(code, li);
            local_get(code, ri);
            call(code, FN_STR_EQ);
            if args.rel == Relation::NotEqual {
                code.push(0x45); // i32.eqz
            }
        }
        ValueFmt::Scalar(_) | ValueFmt::Enum(_) => {
            let ty = args.fmt.scalar_type();
            local_get(code, li);
            local_get(code, ri);
            code.push(compare_opcode(args.rel, ty));
        }
    }
    code.push(0x45);
    code.push(0x04);
    code.push(VOID);
    let prefix = expect_prefix(args.line, args.column);
    let (paddr, plen) = ctx.data.push(prefix.as_bytes());
    i32_const(code, paddr);
    i32_const(code, plen);
    i32_const(code, 2);
    call(code, FN_WRITE_BYTES);
    emit_print_value(code, args.fmt, li, 2, false, ctx);
    let mid = ctx.expect_mids[args.rel.index()];
    i32_const(code, mid.0);
    i32_const(code, mid.1);
    i32_const(code, 2);
    call(code, FN_WRITE_BYTES);
    emit_print_value(code, args.fmt, ri, 2, false, ctx);
    i32_const(code, ctx.newline.0);
    i32_const(code, ctx.newline.1);
    i32_const(code, 2);
    call(code, FN_WRITE_BYTES);
    i32_const(
        code,
        u32::try_from(FAILURE_STATUS).expect("status fits u32"),
    );
    call(code, FN_PROC_EXIT);
    code.push(0x00);
    code.push(0x0b);
}

pub(crate) fn emit_fail(
    code: &mut Vec<u8>,
    kind: FailKind,
    msg: ValueId,
    line: usize,
    column: usize,
    ctx: &mut EmitCtx<'_>,
) {
    let prefix = kind.prefix(line, column);
    let (paddr, plen) = ctx.data.push(prefix.as_bytes());
    i32_const(code, paddr);
    i32_const(code, plen);
    i32_const(code, 2);
    call(code, FN_WRITE_BYTES);
    local_get(code, ctx.val_loc(msg));
    i32_const(code, 2);
    i32_const(code, 1);
    call(code, FN_PRINT_STR);
    i32_const(
        code,
        u32::try_from(FAILURE_STATUS).expect("status fits u32"),
    );
    call(code, FN_PROC_EXIT);
    code.push(0x00);
}

pub(crate) fn emit_draw_line(code: &mut Vec<u8>, coords: [ValueId; 4], ctx: &EmitCtx<'_>) {
    let (laddr, llen) = ctx.line_prefix;
    let (saddr, slen) = ctx.space;
    i32_const(code, laddr);
    i32_const(code, llen);
    i32_const(code, 1);
    call(code, FN_WRITE_BYTES);
    for (i, v) in coords.iter().enumerate() {
        local_get(code, ctx.val_loc(*v));
        code.push(0xbd); // i64.reinterpret_f64
        i32_const(code, 1);
        i32_const(code, u32::from(i == 3));
        call(code, fn_print(ScalarType::F64));
        if i < 3 {
            i32_const(code, saddr);
            i32_const(code, slen);
            i32_const(code, 1);
            call(code, FN_WRITE_BYTES);
        }
    }
}

pub(crate) fn emit_draw_background(code: &mut Vec<u8>, color: ValueId, ctx: &EmitCtx<'_>) {
    let (baddr, blen) = ctx.background_prefix;
    i32_const(code, baddr);
    i32_const(code, blen);
    i32_const(code, 1);
    call(code, FN_WRITE_BYTES);
    local_get(code, ctx.val_loc(color));
    i32_const(code, 1);
    i32_const(code, 1);
    call(code, FN_PRINT_STR);
}

pub(crate) fn emit_draw_stroke(
    code: &mut Vec<u8>,
    color: ValueId,
    width: ValueId,
    ctx: &EmitCtx<'_>,
) {
    let (staddr, stlen) = ctx.stroke_prefix;
    let (saddr, slen) = ctx.space;
    i32_const(code, staddr);
    i32_const(code, stlen);
    i32_const(code, 1);
    call(code, FN_WRITE_BYTES);
    local_get(code, ctx.val_loc(width));
    code.push(0xbd); // i64.reinterpret_f64
    i32_const(code, 1);
    i32_const(code, 0);
    call(code, fn_print(ScalarType::F64));
    i32_const(code, saddr);
    i32_const(code, slen);
    i32_const(code, 1);
    call(code, FN_WRITE_BYTES);
    local_get(code, ctx.val_loc(color));
    i32_const(code, 1);
    i32_const(code, 1);
    call(code, FN_PRINT_STR);
}

pub(crate) fn emit_draw_fill(code: &mut Vec<u8>, color: ValueId, ctx: &EmitCtx<'_>) {
    let (faddr, flen) = ctx.fill_prefix;
    i32_const(code, faddr);
    i32_const(code, flen);
    i32_const(code, 1);
    call(code, FN_WRITE_BYTES);
    local_get(code, ctx.val_loc(color));
    i32_const(code, 1);
    i32_const(code, 1);
    call(code, FN_PRINT_STR);
}

pub(crate) fn emit_draw_circle(code: &mut Vec<u8>, coords: [ValueId; 3], ctx: &EmitCtx<'_>) {
    let (caddr, clen) = ctx.circle_prefix;
    let (saddr, slen) = ctx.space;
    i32_const(code, caddr);
    i32_const(code, clen);
    i32_const(code, 1);
    call(code, FN_WRITE_BYTES);
    for (i, v) in coords.iter().enumerate() {
        local_get(code, ctx.val_loc(*v));
        code.push(0xbd); // i64.reinterpret_f64
        i32_const(code, 1);
        i32_const(code, u32::from(i == 2));
        call(code, fn_print(ScalarType::F64));
        if i < 2 {
            i32_const(code, saddr);
            i32_const(code, slen);
            i32_const(code, 1);
            call(code, FN_WRITE_BYTES);
        }
    }
}

pub(crate) fn emit_draw_polygon(
    code: &mut Vec<u8>,
    xs: ArrayRef,
    ys: ArrayRef,
    ctx: &EmitCtx<'_>,
) {
    push_header_addr(code, xs, ctx);
    push_header_addr(code, ys, ctx);
    call(code, FN_DRAW_POLYGON);
}

pub(crate) fn emit_draw_frame(code: &mut Vec<u8>, ms: ValueId, ctx: &EmitCtx<'_>) {
    let (faddr, flen) = ctx.frame_prefix;
    i32_const(code, faddr);
    i32_const(code, flen);
    i32_const(code, 1);
    call(code, FN_WRITE_BYTES);
    local_get(code, ctx.val_loc(ms));
    code.push(0xbd); // i64.reinterpret_f64
    i32_const(code, 1);
    i32_const(code, 1);
    call(code, fn_print(ScalarType::F64));
}

pub(crate) fn emit_write_bin(
    code: &mut Vec<u8>,
    kind: kava_vocab::BinWriteKind,
    value: ValueId,
    ctx: &EmitCtx<'_>,
) {
    local_get(code, ctx.val_loc(value));
    match kind {
        kava_vocab::BinWriteKind::U8 => call(code, FN_WRITE_U8),
        kava_vocab::BinWriteKind::U32 => call(code, FN_WRITE_U32),
        kava_vocab::BinWriteKind::F32 => {
            code.push(0xb6); // f32.demote_f64
            code.push(0xbc); // i32.reinterpret_f32
            code.push(0xad); // i64.extend_i32_u
            call(code, FN_WRITE_U32);
        }
    }
}

pub(crate) fn emit_write_flush(code: &mut Vec<u8>) {
    call(code, FN_FLUSH_STDOUT);
}
