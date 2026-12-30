use std::collections::BTreeMap;

use kava_lower::{ArrayRef, BoundsCheck, Cond, LowerArg, Op, Stmt, Var};
use kava_vocab::{expect_prefix, F64Op, Id, Rounding, ScalarType, Trap, HEAP_BUDGET};

use crate::arith::{compare_opcode, emit_binary};
use crate::leb::{
    call, global_get, global_set, i32_const, i32_store, i64_const, leb_u32, local_get, local_set,
    VOID,
};
use crate::routines::{
    emit_elem_load, emit_elem_store, fn_print, fn_trap, i32_load, ARRAY_HEADERS_BASE,
    ARRAY_HEADER_BYTES, FN_ALLOC_BYTES, FN_ARRAY_PUSH, FN_PROC_EXIT, FN_USER_BASE, FN_WRITE_BYTES,
    GLOBAL_DEPTH, GLOBAL_HEAP_USED, GLOBAL_USER_BASE,
};

pub(crate) struct DataPool {
    next_addr: u32,
    pub(crate) segments: Vec<(u32, Vec<u8>)>,
}

impl DataPool {
    pub(crate) fn new(start: u32) -> Self {
        Self {
            next_addr: start,
            segments: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, bytes: &[u8]) -> (u32, u32) {
        let addr = self.next_addr;
        let len = u32::try_from(bytes.len()).expect("data fits u32");
        self.segments.push((addr, bytes.to_vec()));
        self.next_addr = self.next_addr.checked_add(len).expect("data fits u32");
        debug_assert!(self.next_addr <= ARRAY_HEADERS_BASE, "static data overflowed header region");
        (addr, len)
    }
}

pub(crate) struct EmitCtx<'a> {
    pub(crate) val_base: u32,
    pub(crate) lhs_tmp: u32,
    pub(crate) rhs_tmp: u32,
    pub(crate) res_tmp: u32,
    pub(crate) array_param_locals: Vec<u32>,
    pub(crate) local_var_locals: Vec<u32>,
    pub(crate) hoist_slots: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    pub(crate) active_hoists: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    pub(crate) data: &'a mut DataPool,
    pub(crate) expect_mids: [(u32, u32); 6],
    pub(crate) newline: (u32, u32),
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

pub(crate) fn alloc_hoist_slots(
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

pub(crate) fn emit_stmts(code: &mut Vec<u8>, stmts: &[Stmt], ctx: &mut EmitCtx<'_>) {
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
