use kava_vocab::{ScalarType, Trap, HEAP_BUDGET, LIMBS_OF_ANY_F64, POLYGON_PREFIX};

use crate::leb::{
    call, encode_func_body, global_get, global_set, i32_const, i32_store, i32_store8, i64_const,
    leb_u32, local_get, local_set, VAL_I32, VAL_I64, VOID,
};

// Static linear-memory layout (below ARRAY_HEADERS_BASE = 65536):
//   0..704:       trap messages (Trap::ALL.len() * TRAP_STRIDE; room up to 1024)
//   1024..1032:   WASI iovec { ptr, len }
//   1032..1036:   WASI nwritten
//   1056..1088:   integer digit scratch (32 B; max 21 B for i64 + '\n')
//   32768..33568: f64 printer limbs (LIMBS_OF_ANY_F64 * 4 B)
//   33792..34592: f64 printer decimal digits (4 * LIMBS_OF_ANY_F64 B, 1 B/digit)
//   35840..35936: f64 printer kept[0..17] (+0..+32) + formatted output (+32..+96)
//   36096..36187: f64 & canvas static literals (inf, -inf, nan, 0, -0, \n, space, polygon)
//   40960..49152: buffered stdout staging buffer (8 KiB)
//   65536..:      array headers (12 B each), DataPool (expect/line strings), 8-B aligned heap
pub(crate) const TRAP_STRIDE: u32 = 64;
pub(crate) const IOVEC_ADDR: u32 = 1024;
pub(crate) const NWRITTEN_ADDR: u32 = 1032;
const DIGIT_BUF_START: u32 = 1056;
pub(crate) const DIGIT_BUF_END: u32 = 1088;
pub(crate) const F64_LIMBS_ADDR: u32 = 32768;
pub(crate) const F64_DIGITS_ADDR: u32 = 33792;
pub(crate) const F64_OUT_ADDR: u32 = 35840;
pub(crate) const LIT_INF: u32 = 36096; // "inf" (3)
pub(crate) const LIT_NEG_INF: u32 = 36100; // "-inf" (4)
pub(crate) const LIT_NAN: u32 = 36108; // "nan" (3)
pub(crate) const LIT_ZERO: u32 = 36116; // "0.0000000000000000e+00" (22)
pub(crate) const LIT_NEG_ZERO: u32 = 36144; // "-0.0000000000000000e+00" (23)
pub(crate) const LIT_NL: u32 = 36172; // "\n" (1)
pub(crate) const LIT_SPACE: u32 = 36176; // " " (1)
pub(crate) const LIT_POLYGON: u32 = 36180; // "polygon" (7)
const STDOUT_BUF_ADDR: u32 = 40960;
const STDOUT_BUF_CAP: u32 = 8192;
pub(crate) const ARRAY_HEADERS_BASE: u32 = 65536;
pub(crate) const ARRAY_HEADER_BYTES: u32 = 12; // [ptr: i32, len: i32, cap: i32]

pub(crate) const F64_STATIC_LITERALS: [(u32, &[u8]); 8] = [
    (LIT_INF, b"inf"),
    (LIT_NEG_INF, b"-inf"),
    (LIT_NAN, b"nan"),
    (LIT_ZERO, b"0.0000000000000000e+00"),
    (LIT_NEG_ZERO, b"-0.0000000000000000e+00"),
    (LIT_NL, b"\n"),
    (LIT_SPACE, b" "),
    (LIT_POLYGON, POLYGON_PREFIX.as_bytes()),
];

const _: () = {
    assert!((Trap::ALL.len() as u32) * TRAP_STRIDE <= IOVEC_ADDR);
    assert!(IOVEC_ADDR + 8 <= NWRITTEN_ADDR);
    assert!(NWRITTEN_ADDR + 4 <= DIGIT_BUF_START);
    assert!(DIGIT_BUF_START + 21 <= DIGIT_BUF_END);
    assert!(DIGIT_BUF_END <= F64_LIMBS_ADDR);
    let limbs_bytes = (LIMBS_OF_ANY_F64 as u32) * 4;
    let digits_bytes = (LIMBS_OF_ANY_F64 as u32) * 4 * 2;
    assert!(F64_LIMBS_ADDR + limbs_bytes <= F64_DIGITS_ADDR);
    assert!(F64_DIGITS_ADDR + digits_bytes <= F64_OUT_ADDR);
    assert!(F64_OUT_ADDR + 96 <= LIT_INF);
    let mut i = 0;
    while i + 1 < F64_STATIC_LITERALS.len() {
        let (addr, bytes) = F64_STATIC_LITERALS[i];
        let (next_addr, _) = F64_STATIC_LITERALS[i + 1];
        assert!(addr + (bytes.len() as u32) <= next_addr);
        i += 1;
    }
    let (last_addr, last_bytes) = F64_STATIC_LITERALS[F64_STATIC_LITERALS.len() - 1];
    assert!(last_addr + (last_bytes.len() as u32) <= STDOUT_BUF_ADDR);
    assert!(STDOUT_BUF_ADDR + STDOUT_BUF_CAP <= ARRAY_HEADERS_BASE);
};

// Global indices:
//   0: depth (i32)
//   1: heap bump pointer (i32)
//   2: logical heap bytes used (i32)
//   3: buffered stdout write cursor (i32)
//   4..: user globals (i64 or f64 by ScalarType)
pub(crate) const GLOBAL_DEPTH: u32 = 0;
pub(crate) const GLOBAL_HEAP: u32 = 1;
pub(crate) const GLOBAL_HEAP_USED: u32 = 2;
pub(crate) const GLOBAL_STDOUT_POS: u32 = 3;
pub(crate) const GLOBAL_USER_BASE: u32 = 4;

// Function indices:
//   0: import fd_write
//   1: import proc_exit
//   2..2+Trap::ALL.len(): trap_fn(Trap::ALL)
//   FN_WRITE_BYTES + 0..18: write_bytes, print_signed, print_unsigned, alloc_bytes,
//     array_push, format_f64, print_f64, print_str, str_eq, alloc_string,
//     str_concat, int_to_str, f64_to_str, array_pop, array_clear, draw_polygon,
//     flush_stdout, write_u8, write_u32
//   FN_USER_BASE..: user functions
pub(crate) const FN_FD_WRITE: u32 = 0;
pub(crate) const FN_PROC_EXIT: u32 = 1;
pub(crate) const FN_TRAP_BASE: u32 = 2;
pub(crate) const FN_WRITE_BYTES: u32 = FN_TRAP_BASE + Trap::ALL.len() as u32;
pub(crate) const FN_PRINT_SIGNED: u32 = FN_WRITE_BYTES + 1;
pub(crate) const FN_PRINT_UNSIGNED: u32 = FN_WRITE_BYTES + 2;
pub(crate) const FN_ALLOC_BYTES: u32 = FN_WRITE_BYTES + 3;
pub(crate) const FN_ARRAY_PUSH: u32 = FN_WRITE_BYTES + 4;
pub(crate) const FN_FORMAT_F64: u32 = FN_WRITE_BYTES + 5;
pub(crate) const FN_PRINT_F64: u32 = FN_WRITE_BYTES + 6;
pub(crate) const FN_PRINT_STR: u32 = FN_WRITE_BYTES + 7;
pub(crate) const FN_STR_EQ: u32 = FN_WRITE_BYTES + 8;
pub(crate) const FN_ALLOC_STRING: u32 = FN_WRITE_BYTES + 9;
pub(crate) const FN_STR_CONCAT: u32 = FN_WRITE_BYTES + 10;
pub(crate) const FN_INT_TO_STR: u32 = FN_WRITE_BYTES + 11;
pub(crate) const FN_F64_TO_STR: u32 = FN_WRITE_BYTES + 12;
pub(crate) const FN_ARRAY_POP: u32 = FN_WRITE_BYTES + 13;
pub(crate) const FN_ARRAY_CLEAR: u32 = FN_WRITE_BYTES + 14;
pub(crate) const FN_DRAW_POLYGON: u32 = FN_WRITE_BYTES + 15;
pub(crate) const FN_FLUSH_STDOUT: u32 = FN_WRITE_BYTES + 16;
pub(crate) const FN_WRITE_U8: u32 = FN_WRITE_BYTES + 17;
pub(crate) const FN_WRITE_U32: u32 = FN_WRITE_BYTES + 18;
pub(crate) const FN_USER_BASE: u32 = FN_WRITE_BYTES + 19;

pub(crate) fn fn_trap(trap: Trap) -> u32 {
    FN_TRAP_BASE + u32::try_from(trap.index()).expect("trap index fits u32")
}

/// Calls a non-returning trap routine and marks the continuation `unreachable`
/// so Wasm JITs (Cranelift / TurboFan) treat the trap arm as cold and avoid
/// spilling hot-loop registers around it.
pub(crate) fn emit_trap_call(code: &mut Vec<u8>, trap: Trap) {
    call(code, fn_trap(trap));
    code.push(0x00); // unreachable
}

pub(crate) fn fn_print(ty: ScalarType) -> u32 {
    match ty {
        ScalarType::F64 => FN_PRINT_F64,
        ScalarType::Int(it) if it.is_signed() => FN_PRINT_SIGNED,
        ScalarType::Int(_) => FN_PRINT_UNSIGNED,
    }
}

pub(crate) fn trap_msg_addr(trap: Trap) -> u32 {
    u32::try_from(trap.index()).expect("trap index fits u32") * TRAP_STRIDE
}

pub(crate) fn i32_load(code: &mut Vec<u8>, offset: u32) {
    code.push(0x28);
    leb_u32(code, 2);
    leb_u32(code, offset);
}

pub(crate) fn emit_elem_load(code: &mut Vec<u8>, ty: ScalarType) {
    let (op, align) = match ty {
        ScalarType::Int(kava_vocab::IntegerType::U8) => (0x31, 0), // i64.load8_u
        ScalarType::Int(kava_vocab::IntegerType::U32) => (0x35, 2), // i64.load32_u
        ScalarType::Int(kava_vocab::IntegerType::I32) => (0x34, 2), // i64.load32_s
        ScalarType::Int(kava_vocab::IntegerType::U64 | kava_vocab::IntegerType::I64) => (0x29, 3), // i64.load
        ScalarType::F64 => (0x2b, 3), // f64.load
    };
    code.push(op);
    leb_u32(code, align);
    leb_u32(code, 0);
}

pub(crate) fn emit_elem_store(code: &mut Vec<u8>, ty: ScalarType) {
    let (op, align) = match ty {
        ScalarType::Int(kava_vocab::IntegerType::U8) => (0x3c, 0), // i64.store8
        ScalarType::Int(kava_vocab::IntegerType::U32 | kava_vocab::IntegerType::I32) => (0x3e, 2), // i64.store32
        ScalarType::Int(kava_vocab::IntegerType::U64 | kava_vocab::IntegerType::I64) => (0x37, 3), // i64.store
        ScalarType::F64 => (0x39, 3), // f64.store
    };
    code.push(op);
    leb_u32(code, align);
    leb_u32(code, 0);
}

pub(crate) fn build_flush_stdout() -> Vec<u8> {
    let mut code = Vec::new();
    global_get(&mut code, GLOBAL_STDOUT_POS);
    code.push(0x04); // if pos != 0
    code.push(VOID);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, STDOUT_BUF_ADDR);
    i32_store(&mut code, 0);
    i32_const(&mut code, IOVEC_ADDR);
    global_get(&mut code, GLOBAL_STDOUT_POS);
    i32_store(&mut code, 4);
    i32_const(&mut code, 1);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, 1);
    i32_const(&mut code, NWRITTEN_ADDR);
    call(&mut code, FN_FD_WRITE);
    code.push(0x1a); // drop
    i32_const(&mut code, 0);
    global_set(&mut code, GLOBAL_STDOUT_POS);
    code.push(0x0b);
    encode_func_body(&[], &code)
}

pub(crate) fn build_write_bytes() -> Vec<u8> {
    // params: 0 ptr (i32), 1 len (i32), 2 fd (i32)
    // locals: 3 pos (i32), 4 i (i32)
    const PTR: u32 = 0;
    const LEN: u32 = 1;
    const FD: u32 = 2;
    const POS: u32 = 3;
    const I: u32 = 4;

    let mut code = Vec::new();
    // if len == 0 { return; }
    local_get(&mut code, LEN);
    code.push(0x45); // i32.eqz
    code.push(0x04);
    code.push(VOID);
    code.push(0x0f); // return
    code.push(0x0b);

    // if fd != 1 { flush_stdout(); direct fd_write(fd, ptr, len); return; }
    local_get(&mut code, FD);
    i32_const(&mut code, 1);
    code.push(0x47); // i32.ne
    code.push(0x04);
    code.push(VOID);
    call(&mut code, FN_FLUSH_STDOUT);
    i32_const(&mut code, IOVEC_ADDR);
    local_get(&mut code, PTR);
    i32_store(&mut code, 0);
    i32_const(&mut code, IOVEC_ADDR);
    local_get(&mut code, LEN);
    i32_store(&mut code, 4);
    local_get(&mut code, FD);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, 1);
    i32_const(&mut code, NWRITTEN_ADDR);
    call(&mut code, FN_FD_WRITE);
    code.push(0x1a);
    code.push(0x0f); // return
    code.push(0x0b);

    // fd == 1: buffer into STDOUT_BUF_ADDR
    global_get(&mut code, GLOBAL_STDOUT_POS);
    local_set(&mut code, POS);
    // if len > STDOUT_BUF_CAP - pos { flush_stdout(); pos = 0; }
    local_get(&mut code, LEN);
    i32_const(&mut code, STDOUT_BUF_CAP);
    local_get(&mut code, POS);
    code.push(0x6b); // i32.sub
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    call(&mut code, FN_FLUSH_STDOUT);
    i32_const(&mut code, 0);
    local_set(&mut code, POS);
    // if len > STDOUT_BUF_CAP { direct fd_write(1, ptr, len); return; }
    local_get(&mut code, LEN);
    i32_const(&mut code, STDOUT_BUF_CAP);
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    i32_const(&mut code, IOVEC_ADDR);
    local_get(&mut code, PTR);
    i32_store(&mut code, 0);
    i32_const(&mut code, IOVEC_ADDR);
    local_get(&mut code, LEN);
    i32_store(&mut code, 4);
    i32_const(&mut code, 1);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, 1);
    i32_const(&mut code, NWRITTEN_ADDR);
    call(&mut code, FN_FD_WRITE);
    code.push(0x1a);
    code.push(0x0f); // return
    code.push(0x0b);
    code.push(0x0b);

    // Copy len bytes into STDOUT_BUF_ADDR + pos
    i32_const(&mut code, 0);
    local_set(&mut code, I);
    code.push(0x02); // block
    code.push(VOID);
    code.push(0x03); // loop
    code.push(VOID);
    local_get(&mut code, I);
    local_get(&mut code, LEN);
    code.push(0x4f); // i32.ge_u
    code.push(0x0d);
    leb_u32(&mut code, 1);
    i32_const(&mut code, STDOUT_BUF_ADDR);
    local_get(&mut code, POS);
    code.push(0x6a);
    local_get(&mut code, I);
    code.push(0x6a);
    local_get(&mut code, PTR);
    local_get(&mut code, I);
    code.push(0x6a);
    code.push(0x2d); // i32.load8_u
    leb_u32(&mut code, 0);
    leb_u32(&mut code, 0);
    i32_store8(&mut code, 0);
    local_get(&mut code, I);
    i32_const(&mut code, 1);
    code.push(0x6a);
    local_set(&mut code, I);
    code.push(0x0c);
    leb_u32(&mut code, 0);
    code.push(0x0b);
    code.push(0x0b);

    local_get(&mut code, POS);
    local_get(&mut code, LEN);
    code.push(0x6a);
    global_set(&mut code, GLOBAL_STDOUT_POS);

    encode_func_body(&[(2, VAL_I32)], &code)
}

pub(crate) fn build_trap_fn(trap: Trap) -> Vec<u8> {
    let msg_len = u32::try_from(trap.text().len()).expect("msg fits u32");
    let mut code = Vec::new();
    i32_const(&mut code, trap_msg_addr(trap));
    i32_const(&mut code, msg_len);
    i32_const(&mut code, 2);
    call(&mut code, FN_WRITE_BYTES);
    i32_const(&mut code, u32::try_from(trap.status()).expect("status fits u32"));
    call(&mut code, FN_PROC_EXIT);
    code.push(0x00);
    encode_func_body(&[], &code)
}

pub(crate) fn build_alloc_bytes() -> Vec<u8> {
    // param 0: bytes (i32)
    // locals: 1 ptr (i32), 2 next (i32), 3 cur_bytes (i32), 4 need_pages (i32)
    let mut code = Vec::new();
    // ptr = (heap + 7) & !7
    global_get(&mut code, GLOBAL_HEAP);
    i32_const(&mut code, 7);
    code.push(0x6a); // add
    i32_const(&mut code, !7u32);
    code.push(0x71); // and
    local_set(&mut code, 1);
    // next = ptr + bytes (check wrap)
    local_get(&mut code, 1);
    local_get(&mut code, 0);
    code.push(0x6a);
    local_set(&mut code, 2);
    local_get(&mut code, 2);
    local_get(&mut code, 1);
    code.push(0x49); // i32.lt_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::OutOfMemory);
    code.push(0x0b);
    // cur_bytes = memory.size * 65536
    code.push(0x3f);
    code.push(0x00);
    i32_const(&mut code, 65536);
    code.push(0x6c); // mul
    local_set(&mut code, 3);
    // if next > cur_bytes { grow by ceil((next - cur_bytes) / 65536) pages }
    // Using `(diff - 1) / 65536 + 1` avoids `u32` wrap near 4 GiB.
    local_get(&mut code, 2);
    local_get(&mut code, 3);
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, 2);
    local_get(&mut code, 3);
    code.push(0x6b); // sub (diff >= 1)
    i32_const(&mut code, 1);
    code.push(0x6b); // sub (diff - 1)
    i32_const(&mut code, 65536);
    code.push(0x6e); // div_u
    i32_const(&mut code, 1);
    code.push(0x6a); // add
    local_set(&mut code, 4);
    local_get(&mut code, 4);
    code.push(0x40); // memory.grow
    code.push(0x00);
    i32_const(&mut code, u32::MAX);
    code.push(0x46); // eq -1
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::OutOfMemory);
    code.push(0x0b);
    code.push(0x0b);
    local_get(&mut code, 2);
    global_set(&mut code, GLOBAL_HEAP);
    local_get(&mut code, 1);
    encode_func_body(&[(4, VAL_I32)], &code)
}

pub(crate) fn build_array_pop() -> Vec<u8> {
    // params: 0 hdr (i32), 1 elem_size (i32), 2 check_empty (i32)
    // locals: 3 len (i32)
    const HDR: u32 = 0;
    const ESZ: u32 = 1;
    const CHECK: u32 = 2;
    const LEN: u32 = 3;

    let mut code = Vec::new();
    local_get(&mut code, HDR);
    i32_load(&mut code, 4);
    local_set(&mut code, LEN);
    local_get(&mut code, CHECK);
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, LEN);
    code.push(0x45); // i32.eqz
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(&mut code, Trap::IndexOutOfBounds);
    code.push(0x0b);
    code.push(0x0b);
    local_get(&mut code, HDR);
    local_get(&mut code, LEN);
    i32_const(&mut code, 1);
    code.push(0x6b); // i32.sub
    i32_store(&mut code, 4);
    global_get(&mut code, GLOBAL_HEAP_USED);
    local_get(&mut code, ESZ);
    code.push(0x6b); // i32.sub
    global_set(&mut code, GLOBAL_HEAP_USED);
    encode_func_body(&[(1, VAL_I32)], &code)
}

pub(crate) fn build_array_clear() -> Vec<u8> {
    // params: 0 hdr (i32), 1 elem_size (i32)
    // locals: 2 len (i32)
    const HDR: u32 = 0;
    const ESZ: u32 = 1;
    const LEN: u32 = 2;

    let mut code = Vec::new();
    local_get(&mut code, HDR);
    i32_load(&mut code, 4);
    local_set(&mut code, LEN);
    local_get(&mut code, HDR);
    i32_const(&mut code, 0);
    i32_store(&mut code, 4);
    global_get(&mut code, GLOBAL_HEAP_USED);
    local_get(&mut code, LEN);
    local_get(&mut code, ESZ);
    code.push(0x6c); // i32.mul
    code.push(0x6b); // i32.sub
    global_set(&mut code, GLOBAL_HEAP_USED);
    encode_func_body(&[(1, VAL_I32)], &code)
}

pub(crate) fn build_write_bin_int(bytes: u32) -> Vec<u8> {
    // param 0: val (i64); local 1: pos (i32)
    let mut code = Vec::new();
    global_get(&mut code, GLOBAL_STDOUT_POS);
    local_set(&mut code, 1);
    local_get(&mut code, 1);
    i32_const(&mut code, bytes);
    code.push(0x6a); // i32.add
    i32_const(&mut code, STDOUT_BUF_CAP);
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    call(&mut code, FN_FLUSH_STDOUT);
    i32_const(&mut code, 0);
    local_set(&mut code, 1);
    code.push(0x0b);
    i32_const(&mut code, STDOUT_BUF_ADDR);
    local_get(&mut code, 1);
    code.push(0x6a); // i32.add
    local_get(&mut code, 0);
    code.push(if bytes == 1 { 0x3c } else { 0x3e }); // i64.store8 / i64.store32
    leb_u32(&mut code, 0);
    leb_u32(&mut code, 0);
    local_get(&mut code, 1);
    i32_const(&mut code, bytes);
    code.push(0x6a);
    global_set(&mut code, GLOBAL_STDOUT_POS);
    encode_func_body(&[(1, VAL_I32)], &code)
}

pub(crate) fn build_array_push() -> Vec<u8> {
    // params: 0 hdr (i32), 1 elem_size (i32), 2 val (i64)
    // locals: 3 len, 4 cap, 5 old_ptr, 6 new_cap, 7 new_ptr, 8 bytes, 9 i
    const HDR: u32 = 0;
    const ESZ: u32 = 1;
    const VAL: u32 = 2;
    const LEN: u32 = 3;
    const CAP: u32 = 4;
    const OLD_PTR: u32 = 5;
    const NEW_CAP: u32 = 6;
    const NEW_PTR: u32 = 7;
    const BYTES: u32 = 8;
    const IDX: u32 = 9;

    let mut fixed = Vec::new();
    // Enforce exact shared logical heap budget before growing or storing.
    i32_const(&mut fixed, u32::try_from(HEAP_BUDGET).expect("heap budget fits u32"));
    local_get(&mut fixed, ESZ);
    fixed.push(0x6b); // i32.sub
    global_get(&mut fixed, GLOBAL_HEAP_USED);
    fixed.push(0x49); // i32.lt_u (budget - esz < used)
    fixed.push(0x04);
    fixed.push(VOID);
    emit_trap_call(&mut fixed, Trap::OutOfMemory);
    fixed.push(0x0b);
    global_get(&mut fixed, GLOBAL_HEAP_USED);
    local_get(&mut fixed, ESZ);
    fixed.push(0x6a); // i32.add
    global_set(&mut fixed, GLOBAL_HEAP_USED);

    local_get(&mut fixed, HDR); i32_load(&mut fixed, 0); local_set(&mut fixed, OLD_PTR);
    local_get(&mut fixed, HDR); i32_load(&mut fixed, 4); local_set(&mut fixed, LEN);
    local_get(&mut fixed, HDR); i32_load(&mut fixed, 8); local_set(&mut fixed, CAP);
    local_get(&mut fixed, LEN);
    local_get(&mut fixed, CAP);
    fixed.push(0x46);
    fixed.push(0x04);
    fixed.push(VOID);
    local_get(&mut fixed, CAP);
    i32_const(&mut fixed, 0);
    fixed.push(0x46);
    fixed.push(0x04);
    fixed.push(VAL_I32);
    i32_const(&mut fixed, 4);
    fixed.push(0x05);
    local_get(&mut fixed, CAP);
    i32_const(&mut fixed, 2);
    fixed.push(0x6c);
    fixed.push(0x0b);
    local_set(&mut fixed, NEW_CAP);
    local_get(&mut fixed, NEW_CAP);
    local_get(&mut fixed, ESZ);
    fixed.push(0x6c);
    call(&mut fixed, FN_ALLOC_BYTES);
    local_set(&mut fixed, NEW_PTR);
    local_get(&mut fixed, LEN);
    local_get(&mut fixed, ESZ);
    fixed.push(0x6c);
    local_set(&mut fixed, BYTES);
    i32_const(&mut fixed, 0);
    local_set(&mut fixed, IDX);
    fixed.push(0x02); fixed.push(VOID);
    fixed.push(0x03); fixed.push(VOID);
    local_get(&mut fixed, IDX);
    local_get(&mut fixed, BYTES);
    fixed.push(0x4f); // i32.ge_u
    fixed.push(0x0d); leb_u32(&mut fixed, 1);
    local_get(&mut fixed, NEW_PTR);
    local_get(&mut fixed, IDX);
    fixed.push(0x6a);
    local_get(&mut fixed, OLD_PTR);
    local_get(&mut fixed, IDX);
    fixed.push(0x6a);
    fixed.push(0x2d); leb_u32(&mut fixed, 0); leb_u32(&mut fixed, 0);
    i32_store8(&mut fixed, 0);
    local_get(&mut fixed, IDX);
    i32_const(&mut fixed, 1);
    fixed.push(0x6a);
    local_set(&mut fixed, IDX);
    fixed.push(0x0c); leb_u32(&mut fixed, 0);
    fixed.push(0x0b); fixed.push(0x0b);
    local_get(&mut fixed, HDR);
    local_get(&mut fixed, NEW_PTR);
    i32_store(&mut fixed, 0);
    local_get(&mut fixed, HDR);
    local_get(&mut fixed, NEW_CAP);
    i32_store(&mut fixed, 8);
    local_get(&mut fixed, NEW_PTR);
    local_set(&mut fixed, OLD_PTR);
    fixed.push(0x0b);

    local_get(&mut fixed, ESZ);
    i32_const(&mut fixed, 1);
    fixed.push(0x46);
    fixed.push(0x04); fixed.push(VOID);
    local_get(&mut fixed, OLD_PTR);
    local_get(&mut fixed, LEN);
    fixed.push(0x6a);
    local_get(&mut fixed, VAL);
    emit_elem_store(&mut fixed, ScalarType::Int(kava_vocab::IntegerType::U8));
    fixed.push(0x05);
    local_get(&mut fixed, ESZ);
    i32_const(&mut fixed, 4);
    fixed.push(0x46);
    fixed.push(0x04); fixed.push(VOID);
    local_get(&mut fixed, OLD_PTR);
    local_get(&mut fixed, LEN);
    i32_const(&mut fixed, 4);
    fixed.push(0x6c);
    fixed.push(0x6a);
    local_get(&mut fixed, VAL);
    emit_elem_store(&mut fixed, ScalarType::Int(kava_vocab::IntegerType::U32));
    fixed.push(0x05);
    local_get(&mut fixed, OLD_PTR);
    local_get(&mut fixed, LEN);
    i32_const(&mut fixed, 8);
    fixed.push(0x6c);
    fixed.push(0x6a);
    local_get(&mut fixed, VAL);
    emit_elem_store(&mut fixed, ScalarType::Int(kava_vocab::IntegerType::U64));
    fixed.push(0x0b);
    fixed.push(0x0b);

    local_get(&mut fixed, HDR);
    local_get(&mut fixed, LEN);
    i32_const(&mut fixed, 1);
    fixed.push(0x6a);
    i32_store(&mut fixed, 4);
    encode_func_body(&[(7, VAL_I32)], &fixed)
}

pub(crate) fn build_print_fn(signed: bool) -> Vec<u8> {
    const VAL: u32 = 0;
    const FD: u32 = 1;
    const NL: u32 = 2;
    const POS: u32 = 3;
    const NEG: u32 = 4;
    const MAG: u32 = 5;

    let mut code = Vec::new();
    i32_const(&mut code, DIGIT_BUF_END);
    local_set(&mut code, POS);

    local_get(&mut code, NL);
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, POS);
    i32_const(&mut code, 1);
    code.push(0x6b);
    local_set(&mut code, POS);
    local_get(&mut code, POS);
    i32_const(&mut code, u32::from(b'\n'));
    i32_store8(&mut code, 0);
    code.push(0x0b);

    if signed {
        local_get(&mut code, VAL);
        i64_const(&mut code, 0);
        code.push(0x53);
        local_set(&mut code, NEG);

        local_get(&mut code, NEG);
        code.push(0x04);
        code.push(VAL_I64);
        i64_const(&mut code, 0);
        local_get(&mut code, VAL);
        code.push(0x7d);
        code.push(0x05);
        local_get(&mut code, VAL);
        code.push(0x0b);
        local_set(&mut code, MAG);
    } else {
        i32_const(&mut code, 0);
        local_set(&mut code, NEG);
        local_get(&mut code, VAL);
        local_set(&mut code, MAG);
    }

    code.push(0x03);
    code.push(VOID);
    local_get(&mut code, POS);
    i32_const(&mut code, 1);
    code.push(0x6b);
    local_set(&mut code, POS);
    local_get(&mut code, POS);
    local_get(&mut code, MAG);
    i64_const(&mut code, 10);
    code.push(0x82);
    code.push(0xa7);
    i32_const(&mut code, u32::from(b'0'));
    code.push(0x6a);
    i32_store8(&mut code, 0);
    local_get(&mut code, MAG);
    i64_const(&mut code, 10);
    code.push(0x80);
    local_set(&mut code, MAG);
    local_get(&mut code, MAG);
    i64_const(&mut code, 0);
    code.push(0x52);
    code.push(0x0d);
    leb_u32(&mut code, 0);
    code.push(0x0b);

    if signed {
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
    }

    local_get(&mut code, POS);
    i32_const(&mut code, DIGIT_BUF_END);
    local_get(&mut code, POS);
    code.push(0x6b);
    local_get(&mut code, FD);
    call(&mut code, FN_WRITE_BYTES);

    encode_func_body(&[(2, VAL_I32), (1, VAL_I64)], &code)
}

/// Prints a length-prefixed UTF-8 string `[len: u64][bytes...]` pointed to by
/// `param 0 (i64)` to `param 1 (fd: i32)`, with optional `\n` if `param 2 != 0`.
pub(crate) fn build_print_str() -> Vec<u8> {
    const PTR: u32 = 0;
    const FD: u32 = 1;
    const NL: u32 = 2;
    const P32: u32 = 3;
    const LEN: u32 = 4;

    let mut code = Vec::new();
    local_get(&mut code, PTR);
    code.push(0xa7); // i32.wrap_i64
    local_set(&mut code, P32);

    local_get(&mut code, P32);
    code.push(0x29); // i64.load align=3 offset=0
    leb_u32(&mut code, 3);
    leb_u32(&mut code, 0);
    code.push(0xa7); // i32.wrap_i64
    local_set(&mut code, LEN);

    local_get(&mut code, LEN);
    code.push(0x04); // if len != 0
    code.push(VOID);
    local_get(&mut code, P32);
    i32_const(&mut code, 8);
    code.push(0x6a); // i32.add
    local_get(&mut code, LEN);
    local_get(&mut code, FD);
    call(&mut code, FN_WRITE_BYTES);
    code.push(0x0b);

    local_get(&mut code, NL);
    code.push(0x04); // if nl != 0
    code.push(VOID);
    i32_const(&mut code, LIT_NL);
    i32_const(&mut code, 1);
    local_get(&mut code, FD);
    call(&mut code, FN_WRITE_BYTES);
    code.push(0x0b);

    encode_func_body(&[(2, VAL_I32)], &code)
}
