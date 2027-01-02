use kava_vocab::{Trap, HEAP_BUDGET};

use crate::leb::{
    call, encode_func_body, global_get, global_set, i32_const, i32_store, i64_const, local_get,
    local_set, VAL_I32, VOID,
};
use crate::routines::{emit_trap_call, i32_load, FN_ALLOC_BYTES, GLOBAL_HEAP_USED};

/// Appends one `Slot(N)` element from `src_ptr` onto a `SlotArray` header `[ptr, len, cap]`.
/// Signature: `(hdr: i32, elem_words: i32, elem_byte_size: i32, src_ptr: i32) -> ()`.
pub(crate) fn build_slot_array_push() -> Vec<u8> {
    const HDR: u32 = 0;
    const EWORDS: u32 = 1;
    const EBYTES: u32 = 2;
    const SRC: u32 = 3;
    const LEN: u32 = 4;
    const CAP: u32 = 5;
    const PTR: u32 = 6;
    const STRIDE: u32 = 7;
    const NEW_CAP: u32 = 8;
    const NEW_PTR: u32 = 9;

    let mut code = Vec::new();
    // Enforce exact shared logical heap budget (`elem_byte_size`) in unsigned i64
    // so `elem_byte_size > HEAP_BUDGET` cannot underflow `HEAP_BUDGET - elem_byte_size`.
    global_get(&mut code, GLOBAL_HEAP_USED);
    code.push(0xad); // i64.extend_i32_u
    local_get(&mut code, EBYTES);
    code.push(0xad); // i64.extend_i32_u
    code.push(0x7c); // i64.add
    i64_const(
        &mut code,
        i64::try_from(HEAP_BUDGET).expect("heap budget fits i64"),
    );
    code.push(0x56); // i64.gt_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::OutOfMemory);
    code.push(0x0b);
    global_get(&mut code, GLOBAL_HEAP_USED);
    local_get(&mut code, EBYTES);
    code.push(0x6a); // i32.add
    global_set(&mut code, GLOBAL_HEAP_USED);

    // Guard `elem_words * 8` against u32 overflow before shifting.
    local_get(&mut code, EWORDS);
    i32_const(&mut code, u32::MAX >> 3);
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::OutOfMemory);
    code.push(0x0b);
    local_get(&mut code, EWORDS);
    i32_const(&mut code, 3);
    code.push(0x74); // i32.shl (* 8)
    local_set(&mut code, STRIDE);

    local_get(&mut code, HDR);
    i32_load(&mut code, 0);
    local_set(&mut code, PTR);
    local_get(&mut code, HDR);
    i32_load(&mut code, 4);
    local_set(&mut code, LEN);
    local_get(&mut code, HDR);
    i32_load(&mut code, 8);
    local_set(&mut code, CAP);

    local_get(&mut code, LEN);
    local_get(&mut code, CAP);
    code.push(0x46); // i32.eq
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, CAP);
    code.push(0x45); // i32.eqz
    code.push(0x04);
    code.push(VAL_I32);
    i32_const(&mut code, 4);
    code.push(0x05);
    local_get(&mut code, CAP);
    i32_const(&mut code, 2);
    code.push(0x6c); // i32.mul
    code.push(0x0b);
    local_set(&mut code, NEW_CAP);

    // Guard `new_cap * stride` against 32-bit overflow before calling `FN_ALLOC_BYTES`.
    local_get(&mut code, NEW_CAP);
    code.push(0xad); // i64.extend_i32_u
    local_get(&mut code, STRIDE);
    code.push(0xad); // i64.extend_i32_u
    code.push(0x7e); // i64.mul
    i64_const(&mut code, i64::from(u32::MAX));
    code.push(0x56); // i64.gt_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::OutOfMemory);
    code.push(0x0b);

    local_get(&mut code, NEW_CAP);
    local_get(&mut code, STRIDE);
    code.push(0x6c); // i32.mul
    call(&mut code, FN_ALLOC_BYTES);
    local_set(&mut code, NEW_PTR);

    local_get(&mut code, LEN);
    code.push(0x04); // if len != 0: copy existing elements
    code.push(VOID);
    local_get(&mut code, NEW_PTR);
    local_get(&mut code, PTR);
    local_get(&mut code, LEN);
    local_get(&mut code, STRIDE);
    code.push(0x6c); // i32.mul
    code.extend_from_slice(&[0xfc, 0x0a, 0x00, 0x00]); // memory.copy
    code.push(0x0b);

    local_get(&mut code, HDR);
    local_get(&mut code, NEW_PTR);
    i32_store(&mut code, 0);
    local_get(&mut code, HDR);
    local_get(&mut code, NEW_CAP);
    i32_store(&mut code, 8);
    local_get(&mut code, NEW_PTR);
    local_set(&mut code, PTR);
    code.push(0x0b);

    // Copy element from `src_ptr` into `ptr + len * stride`.
    local_get(&mut code, PTR);
    local_get(&mut code, LEN);
    local_get(&mut code, STRIDE);
    code.push(0x6c);
    code.push(0x6a);
    local_get(&mut code, SRC);
    local_get(&mut code, STRIDE);
    code.extend_from_slice(&[0xfc, 0x0a, 0x00, 0x00]); // memory.copy

    local_get(&mut code, HDR);
    local_get(&mut code, LEN);
    i32_const(&mut code, 1);
    code.push(0x6a);
    i32_store(&mut code, 4);
    encode_func_body(&[(6, VAL_I32)], &code)
}

/// Bounds-checks `idx` (when `check_bounds != 0`) and returns `&arr[idx]` byte address.
/// Signature: `(hdr: i32, elem_words: i32, idx: i64, check_bounds: i32) -> i32`.
pub(crate) fn build_slot_array_addr() -> Vec<u8> {
    const HDR: u32 = 0;
    const EWORDS: u32 = 1;
    const IDX: u32 = 2;
    const CHECK: u32 = 3;

    let mut code = Vec::new();
    local_get(&mut code, CHECK);
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, IDX);
    local_get(&mut code, HDR);
    i32_load(&mut code, 4);
    code.push(0xad); // i64.extend_i32_u
    code.push(0x5a); // i64.ge_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::IndexOutOfBounds);
    code.push(0x0b);
    code.push(0x0b);

    local_get(&mut code, HDR);
    i32_load(&mut code, 0);
    local_get(&mut code, IDX);
    code.push(0xa7); // i32.wrap_i64
    local_get(&mut code, EWORDS);
    i32_const(&mut code, 3);
    code.push(0x74); // i32.shl (* 8)
    code.push(0x6c); // i32.mul
    code.push(0x6a); // i32.add
    encode_func_body(&[], &code)
}
