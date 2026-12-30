#![deny(dead_code, unused, unreachable_patterns)]

use kava_lower::{Cond, LowerProgram, Op, Stmt};
use kava_vocab::{Id, Trap, DEPTH_LIMIT};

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
const DEPTH_MSG_ADDR: u32 = 32;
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
const FN_FD_WRITE: u32 = 0;
const FN_PROC_EXIT: u32 = 1;
const FN_TRAP_OVERFLOW: u32 = 2;
const FN_TRAP_DEPTH: u32 = 3;
const FN_PRINT_I64: u32 = 4;
const FN_USER_BASE: u32 = 5;

// Global index 0 is the i32 recursion depth counter; user i64 globals follow at 1..
const GLOBAL_DEPTH: u32 = 0;
const GLOBAL_USER_BASE: u32 = 1;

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
    leb_u32(out, 2);
    leb_u32(out, offset);
}

fn i32_store8(out: &mut Vec<u8>, offset: u32) {
    out.push(0x3a);
    leb_u32(out, 0);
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

fn build_trap_fn(msg_addr: u32, trap: Trap) -> Vec<u8> {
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

fn build_print_i64() -> Vec<u8> {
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

struct EmitCtx {
    val_base: u32,
    lhs_tmp: u32,
    rhs_tmp: u32,
    res_tmp: u32,
}

fn emit_stmts(code: &mut Vec<u8>, stmts: &[Stmt], ctx: &EmitCtx) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(id, op) => {
                let dst = ctx.val_base + u32::try_from(id.index()).expect("local id fits u32");
                match op {
                    Op::ConstI64(n) => {
                        i64_const(code, *n);
                        local_set(code, dst);
                    }
                    Op::LoadGlobal(g) => {
                        global_get(
                            code,
                            GLOBAL_USER_BASE + u32::try_from(g.index()).expect("global id fits u32"),
                        );
                        local_set(code, dst);
                    }
                    Op::LoadLocal(_) => {
                        local_get(code, 0); // param 0
                        local_set(code, dst);
                    }
                    Op::AddI64(l, r) => {
                        let li = ctx.val_base + u32::try_from(l.index()).expect("local fits u32");
                        let ri = ctx.val_base + u32::try_from(r.index()).expect("local fits u32");
                        local_get(code, li);
                        local_set(code, ctx.lhs_tmp);
                        local_get(code, ri);
                        local_set(code, ctx.rhs_tmp);
                        local_get(code, ctx.lhs_tmp);
                        local_get(code, ctx.rhs_tmp);
                        code.push(0x7c); // i64.add
                        local_set(code, ctx.res_tmp);
                        // signed add overflow iff ((lhs ^ sum) & (rhs ^ sum)) < 0
                        local_get(code, ctx.lhs_tmp);
                        local_get(code, ctx.res_tmp);
                        code.push(0x85);
                        local_get(code, ctx.rhs_tmp);
                        local_get(code, ctx.res_tmp);
                        code.push(0x85);
                        code.push(0x83);
                        i64_const(code, 0);
                        code.push(0x53);
                        code.push(0x04);
                        code.push(VOID);
                        call(code, FN_TRAP_OVERFLOW);
                        code.push(0x0b);
                        local_get(code, ctx.res_tmp);
                        local_set(code, dst);
                    }
                    Op::SubI64(l, r) => {
                        let li = ctx.val_base + u32::try_from(l.index()).expect("local fits u32");
                        let ri = ctx.val_base + u32::try_from(r.index()).expect("local fits u32");
                        local_get(code, li);
                        local_set(code, ctx.lhs_tmp);
                        local_get(code, ri);
                        local_set(code, ctx.rhs_tmp);
                        local_get(code, ctx.lhs_tmp);
                        local_get(code, ctx.rhs_tmp);
                        code.push(0x7d); // i64.sub
                        local_set(code, ctx.res_tmp);
                        // signed sub overflow iff ((lhs ^ rhs) & (lhs ^ diff)) < 0
                        local_get(code, ctx.lhs_tmp);
                        local_get(code, ctx.rhs_tmp);
                        code.push(0x85);
                        local_get(code, ctx.lhs_tmp);
                        local_get(code, ctx.res_tmp);
                        code.push(0x85);
                        code.push(0x83);
                        i64_const(code, 0);
                        code.push(0x53);
                        code.push(0x04);
                        code.push(VOID);
                        call(code, FN_TRAP_OVERFLOW);
                        code.push(0x0b);
                        local_get(code, ctx.res_tmp);
                        local_set(code, dst);
                    }
                    Op::Call(func, arg) => {
                        local_get(
                            code,
                            ctx.val_base + u32::try_from(arg.index()).expect("local fits u32"),
                        );
                        call(
                            code,
                            FN_USER_BASE + u32::try_from(func.index()).expect("func id fits u32"),
                        );
                        local_set(code, dst);
                    }
                }
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                match cond {
                    Cond::LessI64(l, r) => {
                        local_get(
                            code,
                            ctx.val_base + u32::try_from(l.index()).expect("local fits u32"),
                        );
                        local_get(
                            code,
                            ctx.val_base + u32::try_from(r.index()).expect("local fits u32"),
                        );
                        code.push(0x53); // i64.lt_s
                    }
                }
                let dst_local = ctx.val_base + u32::try_from(dst.index()).expect("local fits u32");
                code.push(0x04);
                code.push(VOID);
                emit_stmts(code, then_stmts, ctx);
                local_get(
                    code,
                    ctx.val_base + u32::try_from(then_result.index()).expect("local fits u32"),
                );
                local_set(code, dst_local);
                code.push(0x05);
                emit_stmts(code, else_stmts, ctx);
                local_get(
                    code,
                    ctx.val_base + u32::try_from(else_result.index()).expect("local fits u32"),
                );
                local_set(code, dst_local);
                code.push(0x0b);
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
            } => {
                code.push(0x02); // block void (exit)
                code.push(VOID);
                code.push(0x03); // loop void (top)
                code.push(VOID);
                emit_stmts(code, cond_stmts, ctx);
                match cond {
                    Cond::LessI64(l, r) => {
                        local_get(
                            code,
                            ctx.val_base + u32::try_from(l.index()).expect("local fits u32"),
                        );
                        local_get(
                            code,
                            ctx.val_base + u32::try_from(r.index()).expect("local fits u32"),
                        );
                        code.push(0x53); // i64.lt_s
                    }
                }
                code.push(0x45); // i32.eqz
                code.push(0x0d); // br_if 1 (exit)
                leb_u32(code, 1);
                emit_stmts(code, body, ctx);
                code.push(0x0c); // br 0 (top)
                leb_u32(code, 0);
                code.push(0x0b); // end loop
                code.push(0x0b); // end block
            }
            Stmt::StoreGlobal(g, v) => {
                local_get(
                    code,
                    ctx.val_base + u32::try_from(v.index()).expect("local fits u32"),
                );
                global_set(
                    code,
                    GLOBAL_USER_BASE + u32::try_from(g.index()).expect("global id fits u32"),
                );
            }
            Stmt::PrintI64(v) => {
                local_get(
                    code,
                    ctx.val_base + u32::try_from(v.index()).expect("local fits u32"),
                );
                call(code, FN_PRINT_I64);
            }
        }
    }
}

fn build_user_func(func: &kava_lower::LowerFunc) -> Vec<u8> {
    // local 0 is param (i64); temporaries start at 1
    let val_base = 1;
    let lhs_tmp = val_base + u32::try_from(func.value_count).expect("locals fit u32");
    let ctx = EmitCtx {
        val_base,
        lhs_tmp,
        rhs_tmp: lhs_tmp + 1,
        res_tmp: lhs_tmp + 2,
    };
    let mut code = Vec::new();
    // depth += 1; if depth >= DEPTH_LIMIT { trap_call_too_deep() }
    global_get(&mut code, GLOBAL_DEPTH);
    i32_const(&mut code, 1);
    code.push(0x6a); // i32.add
    global_set(&mut code, GLOBAL_DEPTH);
    global_get(&mut code, GLOBAL_DEPTH);
    i32_const(&mut code, DEPTH_LIMIT);
    code.push(0x4f); // i32.ge_u
    code.push(0x04);
    code.push(VOID);
    call(&mut code, FN_TRAP_DEPTH);
    code.push(0x0b);

    emit_stmts(&mut code, &func.body, &ctx);

    // depth -= 1; return ret
    global_get(&mut code, GLOBAL_DEPTH);
    i32_const(&mut code, 1);
    code.push(0x6b); // i32.sub
    global_set(&mut code, GLOBAL_DEPTH);
    local_get(
        &mut code,
        val_base + u32::try_from(func.ret.index()).expect("local fits u32"),
    );

    let extra_locals = u32::try_from(func.value_count + 3).expect("locals fit u32");
    encode_func_body(&[(extra_locals, VAL_I64)], &code)
}

fn build_start(program: &LowerProgram) -> Vec<u8> {
    let lhs_tmp = u32::try_from(program.main_value_count).expect("locals fit u32");
    let ctx = EmitCtx {
        val_base: 0,
        lhs_tmp,
        rhs_tmp: lhs_tmp + 1,
        res_tmp: lhs_tmp + 2,
    };
    let mut code = Vec::new();
    emit_stmts(&mut code, &program.stmts, &ctx);
    let total_locals = u32::try_from(program.main_value_count + 3).expect("locals fit u32");
    encode_func_body(&[(total_locals, VAL_I64)], &code)
}

pub fn emit(program: &LowerProgram) -> Vec<u8> {
    let mut out = Vec::from(WASM_MAGIC);
    let overflow_msg = Trap::I64Overflow.text().as_bytes();
    let depth_msg = Trap::CallTooDeep.text().as_bytes();

    // Section 1: Types
    //   0: (i32, i32, i32, i32) -> (i32)   [fd_write]
    //   1: (i32) -> ()                     [proc_exit]
    //   2: () -> ()                        [trap_overflow, trap_call_too_deep, _start]
    //   3: (i64) -> ()                     [print_i64]
    //   4: (i64) -> (i64)                  [user functions]
    let mut types = Vec::new();
    leb_u32(&mut types, 5);
    types.extend_from_slice(&[0x60, 4, VAL_I32, VAL_I32, VAL_I32, VAL_I32, 1, VAL_I32]);
    types.extend_from_slice(&[0x60, 1, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 0, 0]);
    types.extend_from_slice(&[0x60, 1, VAL_I64, 0]);
    types.extend_from_slice(&[0x60, 1, VAL_I64, 1, VAL_I64]);
    write_section(&mut out, SEC_TYPE, &types);

    // Section 2: Imports
    let mut imports = Vec::new();
    leb_u32(&mut imports, 2);
    write_name(&mut imports, "wasi_snapshot_preview1");
    write_name(&mut imports, "fd_write");
    imports.extend_from_slice(&[0x00, 0]);
    write_name(&mut imports, "wasi_snapshot_preview1");
    write_name(&mut imports, "proc_exit");
    imports.extend_from_slice(&[0x00, 1]);
    write_section(&mut out, SEC_IMPORT, &imports);

    // Section 3: Functions
    let defined_count = 3 + program.funcs.len() + 1;
    let mut funcs = Vec::new();
    leb_u32(
        &mut funcs,
        u32::try_from(defined_count).expect("func count fits u32"),
    );
    funcs.extend_from_slice(&[2, 2, 3]); // trap_overflow, trap_call_too_deep, print_i64
    for _ in &program.funcs {
        funcs.push(4);
    }
    funcs.push(2); // _start
    write_section(&mut out, SEC_FUNCTION, &funcs);

    // Section 5: Memory (1 page)
    let mut mem = Vec::new();
    leb_u32(&mut mem, 1);
    mem.extend_from_slice(&[0x00, 1]);
    write_section(&mut out, SEC_MEMORY, &mem);

    // Section 6: Globals (global 0 = depth i32, globals 1.. = user i64s)
    let mut globals = Vec::new();
    leb_u32(
        &mut globals,
        GLOBAL_USER_BASE + u32::try_from(program.global_count).expect("globals fit u32"),
    );
    globals.push(VAL_I32);
    globals.push(0x01);
    i32_const(&mut globals, 0);
    globals.push(0x0b);
    for _ in 0..program.global_count {
        globals.push(VAL_I64);
        globals.push(0x01);
        i64_const(&mut globals, 0);
        globals.push(0x0b);
    }
    write_section(&mut out, SEC_GLOBAL, &globals);

    // Section 7: Exports
    let start_idx = FN_USER_BASE + u32::try_from(program.funcs.len()).expect("funcs fit u32");
    let mut exports = Vec::new();
    leb_u32(&mut exports, 2);
    write_name(&mut exports, "memory");
    exports.extend_from_slice(&[0x02, 0]);
    write_name(&mut exports, "_start");
    exports.push(0x00);
    leb_u32(&mut exports, start_idx);
    write_section(&mut out, SEC_EXPORT, &exports);

    // Section 10: Code
    let mut code = Vec::new();
    leb_u32(
        &mut code,
        u32::try_from(defined_count).expect("func count fits u32"),
    );
    code.extend_from_slice(&build_trap_fn(OVERFLOW_MSG_ADDR, Trap::I64Overflow));
    code.extend_from_slice(&build_trap_fn(DEPTH_MSG_ADDR, Trap::CallTooDeep));
    code.extend_from_slice(&build_print_i64());
    for func in &program.funcs {
        code.extend_from_slice(&build_user_func(func));
    }
    code.extend_from_slice(&build_start(program));
    write_section(&mut out, SEC_CODE, &code);

    // Section 11: Data (overflow at 0, call_too_deep at 32)
    let mut data = Vec::new();
    leb_u32(&mut data, 2);
    data.push(0x00);
    i32_const(&mut data, OVERFLOW_MSG_ADDR);
    data.push(0x0b);
    leb_u32(&mut data, u32::try_from(overflow_msg.len()).expect("msg fits u32"));
    data.extend_from_slice(overflow_msg);
    data.push(0x00);
    i32_const(&mut data, DEPTH_MSG_ADDR);
    data.push(0x0b);
    leb_u32(&mut data, u32::try_from(depth_msg.len()).expect("msg fits u32"));
    data.extend_from_slice(depth_msg);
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
            funcs: vec![],
            main_value_count: 0,
            stmts: vec![],
        };
        let bytes = emit(&prog);
        assert_eq!(&bytes[0..8], &WASM_MAGIC);
    }
}
