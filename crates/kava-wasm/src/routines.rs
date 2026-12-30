use kava_vocab::{IntegerType, Trap};

use crate::leb::{
    call, encode_func_body, i32_const, i32_store, i32_store8, i64_const, leb_u32, local_get,
    local_set, VAL_I32, VAL_I64, VOID,
};

pub(crate) const TRAP_STRIDE: u32 = 32;
pub(crate) const IOVEC_ADDR: u32 = 256;
pub(crate) const NWRITTEN_ADDR: u32 = 264;
const DIGIT_BUF_END: u32 = 320; // [288..320)
pub(crate) const EXTRA_DATA_BASE: u32 = 320;

// Function indices:
//   0: import fd_write(i32, i32, i32, i32) -> i32
//   1: import proc_exit(i32) -> ()
//   2..9: trap_fn(Trap::ALL[0..7]) -> ()
//   9: write_bytes(ptr: i32, len: i32, fd: i32) -> ()
//   10: print_signed(val: i64, fd: i32, newline: i32) -> ()
//   11: print_unsigned(val: i64, fd: i32, newline: i32) -> ()
//   12..12+N: user functions(i64) -> i64
//   12+N: _start() -> ()
pub(crate) const FN_FD_WRITE: u32 = 0;
pub(crate) const FN_PROC_EXIT: u32 = 1;
pub(crate) const FN_TRAP_BASE: u32 = 2;
pub(crate) const FN_WRITE_BYTES: u32 = FN_TRAP_BASE + Trap::ALL.len() as u32;
pub(crate) const FN_PRINT_SIGNED: u32 = FN_WRITE_BYTES + 1;
pub(crate) const FN_PRINT_UNSIGNED: u32 = FN_WRITE_BYTES + 2;
pub(crate) const FN_USER_BASE: u32 = FN_WRITE_BYTES + 3;

pub(crate) fn fn_trap(trap: Trap) -> u32 {
    FN_TRAP_BASE + u32::try_from(trap.index()).expect("trap index fits u32")
}

pub(crate) fn fn_print(ty: IntegerType) -> u32 {
    if ty.is_signed() {
        FN_PRINT_SIGNED
    } else {
        FN_PRINT_UNSIGNED
    }
}

pub(crate) fn trap_msg_addr(trap: Trap) -> u32 {
    u32::try_from(trap.index()).expect("trap index fits u32") * TRAP_STRIDE
}

pub(crate) fn build_write_bytes() -> Vec<u8> {
    // params: 0 ptr (i32), 1 len (i32), 2 fd (i32)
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
    code.push(0x1a); // drop
    encode_func_body(&[], &code)
}

pub(crate) fn build_trap_fn(trap: Trap) -> Vec<u8> {
    let msg_len = u32::try_from(trap.text().len()).expect("msg fits u32");
    let mut code = Vec::new();
    i32_const(&mut code, trap_msg_addr(trap));
    i32_const(&mut code, msg_len);
    i32_const(&mut code, 2); // stderr
    call(&mut code, FN_WRITE_BYTES);
    i32_const(&mut code, u32::try_from(trap.status()).expect("status fits u32"));
    call(&mut code, FN_PROC_EXIT);
    code.push(0x00); // unreachable
    encode_func_body(&[], &code)
}

pub(crate) fn build_print_fn(signed: bool) -> Vec<u8> {
    // params: 0 val (i64), 1 fd (i32), 2 newline (i32)
    // locals: 3 pos (i32), 4 neg (i32), 5 mag (i64)
    const VAL: u32 = 0;
    const FD: u32 = 1;
    const NL: u32 = 2;
    const POS: u32 = 3;
    const NEG: u32 = 4;
    const MAG: u32 = 5;

    let mut code = Vec::new();
    i32_const(&mut code, DIGIT_BUF_END);
    local_set(&mut code, POS);

    // if newline != 0 { pos -= 1; mem[pos] = '\n'; }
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
        code.push(0x53); // i64.lt_s
        local_set(&mut code, NEG);

        local_get(&mut code, NEG);
        code.push(0x04);
        code.push(VAL_I64);
        i64_const(&mut code, 0);
        local_get(&mut code, VAL);
        code.push(0x7d); // i64.sub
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
    code.push(0xa7); // i32.wrap_i64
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
