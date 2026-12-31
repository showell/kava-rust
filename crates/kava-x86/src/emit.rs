use std::collections::BTreeMap;

use kava_lower::ValueFmt;
use kava_vocab::{
    expect_prefix, BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType, Trap,
    BACKGROUND_PREFIX, FAILURE_STATUS, HEAP_BUDGET, LINE_PREFIX, STROKE_PREFIX,
};

use crate::arith::{
    emit_binary, emit_branch_if_false, emit_load_rax, emit_load_rcx, emit_select, emit_store_rax,
    try_emit_direct_add_sub, try_emit_direct_select,
};
use crate::arrays;
use crate::elf::{array_header_vaddr, global_vaddr, HEAP_USED_VADDR};
use crate::encode::{Cc, CodeBuf};
use crate::f64;
use crate::ir::{Block, BlockId, Instr, Rhs, Term};
use crate::regs::{FrameLayout, FrameSlot, Gpr, RegAlloc, XmmReg};

/// Block-local register & EFLAGS cache maintained while emitting a basic block.
/// Centralizing updates prevents missed invalidations across instruction arms.
#[derive(Default)]
struct BlockState {
    rax_holds: Vec<FrameSlot>,
    flags_cmp: Option<(IntegerType, FrameSlot, Rhs)>,
}

impl BlockState {
    fn rax_if_holds(&self, slot: FrameSlot) -> Option<FrameSlot> {
        self.rax_holds.contains(&slot).then_some(slot)
    }

    fn set_rax(&mut self, slot: FrameSlot) {
        self.rax_holds.clear();
        self.rax_holds.push(slot);
    }

    fn also_holds_rax(&mut self, slot: FrameSlot) {
        if !self.rax_holds.contains(&slot) {
            self.rax_holds.push(slot);
        }
    }

    fn clear_rax(&mut self) {
        self.rax_holds.clear();
    }

    fn kill_slot(&mut self, written: FrameSlot) {
        self.rax_holds.retain(|s| *s != written);
        if let Some((_, l, r)) = self.flags_cmp {
            if l == written || r == Rhs::Slot(written) {
                self.flags_cmp = None;
            }
        }
    }

    fn clobber_flags(&mut self) {
        self.flags_cmp = None;
    }

    fn clobber_all(&mut self) {
        self.rax_holds.clear();
        self.flags_cmp = None;
    }

    fn matches_flags(&self, ty: IntegerType, lhs: FrameSlot, rhs: Rhs) -> bool {
        self.flags_cmp == Some((ty, lhs, rhs))
    }

    fn set_flags(&mut self, ty: IntegerType, lhs: FrameSlot, rhs: Rhs) {
        self.flags_cmp = Some((ty, lhs, rhs));
    }

    fn kill_flags_for(&mut self, written: FrameSlot) {
        if let Some((_, l, r)) = self.flags_cmp {
            if l == written || r == Rhs::Slot(written) {
                self.flags_cmp = None;
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct DataBlobs {
    entries: Vec<(usize, Vec<u8>)>,
    intern: BTreeMap<Vec<u8>, usize>,
}

impl DataBlobs {
    pub(crate) fn intern(&mut self, buf: &mut CodeBuf, text: &[u8]) -> usize {
        if let Some(&label) = self.intern.get(text) {
            return label;
        }
        let label = buf.new_label();
        self.entries.push((label, text.to_vec()));
        self.intern.insert(text.to_vec(), label);
        label
    }

    pub(crate) fn intern_string(&mut self, buf: &mut CodeBuf, text: &str) -> usize {
        let mut blob = Vec::with_capacity(8 + text.len());
        blob.extend_from_slice(&(text.len() as u64).to_le_bytes());
        blob.extend_from_slice(text.as_bytes());
        self.intern(buf, &blob)
    }

    pub(crate) fn into_entries(self) -> Vec<(usize, Vec<u8>)> {
        self.entries
    }
}

pub(crate) struct EmitCtx<'a> {
    pub(crate) enum_tables: &'a [Vec<String>],
    pub(crate) string_labels: &'a [usize],
    pub(crate) global_count: usize,
    pub(crate) func_labels: &'a [usize],
    pub(crate) print_signed: usize,
    pub(crate) print_unsigned: usize,
    pub(crate) print_f64: usize,
    pub(crate) print_str: usize,
    pub(crate) str_eq: usize,
    pub(crate) str_concat: usize,
    pub(crate) int_to_str: usize,
    pub(crate) f64_to_str: usize,
    pub(crate) alloc_label: usize,
    pub(crate) push_label: usize,
    pub(crate) trap_labels: &'a [usize],
    pub(crate) data_blobs: DataBlobs,
}

fn emit_print_rax(
    buf: &mut CodeBuf,
    fmt: ValueFmt,
    fd: u32,
    newline: bool,
    ctx: &mut EmitCtx<'_>,
) {
    match fmt {
        ValueFmt::Scalar(ty) => {
            let print_fn = print_label_for(ty, ctx);
            buf.emit_bytes(&[0xbf]);
            buf.emit_u32(fd);
            buf.emit_bytes(&[0x41, 0xb9]);
            buf.emit_u32(u32::from(newline));
            buf.call(print_fn);
        }
        ValueFmt::Enum(idx) => {
            let done = buf.new_label();
            for (tag, name) in ctx.enum_tables[idx as usize].iter().enumerate() {
                let next = buf.new_label();
                buf.emit_bytes(&[0x48, 0x3d]); // cmp rax, imm32
                buf.emit_u32(u32::try_from(tag).expect("tag fits u32"));
                buf.jcc(Cc::Ne, next);
                let mut bytes = name.as_bytes().to_vec();
                if newline {
                    bytes.push(b'\n');
                }
                emit_write_literal(buf, fd, &bytes, &mut ctx.data_blobs);
                buf.jmp(done);
                buf.bind_label(next);
            }
            buf.bind_label(done);
        }
        ValueFmt::String => {
            buf.emit_bytes(&[0xbf]);
            buf.emit_u32(fd);
            buf.emit_bytes(&[0x41, 0xb9]);
            buf.emit_u32(u32::from(newline));
            buf.call(ctx.print_str);
        }
    }
}

fn emit_print_value(
    buf: &mut CodeBuf,
    fmt: ValueFmt,
    slot: FrameSlot,
    fd: u32,
    newline: bool,
    alloc: &RegAlloc,
    st: &BlockState,
    ctx: &mut EmitCtx<'_>,
) {
    if st.rax_if_holds(slot).is_none() {
        emit_load_rax(buf, slot, alloc);
    }
    emit_print_rax(buf, fmt, fd, newline, ctx);
}

fn print_label_for(ty: ScalarType, ctx: &EmitCtx<'_>) -> usize {
    match ty {
        ScalarType::F64 => ctx.print_f64,
        ScalarType::Int(it) if it.is_signed() => ctx.print_signed,
        ScalarType::Int(_) => ctx.print_unsigned,
    }
}

pub(crate) fn emit_write_literal(
    buf: &mut CodeBuf,
    fd: u32,
    text: &[u8],
    data_blobs: &mut DataBlobs,
) {
    let label = data_blobs.intern(buf, text);
    let len = u32::try_from(text.len()).expect("literal fits u32");
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(fd);
    buf.emit_rel32(&[0x48, 0x8d, 0x35], label);
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(len);
    buf.emit_bytes(&[0x0f, 0x05]);
}

fn emit_instrs(
    buf: &mut CodeBuf,
    instrs: &[Instr],
    layout: FrameLayout,
    alloc: &RegAlloc,
    ctx: &mut EmitCtx<'_>,
) -> BlockState {
    let oob_label = ctx.trap_labels[Trap::IndexOutOfBounds.index()];
    let arr_base = layout.arr_base_slot().offset_bytes();
    let mut st = BlockState::default();
    for instr in instrs {
        match instr {
            Instr::MovImm64 { dst, bits } => {
                if *bits == 0 {
                    if let Some(d) = alloc.xmm_of(*dst) {
                        f64::emit_xorpd_zero(buf, d);
                        st.kill_slot(*dst);
                        continue;
                    }
                }
                buf.mov_ri64(Gpr::Rax, *bits);
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.kill_flags_for(*dst);
            }
            Instr::ConstString { dst, idx } => {
                let label = ctx.string_labels[*idx as usize];
                buf.emit_rel32(&[0x48, 0x8d, 0x05], label); // lea rax, [rip + label]
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.kill_flags_for(*dst);
            }
            Instr::StringConcat { dst, lhs, rhs } => {
                if st.rax_if_holds(*lhs).is_none() {
                    emit_load_rax(buf, *lhs, alloc);
                }
                emit_load_rcx(buf, *rhs, alloc);
                buf.call(ctx.str_concat);
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.clobber_flags();
            }
            Instr::StringLen { dst, src } => {
                if st.rax_if_holds(*src).is_none() {
                    emit_load_rax(buf, *src, alloc);
                }
                buf.emit_bytes(&[0x48, 0x8b, 0x00]); // mov rax, [rax]
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.kill_flags_for(*dst);
            }
            Instr::ToString { dst, fmt, src } => {
                if st.rax_if_holds(*src).is_none() {
                    emit_load_rax(buf, *src, alloc);
                }
                match *fmt {
                    ValueFmt::Scalar(ScalarType::F64) => {
                        buf.call(ctx.f64_to_str);
                    }
                    ValueFmt::Scalar(ScalarType::Int(it)) => {
                        buf.emit_bytes(&[0x41, 0xb9]); // mov r9d, signed
                        buf.emit_u32(u32::from(it.is_signed()));
                        buf.call(ctx.int_to_str);
                    }
                    ValueFmt::Enum(idx) => {
                        let done = buf.new_label();
                        for (tag, name) in ctx.enum_tables[idx as usize].iter().enumerate() {
                            let next = buf.new_label();
                            buf.emit_bytes(&[0x48, 0x3d]); // cmp rax, imm32
                            buf.emit_u32(u32::try_from(tag).expect("tag fits u32"));
                            buf.jcc(Cc::Ne, next);
                            let label = ctx.data_blobs.intern_string(buf, name);
                            buf.emit_rel32(&[0x48, 0x8d, 0x05], label); // lea rax, [rip + label]
                            buf.jmp(done);
                            buf.bind_label(next);
                        }
                        buf.bind_label(done);
                    }
                    ValueFmt::String => {
                        unreachable!("ToString cannot have ValueFmt::String");
                    }
                }
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.clobber_flags();
            }
            Instr::Copy { dst, src } => {
                if src == dst {
                    continue;
                }
                if alloc.xmm_of(*src).is_some() || alloc.xmm_of(*dst).is_some() {
                    if let Some(d) = alloc.xmm_of(*dst) {
                        f64::emit_load_xmm(buf, d, *src, alloc);
                    } else if let Some(s) = alloc.xmm_of(*src) {
                        f64::emit_store_xmm(buf, s, *dst, alloc);
                    }
                    st.kill_slot(*dst);
                    continue;
                }
                if let (Some(d), Some(s)) = (alloc.home_of(*dst), alloc.home_of(*src)) {
                    buf.mov_rr(d.gpr(), s.gpr());
                    st.kill_slot(*dst);
                    continue;
                }
                if st.rax_if_holds(*src).is_none() {
                    emit_load_rax(buf, *src, alloc);
                    st.set_rax(*src);
                }
                emit_store_rax(buf, *dst, alloc);
                st.also_holds_rax(*dst);
                st.kill_flags_for(*dst);
            }
            Instr::LoadGlobal { dst, id } => {
                buf.mov_ri64(Gpr::Rbx, global_vaddr(id.index()));
                buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 0);
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.kill_flags_for(*dst);
            }
            Instr::StoreGlobal { id, src } => {
                if st.rax_if_holds(*src).is_none() {
                    emit_load_rax(buf, *src, alloc);
                    st.set_rax(*src);
                }
                buf.mov_ri64(Gpr::Rbx, global_vaddr(id.index()));
                buf.mov_mbase_r(Gpr::Rbx, 0, Gpr::Rax);
            }
            Instr::Binary {
                dst,
                op,
                ty,
                lhs,
                rhs,
                overflow,
            } => {
                if let Some(d) = *dst {
                    if try_emit_direct_add_sub(
                        buf,
                        *op,
                        *ty,
                        *lhs,
                        *rhs,
                        d,
                        *overflow,
                        alloc,
                        ctx.trap_labels,
                    ) {
                        st.kill_slot(d);
                        // `sub dst, imm` sets EFLAGS identically to `cmp lhs, imm`
                        // when `lhs != dst` and `rhs` is a non-negative Imm32 or live slot.
                        if *op == BinOp::Sub
                            && *ty == IntegerType::U32
                            && *lhs != d
                            && *rhs != Rhs::Slot(d)
                            && !matches!(*rhs, Rhs::Imm32(v) if v < 0)
                        {
                            st.set_flags(*ty, *lhs, *rhs);
                        } else {
                            st.clobber_flags();
                        }
                        continue;
                    }
                }
                emit_binary(
                    buf,
                    *op,
                    *ty,
                    *lhs,
                    *rhs,
                    *overflow,
                    alloc,
                    st.rax_if_holds(*lhs),
                    ctx.trap_labels,
                );
                st.clobber_all();
                if let Some(d) = *dst {
                    emit_store_rax(buf, d, alloc);
                    st.set_rax(d);
                }
            }
            Instr::Select {
                dst,
                rel,
                ty,
                lhs,
                rhs,
                then_val,
                else_val,
            } => {
                let skip_cmp = st.matches_flags(*ty, *lhs, *rhs);
                if try_emit_direct_select(
                    buf, *rel, *ty, *lhs, *rhs, *then_val, *else_val, *dst, alloc, skip_cmp,
                ) {
                    st.kill_slot(*dst);
                    st.set_flags(*ty, *lhs, *rhs);
                    st.kill_flags_for(*dst);
                    continue;
                }
                emit_select(
                    buf,
                    *rel,
                    *ty,
                    *lhs,
                    *rhs,
                    *then_val,
                    *else_val,
                    alloc,
                    st.rax_if_holds(*lhs),
                    skip_cmp,
                );
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.set_flags(*ty, *lhs, *rhs);
                st.kill_flags_for(*dst);
            }
            Instr::F64Binary { dst, op, lhs, rhs } => {
                f64::emit_f64_binary_direct(buf, *op, *lhs, *rhs, *dst, alloc);
                st.kill_slot(*dst);
            }
            Instr::F64Negate { dst, val } => {
                f64::emit_f64_negate(buf, *val, alloc);
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.clobber_flags();
            }
            Instr::Sqrt { dst, val } => {
                f64::emit_f64_sqrt_direct(buf, *val, *dst, alloc);
                st.kill_slot(*dst);
            }
            Instr::ToF64 { dst, from, val } => {
                f64::emit_to_f64(buf, *from, *val, alloc);
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.clobber_flags();
            }
            Instr::RoundToI64 { dst, rounding, val } => {
                f64::emit_round_to_i64(
                    buf,
                    *rounding,
                    *val,
                    alloc,
                    ctx.trap_labels[Trap::NoI64.index()],
                );
                st.clobber_all();
                if let Some(d) = *dst {
                    emit_store_rax(buf, d, alloc);
                    st.set_rax(d);
                }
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
                    buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
                    buf.mov_r_mbase(Gpr::Rax, Gpr::Rcx, 0);
                    buf.mov_ri64(Gpr::Rbx, bytes);
                    buf.emit_bytes(&[0x48, 0x01, 0xd8]); // add rax, rbx
                    buf.jcc(Cc::B, oom_label);
                    buf.mov_ri64(Gpr::Rbx, HEAP_BUDGET);
                    buf.cmp_rr(Gpr::Rax, Gpr::Rbx);
                    buf.jcc(Cc::A, oom_label);
                    buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);
                    buf.mov_ri64(Gpr::Rdi, bytes);
                    buf.call(ctx.alloc_label); // rax = ptr
                    buf.mov_ri64(Gpr::Rbx, array_header_vaddr(ctx.global_count, id.index()));
                    buf.mov_mbase_r(Gpr::Rbx, 0, Gpr::Rax);
                    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x08]); // mov qword [rbx+8], count
                    buf.emit_bytes(&count.to_le_bytes());
                    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10]); // mov qword [rbx+16], count
                    buf.emit_bytes(&count.to_le_bytes());
                    buf.mov_rr(Gpr::Rdi, Gpr::Rax);
                    for (i, slot) in elem_slots.iter().enumerate() {
                        emit_load_rax(buf, *slot, alloc);
                        arrays::emit_elem_store_rax(buf, *elem_ty);
                        if i + 1 < elem_slots.len() {
                            buf.emit_bytes(&[0x48, 0x83, 0xc7, esz as u8]); // add rdi, esz
                        }
                    }
                } else {
                    buf.mov_ri64(Gpr::Rbx, array_header_vaddr(ctx.global_count, id.index()));
                    buf.emit_bytes(&[0x48, 0xc7, 0x03]);
                    buf.emit_u32(0);
                    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x08]);
                    buf.emit_u32(0);
                    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10]);
                    buf.emit_u32(0);
                }
                st.clobber_all();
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
                // HoistArray only touches rbx/r9/r10/r11/rsi, never rax or flags.
            }
            Instr::ArrayGet {
                dst,
                array,
                elem_ty,
                idx,
                bounds,
                hoisted_ptr,
                hoisted_len,
            } => {
                if let Some(d) = *dst {
                    if let (Some(ptr_reg), Some(idx_reg)) = (*hoisted_ptr, alloc.home_of(*idx)) {
                        let check_ok =
                            *bounds == kava_lower::BoundsCheck::Proven || hoisted_len.is_some();
                        if check_ok {
                            if let Some(dst_reg) = alloc.home_of(d) {
                                if *bounds == kava_lower::BoundsCheck::Checked {
                                    arrays::emit_direct_bounds_check(
                                        buf,
                                        idx_reg,
                                        hoisted_len.unwrap(),
                                        oob_label,
                                    );
                                }
                                arrays::emit_direct_elem_load(
                                    buf, dst_reg, *elem_ty, ptr_reg, idx_reg,
                                );
                                st.kill_slot(d);
                                if *bounds == kava_lower::BoundsCheck::Checked {
                                    st.clobber_flags();
                                }
                                continue;
                            } else if *elem_ty == ScalarType::F64 {
                                if let Some(xr) = alloc.xmm_of(d) {
                                    if *bounds == kava_lower::BoundsCheck::Checked {
                                        arrays::emit_direct_bounds_check(
                                            buf,
                                            idx_reg,
                                            hoisted_len.unwrap(),
                                            oob_label,
                                        );
                                    }
                                    arrays::emit_direct_f64_load(buf, xr, ptr_reg, idx_reg);
                                    st.kill_slot(d);
                                    if *bounds == kava_lower::BoundsCheck::Checked {
                                        st.clobber_flags();
                                    }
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
                            st.rax_if_holds(*idx),
                            oob_label,
                        );
                        if let Some(xr) = alloc.xmm_of(d) {
                            f64::emit_movsd_load_rdi(buf, xr);
                        } else {
                            f64::emit_movsd_load_rdi(buf, XmmReg::XMM0);
                            f64::emit_store_xmm(buf, XmmReg::XMM0, d, alloc);
                        }
                        st.set_rax(*idx);
                        if *bounds == kava_lower::BoundsCheck::Checked {
                            st.clobber_flags();
                        } else {
                            st.kill_flags_for(d);
                        }
                        continue;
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
                    st.rax_if_holds(*idx),
                    oob_label,
                );
                st.clear_rax();
                if let Some(d) = *dst {
                    arrays::emit_elem_load_rax(buf, *elem_ty);
                    emit_store_rax(buf, d, alloc);
                    st.set_rax(d);
                    if *bounds == kava_lower::BoundsCheck::Checked {
                        st.clobber_flags();
                    } else {
                        st.kill_flags_for(d);
                    }
                } else {
                    st.set_rax(*idx);
                    if *bounds == kava_lower::BoundsCheck::Checked {
                        st.clobber_flags();
                    }
                }
            }
            Instr::ArrayLen {
                dst,
                array,
                hoisted_len,
            } => {
                if let Some(lr) = *hoisted_len {
                    arrays::emit_load_hoisted_len_rax(buf, lr);
                } else {
                    arrays::emit_load_header_rbx(buf, *array, ctx.global_count, arr_base);
                    buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8);
                }
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.kill_flags_for(*dst);
            }
            Instr::ArrayHandle { dst, array } => {
                arrays::emit_load_header_rbx(buf, *array, ctx.global_count, arr_base);
                buf.mov_rr(Gpr::Rax, Gpr::Rbx);
                emit_store_rax(buf, *dst, alloc);
                st.set_rax(*dst);
                st.kill_flags_for(*dst);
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
                                st.clobber_flags();
                            }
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
                                    st.clobber_flags();
                                }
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
                    st.rax_if_holds(*idx),
                    oob_label,
                );
                if *elem_ty == ScalarType::F64 {
                    if let Some(xr) = alloc.xmm_of(*val) {
                        f64::emit_movsd_store_rdi(buf, xr);
                    } else {
                        f64::emit_load_xmm(buf, XmmReg::XMM0, *val, alloc);
                        f64::emit_movsd_store_rdi(buf, XmmReg::XMM0);
                    }
                    st.set_rax(*idx);
                } else {
                    if *idx != *val {
                        emit_load_rax(buf, *val, alloc);
                    }
                    arrays::emit_elem_store_rax(buf, *elem_ty);
                    st.set_rax(*val);
                }
                if *bounds == kava_lower::BoundsCheck::Checked {
                    st.clobber_flags();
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
                    buf.mov_rr(Gpr::R10, reg.gpr());
                } else if let Some(xr) = alloc.xmm_of(*val) {
                    buf.movq_r_xmm(Gpr::R10, xr);
                } else {
                    let disp = -i32::try_from(val.offset_bytes()).expect("slot fits i32");
                    buf.mov_r_mbase(Gpr::R10, Gpr::Rbp, disp);
                }
                buf.call(ctx.push_label);
                st.clobber_all();
            }
            Instr::Expect {
                rel,
                fmt,
                lhs,
                rhs,
                line,
                column,
            } => {
                let fail_label = buf.new_label();
                let ok_label = buf.new_label();
                match *fmt {
                    ValueFmt::String => {
                        if st.rax_if_holds(*lhs).is_none() {
                            emit_load_rax(buf, *lhs, alloc);
                        }
                        emit_load_rcx(buf, *rhs, alloc);
                        buf.call(ctx.str_eq);
                        buf.emit_bytes(&[0x84, 0xc0]); // test al, al
                        let fail_cc = if *rel == Relation::Equal { Cc::E } else { Cc::Ne };
                        buf.jcc(fail_cc, fail_label);
                    }
                    _ => {
                        let ty = fmt.scalar_type();
                        emit_branch_if_false(
                            buf,
                            *rel,
                            ty,
                            *lhs,
                            Rhs::Slot(*rhs),
                            alloc,
                            st.rax_if_holds(*lhs),
                            fail_label,
                        );
                    }
                }
                buf.jmp(ok_label);
                buf.bind_label(fail_label);

                // Save `lhs` and `rhs` on the stack before `emit_write_literal` /
                // `print` clobber caller-saved home registers (`r8`, `rsi`).
                emit_load_rax(buf, *rhs, alloc);
                buf.push_r(Gpr::Rax);
                emit_load_rax(buf, *lhs, alloc);
                buf.push_r(Gpr::Rax);
                let prefix = expect_prefix(*line, *column);
                emit_write_literal(buf, 2, prefix.as_bytes(), &mut ctx.data_blobs);
                buf.pop_r(Gpr::Rax);
                emit_print_rax(buf, *fmt, 2, false, ctx);
                emit_write_literal(buf, 2, rel.expect_middle().as_bytes(), &mut ctx.data_blobs);
                buf.pop_r(Gpr::Rax);
                emit_print_rax(buf, *fmt, 2, false, ctx);
                emit_write_literal(buf, 2, b"\n", &mut ctx.data_blobs);
                buf.emit_bytes(&[0xb8]);
                buf.emit_u32(60);
                buf.emit_bytes(&[0xbf]);
                buf.emit_u32(u32::try_from(FAILURE_STATUS).expect("status fits u32"));
                buf.emit_bytes(&[0x0f, 0x05]);

                buf.bind_label(ok_label);
                st.clobber_all();
            }
            Instr::Call {
                dst,
                func,
                arg_slots,
            } => {
                for slot in arg_slots {
                    if let Some(reg) = alloc.home_of(*slot) {
                        buf.push_r(reg.gpr());
                    } else if let Some(xr) = alloc.xmm_of(*slot) {
                        buf.movq_r_xmm(Gpr::Rax, xr);
                        buf.push_r(Gpr::Rax);
                    } else {
                        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
                        buf.emit_bytes(&[0xff, 0xb5]); // push qword [rbp - slot]
                        buf.emit_bytes(&disp.to_le_bytes());
                    }
                }
                buf.call(ctx.func_labels[func.index()]);
                if !arg_slots.is_empty() {
                    let bytes = u32::try_from(arg_slots.len() * 8).expect("arg bytes fit u32");
                    buf.emit_bytes(&[0x48, 0x81, 0xc4]); // add rsp, bytes
                    buf.emit_u32(bytes);
                }
                st.clobber_all();
                if let Some(d) = *dst {
                    emit_store_rax(buf, d, alloc);
                    st.set_rax(d);
                }
            }
            Instr::CallMulti {
                dsts,
                func,
                arg_slots,
            } => {
                let ret_disp = layout.ret_buf_disp();
                // Push hidden return-buffer pointer FIRST so existing params stay at
                // `[rbp + 16 + (n_params - 1 - p) * 8]` and ret_ptr sits at
                // `[rbp + 16 + n_params * 8]`.
                buf.lea_r_rbp(Gpr::Rax, ret_disp);
                buf.push_r(Gpr::Rax);
                for slot in arg_slots {
                    if let Some(reg) = alloc.home_of(*slot) {
                        buf.push_r(reg.gpr());
                    } else if let Some(xr) = alloc.xmm_of(*slot) {
                        buf.movq_r_xmm(Gpr::Rax, xr);
                        buf.push_r(Gpr::Rax);
                    } else {
                        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
                        buf.emit_bytes(&[0xff, 0xb5]); // push qword [rbp - slot]
                        buf.emit_bytes(&disp.to_le_bytes());
                    }
                }
                buf.call(ctx.func_labels[func.index()]);
                let bytes = u32::try_from((arg_slots.len() + 1) * 8).expect("arg bytes fit u32");
                buf.emit_bytes(&[0x48, 0x81, 0xc4]); // add rsp, bytes
                buf.emit_u32(bytes);
                st.clobber_all();
                for (i, dst_opt) in dsts.iter().enumerate() {
                    if let Some(d) = *dst_opt {
                        let elem_disp = ret_disp + i32::try_from(i * 8).expect("ret disp fits i32");
                        buf.mov_r_mbase(Gpr::Rax, Gpr::Rbp, elem_disp);
                        emit_store_rax(buf, d, alloc);
                    }
                }
            }
            Instr::CallPrint { fmt, slot, newline } => {
                emit_print_value(buf, *fmt, *slot, 1, *newline, alloc, &st, ctx);
                st.clobber_all();
            }
            Instr::Line { x1, y1, x2, y2 } => {
                emit_write_literal(buf, 1, LINE_PREFIX.as_bytes(), &mut ctx.data_blobs);
                for (k, slot) in [x1, y1, x2, y2].iter().enumerate() {
                    emit_load_rax(buf, **slot, alloc);
                    buf.emit_bytes(&[0xbf]);
                    buf.emit_u32(1);
                    buf.emit_bytes(&[0x41, 0xb9]);
                    buf.emit_u32(u32::from(k == 3));
                    buf.call(ctx.print_f64);
                    if k < 3 {
                        emit_write_literal(buf, 1, b" ", &mut ctx.data_blobs);
                    }
                }
                st.clobber_all();
            }
            Instr::Background { color } => {
                // Save `color` before `emit_write_literal` clobbers `rsi`.
                emit_load_rax(buf, *color, alloc);
                buf.push_r(Gpr::Rax);
                emit_write_literal(buf, 1, BACKGROUND_PREFIX.as_bytes(), &mut ctx.data_blobs);
                buf.pop_r(Gpr::Rax);
                buf.emit_bytes(&[0xbf]);
                buf.emit_u32(1);
                buf.emit_bytes(&[0x41, 0xb9]);
                buf.emit_u32(1);
                buf.call(ctx.print_str);
                st.clobber_all();
            }
            Instr::Stroke { color, width } => {
                // Save `color` before `emit_write_literal` / `print_f64` clobber `r8`/`rsi`.
                emit_load_rax(buf, *color, alloc);
                buf.push_r(Gpr::Rax);
                emit_load_rax(buf, *width, alloc);
                buf.push_r(Gpr::Rax);
                emit_write_literal(buf, 1, STROKE_PREFIX.as_bytes(), &mut ctx.data_blobs);
                buf.pop_r(Gpr::Rax);
                buf.emit_bytes(&[0xbf]);
                buf.emit_u32(1);
                buf.emit_bytes(&[0x41, 0xb9]);
                buf.emit_u32(0);
                buf.call(ctx.print_f64);
                emit_write_literal(buf, 1, b" ", &mut ctx.data_blobs);
                buf.pop_r(Gpr::Rax);
                buf.emit_bytes(&[0xbf]);
                buf.emit_u32(1);
                buf.emit_bytes(&[0x41, 0xb9]);
                buf.emit_u32(1);
                buf.call(ctx.print_str);
                st.clobber_all();
            }
        }
    }
    st
}

pub(crate) fn emit_blocks(
    buf: &mut CodeBuf,
    blocks: &PrimaryMap<BlockId, Block>,
    layout: FrameLayout,
    n_params: usize,
    alloc: &RegAlloc,
    ctx: &mut EmitCtx<'_>,
) {
    let arr_base_slot = layout.arr_base_slot();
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
        let st = emit_instrs(buf, &block.instrs, layout, alloc, ctx);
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
                    st.rax_if_holds(*lhs),
                    labels[else_block.index()],
                );
                if next != Some(*then_block) {
                    buf.jmp(labels[then_block.index()]);
                }
            }
            Term::BranchStringEq {
                equal,
                lhs,
                rhs,
                then_block,
                else_block,
            } => {
                if st.rax_if_holds(*lhs).is_none() {
                    emit_load_rax(buf, *lhs, alloc);
                }
                emit_load_rcx(buf, *rhs, alloc);
                buf.call(ctx.str_eq);
                buf.emit_bytes(&[0x84, 0xc0]); // test al, al
                let false_cc = if *equal { Cc::E } else { Cc::Ne };
                buf.jcc(false_cc, labels[else_block.index()]);
                if next != Some(*then_block) {
                    buf.jmp(labels[then_block.index()]);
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
                buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8); // other.len
                arrays::emit_load_header_rbx(buf, *limit, ctx.global_count, arr_base);
                buf.emit_bytes(&[0x48, 0x3b, 0x43, 0x08]); // cmp rax, [rbx + 8] (limit.len)
                buf.jcc(Cc::B, labels[else_block.index()]);
                if next != Some(*then_block) {
                    buf.jmp(labels[then_block.index()]);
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
                buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8); // array.len
                buf.mov_ri64(Gpr::Rcx, *min_len);
                buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
                buf.jcc(Cc::B, labels[else_block.index()]);
                if next != Some(*then_block) {
                    buf.jmp(labels[then_block.index()]);
                }
            }
            Term::Return(slot) => {
                if let Some(s) = slot {
                    if st.rax_if_holds(*s).is_none() {
                        emit_load_rax(buf, *s, alloc);
                    }
                }
                for &reg in alloc.used_regs().iter().rev() {
                    buf.pop_r(reg.gpr());
                }
                buf.mov_rr(Gpr::Rsp, Gpr::Rbp);
                buf.pop_r(Gpr::Rbp);
                buf.emit_bytes(&[0x49, 0xff, 0xcf]); // dec r15
                buf.emit_bytes(&[0xc3]); // ret
            }
            Term::ReturnMulti(slots) => {
                let ret_ptr_off =
                    i32::try_from(16 + n_params * 8).expect("ret_ptr offset fits i32");
                buf.mov_r_mbase(Gpr::Rbx, Gpr::Rbp, ret_ptr_off);
                for (i, &s) in slots.iter().enumerate() {
                    emit_load_rax(buf, s, alloc);
                    let disp = i32::try_from(i * 8).expect("ret elem disp fits i32");
                    buf.mov_mbase_r(Gpr::Rbx, disp, Gpr::Rax);
                }
                for &reg in alloc.used_regs().iter().rev() {
                    buf.pop_r(reg.gpr());
                }
                buf.mov_rr(Gpr::Rsp, Gpr::Rbp);
                buf.pop_r(Gpr::Rbp);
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
