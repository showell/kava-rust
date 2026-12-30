use std::collections::BTreeMap;

use kava_lower::{LowerFunc, LowerProgram, ParamSlot};
use kava_vocab::{Id, Relation, Trap, DEPTH_LIMIT};

use crate::f64_print::{build_print_f64, F64_STATIC_LITERALS};
use crate::leb::{
    call, encode_func_body, global_get, global_set, i32_const, i64_const, leb_u32, write_name,
    write_section, SEC_CODE, SEC_DATA, SEC_EXPORT, SEC_FUNCTION, SEC_GLOBAL, SEC_IMPORT,
    SEC_MEMORY, SEC_TYPE, VAL_I32, VAL_I64, VOID, WASM_MAGIC,
};
use crate::routines::{
    build_alloc_bytes, build_array_push, build_print_fn, build_trap_fn, build_write_bytes, fn_trap,
    trap_msg_addr, ARRAY_HEADERS_BASE, ARRAY_HEADER_BYTES, EXTRA_DATA_BASE, FN_TRAP_BASE,
    FN_USER_BASE, GLOBAL_DEPTH, GLOBAL_USER_BASE,
};
use crate::stmt::{alloc_hoist_slots, emit_stmts, DataPool, EmitCtx};

fn build_user_func(
    func: &LowerFunc,
    data: &mut DataPool,
    expect_mids: [(u32, u32); 6],
    newline: (u32, u32),
) -> Vec<u8> {
    let mut local_var_locals = vec![0u32; func.local_count()];
    let mut array_param_locals = vec![0u32; func.array_param_count];
    for (pos, p) in func.params.iter().enumerate() {
        let widx = u32::try_from(pos).expect("param fits u32");
        match p {
            ParamSlot::Scalar(id) => local_var_locals[id.index()] = widx,
            ParamSlot::Array(id) => array_param_locals[id.index()] = widx,
        }
    }
    let mut next_local = u32::try_from(func.params.len()).expect("params fit u32");
    for (i, slot) in local_var_locals.iter_mut().enumerate() {
        let is_param = func
            .params
            .iter()
            .any(|p| matches!(p, ParamSlot::Scalar(id) if id.index() == i));
        if !is_param {
            *slot = next_local;
            next_local += 1;
        }
    }
    let val_base = next_local;
    let lhs_tmp = val_base + u32::try_from(func.value_count()).expect("locals fit u32");
    let extra_locals = (next_local - u32::try_from(func.params.len()).expect("params fit u32"))
        + u32::try_from(func.value_count() + 3).expect("locals fit u32");

    let first_i32 = u32::try_from(func.params.len()).expect("params fit u32") + extra_locals;
    let (hoist_slots, i32_count) = alloc_hoist_slots(&func.body, first_i32);

    let mut ctx = EmitCtx {
        val_base,
        lhs_tmp,
        rhs_tmp: lhs_tmp + 1,
        res_tmp: lhs_tmp + 2,
        array_param_locals,
        local_var_locals,
        hoist_slots,
        active_hoists: BTreeMap::new(),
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
    code.push(0x4b); // i32.gt_u: depth 1..=DEPTH_LIMIT allowed, > DEPTH_LIMIT traps
    code.push(0x04);
    code.push(VOID);
    call(&mut code, fn_trap(Trap::CallTooDeep));
    code.push(0x0b);

    emit_stmts(&mut code, &func.body, &mut ctx);

    if func.returns_value {
        code.push(0x00);
    } else {
        global_get(&mut code, GLOBAL_DEPTH);
        i32_const(&mut code, 1);
        code.push(0x6b);
        global_set(&mut code, GLOBAL_DEPTH);
    }

    if i32_count > 0 {
        encode_func_body(&[(extra_locals, VAL_I64), (i32_count, VAL_I32)], &code)
    } else {
        encode_func_body(&[(extra_locals, VAL_I64)], &code)
    }
}

fn build_start(
    program: &LowerProgram,
    data: &mut DataPool,
    expect_mids: [(u32, u32); 6],
    newline: (u32, u32),
) -> Vec<u8> {
    let lhs_tmp = u32::try_from(program.main_value_count()).expect("locals fit u32");
    let total_locals = u32::try_from(program.main_value_count() + 3).expect("locals fit u32");
    let (hoist_slots, i32_count) = alloc_hoist_slots(&program.stmts, total_locals);
    let mut ctx = EmitCtx {
        val_base: 0,
        lhs_tmp,
        rhs_tmp: lhs_tmp + 1,
        res_tmp: lhs_tmp + 2,
        array_param_locals: Vec::new(),
        local_var_locals: Vec::new(),
        hoist_slots,
        active_hoists: BTreeMap::new(),
        data,
        expect_mids,
        newline,
    };
    let mut code = Vec::new();
    emit_stmts(&mut code, &program.stmts, &mut ctx);
    if i32_count > 0 {
        encode_func_body(&[(total_locals, VAL_I64), (i32_count, VAL_I32)], &code)
    } else {
        encode_func_body(&[(total_locals, VAL_I64)], &code)
    }
}

pub(crate) fn emit(program: &LowerProgram) -> Vec<u8> {
    let mut out = Vec::from(WASM_MAGIC);
    let mut data_pool = DataPool::new(EXTRA_DATA_BASE);
    let expect_mids = Relation::ALL.map(|rel| data_pool.push(rel.expect_middle().as_bytes()));
    let newline = data_pool.push(b"\n");
    let heap_start = ARRAY_HEADERS_BASE
        + u32::try_from(program.array_count).expect("arrays fit u32") * ARRAY_HEADER_BYTES;

    // Fixed types:
    //   0: fd_write    (i32,i32,i32,i32)->i32
    //   1: proc_exit   (i32)->()
    //   2: ()->()      [traps, _start]
    //   3: write_bytes (i32,i32,i32)->()
    //   4: print       (i64,i32,i32)->()
    //   5: alloc_bytes (i32)->i32
    //   6: array_push  (i32,i32,i64)->()
    const FIRST_USER_TYPE: u32 = 7;
    let mut sigs: Vec<(usize, bool)> = Vec::new();
    let mut user_type_indices: Vec<u32> = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let key = (func.params.len(), func.returns_value);
        let idx = if let Some(pos) = sigs.iter().position(|s| *s == key) {
            pos
        } else {
            let pos = sigs.len();
            sigs.push(key);
            pos
        };
        user_type_indices.push(FIRST_USER_TYPE + u32::try_from(idx).expect("types fit u32"));
    }

    let mut types = Vec::new();
    leb_u32(
        &mut types,
        FIRST_USER_TYPE + u32::try_from(sigs.len()).expect("types fit u32"),
    );
    types.extend_from_slice(&[0x60, 4, VAL_I32, VAL_I32, VAL_I32, VAL_I32, 1, VAL_I32]);
    types.extend_from_slice(&[0x60, 1, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 0, 0]);
    types.extend_from_slice(&[0x60, 3, VAL_I32, VAL_I32, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 3, VAL_I64, VAL_I32, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 1, VAL_I32, 1, VAL_I32]);
    types.extend_from_slice(&[0x60, 3, VAL_I32, VAL_I32, VAL_I64, 0]);
    for (param_count, returns_value) in &sigs {
        types.push(0x60);
        leb_u32(&mut types, u32::try_from(*param_count).expect("params fit u32"));
        for _ in 0..*param_count {
            types.push(VAL_I64);
        }
        if *returns_value {
            types.push(1);
            types.push(VAL_I64);
        } else {
            types.push(0);
        }
    }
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

    let defined_count = Trap::ALL.len() + 6 + program.funcs.len() + 1;
    let mut funcs = Vec::new();
    leb_u32(
        &mut funcs,
        u32::try_from(defined_count).expect("func count fits u32"),
    );
    for _ in Trap::ALL {
        funcs.push(2);
    }
    funcs.push(3); // write_bytes
    funcs.push(4); // print_signed
    funcs.push(4); // print_unsigned
    funcs.push(5); // alloc_bytes
    funcs.push(6); // array_push
    funcs.push(4); // print_f64
    for &tidx in &user_type_indices {
        leb_u32(&mut funcs, tidx);
    }
    funcs.push(2); // _start
    write_section(&mut out, SEC_FUNCTION, &funcs);

    let initial_pages = heap_start.div_ceil(65536).max(1);
    let mut mem = Vec::new();
    leb_u32(&mut mem, 1);
    mem.push(0x00);
    leb_u32(&mut mem, initial_pages);
    write_section(&mut out, SEC_MEMORY, &mem);

    let mut globals = Vec::new();
    leb_u32(
        &mut globals,
        GLOBAL_USER_BASE + u32::try_from(program.global_count()).expect("globals fit u32"),
    );
    globals.push(VAL_I32); globals.push(0x01); i32_const(&mut globals, 0); globals.push(0x0b);
    globals.push(VAL_I32); globals.push(0x01); i32_const(&mut globals, heap_start); globals.push(0x0b);
    globals.push(VAL_I32); globals.push(0x01); i32_const(&mut globals, 0); globals.push(0x0b);
    for _ in 0..program.global_count() {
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
    leb_u32(
        &mut code,
        u32::try_from(defined_count).expect("func count fits u32"),
    );
    for trap in Trap::ALL {
        debug_assert_eq!(fn_trap(trap), FN_TRAP_BASE + trap.index() as u32);
        code.extend_from_slice(&build_trap_fn(trap));
    }
    code.extend_from_slice(&build_write_bytes());
    code.extend_from_slice(&build_print_fn(true));
    code.extend_from_slice(&build_print_fn(false));
    code.extend_from_slice(&build_alloc_bytes());
    code.extend_from_slice(&build_array_push());
    code.extend_from_slice(&build_print_f64());
    for func in &program.funcs {
        code.extend_from_slice(&build_user_func(func, &mut data_pool, expect_mids, newline));
    }
    code.extend_from_slice(&build_start(program, &mut data_pool, expect_mids, newline));
    write_section(&mut out, SEC_CODE, &code);

    let total_segs = Trap::ALL.len() + F64_STATIC_LITERALS.len() + data_pool.segments.len();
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
    for (addr, bytes) in F64_STATIC_LITERALS {
        data.push(0x00);
        i32_const(&mut data, addr);
        data.push(0x0b);
        leb_u32(&mut data, u32::try_from(bytes.len()).expect("seg fits u32"));
        data.extend_from_slice(bytes);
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
