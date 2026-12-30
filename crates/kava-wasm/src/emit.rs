use kava_lower::{Cond, LowerFunc, LowerProgram, Op, Stmt};
use kava_vocab::{expect_prefix, Id, Relation, Trap, DEPTH_LIMIT};

use crate::arith::{compare_opcode, emit_binary};
use crate::leb::{
    call, encode_func_body, global_get, global_set, i32_const, i64_const, leb_u32, local_get,
    local_set, write_name, write_section, SEC_CODE, SEC_DATA, SEC_EXPORT, SEC_FUNCTION, SEC_GLOBAL,
    SEC_IMPORT, SEC_MEMORY, SEC_TYPE, VAL_I32, VAL_I64, VOID, WASM_MAGIC,
};
use crate::routines::{
    build_print_fn, build_trap_fn, build_write_bytes, fn_print, fn_trap, trap_msg_addr,
    EXTRA_DATA_BASE, FN_PROC_EXIT, FN_TRAP_BASE, FN_USER_BASE, FN_WRITE_BYTES,
};

const GLOBAL_DEPTH: u32 = 0;
const GLOBAL_USER_BASE: u32 = 1;

struct DataPool {
    next_addr: u32,
    segments: Vec<(u32, Vec<u8>)>,
}

impl DataPool {
    fn new(start: u32) -> Self {
        Self {
            next_addr: start,
            segments: Vec::new(),
        }
    }

    fn push(&mut self, bytes: &[u8]) -> (u32, u32) {
        let addr = self.next_addr;
        let len = u32::try_from(bytes.len()).expect("data fits u32");
        self.segments.push((addr, bytes.to_vec()));
        self.next_addr = self.next_addr.checked_add(len).expect("data fits u32");
        (addr, len)
    }
}

struct EmitCtx<'a> {
    val_base: u32,
    lhs_tmp: u32,
    rhs_tmp: u32,
    res_tmp: u32,
    data: &'a mut DataPool,
    expect_mids: [(u32, u32); 6],
    newline: (u32, u32),
}

fn emit_cond(code: &mut Vec<u8>, cond: &Cond, ctx: &EmitCtx<'_>) {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            local_get(code, ctx.val_base + u32::try_from(left.index()).expect("local fits u32"));
            local_get(code, ctx.val_base + u32::try_from(right.index()).expect("local fits u32"));
            code.push(compare_opcode(*rel, *ty));
        }
    }
}

fn emit_stmts(code: &mut Vec<u8>, stmts: &[Stmt], ctx: &mut EmitCtx<'_>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(id, op) => {
                let dst = ctx.val_base + u32::try_from(id.index()).expect("local id fits u32");
                match op {
                    Op::ConstBits(bits) => {
                        i64_const(code, *bits as i64);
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
                    Op::Binary {
                        op,
                        ty,
                        left,
                        right,
                    } => {
                        let li = ctx.val_base + u32::try_from(left.index()).expect("local fits u32");
                        let ri = ctx.val_base + u32::try_from(right.index()).expect("local fits u32");
                        emit_binary(code, *op, *ty, dst, li, ri, ctx.lhs_tmp, ctx.rhs_tmp, ctx.res_tmp);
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
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                emit_cond(code, cond, ctx);
                code.push(0x04);
                code.push(VOID);
                emit_stmts(code, then_stmts, ctx);
                code.push(0x05);
                emit_stmts(code, else_stmts, ctx);
                code.push(0x0b);
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
            } => {
                code.push(0x02);
                code.push(VOID);
                code.push(0x03);
                code.push(VOID);
                emit_stmts(code, cond_stmts, ctx);
                emit_cond(code, cond, ctx);
                code.push(0x45);
                code.push(0x0d);
                leb_u32(code, 1);
                emit_stmts(code, body, ctx);
                code.push(0x0c);
                leb_u32(code, 0);
                code.push(0x0b);
                code.push(0x0b);
            }
            Stmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                let li = ctx.val_base + u32::try_from(left.index()).expect("local fits u32");
                let ri = ctx.val_base + u32::try_from(right.index()).expect("local fits u32");
                local_get(code, li);
                local_get(code, ri);
                code.push(compare_opcode(*rel, *ty));
                code.push(0x45);
                code.push(0x04);
                code.push(VOID);
                let prefix = expect_prefix(*line, *column);
                let (paddr, plen) = ctx.data.push(prefix.as_bytes());
                i32_const(code, paddr);
                i32_const(code, plen);
                i32_const(code, 2);
                call(code, FN_WRITE_BYTES);
                local_get(code, li);
                i32_const(code, 2);
                i32_const(code, 0);
                call(code, fn_print(*ty));
                let mid = ctx.expect_mids[rel.index()];
                i32_const(code, mid.0);
                i32_const(code, mid.1);
                i32_const(code, 2);
                call(code, FN_WRITE_BYTES);
                local_get(code, ri);
                i32_const(code, 2);
                i32_const(code, 0);
                call(code, fn_print(*ty));
                i32_const(code, ctx.newline.0);
                i32_const(code, ctx.newline.1);
                i32_const(code, 2);
                call(code, FN_WRITE_BYTES);
                i32_const(code, 1);
                call(code, FN_PROC_EXIT);
                code.push(0x00);
                code.push(0x0b);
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
            Stmt::Print { ty, value } => {
                local_get(
                    code,
                    ctx.val_base + u32::try_from(value.index()).expect("local fits u32"),
                );
                i32_const(code, 1);
                i32_const(code, 1);
                call(code, fn_print(*ty));
            }
        }
    }
}

fn build_user_func(
    func: &LowerFunc,
    data: &mut DataPool,
    expect_mids: [(u32, u32); 6],
    newline: (u32, u32),
) -> Vec<u8> {
    let val_base = 1;
    let lhs_tmp = val_base + u32::try_from(func.value_count).expect("locals fit u32");
    let mut ctx = EmitCtx {
        val_base,
        lhs_tmp,
        rhs_tmp: lhs_tmp + 1,
        res_tmp: lhs_tmp + 2,
        data,
        expect_mids,
        newline,
    };
    let mut code = Vec::new();
    global_get(&mut code, GLOBAL_DEPTH);
    i32_const(&mut code, 1);
    code.push(0x6a);
    global_set(&mut code, GLOBAL_DEPTH);
    global_get(&mut code, GLOBAL_DEPTH);
    i32_const(&mut code, DEPTH_LIMIT);
    code.push(0x4f);
    code.push(0x04);
    code.push(VOID);
    call(&mut code, fn_trap(Trap::CallTooDeep));
    code.push(0x0b);

    emit_stmts(&mut code, &func.body, &mut ctx);

    global_get(&mut code, GLOBAL_DEPTH);
    i32_const(&mut code, 1);
    code.push(0x6b);
    global_set(&mut code, GLOBAL_DEPTH);
    local_get(
        &mut code,
        val_base + u32::try_from(func.ret.index()).expect("local fits u32"),
    );

    let extra_locals = u32::try_from(func.value_count + 3).expect("locals fit u32");
    encode_func_body(&[(extra_locals, VAL_I64)], &code)
}

fn build_start(
    program: &LowerProgram,
    data: &mut DataPool,
    expect_mids: [(u32, u32); 6],
    newline: (u32, u32),
) -> Vec<u8> {
    let lhs_tmp = u32::try_from(program.main_value_count).expect("locals fit u32");
    let mut ctx = EmitCtx {
        val_base: 0,
        lhs_tmp,
        rhs_tmp: lhs_tmp + 1,
        res_tmp: lhs_tmp + 2,
        data,
        expect_mids,
        newline,
    };
    let mut code = Vec::new();
    emit_stmts(&mut code, &program.stmts, &mut ctx);
    let total_locals = u32::try_from(program.main_value_count + 3).expect("locals fit u32");
    encode_func_body(&[(total_locals, VAL_I64)], &code)
}

pub(crate) fn emit(program: &LowerProgram) -> Vec<u8> {
    let mut out = Vec::from(WASM_MAGIC);
    let mut data_pool = DataPool::new(EXTRA_DATA_BASE);
    let expect_mids = Relation::ALL.map(|rel| data_pool.push(rel.expect_middle().as_bytes()));
    let newline = data_pool.push(b"\n");

    let mut types = Vec::new();
    leb_u32(&mut types, 6);
    types.extend_from_slice(&[0x60, 4, VAL_I32, VAL_I32, VAL_I32, VAL_I32, 1, VAL_I32]);
    types.extend_from_slice(&[0x60, 1, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 0, 0]);
    types.extend_from_slice(&[0x60, 3, VAL_I32, VAL_I32, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 3, VAL_I64, VAL_I32, VAL_I32, 0]);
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

    let defined_count = Trap::ALL.len() + 3 + program.funcs.len() + 1;
    let mut funcs = Vec::new();
    leb_u32(&mut funcs, u32::try_from(defined_count).expect("func count fits u32"));
    for _ in Trap::ALL {
        funcs.push(2);
    }
    funcs.push(3);
    funcs.push(4);
    funcs.push(4);
    for _ in &program.funcs {
        funcs.push(5);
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
    for trap in Trap::ALL {
        debug_assert_eq!(fn_trap(trap), FN_TRAP_BASE + trap.index() as u32);
        code.extend_from_slice(&build_trap_fn(trap));
    }
    code.extend_from_slice(&build_write_bytes());
    code.extend_from_slice(&build_print_fn(true));
    code.extend_from_slice(&build_print_fn(false));
    for func in &program.funcs {
        code.extend_from_slice(&build_user_func(func, &mut data_pool, expect_mids, newline));
    }
    code.extend_from_slice(&build_start(program, &mut data_pool, expect_mids, newline));
    write_section(&mut out, SEC_CODE, &code);

    let total_segs = Trap::ALL.len() + data_pool.segments.len();
    let mut data = Vec::new();
    leb_u32(&mut data, u32::try_from(total_segs).expect("segs fit u32"));
    for trap in Trap::ALL {
        let msg = trap.text().as_bytes();
        data.push(0x00);
        i32_const(&mut data, trap_msg_addr(trap));
        data.push(0x0b);
        leb_u32(&mut data, u32::try_from(msg.len()).expect("msg fits u32"));
        data.extend_from_slice(msg);
    }
    for (addr, bytes) in data_pool.segments {
        data.push(0x00);
        i32_const(&mut data, addr);
        data.push(0x0b);
        leb_u32(&mut data, u32::try_from(bytes.len()).expect("seg fits u32"));
        data.extend_from_slice(&bytes);
    }
    write_section(&mut out, SEC_DATA, &data);

    out
}
