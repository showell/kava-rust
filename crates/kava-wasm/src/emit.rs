use kava_lower::{Cond, LowerFunc, LowerProgram, Op, Stmt};
use kava_vocab::{Id, Trap, DEPTH_LIMIT};

use crate::leb::{
    call, encode_func_body, global_get, global_set, i32_const, i64_const, leb_u32, local_get,
    local_set, write_name, write_section, SEC_CODE, SEC_DATA, SEC_EXPORT, SEC_FUNCTION, SEC_GLOBAL,
    SEC_IMPORT, SEC_MEMORY, SEC_TYPE, VAL_I32, VAL_I64, VOID, WASM_MAGIC,
};
use crate::routines::{
    build_print_i64, build_trap_fn, DEPTH_MSG_ADDR, FN_PRINT_I64, FN_TRAP_DEPTH, FN_TRAP_OVERFLOW,
    FN_USER_BASE, OVERFLOW_MSG_ADDR,
};

// Global index 0 is the i32 recursion depth counter; user i64 globals follow at 1..
const GLOBAL_DEPTH: u32 = 0;
const GLOBAL_USER_BASE: u32 = 1;

struct EmitCtx {
    val_base: u32,
    lhs_tmp: u32,
    rhs_tmp: u32,
    res_tmp: u32,
}

fn emit_cond(code: &mut Vec<u8>, cond: &Cond, ctx: &EmitCtx) {
    match cond {
        Cond::LessI64(l, r) => {
            local_get(code, ctx.val_base + u32::try_from(l.index()).expect("local fits u32"));
            local_get(code, ctx.val_base + u32::try_from(r.index()).expect("local fits u32"));
            code.push(0x53); // i64.lt_s
        }
    }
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
                        local_get(code, 0);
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
                emit_cond(code, cond, ctx);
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
                emit_cond(code, cond, ctx);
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

fn build_user_func(func: &LowerFunc) -> Vec<u8> {
    let val_base = 1;
    let lhs_tmp = val_base + u32::try_from(func.value_count).expect("locals fit u32");
    let ctx = EmitCtx {
        val_base,
        lhs_tmp,
        rhs_tmp: lhs_tmp + 1,
        res_tmp: lhs_tmp + 2,
    };
    let mut code = Vec::new();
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

pub(crate) fn emit(program: &LowerProgram) -> Vec<u8> {
    let mut out = Vec::from(WASM_MAGIC);
    let overflow_msg = Trap::I64Overflow.text().as_bytes();
    let depth_msg = Trap::CallTooDeep.text().as_bytes();

    // Types: 0 fd_write, 1 proc_exit, 2 ()->(), 3 (i64)->(), 4 (i64)->i64
    let mut types = Vec::new();
    leb_u32(&mut types, 5);
    types.extend_from_slice(&[0x60, 4, VAL_I32, VAL_I32, VAL_I32, VAL_I32, 1, VAL_I32]);
    types.extend_from_slice(&[0x60, 1, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 0, 0]);
    types.extend_from_slice(&[0x60, 1, VAL_I64, 0]);
    types.extend_from_slice(&[0x60, 1, VAL_I64, 1, VAL_I64]);
    write_section(&mut out, SEC_TYPE, &types);

    let mut imports = Vec::new();
    leb_u32(&mut imports, 2);
    write_name(&mut imports, "wasi_snapshot_preview1");
    write_name(&mut imports, "fd_write");
    imports.extend_from_slice(&[0x00, 0]);
    write_name(&mut imports, "wasi_snapshot_preview1");
    write_name(&mut imports, "proc_exit");
    imports.extend_from_slice(&[0x00, 1]);
    write_section(&mut out, SEC_IMPORT, &imports);

    let defined_count = 3 + program.funcs.len() + 1;
    let mut funcs = Vec::new();
    leb_u32(&mut funcs, u32::try_from(defined_count).expect("func count fits u32"));
    funcs.extend_from_slice(&[2, 2, 3]);
    for _ in &program.funcs {
        funcs.push(4);
    }
    funcs.push(2);
    write_section(&mut out, SEC_FUNCTION, &funcs);

    let mut mem = Vec::new();
    leb_u32(&mut mem, 1);
    mem.extend_from_slice(&[0x00, 1]);
    write_section(&mut out, SEC_MEMORY, &mem);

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

    let start_idx = FN_USER_BASE + u32::try_from(program.funcs.len()).expect("funcs fit u32");
    let mut exports = Vec::new();
    leb_u32(&mut exports, 2);
    write_name(&mut exports, "memory");
    exports.extend_from_slice(&[0x02, 0]);
    write_name(&mut exports, "_start");
    exports.push(0x00);
    leb_u32(&mut exports, start_idx);
    write_section(&mut out, SEC_EXPORT, &exports);

    let mut code = Vec::new();
    leb_u32(&mut code, u32::try_from(defined_count).expect("func count fits u32"));
    code.extend_from_slice(&build_trap_fn(OVERFLOW_MSG_ADDR, Trap::I64Overflow));
    code.extend_from_slice(&build_trap_fn(DEPTH_MSG_ADDR, Trap::CallTooDeep));
    code.extend_from_slice(&build_print_i64());
    for func in &program.funcs {
        code.extend_from_slice(&build_user_func(func));
    }
    code.extend_from_slice(&build_start(program));
    write_section(&mut out, SEC_CODE, &code);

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
