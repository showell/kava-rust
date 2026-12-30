#![deny(dead_code, unused, unreachable_patterns)]

use kava_lower::{LowerProgram, Op, Stmt};
use kava_vocab::{Id, Trap};

const WASM_MAGIC: [u8; 8] = [0x00, b'a', b's', b'm', 0x01, 0x00, 0x00, 0x00];

const SEC_TYPE: u8 = 1;
const SEC_IMPORT: u8 = 2;
const SEC_FUNCTION: u8 = 3;
const SEC_MEMORY: u8 = 5;
const SEC_GLOBAL: u8 = 6;
const SEC_EXPORT: u8 = 7;
const SEC_CODE: u8 = 10;
const SEC_DATA: u8 = 11;

const VAL_I32: u8 = 0x7f;
const VAL_I64: u8 = 0x7e;
const VOID: u8 = 0x40;

const OVERFLOW_MSG_ADDR: u32 = 0;
const IOVEC_ADDR: u32 = 32;
const NWRITTEN_ADDR: u32 = 40;
const DIGIT_BUF_END: u32 = 96; // 32-byte buffer at [64..96)

fn leb_u32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn leb_i64(out: &mut Vec<u8>, mut value: i64) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if !done {
            byte |= 0x80;
        }
        out.push(byte);
        if done {
            break;
        }
    }
}

fn write_name(out: &mut Vec<u8>, name: &str) {
    leb_u32(out, u32::try_from(name.len()).expect("name fits in u32"));
    out.extend_from_slice(name.as_bytes());
}

fn write_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    leb_u32(
        out,
        u32::try_from(payload.len()).expect("section fits in u32"),
    );
    out.extend_from_slice(payload);
}

fn i32_const(out: &mut Vec<u8>, value: u32) {
    out.push(0x41);
    leb_i64(out, i64::from(value));
}

fn i64_const(out: &mut Vec<u8>, value: i64) {
    out.push(0x42);
    leb_i64(out, value);
}

fn local_get(out: &mut Vec<u8>, idx: u32) {
    out.push(0x20);
    leb_u32(out, idx);
}

fn local_set(out: &mut Vec<u8>, idx: u32) {
    out.push(0x21);
    leb_u32(out, idx);
}

fn global_get(out: &mut Vec<u8>, idx: u32) {
    out.push(0x23);
    leb_u32(out, idx);
}

fn global_set(out: &mut Vec<u8>, idx: u32) {
    out.push(0x24);
    leb_u32(out, idx);
}

fn i32_store(out: &mut Vec<u8>, offset: u32) {
    out.push(0x36);
    leb_u32(out, 2); // align 4
    leb_u32(out, offset);
}

fn i32_store8(out: &mut Vec<u8>, offset: u32) {
    out.push(0x3a);
    leb_u32(out, 0); // align 1
    leb_u32(out, offset);
}

fn call(out: &mut Vec<u8>, func_idx: u32) {
    out.push(0x10);
    leb_u32(out, func_idx);
}

fn encode_func_body(locals: &[(u32, u8)], code: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    leb_u32(
        &mut body,
        u32::try_from(locals.len()).expect("local groups fit in u32"),
    );
    for &(count, ty) in locals {
        leb_u32(&mut body, count);
        body.push(ty);
    }
    body.extend_from_slice(code);
    body.push(0x0b); // end
    let mut wrapped = Vec::new();
    leb_u32(
        &mut wrapped,
        u32::try_from(body.len()).expect("body fits in u32"),
    );
    wrapped.extend_from_slice(&body);
    wrapped
}

// Function indices:
//   0: import fd_write(i32, i32, i32, i32) -> i32
//   1: import proc_exit(i32) -> ()
//   2: trap_overflow() -> ()
//   3: print_i64(i64) -> ()
//   4: _start() -> ()
const FN_FD_WRITE: u32 = 0;
const FN_PROC_EXIT: u32 = 1;
const FN_TRAP_OVERFLOW: u32 = 2;
const FN_PRINT_I64: u32 = 3;

fn build_trap_overflow(msg_len: u32) -> Vec<u8> {
    let mut code = Vec::new();
    // iovec.ptr = OVERFLOW_MSG_ADDR
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, OVERFLOW_MSG_ADDR);
    i32_store(&mut code, 0);
    // iovec.len = msg_len
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, msg_len);
    i32_store(&mut code, 4);
    // fd_write(2, IOVEC_ADDR, 1, NWRITTEN_ADDR)
    i32_const(&mut code, 2);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, 1);
    i32_const(&mut code, NWRITTEN_ADDR);
    call(&mut code, FN_FD_WRITE);
    code.push(0x1a); // drop
    // proc_exit(1)
    i32_const(&mut code, u32::try_from(Trap::I64Overflow.status()).expect("status fits u32"));
    call(&mut code, FN_PROC_EXIT);
    code.push(0x00); // unreachable
    encode_func_body(&[], &code)
}

fn build_print_i64() -> Vec<u8> {
    // param 0: val (i64)
    // local 1: pos (i32)
    // local 2: neg (i32)
    // local 3: mag (i64, interpreted unsigned)
    const VAL: u32 = 0;
    const POS: u32 = 1;
    const NEG: u32 = 2;
    const MAG: u32 = 3;

    let mut code = Vec::new();
    // pos = DIGIT_BUF_END - 1; mem[pos] = '\n'
    i32_const(&mut code, DIGIT_BUF_END - 1);
    local_set(&mut code, POS);
    local_get(&mut code, POS);
    i32_const(&mut code, u32::from(b'\n'));
    i32_store8(&mut code, 0);

    // neg = val < 0
    local_get(&mut code, VAL);
    i64_const(&mut code, 0);
    code.push(0x53); // i64.lt_s
    local_set(&mut code, NEG);

    // mag = if neg { 0 - val } else { val } (wraps i64::MIN to 0x8000... as unsigned)
    local_get(&mut code, NEG);
    code.push(0x04); // if i64
    code.push(VAL_I64);
    i64_const(&mut code, 0);
    local_get(&mut code, VAL);
    code.push(0x7d); // i64.sub
    code.push(0x05); // else
    local_get(&mut code, VAL);
    code.push(0x0b); // end
    local_set(&mut code, MAG);

    // do {
    //   pos -= 1;
    //   mem[pos] = '0' + (mag %u 10);
    //   mag = mag /u 10;
    // } while (mag != 0)
    code.push(0x03); // loop void
    code.push(VOID);
    local_get(&mut code, POS);
    i32_const(&mut code, 1);
    code.push(0x6b); // i32.sub
    local_set(&mut code, POS);
    local_get(&mut code, POS);
    local_get(&mut code, MAG);
    i64_const(&mut code, 10);
    code.push(0x82); // i64.rem_u
    code.push(0xa7); // i32.wrap_i64
    i32_const(&mut code, u32::from(b'0'));
    code.push(0x6a); // i32.add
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
    code.push(0x0b); // end loop

    // if neg { pos -= 1; mem[pos] = '-'; }
    local_get(&mut code, NEG);
    code.push(0x04); // if void
    code.push(VOID);
    local_get(&mut code, POS);
    i32_const(&mut code, 1);
    code.push(0x6b); // i32.sub
    local_set(&mut code, POS);
    local_get(&mut code, POS);
    i32_const(&mut code, u32::from(b'-'));
    i32_store8(&mut code, 0);
    code.push(0x0b); // end if

    // iovec.ptr = pos; iovec.len = DIGIT_BUF_END - pos
    i32_const(&mut code, IOVEC_ADDR);
    local_get(&mut code, POS);
    i32_store(&mut code, 0);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, DIGIT_BUF_END);
    local_get(&mut code, POS);
    code.push(0x6b); // i32.sub
    i32_store(&mut code, 4);

    // fd_write(1, IOVEC_ADDR, 1, NWRITTEN_ADDR)
    i32_const(&mut code, 1);
    i32_const(&mut code, IOVEC_ADDR);
    i32_const(&mut code, 1);
    i32_const(&mut code, NWRITTEN_ADDR);
    call(&mut code, FN_FD_WRITE);
    code.push(0x1a); // drop

    encode_func_body(&[(2, VAL_I32), (1, VAL_I64)], &code)
}

fn build_start(program: &LowerProgram) -> Vec<u8> {
    // locals: 0..value_count are i64 temporaries, plus two scratch i64s for overflow check
    let lhs_tmp = u32::try_from(program.value_count).expect("locals fit u32");
    let rhs_tmp = lhs_tmp + 1;
    let sum_tmp = lhs_tmp + 2;
    let mut code = Vec::new();

    for stmt in &program.stmts {
        match stmt {
            Stmt::Def(id, op) => {
                let dst = u32::try_from(id.index()).expect("local id fits u32");
                match op {
                    Op::ConstI64(n) => {
                        i64_const(&mut code, *n);
                        local_set(&mut code, dst);
                    }
                    Op::LoadGlobal(g) => {
                        global_get(&mut code, u32::try_from(g.index()).expect("global id fits u32"));
                        local_set(&mut code, dst);
                    }
                    Op::AddI64(l, r) => {
                        let li = u32::try_from(l.index()).expect("local id fits u32");
                        let ri = u32::try_from(r.index()).expect("local id fits u32");
                        local_get(&mut code, li);
                        local_set(&mut code, lhs_tmp);
                        local_get(&mut code, ri);
                        local_set(&mut code, rhs_tmp);
                        local_get(&mut code, lhs_tmp);
                        local_get(&mut code, rhs_tmp);
                        code.push(0x7c); // i64.add
                        local_set(&mut code, sum_tmp);
                        // signed overflow iff ((lhs ^ sum) & (rhs ^ sum)) < 0
                        local_get(&mut code, lhs_tmp);
                        local_get(&mut code, sum_tmp);
                        code.push(0x85); // i64.xor
                        local_get(&mut code, rhs_tmp);
                        local_get(&mut code, sum_tmp);
                        code.push(0x85); // i64.xor
                        code.push(0x83); // i64.and
                        i64_const(&mut code, 0);
                        code.push(0x53); // i64.lt_s
                        code.push(0x04); // if void
                        code.push(VOID);
                        call(&mut code, FN_TRAP_OVERFLOW);
                        code.push(0x0b); // end if
                        local_get(&mut code, sum_tmp);
                        local_set(&mut code, dst);
                    }
                }
            }
            Stmt::StoreGlobal(g, v) => {
                local_get(&mut code, u32::try_from(v.index()).expect("local id fits u32"));
                global_set(&mut code, u32::try_from(g.index()).expect("global id fits u32"));
            }
            Stmt::PrintI64(v) => {
                local_get(&mut code, u32::try_from(v.index()).expect("local id fits u32"));
                call(&mut code, FN_PRINT_I64);
            }
        }
    }

    let total_i64_locals = u32::try_from(program.value_count + 3).expect("locals fit u32");
    encode_func_body(&[(total_i64_locals, VAL_I64)], &code)
}

pub fn emit(program: &LowerProgram) -> Vec<u8> {
    let mut out = Vec::from(WASM_MAGIC);
    let overflow_msg = Trap::I64Overflow.text().as_bytes();

    // Section 1: Types
    //   0: (i32, i32, i32, i32) -> (i32)   [fd_write]
    //   1: (i32) -> ()                     [proc_exit]
    //   2: () -> ()                        [trap_overflow, _start]
    //   3: (i64) -> ()                     [print_i64]
    let mut types = Vec::new();
    leb_u32(&mut types, 4);
    types.extend_from_slice(&[0x60, 4, VAL_I32, VAL_I32, VAL_I32, VAL_I32, 1, VAL_I32]);
    types.extend_from_slice(&[0x60, 1, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 0, 0]);
    types.extend_from_slice(&[0x60, 1, VAL_I64, 0]);
    write_section(&mut out, SEC_TYPE, &types);

    // Section 2: Imports
    let mut imports = Vec::new();
    leb_u32(&mut imports, 2);
    write_name(&mut imports, "wasi_snapshot_preview1");
    write_name(&mut imports, "fd_write");
    imports.extend_from_slice(&[0x00, 0]); // func, type 0
    write_name(&mut imports, "wasi_snapshot_preview1");
    write_name(&mut imports, "proc_exit");
    imports.extend_from_slice(&[0x00, 1]); // func, type 1
    write_section(&mut out, SEC_IMPORT, &imports);

    // Section 3: Functions (defined: trap_overflow, print_i64, _start)
    let mut funcs = Vec::new();
    leb_u32(&mut funcs, 3);
    funcs.extend_from_slice(&[2, 3, 2]);
    write_section(&mut out, SEC_FUNCTION, &funcs);

    // Section 5: Memory (1 page)
    let mut mem = Vec::new();
    leb_u32(&mut mem, 1);
    mem.extend_from_slice(&[0x00, 1]);
    write_section(&mut out, SEC_MEMORY, &mem);

    // Section 6: Globals (mutable i64, init 0)
    let mut globals = Vec::new();
    leb_u32(
        &mut globals,
        u32::try_from(program.global_count).expect("globals fit u32"),
    );
    for _ in 0..program.global_count {
        globals.push(VAL_I64);
        globals.push(0x01); // mut
        i64_const(&mut globals, 0);
        globals.push(0x0b); // end
    }
    write_section(&mut out, SEC_GLOBAL, &globals);

    // Section 7: Exports (memory, _start)
    let mut exports = Vec::new();
    leb_u32(&mut exports, 2);
    write_name(&mut exports, "memory");
    exports.extend_from_slice(&[0x02, 0]); // memory 0
    write_name(&mut exports, "_start");
    exports.extend_from_slice(&[0x00, 4]); // func 4
    write_section(&mut out, SEC_EXPORT, &exports);

    // Section 10: Code
    let mut code = Vec::new();
    leb_u32(&mut code, 3);
    code.extend_from_slice(&build_trap_overflow(
        u32::try_from(overflow_msg.len()).expect("msg fits u32"),
    ));
    code.extend_from_slice(&build_print_i64());
    code.extend_from_slice(&build_start(program));
    write_section(&mut out, SEC_CODE, &code);

    // Section 11: Data (overflow message at offset 0)
    let mut data = Vec::new();
    leb_u32(&mut data, 1);
    data.push(0x00); // active segment, memory 0
    i32_const(&mut data, OVERFLOW_MSG_ADDR);
    data.push(0x0b); // end offset expr
    leb_u32(
        &mut data,
        u32::try_from(overflow_msg.len()).expect("msg fits u32"),
    );
    data.extend_from_slice(overflow_msg);
    write_section(&mut out, SEC_DATA, &data);

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_wasm_header_and_leb128() {
        let mut buf = Vec::new();
        leb_i64(&mut buf, -1);
        assert_eq!(buf, vec![0x7f]);
        let prog = LowerProgram {
            global_count: 0,
            value_count: 0,
            stmts: vec![],
        };
        let bytes = emit(&prog);
        assert_eq!(&bytes[0..8], &WASM_MAGIC);
    }
}
