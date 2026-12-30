use std::collections::BTreeMap;

use kava_lower::{
    ArrayRef, BoundsCheck, Cond, LowerArg, LowerFunc, LowerProgram, Op, ParamSlot, Stmt, Var,
};
use kava_vocab::{
    expect_prefix, F64Op, Id, Relation, Rounding, ScalarType, Trap, DEPTH_LIMIT, HEAP_BUDGET,
};

use crate::arith::{compare_opcode, emit_binary};
use crate::f64_print::{build_print_f64, F64_STATIC_LITERALS};
use crate::leb::{
    call, encode_func_body, global_get, global_set, i32_const, i32_store, i64_const, leb_u32,
    local_get, local_set, write_name, write_section, SEC_CODE, SEC_DATA, SEC_EXPORT, SEC_FUNCTION,
    SEC_GLOBAL, SEC_IMPORT, SEC_MEMORY, SEC_TYPE, VAL_I32, VAL_I64, VOID, WASM_MAGIC,
};
use crate::routines::{
    build_alloc_bytes, build_array_push, build_print_fn, build_trap_fn, build_write_bytes,
    emit_elem_load, emit_elem_store, fn_print, fn_trap, i32_load, trap_msg_addr,
    ARRAY_HEADERS_BASE, ARRAY_HEADER_BYTES, EXTRA_DATA_BASE, FN_ALLOC_BYTES, FN_ARRAY_PUSH,
    FN_PROC_EXIT, FN_TRAP_BASE, FN_USER_BASE, FN_WRITE_BYTES, GLOBAL_DEPTH, GLOBAL_HEAP_USED,
    GLOBAL_USER_BASE,
};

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
        debug_assert!(self.next_addr <= ARRAY_HEADERS_BASE, "static data overflowed header region");
        (addr, len)
    }
}

struct EmitCtx<'a> {
    val_base: u32,
    lhs_tmp: u32,
    rhs_tmp: u32,
    res_tmp: u32,
    // Maps ArrayParamId.index() -> Wasm local index (stored as i64 header address)
    array_param_locals: Vec<u32>,
    // Maps LocalId.index() -> Wasm local index (i64)
    local_var_locals: Vec<u32>,
    // Preallocated i32 locals (ptr, optional len) for arrays hoisted out of stable loops.
    hoist_slots: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    // Currently live hoisted arrays inside enclosing stable loops.
    active_hoists: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    data: &'a mut DataPool,
    expect_mids: [(u32, u32); 6],
    newline: (u32, u32),
}

fn collect_hoist_needs(stmts: &[Stmt], out: &mut BTreeMap<ArrayRef, bool>) {
    for stmt in stmts {
        match stmt {
            Stmt::While {
                cond_stmts,
                body,
                facts,
                ..
            } => {
                for u in &facts.stable_arrays {
                    let entry = out.entry(u.array).or_insert(false);
                    *entry = *entry || u.needs_len;
                }
                collect_hoist_needs(cond_stmts, out);
                collect_hoist_needs(body, out);
            }
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            }
            | Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                collect_hoist_needs(then_stmts, out);
                collect_hoist_needs(else_stmts, out);
            }
            _ => {}
        }
    }
}

fn alloc_hoist_slots(
    stmts: &[Stmt],
    first_i32_local: u32,
) -> (BTreeMap<ArrayRef, (u32, Option<u32>)>, u32) {
    let mut needs = BTreeMap::new();
    collect_hoist_needs(stmts, &mut needs);
    let mut next = first_i32_local;
    let mut slots = BTreeMap::new();
    for (arr, needs_len) in needs {
        let ptr_loc = next;
        next += 1;
        let len_loc = if needs_len {
            let l = next;
            next += 1;
            Some(l)
        } else {
            None
        };
        slots.insert(arr, (ptr_loc, len_loc));
    }
    (slots, next - first_i32_local)
}

fn push_header_addr(code: &mut Vec<u8>, array: ArrayRef, ctx: &EmitCtx<'_>) {
    match array {
        ArrayRef::Global(id) => {
            i32_const(code, ARRAY_HEADERS_BASE + u32::try_from(id.index()).expect("id fits u32") * ARRAY_HEADER_BYTES);
        }
        ArrayRef::Param(id) => {
            local_get(code, ctx.array_param_locals[id.index()]);
            code.push(0xa7); // i32.wrap_i64
        }
    }
}

fn emit_array_addr(
    code: &mut Vec<u8>,
    array: ArrayRef,
    elem_ty: ScalarType,
    idx_local: u32,
    bounds: BoundsCheck,
    ctx: &EmitCtx<'_>,
) {
    let hoisted = ctx.active_hoists.get(&array).copied();
    if bounds == BoundsCheck::Checked {
        // Check unsigned idx >= u64(len) -> catches negative and >= len in one test
        local_get(code, idx_local);
        if let Some((_, Some(len_loc))) = hoisted {
            local_get(code, len_loc);
        } else {
            push_header_addr(code, array, ctx);
            i32_load(code, 4); // len (i32)
        }
        code.push(0xad); // i64.extend_i32_u
        code.push(0x5a); // i64.ge_u
        code.push(0x04);
        code.push(VOID);
        call(code, fn_trap(Trap::IndexOutOfBounds));
        code.push(0x0b);
    }

    if let Some((ptr_loc, _)) = hoisted {
        local_get(code, ptr_loc);
    } else {
        push_header_addr(code, array, ctx);
        i32_load(code, 0); // ptr
    }
    local_get(code, idx_local);
    code.push(0xa7); // i32.wrap_i64
    i32_const(code, elem_ty.byte_size());
    code.push(0x6c); // mul
    code.push(0x6a); // add
}

fn emit_args(code: &mut Vec<u8>, args: &[LowerArg], ctx: &EmitCtx<'_>) {
    for arg in args {
        match arg {
            LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) => {
                local_get(code, ctx.val_base + u32::try_from(v.index()).expect("local fits u32"));
            }
        }
    }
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
            if ty.is_f64() {
                code.push(0xbf); // f64.reinterpret_i64
            }
            local_get(code, ctx.val_base + u32::try_from(right.index()).expect("local fits u32"));
            if ty.is_f64() {
                code.push(0xbf); // f64.reinterpret_i64
            }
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
                    Op::LoadVar(Var::Global(g)) => {
                        global_get(
                            code,
                            GLOBAL_USER_BASE + u32::try_from(g.index()).expect("global id fits u32"),
                        );
                        local_set(code, dst);
                    }
                    Op::LoadVar(Var::Local(l)) => {
                        local_get(code, ctx.local_var_locals[l.index()]);
                        local_set(code, dst);
                    }
                    Op::Binary {
                        op,
                        ty,
                        left,
                        right,
                        overflow: _,
                    } => {
                        let li = ctx.val_base + u32::try_from(left.index()).expect("local fits u32");
                        let ri = ctx.val_base + u32::try_from(right.index()).expect("local fits u32");
                        emit_binary(code, *op, *ty, dst, li, ri, ctx.lhs_tmp, ctx.rhs_tmp, ctx.res_tmp);
                    }
                    Op::F64Binary { op, left, right } => {
                        let li = ctx.val_base + u32::try_from(left.index()).expect("local fits u32");
                        let ri = ctx.val_base + u32::try_from(right.index()).expect("local fits u32");
                        local_get(code, li);
                        code.push(0xbf); // f64.reinterpret_i64
                        local_get(code, ri);
                        code.push(0xbf);
                        code.push(match op {
                            F64Op::Add => 0xa0,
                            F64Op::Sub => 0xa1,
                            F64Op::Mul => 0xa2,
                            F64Op::Div => 0xa3,
                        });
                        code.push(0xbd); // i64.reinterpret_f64
                        local_set(code, dst);
                    }
                    Op::F64Negate(v) => {
                        local_get(code, ctx.val_base + u32::try_from(v.index()).expect("local fits u32"));
                        i64_const(code, i64::MIN);
                        code.push(0x85); // i64.xor
                        local_set(code, dst);
                    }
                    Op::Sqrt(v) => {
                        local_get(code, ctx.val_base + u32::try_from(v.index()).expect("local fits u32"));
                        code.push(0xbf);
                        code.push(0x9f); // f64.sqrt
                        code.push(0xbd);
                        local_set(code, dst);
                    }
                    Op::ToF64 { from, value } => {
                        local_get(code, ctx.val_base + u32::try_from(value.index()).expect("local fits u32"));
                        code.push(if from.is_signed() { 0xb9 } else { 0xba }); // f64.convert_i64_s/u
                        code.push(0xbd);
                        local_set(code, dst);
                    }
                    Op::RoundToI64 { rounding, value } => {
                        let vi = ctx.val_base + u32::try_from(value.index()).expect("local fits u32");
                        local_get(code, vi);
                        code.push(0xbf);
                        i64_const(code, (-9223372036854775808.0f64).to_bits() as i64);
                        code.push(0xbf);
                        code.push(0x66); // f64.ge
                        local_get(code, vi);
                        code.push(0xbf);
                        i64_const(code, 9223372036854775808.0f64.to_bits() as i64);
                        code.push(0xbf);
                        code.push(0x63); // f64.lt
                        code.push(0x71); // i32.and
                        code.push(0x45); // i32.eqz
                        code.push(0x04);
                        code.push(VOID);
                        call(code, fn_trap(Trap::NoI64));
                        code.push(0x0b);
                        local_get(code, vi);
                        code.push(0xbf);
                        if matches!(rounding, Rounding::TiesToEven) {
                            code.push(0x9e); // f64.nearest
                        }
                        code.push(0xb0); // i64.trunc_f64_s
                        local_set(code, dst);
                    }
                    Op::ArrayGet {
                        array,
                        elem_ty,
                        index,
                        bounds,
                    } => {
                        let idx_local = ctx.val_base + u32::try_from(index.index()).expect("local fits u32");
                        emit_array_addr(code, *array, *elem_ty, idx_local, *bounds, ctx);
                        emit_elem_load(code, *elem_ty);
                        local_set(code, dst);
                    }
                    Op::ArrayLen(array) => {
                        if let Some((_, Some(len_loc))) = ctx.active_hoists.get(array).copied() {
                            local_get(code, len_loc);
                        } else {
                            push_header_addr(code, *array, ctx);
                            i32_load(code, 4);
                        }
                        code.push(0xad); // i64.extend_i32_u
                        local_set(code, dst);
                    }
                    Op::ArrayHandle(array) => {
                        push_header_addr(code, *array, ctx);
                        code.push(0xad); // i64.extend_i32_u
                        local_set(code, dst);
                    }
                    Op::Call { func, args } => {
                        emit_args(code, args, ctx);
                        call(
                            code,
                            FN_USER_BASE + u32::try_from(func.index()).expect("func id fits u32"),
                        );
                        local_set(code, dst);
                    }
                }
            }
            Stmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                let hdr = ARRAY_HEADERS_BASE
                    + u32::try_from(id.index()).expect("array id fits u32") * ARRAY_HEADER_BYTES;
                let len = u32::try_from(elements.len()).expect("len fits u32");
                let cap = if len < 4 { 4 } else { len };
                let esz = elem_ty.byte_size();
                let data_bytes = len * esz;
                if data_bytes > 0 {
                    let budget = u32::try_from(HEAP_BUDGET).expect("heap budget fits u32");
                    if data_bytes > budget {
                        call(code, fn_trap(Trap::OutOfMemory));
                    } else {
                        global_get(code, GLOBAL_HEAP_USED);
                        i32_const(code, budget - data_bytes);
                        code.push(0x4b); // i32.gt_u
                        code.push(0x04);
                        code.push(VOID);
                        call(code, fn_trap(Trap::OutOfMemory));
                        code.push(0x0b);
                        global_get(code, GLOBAL_HEAP_USED);
                        i32_const(code, data_bytes);
                        code.push(0x6a); // i32.add
                        global_set(code, GLOBAL_HEAP_USED);
                    }
                }
                // ptr = alloc_bytes(cap * esz)
                i32_const(code, cap * esz);
                call(code, FN_ALLOC_BYTES);
                code.push(0xad); // extend_i32_u
                local_set(code, ctx.res_tmp);
                i32_const(code, hdr);
                local_get(code, ctx.res_tmp);
                code.push(0xa7);
                i32_store(code, 0);
                i32_const(code, hdr);
                i32_const(code, len);
                i32_store(code, 4);
                i32_const(code, hdr);
                i32_const(code, cap);
                i32_store(code, 8);
                for (i, elem) in elements.iter().enumerate() {
                    local_get(code, ctx.res_tmp);
                    code.push(0xa7);
                    i32_const(code, u32::try_from(i).expect("idx fits u32") * esz);
                    code.push(0x6a);
                    local_get(
                        code,
                        ctx.val_base + u32::try_from(elem.index()).expect("local fits u32"),
                    );
                    emit_elem_store(code, *elem_ty);
                }
            }
            Stmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
                bounds,
            } => {
                let idx_local = ctx.val_base + u32::try_from(index.index()).expect("local fits u32");
                emit_array_addr(code, *array, *elem_ty, idx_local, *bounds, ctx);
                local_get(
                    code,
                    ctx.val_base + u32::try_from(value.index()).expect("local fits u32"),
                );
                emit_elem_store(code, *elem_ty);
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                push_header_addr(code, *array, ctx);
                i32_const(code, elem_ty.byte_size());
                local_get(
                    code,
                    ctx.val_base + u32::try_from(value.index()).expect("local fits u32"),
                );
                call(code, FN_ARRAY_PUSH);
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
                facts,
            } => {
                let mut saved: Vec<(ArrayRef, Option<(u32, Option<u32>)>)> = Vec::new();
                for u in &facts.stable_arrays {
                    let prev = ctx.active_hoists.get(&u.array).copied();
                    let already_ok = matches!(prev, Some((_, len)) if !u.needs_len || len.is_some());
                    if already_ok {
                        continue;
                    }
                    let (ptr_loc, len_loc) = ctx.hoist_slots[&u.array];
                    if prev.is_none() {
                        push_header_addr(code, u.array, ctx);
                        i32_load(code, 0);
                        local_set(code, ptr_loc);
                    }
                    let loaded_len = if u.needs_len {
                        let l = len_loc.expect("allocated len local");
                        push_header_addr(code, u.array, ctx);
                        i32_load(code, 4);
                        local_set(code, l);
                        Some(l)
                    } else {
                        prev.and_then(|(_, l)| l)
                    };
                    saved.push((u.array, prev));
                    ctx.active_hoists.insert(u.array, (ptr_loc, loaded_len));
                }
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
                for (arr, prev) in saved.into_iter().rev() {
                    match prev {
                        Some(p) => {
                            ctx.active_hoists.insert(arr, p);
                        }
                        None => {
                            ctx.active_hoists.remove(&arr);
                        }
                    }
                }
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
                if ty.is_f64() {
                    code.push(0xbf);
                }
                local_get(code, ri);
                if ty.is_f64() {
                    code.push(0xbf);
                }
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
            Stmt::StoreVar(Var::Global(g), v) => {
                local_get(
                    code,
                    ctx.val_base + u32::try_from(v.index()).expect("local fits u32"),
                );
                global_set(
                    code,
                    GLOBAL_USER_BASE + u32::try_from(g.index()).expect("global id fits u32"),
                );
            }
            Stmt::StoreVar(Var::Local(l), v) => {
                local_get(
                    code,
                    ctx.val_base + u32::try_from(v.index()).expect("local fits u32"),
                );
                local_set(code, ctx.local_var_locals[l.index()]);
            }
            Stmt::Return(val) => {
                global_get(code, GLOBAL_DEPTH);
                i32_const(code, 1);
                code.push(0x6b);
                global_set(code, GLOBAL_DEPTH);
                if let Some(v) = val {
                    local_get(
                        code,
                        ctx.val_base + u32::try_from(v.index()).expect("local fits u32"),
                    );
                }
                code.push(0x0f);
            }
            Stmt::CallVoid { func, args } => {
                emit_args(code, args, ctx);
                call(
                    code,
                    FN_USER_BASE + u32::try_from(func.index()).expect("func id fits u32"),
                );
            }
            Stmt::Print { ty, value, newline } => {
                local_get(
                    code,
                    ctx.val_base + u32::try_from(value.index()).expect("local fits u32"),
                );
                i32_const(code, 1);
                i32_const(code, u32::from(*newline));
                call(code, fn_print(*ty));
            }
            Stmt::Line { x1, y1, x2, y2 } => {
                let (laddr, llen) = ctx.data.push(b"line ");
                let (saddr, slen) = ctx.data.push(b" ");
                i32_const(code, laddr);
                i32_const(code, llen);
                i32_const(code, 1);
                call(code, FN_WRITE_BYTES);
                for (i, v) in [x1, y1, x2, y2].iter().enumerate() {
                    local_get(
                        code,
                        ctx.val_base + u32::try_from(v.index()).expect("local fits u32"),
                    );
                    i32_const(code, 1);
                    i32_const(code, u32::from(i == 3));
                    call(code, fn_print(ScalarType::F64));
                    if i < 3 {
                        i32_const(code, saddr);
                        i32_const(code, slen);
                        i32_const(code, 1);
                        call(code, FN_WRITE_BYTES);
                    }
                }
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
    // Map params (in order) to Wasm locals 0..params.len()
    let mut local_var_locals = vec![0u32; func.local_count];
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
        let is_param = func.params.iter().any(|p| matches!(p, ParamSlot::Scalar(id) if id.index() == i));
        if !is_param {
            *slot = next_local;
            next_local += 1;
        }
    }
    let val_base = next_local;
    let lhs_tmp = val_base + u32::try_from(func.value_count).expect("locals fit u32");
    let extra_locals = (next_local - u32::try_from(func.params.len()).expect("params fit u32"))
        + u32::try_from(func.value_count + 3).expect("locals fit u32");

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
    let lhs_tmp = u32::try_from(program.main_value_count).expect("locals fit u32");
    let total_locals = u32::try_from(program.main_value_count + 3).expect("locals fit u32");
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
    leb_u32(&mut types, FIRST_USER_TYPE + u32::try_from(sigs.len()).expect("types fit u32"));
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
    leb_u32(&mut funcs, u32::try_from(defined_count).expect("func count fits u32"));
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
        GLOBAL_USER_BASE + u32::try_from(program.global_count).expect("globals fit u32"),
    );
    globals.push(VAL_I32); globals.push(0x01); i32_const(&mut globals, 0); globals.push(0x0b);
    globals.push(VAL_I32); globals.push(0x01); i32_const(&mut globals, heap_start); globals.push(0x0b);
    globals.push(VAL_I32); globals.push(0x01); i32_const(&mut globals, 0); globals.push(0x0b);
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
