use kava_vocab::{
    expect_prefix, BinOp, Id, IntegerType, PrimaryMap, ScalarType, Trap, DEPTH_LIMIT, HEAP_BUDGET,
};

use crate::arith::{
    emit_binary, emit_branch_if_false, emit_load_rax, emit_select, emit_store_rax,
    try_emit_direct_add_sub, try_emit_direct_select,
};
use crate::arrays;
use crate::elf::DATA_VADDR;
use crate::encode::CodeBuf;
use crate::f64;
use crate::ir::{Block, BlockId, Instr, Program, Rhs, Term};
use crate::opt::allocate_func;
use crate::regs::{rex, FrameSlot, RegAlloc};

struct EmitCtx<'a> {
    global_count: usize,
    func_labels: &'a [usize],
    print_signed: usize,
    print_unsigned: usize,
    print_f64: usize,
    alloc_label: usize,
    push_label: usize,
    trap_labels: &'a [usize],
    data_blobs: Vec<(usize, Vec<u8>)>,
}

fn print_label_for(ty: ScalarType, ctx: &EmitCtx<'_>) -> usize {
    match ty {
        ScalarType::F64 => ctx.print_f64,
        ScalarType::Int(it) if it.is_signed() => ctx.print_signed,
        ScalarType::Int(_) => ctx.print_unsigned,
    }
}

fn emit_write_literal(buf: &mut CodeBuf, fd: u32, text: &[u8], data_blobs: &mut Vec<(usize, Vec<u8>)>) {
    let label = buf.new_label();
    let len = u32::try_from(text.len()).expect("literal fits u32");
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(fd);
    buf.emit_rel32(&[0x48, 0x8d, 0x35], label);
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(len);
    buf.emit_bytes(&[0x0f, 0x05]);
    data_blobs.push((label, text.to_vec()));
}

fn emit_instrs(
    buf: &mut CodeBuf,
    instrs: &[Instr],
    arr_base_slot: FrameSlot,
    alloc: &RegAlloc,
    ctx: &mut EmitCtx<'_>,
) -> Vec<FrameSlot> {
    let oob_label = ctx.trap_labels[Trap::IndexOutOfBounds.index()];
    let arr_base = arr_base_slot.offset_bytes();
    let mut rax_holds: Vec<FrameSlot> = Vec::new();
    let mut flags_cmp: Option<(IntegerType, FrameSlot, Rhs)> = None;
    let kills_flags = |fc: &mut Option<(IntegerType, FrameSlot, Rhs)>, written: FrameSlot| {
        if let Some((_, l, r)) = *fc {
            if l == written || r == Rhs::Slot(written) {
                *fc = None;
            }
        }
    };
    let mut i = 0;
    while i < instrs.len() {
        let instr = &instrs[i];
        if let Instr::F64Binary { op, lhs, rhs } = instr {
            if let Some(Instr::StoreSlot { slot: dst }) = instrs.get(i + 1) {
                f64::emit_f64_binary_direct(buf, *op, *lhs, *rhs, *dst, alloc);
                rax_holds.retain(|s| s != dst);
                kills_flags(&mut flags_cmp, *dst);
                i += 2;
                continue;
            }
        }
        if let Instr::Sqrt { val } = instr {
            if let Some(Instr::StoreSlot { slot: dst }) = instrs.get(i + 1) {
                f64::emit_f64_sqrt_direct(buf, *val, *dst, alloc);
                rax_holds.retain(|s| s != dst);
                kills_flags(&mut flags_cmp, *dst);
                i += 2;
                continue;
            }
        }
        if let Instr::MovImm64 { bits: 0 } = instr {
            if let Some(Instr::StoreSlot { slot: dst }) = instrs.get(i + 1) {
                if let Some(d) = alloc.xmm_of(*dst) {
                    f64::emit_xorpd_zero(buf, d);
                    rax_holds.retain(|s| s != dst);
                    kills_flags(&mut flags_cmp, *dst);
                    i += 2;
                    continue;
                }
            }
        }
        if let Instr::LoadSlot { slot: src } = instr {
            if let Some(Instr::StoreSlot { slot: dst }) = instrs.get(i + 1) {
                if alloc.xmm_of(*src).is_some() || alloc.xmm_of(*dst).is_some() {
                    if src != dst {
                        if let Some(d) = alloc.xmm_of(*dst) {
                            f64::emit_load_xmm(buf, d.num(), *src, alloc);
                        } else if let Some(s) = alloc.xmm_of(*src) {
                            f64::emit_store_xmm(buf, s.num(), *dst, alloc);
                        }
                    }
                    rax_holds.retain(|s| s != dst);
                    kills_flags(&mut flags_cmp, *dst);
                    i += 2;
                    continue;
                }
            }
        }
        if let Instr::ArrayGet {
            array,
            elem_ty,
            idx,
            bounds,
            hoisted_ptr,
            hoisted_len,
        } = instr
        {
            if let Some(Instr::StoreSlot { slot: dst }) = instrs.get(i + 1) {
                if let (Some(ptr_reg), Some(idx_reg)) = (*hoisted_ptr, alloc.home_of(*idx)) {
                    let check_ok =
                        *bounds == kava_lower::BoundsCheck::Proven || hoisted_len.is_some();
                    if check_ok {
                        if let Some(dst_reg) = alloc.home_of(*dst) {
                            if *bounds == kava_lower::BoundsCheck::Checked {
                                arrays::emit_direct_bounds_check(
                                    buf,
                                    idx_reg,
                                    hoisted_len.unwrap(),
                                    oob_label,
                                );
                            }
                            arrays::emit_direct_elem_load(buf, dst_reg, *elem_ty, ptr_reg, idx_reg);
                            rax_holds.retain(|s| s != dst);
                            if *bounds == kava_lower::BoundsCheck::Checked {
                                flags_cmp = None;
                            } else {
                                kills_flags(&mut flags_cmp, *dst);
                            }
                            i += 2;
                            continue;
                        } else if *elem_ty == ScalarType::F64 {
                            if let Some(xr) = alloc.xmm_of(*dst) {
                                if *bounds == kava_lower::BoundsCheck::Checked {
                                    arrays::emit_direct_bounds_check(
                                        buf,
                                        idx_reg,
                                        hoisted_len.unwrap(),
                                        oob_label,
                                    );
                                }
                                arrays::emit_direct_f64_load(buf, xr, ptr_reg, idx_reg);
                                rax_holds.retain(|s| s != dst);
                                if *bounds == kava_lower::BoundsCheck::Checked {
                                    flags_cmp = None;
                                } else {
                                    kills_flags(&mut flags_cmp, *dst);
                                }
                                i += 2;
                                continue;
                            }
                        }
                    }
                }
                if *elem_ty == ScalarType::F64 {
                    arrays::emit_elem_addr_rdi(
                        buf,
                        *array,
                        *elem_ty,
                        *idx,
                        *bounds,
                        *hoisted_ptr,
                        *hoisted_len,
                        ctx.global_count,
                        arr_base,
                        alloc,
                        rax_holds.contains(idx).then_some(*idx),
                        oob_label,
                    );
                    if let Some(xr) = alloc.xmm_of(*dst) {
                        f64::emit_movsd_load_rdi(buf, xr.num());
                    } else {
                        f64::emit_movsd_load_rdi(buf, 0);
                        f64::emit_store_xmm(buf, 0, *dst, alloc);
                    }
                    rax_holds.clear();
                    rax_holds.push(*idx);
                    if *bounds == kava_lower::BoundsCheck::Checked {
                        flags_cmp = None;
                    } else {
                        kills_flags(&mut flags_cmp, *dst);
                    }
                    i += 2;
                    continue;
                }
            }
        }
        if let Instr::Select {
            rel,
            ty,
            lhs,
            rhs,
            then_val,
            else_val,
        } = instr
        {
            if let Some(Instr::StoreSlot { slot: dst }) = instrs.get(i + 1) {
                let skip_cmp = flags_cmp == Some((*ty, *lhs, *rhs));
                if try_emit_direct_select(
                    buf, *rel, *ty, *lhs, *rhs, *then_val, *else_val, *dst, alloc, skip_cmp,
                ) {
                    rax_holds.retain(|s| s != dst);
                    flags_cmp = Some((*ty, *lhs, *rhs));
                    kills_flags(&mut flags_cmp, *dst);
                    i += 2;
                    continue;
                }
            }
        }
        if let Instr::Binary {
            op,
            ty,
            lhs,
            rhs,
            overflow,
        } = instr
        {
            if let Some(Instr::StoreSlot { slot: dst }) = instrs.get(i + 1) {
                if try_emit_direct_add_sub(
                    buf,
                    *op,
                    *ty,
                    *lhs,
                    *rhs,
                    *dst,
                    *overflow,
                    alloc,
                    ctx.trap_labels,
                ) {
                    rax_holds.retain(|s| s != dst);
                    // `sub dst, imm` sets EFLAGS identically to `cmp lhs, imm`
                    // when `lhs != dst` and `rhs` is a non-negative Imm32 or live slot.
                    if *op == BinOp::Sub
                        && *ty == IntegerType::U32
                        && *lhs != *dst
                        && *rhs != Rhs::Slot(*dst)
                        && !matches!(*rhs, Rhs::Imm32(v) if v < 0)
                    {
                        flags_cmp = Some((*ty, *lhs, *rhs));
                    } else {
                        flags_cmp = None;
                    }
                    i += 2;
                    continue;
                }
            }
        }
        match instr {
            Instr::MovImm64 { bits } => {
                buf.emit_bytes(&[0x48, 0xb8]);
                buf.emit_i64(*bits as i64);
                rax_holds.clear();
            }
            Instr::LoadSlot { slot } => {
                if !rax_holds.contains(slot) {
                    emit_load_rax(buf, *slot, alloc);
                    rax_holds.clear();
                    rax_holds.push(*slot);
                }
            }
            Instr::StoreSlot { slot } => {
                emit_store_rax(buf, *slot, alloc);
                if !rax_holds.contains(slot) {
                    rax_holds.push(*slot);
                }
                kills_flags(&mut flags_cmp, *slot);
            }
            Instr::LoadGlobal { id } => {
                buf.emit_bytes(&[0x48, 0xbb]); // mov rbx, global_vaddr
                buf.emit_i64(arrays::global_vaddr(id.index()) as i64);
                buf.emit_bytes(&[0x48, 0x8b, 0x03]); // mov rax, [rbx]
                rax_holds.clear();
            }
            Instr::StoreGlobal { id } => {
                buf.emit_bytes(&[0x48, 0xbb]); // mov rbx, global_vaddr
                buf.emit_i64(arrays::global_vaddr(id.index()) as i64);
                buf.emit_bytes(&[0x48, 0x89, 0x03]); // mov [rbx], rax
                // rax is untouched by StoreGlobal, so rax_holds stays valid.
            }
            Instr::Binary {
                op,
                ty,
                lhs,
                rhs,
                overflow,
            } => {
                emit_binary(
                    buf,
                    *op,
                    *ty,
                    *lhs,
                    *rhs,
                    *overflow,
                    alloc,
                    rax_holds.contains(lhs).then_some(*lhs),
                    ctx.trap_labels,
                );
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::Select {
                rel,
                ty,
                lhs,
                rhs,
                then_val,
                else_val,
            } => {
                let skip_cmp = flags_cmp == Some((*ty, *lhs, *rhs));
                emit_select(
                    buf,
                    *rel,
                    *ty,
                    *lhs,
                    *rhs,
                    *then_val,
                    *else_val,
                    alloc,
                    rax_holds.contains(lhs).then_some(*lhs),
                    skip_cmp,
                );
                rax_holds.clear();
                flags_cmp = Some((*ty, *lhs, *rhs));
            }
            Instr::F64Binary { op, lhs, rhs } => {
                f64::emit_f64_binary(buf, *op, *lhs, *rhs, alloc);
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::F64Negate { val } => {
                f64::emit_f64_negate(buf, *val, alloc);
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::Sqrt { val } => {
                f64::emit_f64_sqrt(buf, *val, alloc);
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::ToF64 { from, val } => {
                f64::emit_to_f64(buf, *from, *val, alloc);
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::RoundToI64 { rounding, val } => {
                f64::emit_round_to_i64(
                    buf,
                    *rounding,
                    *val,
                    alloc,
                    ctx.trap_labels[Trap::NoI64.index()],
                );
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::InitArray {
                id,
                elem_ty,
                elem_slots,
            } => {
                let count = i32::try_from(elem_slots.len()).expect("array literal len fits i32");
                if count > 0 {
                    let esz = elem_ty.byte_size();
                    let bytes = (elem_slots.len() as u64) * (esz as u64);
                    let oom_label = ctx.trap_labels[Trap::OutOfMemory.index()];
                    buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, HEAP_USED_VADDR
                    buf.emit_i64(arrays::HEAP_USED_VADDR as i64);
                    buf.emit_bytes(&[0x48, 0x8b, 0x01]); // mov rax, [rcx]
                    buf.emit_bytes(&[0x48, 0xbb]); // mov rbx, bytes
                    buf.emit_i64(bytes as i64);
                    buf.emit_bytes(&[0x48, 0x01, 0xd8]); // add rax, rbx
                    buf.emit_rel32(&[0x0f, 0x82], oom_label); // jc oom
                    buf.emit_bytes(&[0x48, 0xbb]); // mov rbx, HEAP_BUDGET
                    buf.emit_i64(HEAP_BUDGET as i64);
                    buf.emit_bytes(&[0x48, 0x39, 0xd8]); // cmp rax, rbx
                    buf.emit_rel32(&[0x0f, 0x87], oom_label); // ja oom
                    buf.emit_bytes(&[0x48, 0x89, 0x01]); // mov [rcx], rax
                    buf.emit_bytes(&[0x48, 0xbf]); // mov rdi, bytes
                    buf.emit_i64(bytes as i64);
                    buf.emit_rel32(&[0xe8], ctx.alloc_label); // rax = ptr
                    buf.emit_bytes(&[0x48, 0xbb]); // mov rbx, header_vaddr
                    buf.emit_i64(arrays::array_header_vaddr(ctx.global_count, id.index()) as i64);
                    buf.emit_bytes(&[0x48, 0x89, 0x03]); // mov [rbx], rax
                    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x08]); // mov qword [rbx+8], count
                    buf.emit_bytes(&count.to_le_bytes());
                    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10]); // mov qword [rbx+16], count
                    buf.emit_bytes(&count.to_le_bytes());
                    buf.emit_bytes(&[0x48, 0x89, 0xc7]); // mov rdi, rax
                    for (i, slot) in elem_slots.iter().enumerate() {
                        emit_load_rax(buf, *slot, alloc);
                        arrays::emit_elem_store_rax(buf, *elem_ty);
                        if i + 1 < elem_slots.len() {
                            buf.emit_bytes(&[0x48, 0x83, 0xc7, esz as u8]); // add rdi, esz
                        }
                    }
                } else {
                    buf.emit_bytes(&[0x48, 0xbb]); // mov rbx, header_vaddr
                    buf.emit_i64(arrays::array_header_vaddr(ctx.global_count, id.index()) as i64);
                    buf.emit_bytes(&[0x48, 0xc7, 0x03]);
                    buf.emit_u32(0);
                    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x08]);
                    buf.emit_u32(0);
                    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10]);
                    buf.emit_u32(0);
                }
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::HoistArray {
                array,
                ptr_reg,
                len_reg,
            } => {
                arrays::emit_hoist_array(
                    buf,
                    *array,
                    *ptr_reg,
                    *len_reg,
                    ctx.global_count,
                    arr_base,
                );
                // HoistArray only touches rbx/r9/r10/r11/rsi, never rax.
            }
            Instr::ArrayGet {
                array,
                elem_ty,
                idx,
                bounds,
                hoisted_ptr,
                hoisted_len,
            } => {
                arrays::emit_elem_addr_rdi(
                    buf,
                    *array,
                    *elem_ty,
                    *idx,
                    *bounds,
                    *hoisted_ptr,
                    *hoisted_len,
                    ctx.global_count,
                    arr_base,
                    alloc,
                    rax_holds.contains(idx).then_some(*idx),
                    oob_label,
                );
                arrays::emit_elem_load_rax(buf, *elem_ty);
                rax_holds.clear();
                if *bounds == kava_lower::BoundsCheck::Checked {
                    flags_cmp = None;
                }
            }
            Instr::ArrayLen { array, hoisted_len } => {
                if let Some(lr) = *hoisted_len {
                    arrays::emit_load_hoisted_len_rax(buf, lr);
                } else {
                    arrays::emit_load_header_rbx(buf, *array, ctx.global_count, arr_base);
                    buf.emit_bytes(&[0x48, 0x8b, 0x43, 0x08]); // mov rax, [rbx + 8]
                }
                rax_holds.clear();
            }
            Instr::ArrayHandle { array } => {
                arrays::emit_load_header_rbx(buf, *array, ctx.global_count, arr_base);
                buf.emit_bytes(&[0x48, 0x89, 0xd8]); // mov rax, rbx
                rax_holds.clear();
            }
            Instr::ArraySet {
                array,
                elem_ty,
                idx,
                val,
                bounds,
                hoisted_ptr,
                hoisted_len,
            } => {
                if let (Some(ptr_reg), Some(idx_reg)) = (*hoisted_ptr, alloc.home_of(*idx)) {
                    if *bounds == kava_lower::BoundsCheck::Proven || hoisted_len.is_some() {
                        if let Some(val_reg) = alloc.home_of(*val) {
                            if *bounds == kava_lower::BoundsCheck::Checked {
                                arrays::emit_direct_bounds_check(
                                    buf,
                                    idx_reg,
                                    hoisted_len.unwrap(),
                                    oob_label,
                                );
                            }
                            arrays::emit_direct_elem_store(buf, val_reg, *elem_ty, ptr_reg, idx_reg);
                            if *bounds == kava_lower::BoundsCheck::Checked {
                                flags_cmp = None;
                            }
                            i += 1;
                            continue;
                        } else if *elem_ty == ScalarType::F64 {
                            if let Some(xr) = alloc.xmm_of(*val) {
                                if *bounds == kava_lower::BoundsCheck::Checked {
                                    arrays::emit_direct_bounds_check(
                                        buf,
                                        idx_reg,
                                        hoisted_len.unwrap(),
                                        oob_label,
                                    );
                                }
                                arrays::emit_direct_f64_store(buf, xr, ptr_reg, idx_reg);
                                if *bounds == kava_lower::BoundsCheck::Checked {
                                    flags_cmp = None;
                                }
                                i += 1;
                                continue;
                            }
                        }
                    }
                }
                arrays::emit_elem_addr_rdi(
                    buf,
                    *array,
                    *elem_ty,
                    *idx,
                    *bounds,
                    *hoisted_ptr,
                    *hoisted_len,
                    ctx.global_count,
                    arr_base,
                    alloc,
                    rax_holds.contains(idx).then_some(*idx),
                    oob_label,
                );
                if *elem_ty == ScalarType::F64 {
                    if let Some(xr) = alloc.xmm_of(*val) {
                        f64::emit_movsd_store_rdi(buf, xr.num());
                    } else {
                        f64::emit_load_xmm(buf, 0, *val, alloc);
                        f64::emit_movsd_store_rdi(buf, 0);
                    }
                    rax_holds.clear();
                    rax_holds.push(*idx);
                } else {
                    if *idx != *val {
                        emit_load_rax(buf, *val, alloc);
                    }
                    arrays::emit_elem_store_rax(buf, *elem_ty);
                    rax_holds.clear();
                    rax_holds.push(*val);
                }
                if *bounds == kava_lower::BoundsCheck::Checked {
                    flags_cmp = None;
                }
            }
            Instr::ArrayPush {
                array,
                elem_ty,
                val,
            } => {
                arrays::emit_load_header_rbx(buf, *array, ctx.global_count, arr_base);
                buf.emit_bytes(&[0xbf]); // mov edi, elem_size
                buf.emit_u32(elem_ty.byte_size() as u32);
                if let Some(reg) = alloc.home_of(*val) {
                    let rex = if reg.is_ext() { 0x4d } else { 0x4c };
                    buf.emit_bytes(&[rex, 0x89, 0xc2 | (reg.low_bits() << 3)]); // mov r10, home
                } else if let Some(xr) = alloc.xmm_of(*val) {
                    let p = rex(true, xr.is_ext(), false, true);
                    buf.emit_bytes(&[0x66, p, 0x0f, 0x7e, 0xc2 | (xr.low_bits() << 3)]); // movq r10, xmm
                } else {
                    let disp = -i32::try_from(val.offset_bytes()).expect("slot fits i32");
                    buf.emit_bytes(&[0x4c, 0x8b, 0x95]); // mov r10, [rbp - val_slot]
                    buf.emit_bytes(&disp.to_le_bytes());
                }
                buf.emit_rel32(&[0xe8], ctx.push_label);
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::Expect {
                rel,
                ty,
                lhs,
                rhs,
                line,
                column,
            } => {
                let fail_label = buf.new_label();
                let ok_label = buf.new_label();
                let print_fn = print_label_for(*ty, ctx);
                emit_branch_if_false(
                    buf,
                    *rel,
                    *ty,
                    *lhs,
                    Rhs::Slot(*rhs),
                    alloc,
                    rax_holds.contains(lhs).then_some(*lhs),
                    fail_label,
                );
                buf.emit_rel32(&[0xe9], ok_label);
                buf.bind_label(fail_label);

                let prefix = expect_prefix(*line, *column);
                emit_write_literal(buf, 2, prefix.as_bytes(), &mut ctx.data_blobs);
                emit_load_rax(buf, *lhs, alloc);
                buf.emit_bytes(&[0xbf]); buf.emit_u32(2);
                buf.emit_bytes(&[0x41, 0xb9]); buf.emit_u32(0);
                buf.emit_rel32(&[0xe8], print_fn);
                emit_write_literal(buf, 2, rel.expect_middle().as_bytes(), &mut ctx.data_blobs);
                emit_load_rax(buf, *rhs, alloc);
                buf.emit_bytes(&[0xbf]); buf.emit_u32(2);
                buf.emit_bytes(&[0x41, 0xb9]); buf.emit_u32(0);
                buf.emit_rel32(&[0xe8], print_fn);
                emit_write_literal(buf, 2, b"\n", &mut ctx.data_blobs);
                buf.emit_bytes(&[0xb8]); buf.emit_u32(60);
                buf.emit_bytes(&[0xbf]); buf.emit_u32(1);
                buf.emit_bytes(&[0x0f, 0x05]);

                buf.bind_label(ok_label);
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::Call { func, arg_slots } => {
                for slot in arg_slots {
                    if let Some(reg) = alloc.home_of(*slot) {
                        if reg.is_ext() {
                            buf.emit_bytes(&[0x41, 0x50 | reg.low_bits()]); // push r8/r12..r14
                        } else {
                            buf.emit_bytes(&[0x50 | reg.low_bits()]); // push rsi
                        }
                    } else if let Some(xr) = alloc.xmm_of(*slot) {
                        let p = rex(true, xr.is_ext(), false, false);
                        buf.emit_bytes(&[0x66, p, 0x0f, 0x7e, 0xc0 | (xr.low_bits() << 3)]); // movq rax, xmm
                        buf.emit_bytes(&[0x50]); // push rax
                    } else {
                        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
                        buf.emit_bytes(&[0xff, 0xb5]); // push qword [rbp - slot]
                        buf.emit_bytes(&disp.to_le_bytes());
                    }
                }
                buf.emit_rel32(&[0xe8], ctx.func_labels[func.index()]);
                if !arg_slots.is_empty() {
                    let bytes = u32::try_from(arg_slots.len() * 8).expect("arg bytes fit u32");
                    buf.emit_bytes(&[0x48, 0x81, 0xc4]); // add rsp, bytes
                    buf.emit_u32(bytes);
                }
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::CallPrint { ty, slot, newline } => {
                let print_fn = print_label_for(*ty, ctx);
                if !rax_holds.contains(slot) {
                    emit_load_rax(buf, *slot, alloc);
                }
                buf.emit_bytes(&[0xbf]); buf.emit_u32(1);
                buf.emit_bytes(&[0x41, 0xb9]); buf.emit_u32(u32::from(*newline));
                buf.emit_rel32(&[0xe8], print_fn);
                rax_holds.clear();
                flags_cmp = None;
            }
            Instr::Line { x1, y1, x2, y2 } => {
                emit_write_literal(buf, 1, b"line ", &mut ctx.data_blobs);
                for (k, slot) in [x1, y1, x2, y2].iter().enumerate() {
                    emit_load_rax(buf, **slot, alloc);
                    buf.emit_bytes(&[0xbf]); buf.emit_u32(1);
                    buf.emit_bytes(&[0x41, 0xb9]); buf.emit_u32(u32::from(k == 3));
                    buf.emit_rel32(&[0xe8], ctx.print_f64);
                    if k < 3 {
                        emit_write_literal(buf, 1, b" ", &mut ctx.data_blobs);
                    }
                }
                rax_holds.clear();
                flags_cmp = None;
            }
        }
        i += 1;
    }
    rax_holds
}

fn emit_blocks(
    buf: &mut CodeBuf,
    blocks: &PrimaryMap<BlockId, Block>,
    arr_base_slot: FrameSlot,
    alloc: &RegAlloc,
    ctx: &mut EmitCtx<'_>,
) {
    let labels: Vec<usize> = (0..blocks.len()).map(|_| buf.new_label()).collect();
    let count = blocks.len();
    let mut loop_end: Vec<Option<usize>> = vec![None; count];
    for (id, block) in blocks.iter() {
        for succ in crate::facts::successors(&block.term) {
            if succ.index() <= id.index() {
                let entry = &mut loop_end[succ.index()];
                *entry = Some(entry.unwrap_or(id.index()).max(id.index()));
            }
        }
    }
    let mut active_region: Option<(usize, usize)> = None;
    for (id, block) in blocks.iter() {
        let next = (id.index() + 1 < count).then_some(BlockId::from_index(id.index() + 1));
        if active_region.is_none() {
            if let Some(end_idx) = loop_end[id.index()] {
                active_region = Some((buf.pos(), end_idx));
                buf.begin_jcc_region();
            }
        }
        buf.bind_label(labels[id.index()]);
        let rax_holds = emit_instrs(buf, &block.instrs, arr_base_slot, alloc, ctx);
        match &block.term {
            Term::Jump(target) => {
                if next != Some(*target) {
                    buf.emit_jcc_within_32b(buf.pos(), &[0xe9], labels[target.index()]);
                }
            }
            Term::Branch {
                rel,
                ty,
                lhs,
                rhs,
                then_block,
                else_block,
            } => {
                emit_branch_if_false(
                    buf,
                    *rel,
                    *ty,
                    *lhs,
                    *rhs,
                    alloc,
                    rax_holds.contains(lhs).then_some(*lhs),
                    labels[else_block.index()],
                );
                if next != Some(*then_block) {
                    buf.emit_rel32(&[0xe9], labels[then_block.index()]);
                }
            }
            Term::BranchArrayLenGe {
                other,
                limit,
                then_block,
                else_block,
            } => {
                let arr_base = arr_base_slot.offset_bytes();
                arrays::emit_load_header_rbx(buf, *other, ctx.global_count, arr_base);
                buf.emit_bytes(&[0x48, 0x8b, 0x43, 0x08]); // mov rax, [rbx + 8] (other.len)
                arrays::emit_load_header_rbx(buf, *limit, ctx.global_count, arr_base);
                buf.emit_bytes(&[0x48, 0x3b, 0x43, 0x08]); // cmp rax, [rbx + 8] (limit.len)
                buf.emit_rel32(&[0x0f, 0x8c], labels[else_block.index()]); // jl else_block
                if next != Some(*then_block) {
                    buf.emit_rel32(&[0xe9], labels[then_block.index()]);
                }
            }
            Term::BranchArrayLenGeImm {
                array,
                min_len,
                then_block,
                else_block,
            } => {
                let arr_base = arr_base_slot.offset_bytes();
                arrays::emit_load_header_rbx(buf, *array, ctx.global_count, arr_base);
                buf.emit_bytes(&[0x48, 0x8b, 0x43, 0x08]); // mov rax, [rbx + 8] (array.len)
                buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, min_len
                buf.emit_i64(*min_len as i64);
                buf.emit_bytes(&[0x48, 0x39, 0xc8]); // cmp rax, rcx
                buf.emit_rel32(&[0x0f, 0x82], labels[else_block.index()]); // jb else_block
                if next != Some(*then_block) {
                    buf.emit_rel32(&[0xe9], labels[then_block.index()]);
                }
            }
            Term::Return(slot) => {
                if let Some(s) = slot {
                    if !rax_holds.contains(s) {
                        emit_load_rax(buf, *s, alloc);
                    }
                }
                for &reg in alloc.used_regs().iter().rev() {
                    buf.emit_bytes(&[0x41, 0x58 | reg.low_bits()]); // pop r12..r14
                }
                buf.emit_bytes(&[0x48, 0x89, 0xec]); // mov rsp, rbp
                buf.emit_bytes(&[0x5d]); // pop rbp
                buf.emit_bytes(&[0x49, 0xff, 0xcf]); // dec r15
                buf.emit_bytes(&[0xc3]); // ret
            }
            Term::Exit => {
                buf.emit_bytes(&[0xb8]);
                buf.emit_u32(60);
                buf.emit_bytes(&[0x31, 0xff]);
                buf.emit_bytes(&[0x0f, 0x05]);
            }
        }
        if let Some((start_pos, end_idx)) = active_region {
            if id.index() == end_idx {
                buf.end_jcc_region(start_pos);
                active_region = None;
            }
        }
    }
}

fn emit_print_int_body(buf: &mut CodeBuf, signed: bool) {
    let no_nl = buf.new_label();
    let pos_label = buf.new_label();
    let loop_label = buf.new_label();
    let no_sign = buf.new_label();

    buf.emit_bytes(&[0x48, 0x83, 0xec, 0x20]);
    buf.emit_bytes(&[0x41, 0x89, 0xfa]);
    buf.emit_bytes(&[0x49, 0x89, 0xc0]);
    buf.emit_bytes(&[0x48, 0x8d, 0x74, 0x24, 0x20]);

    buf.emit_bytes(&[0x45, 0x85, 0xc9]);
    buf.emit_rel32(&[0x0f, 0x84], no_nl);
    buf.emit_bytes(&[0x48, 0xff, 0xce]);
    buf.emit_bytes(&[0xc6, 0x06, b'\n']);
    buf.bind_label(no_nl);

    if signed {
        buf.emit_bytes(&[0x48, 0x85, 0xc0]);
        buf.emit_rel32(&[0x0f, 0x89], pos_label);
        buf.emit_bytes(&[0x48, 0xf7, 0xd8]);
        buf.bind_label(pos_label);
    }

    buf.emit_bytes(&[0xb9]); buf.emit_u32(10);
    buf.bind_label(loop_label);
    buf.emit_bytes(&[0x31, 0xd2]);
    buf.emit_bytes(&[0x48, 0xf7, 0xf1]);
    buf.emit_bytes(&[0x80, 0xc2, b'0']);
    buf.emit_bytes(&[0x48, 0xff, 0xce]);
    buf.emit_bytes(&[0x88, 0x16]);
    buf.emit_bytes(&[0x48, 0x85, 0xc0]);
    buf.emit_rel32(&[0x0f, 0x85], loop_label);

    if signed {
        buf.emit_bytes(&[0x4d, 0x85, 0xc0]);
        buf.emit_rel32(&[0x0f, 0x89], no_sign);
        buf.emit_bytes(&[0x48, 0xff, 0xce]);
        buf.emit_bytes(&[0xc6, 0x06, b'-']);
        buf.bind_label(no_sign);
    }

    buf.emit_bytes(&[0x48, 0x8d, 0x54, 0x24, 0x20]);
    buf.emit_bytes(&[0x48, 0x29, 0xf2]);
    buf.emit_bytes(&[0xb8]); buf.emit_u32(1);
    buf.emit_bytes(&[0x44, 0x89, 0xd7]);
    buf.emit_bytes(&[0x0f, 0x05]);
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]);
}

pub(crate) fn encode(program: &Program) -> Vec<u8> {
    let mut buf = CodeBuf::new();
    let func_labels: Vec<usize> = (0..program.funcs.len()).map(|_| buf.new_label()).collect();
    let print_signed = buf.new_label();
    let print_unsigned = buf.new_label();
    let print_f64 = buf.new_label();
    let alloc_label = buf.new_label();
    let push_label = buf.new_label();
    let trap_labels: Vec<usize> = Trap::ALL.iter().map(|_| buf.new_label()).collect();
    let mut ctx = EmitCtx {
        global_count: program.global_count,
        func_labels: &func_labels,
        print_signed,
        print_unsigned,
        print_f64,
        alloc_label,
        push_label,
        trap_labels: &trap_labels,
        data_blobs: Vec::new(),
    };

    buf.emit_bytes(&[0x45, 0x31, 0xff]); // xor r15d, r15d (depth = 0)
    buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, DATA_VADDR
    buf.emit_i64(DATA_VADDR as i64);
    buf.emit_bytes(&[0x48, 0xb8]); // mov rax, heap_start_vaddr
    buf.emit_i64(arrays::heap_start_vaddr(program.global_count, program.array_count) as i64);
    buf.emit_bytes(&[0x48, 0x89, 0x01]); // mov [rcx], rax
    buf.emit_bytes(&[0x48, 0x89, 0xe5]); // mov rbp, rsp
    buf.emit_bytes(&[0x48, 0x81, 0xec]);
    buf.emit_u32(program.main_frame_bytes);
    let empty_alloc = RegAlloc::empty();
    emit_blocks(
        &mut buf,
        &program.main_blocks,
        FrameSlot::from_index(0),
        &empty_alloc,
        &mut ctx,
    );

    for (i, func) in program.funcs.iter().enumerate() {
        let alloc = allocate_func(func);
        buf.bind_label(func_labels[i]);
        buf.emit_bytes(&[0x49, 0xff, 0xc7]);
        buf.emit_bytes(&[0x49, 0x81, 0xff]);
        buf.emit_u32(DEPTH_LIMIT);
        buf.emit_rel32(&[0x0f, 0x8f], trap_labels[Trap::CallTooDeep.index()]);
        buf.emit_bytes(&[0x55]);
        buf.emit_bytes(&[0x48, 0x89, 0xe5]);
        buf.emit_bytes(&[0x48, 0x81, 0xec]);
        buf.emit_u32(func.frame_bytes);
        for &reg in alloc.used_regs() {
            buf.emit_bytes(&[0x41, 0x50 | reg.low_bits()]); // push r12..r14 (below frame_bytes)
        }
        let n_params = func.param_slots.len();
        for (p, &dst_slot) in func.param_slots.iter().enumerate() {
            let src_off = i32::try_from(16 + (n_params - 1 - p) * 8).expect("param off fits i32");
            if let Some(xr) = alloc.xmm_of(dst_slot) {
                f64::emit_load_xmm_param(&mut buf, xr, src_off);
            } else {
                buf.emit_bytes(&[0x48, 0x8b, 0x85]); // mov rax, [rbp + src_off]
                buf.emit_bytes(&src_off.to_le_bytes());
                emit_store_rax(&mut buf, dst_slot, &alloc);
            }
        }

        emit_blocks(&mut buf, &func.blocks, func.arr_base_slot, &alloc, &mut ctx);
    }

    buf.bind_label(print_signed);
    emit_print_int_body(&mut buf, true);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_unsigned);
    emit_print_int_body(&mut buf, false);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_f64);
    f64::emit_print_f64_body(&mut buf, &mut ctx.data_blobs);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(alloc_label);
    arrays::emit_alloc_body(&mut buf, trap_labels[Trap::OutOfMemory.index()]);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(push_label);
    arrays::emit_push_body(&mut buf, alloc_label, trap_labels[Trap::OutOfMemory.index()]);
    buf.emit_bytes(&[0xc3]);

    for trap in Trap::ALL {
        buf.bind_label(trap_labels[trap.index()]);
        emit_write_literal(&mut buf, 2, trap.text().as_bytes(), &mut ctx.data_blobs);
        buf.emit_bytes(&[0xb8]); buf.emit_u32(60);
        buf.emit_bytes(&[0xbf]); buf.emit_u32(u32::try_from(trap.status()).expect("status fits u32"));
        buf.emit_bytes(&[0x0f, 0x05]);
    }

    for (label, bytes) in ctx.data_blobs {
        buf.bind_label(label);
        buf.emit_bytes(&bytes);
    }

    buf.finish()
}
