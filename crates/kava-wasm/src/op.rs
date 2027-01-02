use kava_lower::{
    ArrayGlobalId, ArrayRef, BoundsCheck, Cond, LoopGuard, LowerArg, Op, SlotArrayRef, SlotRef,
    ToStringFmt, ValueId, Var,
};
use kava_vocab::{F64Op, Id, Rounding, ScalarType, Trap, HEAP_BUDGET, I64_MIN_F64, I64_UPPER_F64};

use crate::arith::{compare_opcode, emit_binary, BinaryOp};
use crate::leb::{
    call, f64_const, global_get, global_set, i32_const, i32_store, i64_const, leb_u32, local_get,
    local_set, VOID,
};
use crate::routines::{
    emit_elem_load, emit_elem_store, emit_trap_call, i32_load, ARRAY_HEADERS_BASE,
    ARRAY_HEADER_BYTES, FN_ALLOC_BYTES, FN_F64_TO_STR, FN_INT_TO_STR, FN_SLOT_ARRAY_ADDR,
    FN_STR_CONCAT, FN_STR_EQ, FN_USER_BASE, GLOBAL_HEAP_USED, GLOBAL_USER_BASE,
};
use crate::stmt::EmitCtx;

pub(crate) fn push_slot_addr(code: &mut Vec<u8>, slot: SlotRef, word_off: u32, ctx: &EmitCtx<'_>) {
    let off_bytes = word_off * 8;
    match slot {
        SlotRef::Global(sg) => {
            i32_const(code, *ctx.slot_global_addrs.get(sg) + off_bytes);
        }
        SlotRef::Local(sl) => {
            local_get(code, ctx.slot_fp_local);
            let total_off = *ctx.slot_local_offsets.get(sl) + off_bytes;
            if total_off > 0 {
                i32_const(code, total_off);
                code.push(0x6a); // i32.add
            }
        }
        SlotRef::Param(sp) => {
            local_get(code, *ctx.slot_param_locals.get(sp));
            if off_bytes > 0 {
                i32_const(code, off_bytes);
                code.push(0x6a); // i32.add
            }
        }
        SlotRef::Ret => {
            local_get(code, ctx.sret_local);
            if off_bytes > 0 {
                i32_const(code, off_bytes);
                code.push(0x6a); // i32.add
            }
        }
    }
}

pub(crate) fn push_slot_array_header_addr(
    code: &mut Vec<u8>,
    array: SlotArrayRef,
    ctx: &EmitCtx<'_>,
) {
    match array {
        SlotArrayRef::Global(id) => {
            i32_const(
                code,
                ctx.slot_array_headers_base
                    + u32::try_from(id.index()).expect("id fits u32") * ARRAY_HEADER_BYTES,
            );
        }
        SlotArrayRef::Param(id) => {
            local_get(code, *ctx.slot_array_param_locals.get(id));
            code.push(0xa7); // i32.wrap_i64
        }
    }
}

pub(crate) fn emit_slot_word_load(code: &mut Vec<u8>, is_f64: bool) {
    code.push(if is_f64 { 0x2b } else { 0x29 }); // f64.load / i64.load
    leb_u32(code, 3);
    leb_u32(code, 0);
}

pub(crate) fn emit_slot_word_store(code: &mut Vec<u8>, is_f64: bool) {
    code.push(if is_f64 { 0x39 } else { 0x37 }); // f64.store / i64.store
    leb_u32(code, 3);
    leb_u32(code, 0);
}

pub(crate) fn push_header_addr(code: &mut Vec<u8>, array: ArrayRef, ctx: &EmitCtx<'_>) {
    match array {
        ArrayRef::Global(id) => {
            i32_const(
                code,
                ARRAY_HEADERS_BASE
                    + u32::try_from(id.index()).expect("id fits u32") * ARRAY_HEADER_BYTES,
            );
        }
        ArrayRef::Param(id) => {
            local_get(code, ctx.array_param_locals[id.index()]);
            code.push(0xa7); // i32.wrap_i64
        }
    }
}

pub(crate) fn emit_array_len_i32(code: &mut Vec<u8>, array: ArrayRef, ctx: &EmitCtx<'_>) {
    if let Some((_, Some(len_loc))) = ctx.active_hoists.get(&array).copied() {
        local_get(code, len_loc);
    } else {
        push_header_addr(code, array, ctx);
        i32_load(code, 4);
    }
}

pub(crate) fn emit_array_addr(
    code: &mut Vec<u8>,
    array: ArrayRef,
    elem_ty: ScalarType,
    idx_local: u32,
    bounds: BoundsCheck,
    ctx: &EmitCtx<'_>,
) {
    let hoisted = ctx.active_hoists.get(&array).copied();
    if bounds == BoundsCheck::Checked {
        local_get(code, idx_local);
        emit_array_len_i32(code, array, ctx);
        code.push(0xad); // i64.extend_i32_u
        code.push(0x5a); // i64.ge_u
        code.push(0x04);
        code.push(VOID);
        emit_trap_call(code, Trap::IndexOutOfBounds);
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
    let shift = elem_ty.byte_shift();
    if shift > 0 {
        i32_const(code, shift);
        code.push(0x74); // i32.shl
    }
    code.push(0x6a); // i32.add
}

pub(crate) fn emit_args(code: &mut Vec<u8>, args: &[LowerArg], ctx: &EmitCtx<'_>) {
    for arg in args {
        match *arg {
            LowerArg::Scalar(v)
            | LowerArg::ArrayHandle(v)
            | LowerArg::SlotArrayHandle(v) => {
                local_get(code, ctx.val_loc(v));
            }
            LowerArg::Slot { slot, offset } => {
                push_slot_addr(code, slot, offset, ctx);
            }
        }
    }
}

pub(crate) fn emit_cond(code: &mut Vec<u8>, cond: &Cond, ctx: &EmitCtx<'_>) {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            local_get(code, ctx.val_loc(*left));
            local_get(code, ctx.val_loc(*right));
            code.push(compare_opcode(*rel, *ty));
        }
        Cond::StringEq { equal, left, right } => {
            local_get(code, ctx.val_loc(*left));
            local_get(code, ctx.val_loc(*right));
            call(code, FN_STR_EQ);
            if !*equal {
                code.push(0x45); // i32.eqz
            }
        }
    }
}

pub(crate) fn emit_def(
    code: &mut Vec<u8>,
    id: ValueId,
    op: &Op,
    guard: Option<&LoopGuard>,
    ctx: &mut EmitCtx<'_>,
) {
    let dst = ctx.val_loc(id);
    let is_f64 = ctx.val_is_f64(id);
    match op {
        Op::ConstBits(bits) => {
            if is_f64 {
                f64_const(code, *bits);
            } else {
                i64_const(code, *bits as i64);
            }
            local_set(code, dst);
        }
        Op::ConstString(idx) => {
            i64_const(code, i64::from(ctx.string_addrs[*idx as usize]));
            local_set(code, dst);
        }
        Op::StringConcat { left, right } => {
            local_get(code, ctx.val_loc(*left));
            local_get(code, ctx.val_loc(*right));
            call(code, FN_STR_CONCAT);
            local_set(code, dst);
        }
        Op::StringLen(s) => {
            local_get(code, ctx.val_loc(*s));
            code.push(0xa7); // i32.wrap_i64
            code.push(0x29); // i64.load align=3 offset=0
            leb_u32(code, 3);
            leb_u32(code, 0);
            local_set(code, dst);
        }
        Op::ToString { fmt, value } => {
            let vi = ctx.val_loc(*value);
            match *fmt {
                ToStringFmt::Scalar(ScalarType::F64) => {
                    local_get(code, vi);
                    code.push(0xbd); // i64.reinterpret_f64
                    call(code, FN_F64_TO_STR);
                    local_set(code, dst);
                }
                ToStringFmt::Scalar(ScalarType::Int(it)) => {
                    local_get(code, vi);
                    i32_const(code, u32::from(it.is_signed()));
                    call(code, FN_INT_TO_STR);
                    local_set(code, dst);
                }
                ToStringFmt::Enum(idx) => {
                    for (tag, name) in ctx.enum_tables[idx as usize].iter().enumerate() {
                        let addr = ctx.data.push_length_prefixed(name);
                        local_get(code, vi);
                        i64_const(code, tag as i64);
                        code.push(0x51); // i64.eq
                        code.push(0x04);
                        code.push(VOID);
                        i64_const(code, i64::from(addr));
                        local_set(code, dst);
                        code.push(0x0b);
                    }
                }
            }
        }
        Op::LoadVar(Var::Global(g)) => {
            ctx.index_vars.insert(id, Var::Global(*g));
            global_get(
                code,
                GLOBAL_USER_BASE + u32::try_from(g.index()).expect("global id fits u32"),
            );
            local_set(code, dst);
        }
        Op::LoadVar(Var::Local(l)) => {
            ctx.index_vars.insert(id, Var::Local(*l));
            local_get(code, ctx.local_var_locals[l.index()]);
            local_set(code, dst);
        }
        Op::Binary {
            op,
            ty,
            left,
            right,
            overflow,
        } => {
            let li = ctx.val_loc(*left);
            let ri = ctx.val_loc(*right);
            emit_binary(
                code,
                BinaryOp {
                    op: *op,
                    ty: *ty,
                    overflow: *overflow,
                },
                dst,
                li,
                ri,
            );
        }
        Op::F64Binary { op, left, right } => {
            local_get(code, ctx.val_loc(*left));
            local_get(code, ctx.val_loc(*right));
            code.push(match op {
                F64Op::Add => 0xa0,
                F64Op::Sub => 0xa1,
                F64Op::Mul => 0xa2,
                F64Op::Div => 0xa3,
            });
            local_set(code, dst);
        }
        Op::F64Negate(v) => {
            local_get(code, ctx.val_loc(*v));
            code.push(0x9a); // f64.neg
            local_set(code, dst);
        }
        Op::Sqrt(v) => {
            local_get(code, ctx.val_loc(*v));
            code.push(0x9f); // f64.sqrt
            local_set(code, dst);
        }
        Op::ToF64 { from, value } => {
            local_get(code, ctx.val_loc(*value));
            code.push(if from.is_signed() { 0xb9 } else { 0xba }); // f64.convert_i64_s/u
            local_set(code, dst);
        }
        Op::RoundToI64 { rounding, value } => {
            let vi = ctx.val_loc(*value);
            local_get(code, vi);
            f64_const(code, I64_MIN_F64.to_bits());
            code.push(0x66); // f64.ge
            local_get(code, vi);
            f64_const(code, I64_UPPER_F64.to_bits());
            code.push(0x63); // f64.lt
            code.push(0x71); // i32.and
            code.push(0x45); // i32.eqz
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::NoI64);
            code.push(0x0b);
            local_get(code, vi);
            if matches!(rounding, Rounding::TiesToEven) {
                code.push(0x9e); // f64.nearest
            }
            code.push(0xb0); // i64.trunc_f64_s
            local_set(code, dst);
        }
        Op::RoundToU8 { value } => {
            let vi = ctx.val_loc(*value);
            local_get(code, vi);
            code.push(0x9e); // f64.nearest
            f64_const(code, kava_vocab::U8_MIN_F64.to_bits());
            code.push(0x66); // f64.ge
            local_get(code, vi);
            code.push(0x9e); // f64.nearest
            f64_const(code, kava_vocab::U8_MAX_F64.to_bits());
            code.push(0x65); // f64.le
            code.push(0x71); // i32.and
            code.push(0x45); // i32.eqz
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::NoU8);
            code.push(0x0b);
            local_get(code, vi);
            code.push(0x9e); // f64.nearest
            code.push(0xb0); // i64.trunc_f64_s
            local_set(code, dst);
        }
        Op::ArrayGet {
            array,
            elem_ty,
            index,
            bounds,
        } => {
            let idx_local = ctx.val_loc(*index);
            let eff = LoopGuard::resolve_bounds(guard, *array, *index, *bounds, &ctx.index_vars);
            emit_array_addr(code, *array, *elem_ty, idx_local, eff, ctx);
            emit_elem_load(code, *elem_ty);
            local_set(code, dst);
        }
        Op::ArrayLen(array) => {
            emit_array_len_i32(code, *array, ctx);
            code.push(0xad); // i64.extend_i32_u
            local_set(code, dst);
        }
        Op::ArrayHandle(array) => {
            push_header_addr(code, *array, ctx);
            code.push(0xad); // i64.extend_i32_u
            local_set(code, dst);
        }
        Op::SlotGetWord { src, offset, ty } => {
            push_slot_addr(code, *src, *offset, ctx);
            emit_slot_word_load(code, ty.is_f64());
            local_set(code, dst);
        }
        Op::SlotArrayGetWord {
            array,
            layout,
            index,
            word_offset,
            ty,
            bounds,
        } => {
            push_slot_array_header_addr(code, *array, ctx);
            i32_const(code, layout.elem_words);
            local_get(code, ctx.val_loc(*index));
            i32_const(code, u32::from(*bounds == BoundsCheck::Checked));
            call(code, FN_SLOT_ARRAY_ADDR);
            if *word_offset > 0 {
                i32_const(code, word_offset * 8);
                code.push(0x6a); // i32.add
            }
            emit_slot_word_load(code, ty.is_f64());
            local_set(code, dst);
        }
        Op::SlotArrayLen(array) => {
            push_slot_array_header_addr(code, *array, ctx);
            i32_load(code, 4);
            code.push(0xad); // i64.extend_i32_u
            local_set(code, dst);
        }
        Op::SlotArrayHandle(array) => {
            push_slot_array_header_addr(code, *array, ctx);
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

pub(crate) fn emit_init_array(
    code: &mut Vec<u8>,
    id: ArrayGlobalId,
    elem_ty: ScalarType,
    elements: &[ValueId],
    ctx: &mut EmitCtx<'_>,
) {
    let hdr = ARRAY_HEADERS_BASE
        + u32::try_from(id.index()).expect("array id fits u32") * ARRAY_HEADER_BYTES;
    if elements.is_empty() {
        // Match kava-x86 / kava-vm / kava-pascal: empty array allocates 0 bytes
        // (`build_array_push` handles `cap == 0 -> new_cap = 4`).
        i32_const(code, hdr);
        i32_const(code, 0);
        i32_store(code, 0);
        i32_const(code, hdr);
        i32_const(code, 0);
        i32_store(code, 4);
        i32_const(code, hdr);
        i32_const(code, 0);
        i32_store(code, 8);
        return;
    }
    let len = u32::try_from(elements.len()).expect("len fits u32");
    let cap = if len < 4 { 4 } else { len };
    let esz = elem_ty.byte_size();
    let budget = u32::try_from(HEAP_BUDGET).expect("heap budget fits u32");
    let Some(data_bytes) = len.checked_mul(esz).filter(|&b| b <= budget) else {
        emit_trap_call(code, Trap::OutOfMemory);
        return;
    };
    global_get(code, GLOBAL_HEAP_USED);
    i32_const(code, budget - data_bytes);
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(code, Trap::OutOfMemory);
    code.push(0x0b);
    global_get(code, GLOBAL_HEAP_USED);
    i32_const(code, data_bytes);
    code.push(0x6a); // i32.add
    global_set(code, GLOBAL_HEAP_USED);

    i32_const(code, cap * esz);
    call(code, FN_ALLOC_BYTES);
    local_set(code, ctx.init_ptr_tmp);
    i32_const(code, hdr);
    local_get(code, ctx.init_ptr_tmp);
    i32_store(code, 0);
    i32_const(code, hdr);
    i32_const(code, len);
    i32_store(code, 4);
    i32_const(code, hdr);
    i32_const(code, cap);
    i32_store(code, 8);
    for (i, elem) in elements.iter().enumerate() {
        local_get(code, ctx.init_ptr_tmp);
        i32_const(code, u32::try_from(i).expect("idx fits u32") * esz);
        code.push(0x6a);
        local_get(code, ctx.val_loc(*elem));
        emit_elem_store(code, elem_ty);
    }
}
