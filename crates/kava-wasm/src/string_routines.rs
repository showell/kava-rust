use kava_vocab::{Trap, HEAP_BUDGET, POLYGON_PREFIX, STRING_HEADER_BYTES};

use crate::leb::{
    call, encode_func_body, global_get, global_set, i32_const, i32_store8, i64_const, leb_u32,
    local_get, local_set, VAL_I32, VAL_I64, VOID,
};
use crate::routines::{
    emit_trap_call, i32_load, DIGIT_BUF_END, FN_ALLOC_BYTES, FN_ALLOC_STRING, FN_PRINT_F64,
    FN_WRITE_BYTES, GLOBAL_HEAP_USED, LIT_NL, LIT_POLYGON, LIT_SPACE,
};

/// Byte-wise equality of two length-prefixed strings `[len: u64][bytes...]`.
/// Returns `1` if equal, `0` otherwise.
pub(crate) fn build_str_eq() -> Vec<u8> {
    const A: u32 = 0;
    const B: u32 = 1;
    const PA: u32 = 2;
    const PB: u32 = 3;
    const LEN: u32 = 4;
    const IDX: u32 = 5;

    let mut code = Vec::new();
    // Fast path: identical pointers.
    local_get(&mut code, A);
    local_get(&mut code, B);
    code.push(0x51); // i64.eq
    code.push(0x04);
    code.push(VOID);
    i32_const(&mut code, 1);
    code.push(0x0f); // return
    code.push(0x0b);

    local_get(&mut code, A);
    code.push(0xa7);
    local_set(&mut code, PA);
    local_get(&mut code, B);
    code.push(0xa7);
    local_set(&mut code, PB);

    // Compare lengths.
    local_get(&mut code, PA);
    code.push(0x29);
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);
    code.push(0xa7);
    local_set(&mut code, LEN);

    local_get(&mut code, LEN);
    local_get(&mut code, PB);
    code.push(0x29);
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);
    code.push(0xa7);
    code.push(0x47); // i32.ne
    code.push(0x04);
    code.push(VOID);
    i32_const(&mut code, 0);
    code.push(0x0f);
    code.push(0x0b);

    // Compare bytes [0..len).
    i32_const(&mut code, 0);
    local_set(&mut code, IDX);
    code.push(0x02); // block
    code.push(VOID);
    code.push(0x03); // loop
    code.push(VOID);
    local_get(&mut code, IDX);
    local_get(&mut code, LEN);
    code.push(0x4f); // i32.ge_u
    code.push(0x0d); // br_if 1
    leb_u32(&mut code, 1);

    local_get(&mut code, PA);
    local_get(&mut code, IDX);
    code.push(0x6a);
    code.push(0x2d); // i32.load8_u align=0 offset=8
    leb_u32(&mut code, 0);
    leb_u32(&mut code, 8);
    local_get(&mut code, PB);
    local_get(&mut code, IDX);
    code.push(0x6a);
    code.push(0x2d); // i32.load8_u align=0 offset=8
    leb_u32(&mut code, 0);
    leb_u32(&mut code, 8);
    code.push(0x47); // i32.ne
    code.push(0x04);
    code.push(VOID);
    i32_const(&mut code, 0);
    code.push(0x0f);
    code.push(0x0b);

    local_get(&mut code, IDX);
    i32_const(&mut code, 1);
    code.push(0x6a);
    local_set(&mut code, IDX);
    code.push(0x0c); // br 0
    leb_u32(&mut code, 0);
    code.push(0x0b); // end loop
    code.push(0x0b); // end block

    i32_const(&mut code, 1);
    encode_func_body(&[(4, VAL_I32)], &code)
}

fn emit_charge_heap_i32(code: &mut Vec<u8>, cost_local: u32) {
    let budget = u32::try_from(HEAP_BUDGET).expect("heap budget fits u32");
    local_get(code, cost_local);
    i32_const(code, budget);
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(code, Trap::OutOfMemory);
    code.push(0x0b);

    global_get(code, GLOBAL_HEAP_USED);
    i32_const(code, budget);
    local_get(code, cost_local);
    code.push(0x6b); // sub
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(code, Trap::OutOfMemory);
    code.push(0x0b);

    global_get(code, GLOBAL_HEAP_USED);
    local_get(code, cost_local);
    code.push(0x6a); // add
    global_set(code, GLOBAL_HEAP_USED);
}

fn emit_copy_bytes(
    code: &mut Vec<u8>,
    dst_local: u32,
    src_local: u32,
    len_local: u32,
    idx_local: u32,
) {
    i32_const(code, 0);
    local_set(code, idx_local);
    code.push(0x02);
    code.push(VOID);
    code.push(0x03);
    code.push(VOID);
    local_get(code, idx_local);
    local_get(code, len_local);
    code.push(0x4f); // i32.ge_u
    code.push(0x0d);
    leb_u32(code, 1);

    local_get(code, dst_local);
    local_get(code, idx_local);
    code.push(0x6a);
    local_get(code, src_local);
    local_get(code, idx_local);
    code.push(0x6a);
    code.push(0x2d); // i32.load8_u
    leb_u32(code, 0);
    leb_u32(code, 0);
    i32_store8(code, 0);

    local_get(code, idx_local);
    i32_const(code, 1);
    code.push(0x6a);
    local_set(code, idx_local);
    code.push(0x0c);
    leb_u32(code, 0);
    code.push(0x0b);
    code.push(0x0b);
}

/// Allocates a heap string `[len: u64][bytes...]` copied from `(src: i32, len: i32)`,
/// charging `STRING_HEADER_BYTES + len` against `HEAP_BUDGET`. Returns `i64` ptr.
pub(crate) fn build_alloc_string() -> Vec<u8> {
    const SRC: u32 = 0;
    const LEN: u32 = 1;
    const COST: u32 = 2;
    const DST: u32 = 3;
    const DST_BODY: u32 = 4;
    const IDX: u32 = 5;
    let hdr = u32::try_from(STRING_HEADER_BYTES).expect("hdr fits u32");

    let mut code = Vec::new();
    local_get(&mut code, LEN);
    i32_const(&mut code, hdr);
    code.push(0x6a); // add
    local_set(&mut code, COST);
    local_get(&mut code, COST);
    local_get(&mut code, LEN);
    code.push(0x49); // i32.lt_u (wrap check)
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::OutOfMemory);
    code.push(0x0b);

    emit_charge_heap_i32(&mut code, COST);

    local_get(&mut code, COST);
    call(&mut code, FN_ALLOC_BYTES);
    local_set(&mut code, DST);

    local_get(&mut code, DST);
    local_get(&mut code, LEN);
    code.push(0xad); // i64.extend_i32_u
    code.push(0x37); // i64.store align=3 offset=0
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);

    local_get(&mut code, DST);
    i32_const(&mut code, hdr);
    code.push(0x6a);
    local_set(&mut code, DST_BODY);

    emit_copy_bytes(&mut code, DST_BODY, SRC, LEN, IDX);

    local_get(&mut code, DST);
    code.push(0xad); // i64.extend_i32_u
    encode_func_body(&[(4, VAL_I32)], &code)
}

/// Concatenates two length-prefixed strings `(a: i64, b: i64) -> i64`.
/// Returns the non-empty operand with zero allocation if either side is empty.
pub(crate) fn build_str_concat() -> Vec<u8> {
    const A: u32 = 0;
    const B: u32 = 1;
    const PA: u32 = 2;
    const PB: u32 = 3;
    const LA: u32 = 4;
    const LB: u32 = 5;
    const TOTAL: u32 = 6;
    const COST: u32 = 7;
    const DST: u32 = 8;
    const SRC_TMP: u32 = 9;
    const DST_TMP: u32 = 10;
    const IDX: u32 = 11;
    let hdr = u32::try_from(STRING_HEADER_BYTES).expect("hdr fits u32");

    let mut code = Vec::new();
    local_get(&mut code, A);
    code.push(0xa7);
    local_set(&mut code, PA);
    local_get(&mut code, B);
    code.push(0xa7);
    local_set(&mut code, PB);

    local_get(&mut code, PA);
    code.push(0x29);
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);
    code.push(0xa7);
    local_set(&mut code, LA);
    local_get(&mut code, LA);
    code.push(0x45); // i32.eqz
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, B);
    code.push(0x0f);
    code.push(0x0b);

    local_get(&mut code, PB);
    code.push(0x29);
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);
    code.push(0xa7);
    local_set(&mut code, LB);
    local_get(&mut code, LB);
    code.push(0x45); // i32.eqz
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, A);
    code.push(0x0f);
    code.push(0x0b);

    local_get(&mut code, LA);
    local_get(&mut code, LB);
    code.push(0x6a);
    local_set(&mut code, TOTAL);
    local_get(&mut code, TOTAL);
    local_get(&mut code, LA);
    code.push(0x49); // wrap
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::OutOfMemory);
    code.push(0x0b);

    local_get(&mut code, TOTAL);
    i32_const(&mut code, hdr);
    code.push(0x6a);
    local_set(&mut code, COST);
    local_get(&mut code, COST);
    local_get(&mut code, TOTAL);
    code.push(0x49); // wrap
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::OutOfMemory);
    code.push(0x0b);

    emit_charge_heap_i32(&mut code, COST);

    local_get(&mut code, COST);
    call(&mut code, FN_ALLOC_BYTES);
    local_set(&mut code, DST);

    local_get(&mut code, DST);
    local_get(&mut code, TOTAL);
    code.push(0xad); // i64.extend_i32_u
    code.push(0x37); // i64.store align=3 offset=0
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);

    // Copy A bytes
    local_get(&mut code, PA);
    i32_const(&mut code, hdr);
    code.push(0x6a);
    local_set(&mut code, SRC_TMP);
    local_get(&mut code, DST);
    i32_const(&mut code, hdr);
    code.push(0x6a);
    local_set(&mut code, DST_TMP);
    emit_copy_bytes(&mut code, DST_TMP, SRC_TMP, LA, IDX);

    // Copy B bytes
    local_get(&mut code, PB);
    i32_const(&mut code, hdr);
    code.push(0x6a);
    local_set(&mut code, SRC_TMP);
    local_get(&mut code, DST);
    i32_const(&mut code, hdr);
    code.push(0x6a);
    local_get(&mut code, LA);
    code.push(0x6a);
    local_set(&mut code, DST_TMP);
    emit_copy_bytes(&mut code, DST_TMP, SRC_TMP, LB, IDX);

    local_get(&mut code, DST);
    code.push(0xad); // i64.extend_i32_u
    encode_func_body(&[(10, VAL_I32)], &code)
}

/// Formats an integer (`param 0: i64`, `param 1: signed i32`) into a new heap string.
pub(crate) fn build_int_to_str() -> Vec<u8> {
    const VAL: u32 = 0;
    const SIGNED: u32 = 1;
    const POS: u32 = 2;
    const NEG: u32 = 3;
    const MAG: u32 = 4;

    let mut code = Vec::new();
    i32_const(&mut code, DIGIT_BUF_END);
    local_set(&mut code, POS);

    i32_const(&mut code, 0);
    local_set(&mut code, NEG);
    local_get(&mut code, VAL);
    local_set(&mut code, MAG);

    local_get(&mut code, SIGNED);
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, VAL);
    i64_const(&mut code, 0);
    code.push(0x53); // i64.lt_s
    code.push(0x04);
    code.push(VOID);
    i32_const(&mut code, 1);
    local_set(&mut code, NEG);
    i64_const(&mut code, 0);
    local_get(&mut code, VAL);
    code.push(0x7d); // i64.sub
    local_set(&mut code, MAG);
    code.push(0x0b);
    code.push(0x0b);

    code.push(0x03); // loop
    code.push(VOID);
    local_get(&mut code, POS);
    i32_const(&mut code, 1);
    code.push(0x6b);
    local_set(&mut code, POS);
    local_get(&mut code, POS);
    local_get(&mut code, MAG);
    i64_const(&mut code, 10);
    code.push(0x82); // i64.rem_u
    code.push(0xa7);
    i32_const(&mut code, u32::from(b'0'));
    code.push(0x6a);
    i32_store8(&mut code, 0);
    local_get(&mut code, MAG);
    i64_const(&mut code, 10);
    code.push(0x80); // i64.div_u
    local_set(&mut code, MAG);
    local_get(&mut code, MAG);
    i64_const(&mut code, 0);
    code.push(0x52); // i64.ne
    code.push(0x0d);
    leb_u32(&mut code, 0);
    code.push(0x0b);

    local_get(&mut code, NEG);
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, POS);
    i32_const(&mut code, 1);
    code.push(0x6b);
    local_set(&mut code, POS);
    local_get(&mut code, POS);
    i32_const(&mut code, u32::from(b'-'));
    i32_store8(&mut code, 0);
    code.push(0x0b);

    local_get(&mut code, POS);
    i32_const(&mut code, DIGIT_BUF_END);
    local_get(&mut code, POS);
    code.push(0x6b);
    call(&mut code, FN_ALLOC_STRING);

    encode_func_body(&[(2, VAL_I32), (1, VAL_I64)], &code)
}

/// Emits `polygon <x0> <y0> <x1> <y1> ...\n` from two `f64[]` headers
/// (`param 0: xs_hdr i32`, `param 1: ys_hdr i32`). Traps `IndexOutOfBounds`
/// when `xs.length != ys.length`; silent no-op when `len < 3`.
pub(crate) fn build_draw_polygon() -> Vec<u8> {
    const XS_HDR: u32 = 0;
    const YS_HDR: u32 = 1;
    const LEN: u32 = 2;
    const XS_PTR: u32 = 3;
    const YS_PTR: u32 = 4;
    const IDX: u32 = 5;

    let mut code = Vec::new();
    local_get(&mut code, XS_HDR);
    i32_load(&mut code, 4);
    local_set(&mut code, LEN);

    local_get(&mut code, LEN);
    local_get(&mut code, YS_HDR);
    i32_load(&mut code, 4);
    code.push(0x47); // i32.ne
    code.push(0x04); // if
    code.push(VOID);
    emit_trap_call(&mut code, Trap::IndexOutOfBounds);
    code.push(0x0b); // end

    local_get(&mut code, LEN);
    i32_const(&mut code, 3);
    code.push(0x49); // i32.lt_u
    code.push(0x04); // if
    code.push(VOID);
    code.push(0x0f); // return
    code.push(0x0b); // end

    i32_const(&mut code, LIT_POLYGON);
    i32_const(
        &mut code,
        u32::try_from(POLYGON_PREFIX.len()).expect("polygon prefix fits u32"),
    );
    i32_const(&mut code, 1);
    call(&mut code, FN_WRITE_BYTES);

    local_get(&mut code, XS_HDR);
    i32_load(&mut code, 0);
    local_set(&mut code, XS_PTR);
    local_get(&mut code, YS_HDR);
    i32_load(&mut code, 0);
    local_set(&mut code, YS_PTR);
    i32_const(&mut code, 0);
    local_set(&mut code, IDX);

    code.push(0x03); // loop
    code.push(VOID);

    i32_const(&mut code, LIT_SPACE);
    i32_const(&mut code, 1);
    i32_const(&mut code, 1);
    call(&mut code, FN_WRITE_BYTES);

    local_get(&mut code, XS_PTR);
    local_get(&mut code, IDX);
    i32_const(&mut code, 3);
    code.push(0x74); // i32.shl
    code.push(0x6a); // i32.add
    code.push(0x29); // i64.load
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);
    i32_const(&mut code, 1);
    i32_const(&mut code, 0);
    call(&mut code, FN_PRINT_F64);

    i32_const(&mut code, LIT_SPACE);
    i32_const(&mut code, 1);
    i32_const(&mut code, 1);
    call(&mut code, FN_WRITE_BYTES);

    local_get(&mut code, YS_PTR);
    local_get(&mut code, IDX);
    i32_const(&mut code, 3);
    code.push(0x74); // i32.shl
    code.push(0x6a); // i32.add
    code.push(0x29); // i64.load
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);
    i32_const(&mut code, 1);
    i32_const(&mut code, 0);
    call(&mut code, FN_PRINT_F64);

    local_get(&mut code, IDX);
    i32_const(&mut code, 1);
    code.push(0x6a); // i32.add
    local_set(&mut code, IDX);
    local_get(&mut code, IDX);
    local_get(&mut code, LEN);
    code.push(0x49); // i32.lt_u
    code.push(0x0d); // br_if 0
    leb_u32(&mut code, 0);
    code.push(0x0b); // end loop

    i32_const(&mut code, LIT_NL);
    i32_const(&mut code, 1);
    i32_const(&mut code, 1);
    call(&mut code, FN_WRITE_BYTES);

    encode_func_body(&[(4, VAL_I32)], &code)
}
