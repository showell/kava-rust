use kava_vocab::Trap;

use crate::leb::{
    call, encode_func_body, i32_const, i32_store, i32_store8, i64_const, leb_u32, local_get,
    local_set, VAL_I32, VAL_I64, VOID,
};

pub(crate) const OVERFLOW_MSG_ADDR: u32 = 0;
pub(crate) const DEPTH_MSG_ADDR: u32 = 32;
const IOVEC_ADDR: u32 = 64;
const NWRITTEN_ADDR: u32 = 72;
const DIGIT_BUF_END: u32 = 128; // 32-byte buffer at [96..128)

// Function indices:
//   0: import fd_write(i32, i32, i32, i32) -> i32
//   1: import proc_exit(i32) -> ()
//   2: trap_overflow() -> ()
//   3: trap_call_too_deep() -> ()
//   4: print_i64(i64) -> ()
//   5..5+N: user functions(i64) -> i64
//   5+N: _start() -> ()
pub(crate) const FN_FD_WRITE: u32 = 0;
pub(crate) const FN_PROC_EXIT: u32 = 1;
pub(crate) const FN_TRAP_OVERFLOW: u32 = 2;
pub(crate) const FN_TRAP_DEPTH: u32 = 3;
pub(crate) const FN_PRINT_I64: u32 = 4;
pub(crate) const FN_USER_BASE: u32 = 5;

pub(crate) fn build_trap_fn(msg_addr: u32, trap: Trap) -> Vec<u8> {
    let msg_len = u32::try_from(trap.text().len()).expect("msg fits u32");
    let mut code = Vec::new();
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, msg_addr);
    i32_store(&mut code, 0);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, msg_len);
    i32_store(&mut code, 4);
    i32_const(&mut code, 2);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, 1);
    i32_const(&mut code, NWRITTEN_ADDR);
    call(&mut code, FN_FD_WRITE);
    code.push(0x1a); // drop
    i32_const(&mut code, u32::try_from(trap.status()).expect("status fits u32"));
    call(&mut code, FN_PROC_EXIT);
    code.push(0x00); // unreachable
    encode_func_body(&[], &code)
}

pub(crate) fn build_print_i64() -> Vec<u8> {
    const VAL: u32 = 0;
    const POS: u32 = 1;
    const NEG: u32 = 2;
    const MAG: u32 = 3;

    let mut code = Vec::new();
    i32_const(&mut code, DIGIT_BUF_END - 1);
    local_set(&mut code, POS);
    local_get(&mut code, POS);
    i32_const(&mut code, u32::from(b'\n'));
    i32_store8(&mut code, 0);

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
    code.push(0x0d); // br_if 0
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

    i32_const(&mut code, IOVEC_ADDR);
    local_get(&mut code, POS);
    i32_store(&mut code, 0);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, DIGIT_BUF_END);
    local_get(&mut code, POS);
    code.push(0x6b);
    i32_store(&mut code, 4);

    i32_const(&mut code, 1);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, 1);
    i32_const(&mut code, NWRITTEN_ADDR);
    call(&mut code, FN_FD_WRITE);
    code.push(0x1a);

    encode_func_body(&[(2, VAL_I32), (1, VAL_I64)], &code)
}
