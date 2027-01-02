use std::collections::BTreeMap;

use kava_lower::{
    ArrayRef, LowerFunc, LowerParam, LowerProgram, SlotArrayParamId, SlotGlobalId, SlotLocalId,
    SlotParamId, Stmt,
};
use kava_vocab::{Id, PrimaryMap, Relation, ScalarType, Trap, DEPTH_LIMIT, LINE_PREFIX, SLOT_STACK_BYTES};

use crate::f64_print::{build_f64_to_str, build_format_f64, build_print_f64};
use crate::leb::{
    call, encode_func_body, f64_const, global_get, global_set, i32_const, i64_const, leb_u32,
    local_get, local_set, write_name, write_section, SEC_CODE, SEC_DATA, SEC_EXPORT, SEC_FUNCTION,
    SEC_GLOBAL, SEC_IMPORT, SEC_MEMORY, SEC_TYPE, VAL_F64, VAL_I32, VAL_I64, VOID, WASM_MAGIC,
};
use crate::locals::allocate_value_slots;
use crate::routines::{
    build_alloc_bytes, build_array_clear, build_array_pop, build_array_push, build_flush_stdout,
    build_print_fn, build_print_str, build_trap_fn, build_write_bin_int, build_write_bytes,
    emit_trap_call, fn_trap, trap_msg_addr, ARRAY_HEADERS_BASE, ARRAY_HEADER_BYTES,
    F64_STATIC_LITERALS, FN_FLUSH_STDOUT, FN_TRAP_BASE, FN_USER_BASE, GLOBAL_DEPTH, GLOBAL_SP,
    GLOBAL_USER_BASE,
};
use crate::slot_routines::{build_slot_array_addr, build_slot_array_push};
use crate::loops::alloc_hoist_slots;
use crate::stmt::{emit_stmts, DataPool, EmitCtx};
use crate::string_routines::{
    build_alloc_string, build_int_to_str, build_str_concat, build_str_eq,
};

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FuncWasmStats {
    pub index: usize,
    pub body_bytes: usize,
    pub params: usize,
    pub returns: usize,
    pub local_vars: usize,
    pub ssa_values: usize,
    pub wasm_locals: usize,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct WasmStats {
    pub total_bytes: usize,
    pub type_bytes: usize,
    pub func_bytes: usize,
    pub global_bytes: usize,
    pub code_bytes: usize,
    pub data_bytes: usize,
    pub runtime_code_bytes: usize,
    pub start_bytes: usize,
    pub start_ssa_values: usize,
    pub start_wasm_locals: usize,
    pub funcs: Vec<FuncWasmStats>,
}

fn wasm_val_type(ty: ScalarType) -> u8 {
    if ty.is_f64() {
        VAL_F64
    } else {
        VAL_I64
    }
}

fn func_return_wasm_types(func: &LowerFunc) -> Vec<u8> {
    func.ret_tys.iter().copied().map(wasm_val_type).collect()
}

fn func_param_wasm_types(func: &LowerFunc) -> Vec<u8> {
    let mut tys: Vec<u8> = func
        .params
        .iter()
        .map(|p| match p {
            LowerParam::Scalar(id) => wasm_val_type(func.local_types[id.index()]),
            LowerParam::Array(_) | LowerParam::SlotArray(_) => VAL_I64,
            LowerParam::Slot(_) => VAL_I32,
        })
        .collect();
    if func.ret_slot_words.is_some() {
        tys.push(VAL_I32);
    }
    tys
}

#[derive(Copy, Clone)]
struct SharedStrings {
    expect_mids: [(u32, u32); 6],
    newline: (u32, u32),
    line_prefix: (u32, u32),
    space: (u32, u32),
}

struct SlotMemLayout<'a> {
    slot_global_addrs: &'a PrimaryMap<SlotGlobalId, u32>,
    slot_array_headers_base: u32,
    shadow_base: u32,
}

struct LocalLayout {
    val_locals: Vec<u32>,
    local_var_locals: Vec<u32>,
    array_param_locals: Vec<u32>,
    slot_param_locals: PrimaryMap<SlotParamId, u32>,
    slot_array_param_locals: PrimaryMap<SlotArrayParamId, u32>,
    slot_local_offsets: PrimaryMap<SlotLocalId, u32>,
    slot_fp_local: Option<u32>,
    sret_local: Option<u32>,
    slot_frame_bytes: u32,
    init_ptr_tmp: u32,
    hoist_slots: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    groups: Vec<(u32, u8)>,
}

struct ModuleEmitEnv<'a> {
    slot_mem: SlotMemLayout<'a>,
    enum_tables: &'a [Vec<String>],
    string_addrs: &'a [u32],
    strings: SharedStrings,
}

struct FuncLayoutSpec<'a> {
    params: &'a [LowerParam],
    local_types: &'a [ScalarType],
    array_param_count: usize,
    slot_local_words: &'a PrimaryMap<SlotLocalId, u32>,
    slot_param_count: usize,
    slot_array_param_count: usize,
    has_ret_slot: bool,
    value_types: &'a [ScalarType],
    stmts: &'a [Stmt],
}

impl LocalLayout {
    fn allocate(spec: &FuncLayoutSpec<'_>) -> Self {
        let mut local_var_locals = vec![0u32; spec.local_types.len()];
        let mut array_param_locals = vec![0u32; spec.array_param_count];
        let mut slot_param_locals: PrimaryMap<SlotParamId, u32> = PrimaryMap::new();
        for _ in 0..spec.slot_param_count {
            slot_param_locals.push(0);
        }
        let mut slot_array_param_locals: PrimaryMap<SlotArrayParamId, u32> = PrimaryMap::new();
        for _ in 0..spec.slot_array_param_count {
            slot_array_param_locals.push(0);
        }
        let mut is_param_local = vec![false; spec.local_types.len()];
        for (pos, p) in spec.params.iter().enumerate() {
            let widx = u32::try_from(pos).expect("param fits u32");
            match *p {
                LowerParam::Scalar(id) => {
                    local_var_locals[id.index()] = widx;
                    is_param_local[id.index()] = true;
                }
                LowerParam::Array(id) => array_param_locals[id.index()] = widx,
                LowerParam::Slot(id) => *slot_param_locals.get_mut(id) = widx,
                LowerParam::SlotArray(id) => *slot_array_param_locals.get_mut(id) = widx,
            }
        }
        let sret_local = spec
            .has_ret_slot
            .then(|| u32::try_from(spec.params.len()).expect("sret fits u32"));
        let param_total = spec.params.len() + usize::from(spec.has_ret_slot);

        let mut slot_local_offsets: PrimaryMap<SlotLocalId, u32> = PrimaryMap::new();
        let mut slot_frame_bytes = 0u32;
        for (_, &words) in spec.slot_local_words.iter() {
            slot_local_offsets.push(slot_frame_bytes);
            slot_frame_bytes = u32::try_from(u64::from(slot_frame_bytes) + u64::from(words) * 8)
                .expect("slot frame bytes fit u32");
        }

        let mut next_local = u32::try_from(param_total).expect("params fit u32");
        let val_slots = allocate_value_slots(spec.value_types, spec.stmts);
        let mut val_locals = vec![u32::MAX; spec.value_types.len()];

        // Group extra locals by Wasm type: VAL_I64, then VAL_F64, then VAL_I32.
        let i64_start = next_local;
        for (i, &ty) in spec.local_types.iter().enumerate() {
            if !is_param_local[i] && !ty.is_f64() {
                local_var_locals[i] = next_local;
                next_local += 1;
            }
        }
        let i64_val_base = next_local;
        next_local += val_slots.i64_count;
        let n_i64 = next_local - i64_start;

        let f64_start = next_local;
        for (i, &ty) in spec.local_types.iter().enumerate() {
            if !is_param_local[i] && ty.is_f64() {
                local_var_locals[i] = next_local;
                next_local += 1;
            }
        }
        let f64_val_base = next_local;
        next_local += val_slots.f64_count;
        let n_f64 = next_local - f64_start;

        for (i, (&ty, &slot)) in spec.value_types.iter().zip(&val_slots.slot_of).enumerate() {
            if slot != u32::MAX {
                val_locals[i] = if ty.is_f64() {
                    f64_val_base + slot
                } else {
                    i64_val_base + slot
                };
            }
        }

        let init_ptr_tmp = next_local;
        let mut i32_cursor = init_ptr_tmp + 1;
        let slot_fp_local = if slot_frame_bytes > 0 {
            let loc = i32_cursor;
            i32_cursor += 1;
            Some(loc)
        } else {
            None
        };
        let (hoist_slots, hoist_i32) = alloc_hoist_slots(spec.stmts, i32_cursor);
        let n_i32 = (i32_cursor - init_ptr_tmp) + hoist_i32;

        let mut groups = Vec::new();
        if n_i64 > 0 {
            groups.push((n_i64, VAL_I64));
        }
        if n_f64 > 0 {
            groups.push((n_f64, VAL_F64));
        }
        if n_i32 > 0 {
            groups.push((n_i32, VAL_I32));
        }

        Self {
            val_locals,
            local_var_locals,
            array_param_locals,
            slot_param_locals,
            slot_array_param_locals,
            slot_local_offsets,
            slot_fp_local,
            sret_local,
            slot_frame_bytes,
            init_ptr_tmp,
            hoist_slots,
            groups,
        }
    }

    fn into_ctx<'a>(
        self,
        val_types: &'a [ScalarType],
        env: &ModuleEmitEnv<'a>,
        data: &'a mut DataPool,
        flush_on_return: bool,
    ) -> (EmitCtx<'a>, Vec<(u32, u8)>) {
        let ctx = EmitCtx {
            val_locals: self.val_locals,
            val_types,
            init_ptr_tmp: self.init_ptr_tmp,
            array_param_locals: self.array_param_locals,
            local_var_locals: self.local_var_locals,
            slot_global_addrs: env.slot_mem.slot_global_addrs,
            slot_array_headers_base: env.slot_mem.slot_array_headers_base,
            slot_local_offsets: self.slot_local_offsets,
            slot_param_locals: self.slot_param_locals,
            slot_array_param_locals: self.slot_array_param_locals,
            slot_fp_local: self.slot_fp_local.unwrap_or(0),
            sret_local: self.sret_local.unwrap_or(0),
            slot_frame_bytes: self.slot_frame_bytes,
            hoist_slots: self.hoist_slots,
            active_hoists: BTreeMap::new(),
            index_vars: BTreeMap::new(),
            data,
            enum_tables: env.enum_tables,
            string_addrs: env.string_addrs,
            expect_mids: env.strings.expect_mids,
            newline: env.strings.newline,
            line_prefix: env.strings.line_prefix,
            space: env.strings.space,
            flush_on_return,
        };
        (ctx, self.groups)
    }
}

fn count_declared_locals(groups: &[(u32, u8)]) -> usize {
    groups.iter().map(|(n, _)| *n as usize).sum()
}

fn build_user_func(
    func: &LowerFunc,
    env: &ModuleEmitEnv<'_>,
    data: &mut DataPool,
    is_exported: bool,
) -> (Vec<u8>, usize) {
    let layout = LocalLayout::allocate(&FuncLayoutSpec {
        params: &func.params,
        local_types: &func.local_types,
        array_param_count: func.array_param_count,
        slot_local_words: &func.slot_local_words,
        slot_param_count: func.slot_param_words.len(),
        slot_array_param_count: func.slot_array_param_layouts.len(),
        has_ret_slot: func.ret_slot_words.is_some(),
        value_types: &func.value_types,
        stmts: &func.body,
    });
    let declared_locals = count_declared_locals(&layout.groups);
    let frame_bytes = layout.slot_frame_bytes;
    let slot_fp_local = layout.slot_fp_local;
    let (mut ctx, groups) = layout.into_ctx(&func.value_types, env, data, is_exported);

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
    emit_trap_call(&mut code, Trap::CallTooDeep);
    code.push(0x0b);

    if let Some(fp) = slot_fp_local {
        // Guard shadow stack overflow: `(GLOBAL_SP - shadow_base) < frame_bytes` -> CallTooDeep.
        global_get(&mut code, GLOBAL_SP);
        i32_const(&mut code, env.slot_mem.shadow_base);
        code.push(0x6b); // i32.sub
        i32_const(&mut code, frame_bytes);
        code.push(0x49); // i32.lt_u
        code.push(0x04);
        code.push(VOID);
        emit_trap_call(&mut code, Trap::CallTooDeep);
        code.push(0x0b);

        global_get(&mut code, GLOBAL_SP);
        i32_const(&mut code, frame_bytes);
        code.push(0x6b); // i32.sub
        local_set(&mut code, fp);
        local_get(&mut code, fp);
        global_set(&mut code, GLOBAL_SP);
        // Zero-initialize local slot frame.
        local_get(&mut code, fp);
        i32_const(&mut code, 0);
        i32_const(&mut code, frame_bytes);
        code.extend_from_slice(&[0xfc, 0x0b, 0x00]); // memory.fill
    }

    emit_stmts(&mut code, &func.body, &mut ctx);

    if !func.ret_tys.is_empty() || func.ret_slot_words.is_some() {
        code.push(0x00);
    } else {
        global_get(&mut code, GLOBAL_DEPTH);
        i32_const(&mut code, 1);
        code.push(0x6b);
        global_set(&mut code, GLOBAL_DEPTH);
        if frame_bytes > 0 {
            global_get(&mut code, GLOBAL_SP);
            i32_const(&mut code, frame_bytes);
            code.push(0x6a); // i32.add
            global_set(&mut code, GLOBAL_SP);
        }
        if is_exported {
            call(&mut code, FN_FLUSH_STDOUT);
        }
    }

    (encode_func_body(&groups, &code), declared_locals)
}

fn build_start(
    program: &LowerProgram,
    env: &ModuleEmitEnv<'_>,
    data: &mut DataPool,
) -> (Vec<u8>, usize) {
    let empty_slots: PrimaryMap<SlotLocalId, u32> = PrimaryMap::new();
    let layout = LocalLayout::allocate(&FuncLayoutSpec {
        params: &[],
        local_types: &[],
        array_param_count: 0,
        slot_local_words: &empty_slots,
        slot_param_count: 0,
        slot_array_param_count: 0,
        has_ret_slot: false,
        value_types: &program.main_value_types,
        stmts: &program.stmts,
    });
    let declared_locals = count_declared_locals(&layout.groups);
    let (mut ctx, groups) = layout.into_ctx(&program.main_value_types, env, data, false);
    let mut code = Vec::new();
    emit_stmts(&mut code, &program.stmts, &mut ctx);
    call(&mut code, FN_FLUSH_STDOUT);
    (encode_func_body(&groups, &code), declared_locals)
}

fn push_data_segment(data: &mut Vec<u8>, addr: u32, bytes: &[u8]) {
    data.push(0x00);
    i32_const(data, addr);
    data.push(0x0b);
    leb_u32(data, u32::try_from(bytes.len()).expect("segment fits u32"));
    data.extend_from_slice(bytes);
}

pub(crate) fn emit_with_stats(program: &LowerProgram) -> (Vec<u8>, WasmStats) {
    let mut out = Vec::from(WASM_MAGIC);
    let slot_array_headers_base = ARRAY_HEADERS_BASE
        + u32::try_from(program.array_count).expect("arrays fit u32") * ARRAY_HEADER_BYTES;
    let slot_globals_start = (slot_array_headers_base
        + u32::try_from(program.slot_array_layouts.len()).expect("slot arrays fit u32")
            * ARRAY_HEADER_BYTES
        + 7)
        & !7;
    let mut slot_global_addrs: PrimaryMap<SlotGlobalId, u32> = PrimaryMap::new();
    let mut cur_addr = slot_globals_start;
    for (_, &words) in program.slot_global_words.iter() {
        slot_global_addrs.push(cur_addr);
        cur_addr = u32::try_from(u64::from(cur_addr) + u64::from(words) * 8)
            .expect("slot globals fit u32");
    }
    let shadow_base = cur_addr;
    let shadow_size: u32 = if program.uses_slot_stack() {
        u32::try_from(SLOT_STACK_BYTES).expect("SLOT_STACK_BYTES fits u32")
    } else {
        0
    };
    let shadow_top =
        u32::try_from(u64::from(shadow_base) + u64::from(shadow_size)).expect("shadow stack fits u32");
    let slot_mem = SlotMemLayout {
        slot_global_addrs: &slot_global_addrs,
        slot_array_headers_base,
        shadow_base,
    };
    let mut data_pool = DataPool::new(shadow_top);
    let strings = SharedStrings {
        expect_mids: Relation::ALL.map(|rel| data_pool.push(rel.expect_middle().as_bytes())),
        newline: data_pool.push(b"\n"),
        line_prefix: data_pool.push(LINE_PREFIX.as_bytes()),
        space: data_pool.push(b" "),
    };
    let string_addrs: Vec<u32> = program
        .strings
        .iter()
        .map(|s| data_pool.push_length_prefixed(s))
        .collect();
    let emit_env = ModuleEmitEnv {
        slot_mem,
        enum_tables: &program.enum_tables,
        string_addrs: &string_addrs,
        strings,
    };

    // Fixed types:
    //   0: fd_write        (i32,i32,i32,i32)->i32
    //   1: proc_exit       (i32)->()
    //   2: ()->()          [traps, _start]
    //   3: write_bytes     (i32,i32,i32)->()
    //   4: print           (i64,i32,i32)->()
    //   5: alloc_bytes     (i32)->i32
    //   6: array_push      (i32,i32,i64)->()
    //   7: str_eq          (i64,i64)->i32
    //   8: format_f64      (i64)->()
    //   9: alloc_string    (i32,i32)->i64
    //  10: str_concat      (i64,i64)->i64
    //  11: int_to_str      (i64,i32)->i64
    //  12: f64_to_str      (i64)->i64
    //  13: array_clear     (i32,i32)->()
    //  14: slot_array_push (i32,i32,i32,i32)->()
    //  15: slot_array_addr (i32,i32,i64,i32)->i32
    const FIRST_USER_TYPE: u32 = 16;
    let mut sigs: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut user_type_indices: Vec<u32> = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let key = (func_param_wasm_types(func), func_return_wasm_types(func));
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
    types.extend_from_slice(&[0x60, 2, VAL_I64, VAL_I64, 1, VAL_I32]);
    types.extend_from_slice(&[0x60, 1, VAL_I64, 0]);
    types.extend_from_slice(&[0x60, 2, VAL_I32, VAL_I32, 1, VAL_I64]);
    types.extend_from_slice(&[0x60, 2, VAL_I64, VAL_I64, 1, VAL_I64]);
    types.extend_from_slice(&[0x60, 2, VAL_I64, VAL_I32, 1, VAL_I64]);
    types.extend_from_slice(&[0x60, 1, VAL_I64, 1, VAL_I64]);
    types.extend_from_slice(&[0x60, 2, VAL_I32, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 4, VAL_I32, VAL_I32, VAL_I32, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 4, VAL_I32, VAL_I32, VAL_I64, VAL_I32, 1, VAL_I32]);
    for (param_tys, ret_tys) in &sigs {
        types.push(0x60);
        leb_u32(
            &mut types,
            u32::try_from(param_tys.len()).expect("params fit u32"),
        );
        types.extend_from_slice(param_tys);
        leb_u32(
            &mut types,
            u32::try_from(ret_tys.len()).expect("returns fit u32"),
        );
        types.extend_from_slice(ret_tys);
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

    let defined_count = Trap::ALL.len() + 20 + program.funcs.len() + 1;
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
    funcs.push(8); // format_f64
    funcs.push(4); // print_f64
    funcs.push(4); // print_str
    funcs.push(7); // str_eq
    funcs.push(9); // alloc_string
    funcs.push(10); // str_concat
    funcs.push(11); // int_to_str
    funcs.push(12); // f64_to_str
    funcs.push(3); // array_pop
    funcs.push(13); // array_clear
    funcs.push(2); // flush_stdout
    funcs.push(8); // write_u8
    funcs.push(8); // write_u32
    funcs.push(14); // slot_array_push
    funcs.push(15); // slot_array_addr
    for &tidx in &user_type_indices {
        leb_u32(&mut funcs, tidx);
    }
    funcs.push(2); // _start
    write_section(&mut out, SEC_FUNCTION, &funcs);

    // Build code first so `data_pool` finishes growing before sizing `heap_start`.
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
    code.extend_from_slice(&build_format_f64());
    code.extend_from_slice(&build_print_f64());
    code.extend_from_slice(&build_print_str());
    code.extend_from_slice(&build_str_eq());
    code.extend_from_slice(&build_alloc_string());
    code.extend_from_slice(&build_str_concat());
    code.extend_from_slice(&build_int_to_str());
    code.extend_from_slice(&build_f64_to_str());
    code.extend_from_slice(&build_array_pop());
    code.extend_from_slice(&build_array_clear());
    code.extend_from_slice(&build_flush_stdout());
    code.extend_from_slice(&build_write_bin_int(1));
    code.extend_from_slice(&build_write_bin_int(4));
    code.extend_from_slice(&build_slot_array_push());
    code.extend_from_slice(&build_slot_array_addr());
    let runtime_code_bytes = code.len();
    let mut func_stats = Vec::with_capacity(program.funcs.len());
    for (idx, func) in program.funcs.iter().enumerate() {
        let cur_id = kava_lower::FuncId::from_index(idx);
        let is_exported = program.exports.iter().any(|(_, fid)| *fid == cur_id);
        let (body, declared_locals) = build_user_func(func, &emit_env, &mut data_pool, is_exported);
        func_stats.push(FuncWasmStats {
            index: idx,
            body_bytes: body.len(),
            params: func.params.len() + usize::from(func.ret_slot_words.is_some()),
            returns: func.ret_tys.len(),
            local_vars: func.local_types.len(),
            ssa_values: func.value_types.len(),
            wasm_locals: declared_locals,
        });
        code.extend_from_slice(&body);
    }
    let (start_body, start_wasm_locals) = build_start(program, &emit_env, &mut data_pool);
    let start_bytes = start_body.len();
    code.extend_from_slice(&start_body);

    let heap_start = u32::try_from(u64::from(data_pool.end_addr()) + 7).expect("heap fits u32") & !7;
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
    // Global 0: call depth (i32)
    globals.push(VAL_I32);
    globals.push(0x01);
    i32_const(&mut globals, 0);
    globals.push(0x0b);
    // Global 1: heap bump pointer (i32)
    globals.push(VAL_I32);
    globals.push(0x01);
    i32_const(&mut globals, heap_start);
    globals.push(0x0b);
    // Global 2: logical heap bytes used (i32)
    globals.push(VAL_I32);
    globals.push(0x01);
    i32_const(&mut globals, 0);
    globals.push(0x0b);
    // Global 3: buffered stdout cursor (i32)
    globals.push(VAL_I32);
    globals.push(0x01);
    i32_const(&mut globals, 0);
    globals.push(0x0b);
    // Global 4: slot shadow stack pointer (i32)
    globals.push(VAL_I32);
    globals.push(0x01);
    i32_const(&mut globals, shadow_top);
    globals.push(0x0b);
    for &ty in &program.global_types {
        if ty.is_f64() {
            globals.push(VAL_F64);
            globals.push(0x01);
            f64_const(&mut globals, 0);
            globals.push(0x0b);
        } else {
            globals.push(VAL_I64);
            globals.push(0x01);
            i64_const(&mut globals, 0);
            globals.push(0x0b);
        }
    }
    write_section(&mut out, SEC_GLOBAL, &globals);

    let start_idx = FN_USER_BASE + u32::try_from(program.funcs.len()).expect("funcs fit u32");
    let mut exports = Vec::new();
    leb_u32(
        &mut exports,
        2 + u32::try_from(program.exports.len()).expect("exports fit u32"),
    );
    write_name(&mut exports, "memory");
    exports.extend_from_slice(&[0x02, 0]);
    write_name(&mut exports, "_start");
    exports.push(0x00);
    leb_u32(&mut exports, start_idx);
    for (name, fid) in &program.exports {
        write_name(&mut exports, name);
        exports.push(0x00);
        leb_u32(
            &mut exports,
            FN_USER_BASE + u32::try_from(fid.index()).expect("func id fits u32"),
        );
    }
    write_section(&mut out, SEC_EXPORT, &exports);

    write_section(&mut out, SEC_CODE, &code);

    let pool_seg = usize::from(!data_pool.bytes().is_empty());
    let total_segs = Trap::ALL.len() + F64_STATIC_LITERALS.len() + pool_seg;
    let mut data = Vec::new();
    leb_u32(&mut data, u32::try_from(total_segs).expect("segs fit u32"));
    for trap in Trap::ALL {
        push_data_segment(&mut data, trap_msg_addr(trap), trap.text().as_bytes());
    }
    for (addr, bytes) in F64_STATIC_LITERALS {
        push_data_segment(&mut data, addr, bytes);
    }
    if !data_pool.bytes().is_empty() {
        push_data_segment(&mut data, data_pool.base_addr(), data_pool.bytes());
    }
    write_section(&mut out, SEC_DATA, &data);

    let stats = WasmStats {
        total_bytes: out.len(),
        type_bytes: types.len(),
        func_bytes: funcs.len(),
        global_bytes: globals.len(),
        code_bytes: code.len(),
        data_bytes: data.len(),
        runtime_code_bytes,
        start_bytes,
        start_ssa_values: program.main_value_types.len(),
        start_wasm_locals,
        funcs: func_stats,
    };
    (out, stats)
}
