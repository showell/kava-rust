use kava_vocab::{ScalarType, Trap, HEAP_BUDGET, LIMBS_OF_ANY_F64, POLYGON_PREFIX, STRING_HEADER_BYTES};

use crate::leb::{
    call, encode_func_body, global_get, global_set, i32_const, i32_store, i32_store8, i64_const,
    leb_u32, local_get, local_set, VAL_I32, VAL_I64, VOID,
};

// Static linear-memory layout (below ARRAY_HEADERS_BASE = 65536):
//   0..640:       trap messages (Trap::ALL.len() * TRAP_STRIDE)
//   704..712:     WASI iovec { ptr, len }
//   712..716:     WASI nwritten
//   736..768:     integer digit scratch (32 B; max 21 B for i64 + '\n')
//   32768..33568: f64 printer limbs (LIMBS_OF_ANY_F64 * 4 B)
//   33792..34592: f64 printer decimal digits (4 * LIMBS_OF_ANY_F64 B, 1 B/digit)
//   35840..35936: f64 printer kept[0..17] (+0..+32) + formatted output (+32..+96)
//   36096..36187: f64 & canvas static literals (inf, -inf, nan, 0, -0, \n, space, polygon)
//   65536..:      array headers (12 B each), DataPool (expect/line strings), 8-B aligned heap
pub(crate) const TRAP_STRIDE: u32 = 64;
pub(crate) const IOVEC_ADDR: u32 = 704;
pub(crate) const NWRITTEN_ADDR: u32 = 712;
const DIGIT_BUF_START: u32 = 736;
const DIGIT_BUF_END: u32 = 768;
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
    assert!(last_addr + (last_bytes.len() as u32) <= ARRAY_HEADERS_BASE);
};

// Global indices:
//   0: depth (i32)
//   1: heap bump pointer (i32)
//   2: logical heap bytes used (i32)
//   3..: user globals (i64 or f64 by ScalarType)
pub(crate) const GLOBAL_DEPTH: u32 = 0;
pub(crate) const GLOBAL_HEAP: u32 = 1;
pub(crate) const GLOBAL_HEAP_USED: u32 = 2;
pub(crate) const GLOBAL_USER_BASE: u32 = 3;

// Function indices:
//   0: import fd_write
//   1: import proc_exit
//   2..12: trap_fn(Trap::ALL[0..10])
//   12: write_bytes(ptr, len, fd)
//   13: print_signed(val, fd, nl)
//   14: print_unsigned(val, fd, nl)
//   15: alloc_bytes(bytes: i32) -> i32
//   16: array_push(hdr: i32, elem_size: i32, val: i64) -> ()
//   17: format_f64(bits) -> () [stores ptr, len at IOVEC_ADDR]
//   18: print_f64(bits, fd, nl)
//   19: print_str(ptr, fd, nl)
//   20: str_eq(a, b) -> i32
//   21: alloc_string(src, len) -> i64
//   22: str_concat(a, b) -> i64
//   23: int_to_str(val, signed) -> i64
//   24: f64_to_str(bits) -> i64
//   25: array_pop(hdr, elem_size, check_empty) -> ()
//   26: array_clear(hdr, elem_size) -> ()
//   27: draw_polygon(xs_hdr, ys_hdr) -> ()
//   28..: user functions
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
pub(crate) const FN_USER_BASE: u32 = FN_WRITE_BYTES + 16;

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

pub(crate) fn build_write_bytes() -> Vec<u8> {
    let mut code = Vec::new();
    i32_const(&mut code, IOVEC_ADDR);
    local_get(&mut code, 0);
    i32_store(&mut code, 0);
    i32_const(&mut code, IOVEC_ADDR);
    local_get(&mut code, 1);
    i32_store(&mut code, 4);
    local_get(&mut code, 2);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, 1);
    i32_const(&mut code, NWRITTEN_ADDR);
    call(&mut code, FN_FD_WRITE);
    code.push(0x1a);
    encode_func_body(&[], &code)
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
    // if next > cur_bytes { grow }
    local_get(&mut code, 2);
    local_get(&mut code, 3);
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    local_get(&mut code, 2);
    local_get(&mut code, 3);
    code.push(0x6b); // sub
    i32_const(&mut code, 65535);
    code.push(0x6a);
    i32_const(&mut code, 65536);
    code.push(0x6e); // div_u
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

fn emit_copy_bytes(code: &mut Vec<u8>, dst_local: u32, src_local: u32, len_local: u32, idx_local: u32) {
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
