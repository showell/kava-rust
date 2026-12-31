use std::collections::BTreeMap;

use kava_lower::{ArrayGlobalId, ArrayRef, FuncId, ToStringFmt, ValueFmt};
use kava_vocab::{
    expect_prefix, BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType, Trap,
    BACKGROUND_PREFIX, FAILURE_STATUS, HEAP_BUDGET, LINE_PREFIX, STROKE_PREFIX,
};

use crate::arith::{
    emit_binary, emit_branch_if_false, emit_load_rax, emit_load_rcx, emit_select, emit_store_rax,
    try_emit_direct_add_sub, try_emit_direct_select, BinarySpec, CmpSpec, SelectSpec,
};
use crate::arrays::{self, ArrFrame, ElemAddr};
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

struct BlockEmitter<'a, 'b> {
    buf: &'a mut CodeBuf,
    layout: FrameLayout,
    alloc: &'a RegAlloc,
    ctx: &'a mut EmitCtx<'b>,
    arr_frame: ArrFrame,
    st: BlockState,
}

impl BlockEmitter<'_, '_> {
    fn emit_to_string(&mut self, dst: FrameSlot, fmt: ToStringFmt, src: FrameSlot) {
        if self.st.rax_if_holds(src).is_none() {
            emit_load_rax(self.buf, src, self.alloc);
        }
        match fmt {
            ToStringFmt::Scalar(ScalarType::F64) => {
                self.buf.call(self.ctx.f64_to_str);
            }
            ToStringFmt::Scalar(ScalarType::Int(it)) => {
                self.buf.emit_bytes(&[0x41, 0xb9]); // mov r9d, signed
                self.buf.emit_u32(u32::from(it.is_signed()));
                self.buf.call(self.ctx.int_to_str);
            }
            ToStringFmt::Enum(idx) => {
                let done = self.buf.new_label();
                for (tag, name) in self.ctx.enum_tables[idx as usize].iter().enumerate() {
                    let next = self.buf.new_label();
                    self.buf.emit_bytes(&[0x48, 0x3d]); // cmp rax, imm32
                    self.buf.emit_u32(u32::try_from(tag).expect("tag fits u32"));
                    self.buf.jcc(Cc::Ne, next);
                    let label = self.ctx.data_blobs.intern_string(self.buf, name);
                    self.buf.emit_rel32(&[0x48, 0x8d, 0x05], label); // lea rax, [rip + label]
                    self.buf.jmp(done);
                    self.buf.bind_label(next);
                }
                self.buf.bind_label(done);
            }
        }
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.set_rax(dst);
        self.st.clobber_flags();
    }

    fn emit_copy(&mut self, dst: FrameSlot, src: FrameSlot) {
        if src == dst {
            return;
        }
        if self.alloc.xmm_of(src).is_some() || self.alloc.xmm_of(dst).is_some() {
            if let Some(d) = self.alloc.xmm_of(dst) {
                f64::emit_load_xmm(self.buf, d, src, self.alloc);
            } else if let Some(s) = self.alloc.xmm_of(src) {
                f64::emit_store_xmm(self.buf, s, dst, self.alloc);
            }
            self.st.kill_slot(dst);
            return;
        }
        if let (Some(d), Some(s)) = (self.alloc.home_of(dst), self.alloc.home_of(src)) {
            self.buf.mov_rr(d.gpr(), s.gpr());
            self.st.kill_slot(dst);
            return;
        }
        if self.st.rax_if_holds(src).is_none() {
            emit_load_rax(self.buf, src, self.alloc);
            self.st.set_rax(src);
        }
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.also_holds_rax(dst);
        self.st.kill_flags_for(dst);
    }

    fn emit_binary_instr(&mut self, dst: Option<FrameSlot>, spec: BinarySpec) {
        if let Some(d) = dst {
            if try_emit_direct_add_sub(self.buf, spec, d, self.alloc, self.ctx.trap_labels) {
                self.st.kill_slot(d);
                // `sub dst, imm` sets EFLAGS identically to `cmp lhs, imm`
                // when `lhs != dst` and `rhs` is a non-negative Imm32 or live slot.
                if spec.op == BinOp::Sub
                    && spec.ty == IntegerType::U32
                    && spec.lhs != d
                    && spec.rhs != Rhs::Slot(d)
                    && !matches!(spec.rhs, Rhs::Imm32(v) if v < 0)
                {
                    self.st.set_flags(spec.ty, spec.lhs, spec.rhs);
                } else {
                    self.st.clobber_flags();
                }
                return;
            }
        }
        emit_binary(
            self.buf,
            spec,
            self.alloc,
            self.st.rax_if_holds(spec.lhs),
            self.ctx.trap_labels,
        );
        self.st.clobber_all();
        if let Some(d) = dst {
            emit_store_rax(self.buf, d, self.alloc);
            self.st.set_rax(d);
        }
    }

    fn emit_select_instr(&mut self, dst: FrameSlot, sel: SelectSpec) {
        let skip_cmp = self.st.matches_flags(sel.ty, sel.lhs, sel.rhs);
        if try_emit_direct_select(self.buf, sel, dst, self.alloc, skip_cmp) {
            self.st.kill_slot(dst);
            self.st.set_flags(sel.ty, sel.lhs, sel.rhs);
            self.st.kill_flags_for(dst);
            return;
        }
        emit_select(
            self.buf,
            sel,
            self.alloc,
            self.st.rax_if_holds(sel.lhs),
            skip_cmp,
        );
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.set_rax(dst);
        self.st.set_flags(sel.ty, sel.lhs, sel.rhs);
        self.st.kill_flags_for(dst);
    }

    fn emit_init_array(&mut self, id: ArrayGlobalId, elem_ty: ScalarType, elem_slots: &[FrameSlot]) {
        let count = i32::try_from(elem_slots.len()).expect("array literal len fits i32");
        if count > 0 {
            let esz = elem_ty.byte_size();
            let bytes = (elem_slots.len() as u64) * (esz as u64);
            let oom_label = self.ctx.trap_labels[Trap::OutOfMemory.index()];
            self.buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
            self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rcx, 0);
            self.buf.mov_ri64(Gpr::Rbx, bytes);
            self.buf.emit_bytes(&[0x48, 0x01, 0xd8]); // add rax, rbx
            self.buf.jcc(Cc::B, oom_label);
            self.buf.mov_ri64(Gpr::Rbx, HEAP_BUDGET);
            self.buf.cmp_rr(Gpr::Rax, Gpr::Rbx);
            self.buf.jcc(Cc::A, oom_label);
            self.buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);
            self.buf.mov_ri64(Gpr::Rdi, bytes);
            self.buf.call(self.ctx.alloc_label); // rax = ptr
            self.buf
                .mov_ri64(Gpr::Rbx, array_header_vaddr(self.ctx.global_count, id.index()));
            self.buf.mov_mbase_r(Gpr::Rbx, 0, Gpr::Rax);
            self.buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x08]); // mov qword [rbx+8], count
            self.buf.emit_bytes(&count.to_le_bytes());
            self.buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10]); // mov qword [rbx+16], count
            self.buf.emit_bytes(&count.to_le_bytes());
            self.buf.mov_rr(Gpr::Rdi, Gpr::Rax);
            for (i, slot) in elem_slots.iter().enumerate() {
                emit_load_rax(self.buf, *slot, self.alloc);
                arrays::emit_elem_store_rax(self.buf, elem_ty);
                if i + 1 < elem_slots.len() {
                    self.buf.emit_bytes(&[0x48, 0x83, 0xc7, esz as u8]); // add rdi, esz
                }
            }
        } else {
            self.buf
                .mov_ri64(Gpr::Rbx, array_header_vaddr(self.ctx.global_count, id.index()));
            self.buf.emit_bytes(&[0x48, 0xc7, 0x03]);
            self.buf.emit_u32(0);
            self.buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x08]);
            self.buf.emit_u32(0);
            self.buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10]);
            self.buf.emit_u32(0);
        }
        self.st.clobber_all();
    }

    fn emit_array_get(&mut self, dst: Option<FrameSlot>, elem: ElemAddr) {
        let oob_label = self.arr_frame.oob_label;
        if let Some(d) = dst {
            if let (Some(ptr_reg), Some(idx_reg)) = (elem.hoisted_ptr, self.alloc.home_of(elem.idx))
            {
                let direct_check = match (elem.bounds, elem.hoisted_len) {
                    (kava_lower::BoundsCheck::Proven, _) => Some(None),
                    (kava_lower::BoundsCheck::Checked, Some(lr)) => Some(Some(lr)),
                    (kava_lower::BoundsCheck::Checked, None) => None,
                };
                if let Some(len_reg) = direct_check {
                    if let Some(dst_reg) = self.alloc.home_of(d) {
                        if let Some(lr) = len_reg {
                            arrays::emit_direct_bounds_check(self.buf, idx_reg, lr, oob_label);
                            self.st.clobber_flags();
                        }
                        arrays::emit_direct_elem_load(
                            self.buf,
                            dst_reg,
                            elem.elem_ty,
                            ptr_reg,
                            idx_reg,
                        );
                        self.st.kill_slot(d);
                        return;
                    } else if elem.elem_ty == ScalarType::F64 {
                        if let Some(xr) = self.alloc.xmm_of(d) {
                            if let Some(lr) = len_reg {
                                arrays::emit_direct_bounds_check(self.buf, idx_reg, lr, oob_label);
                                self.st.clobber_flags();
                            }
                            arrays::emit_direct_f64_load(self.buf, xr, ptr_reg, idx_reg);
                            self.st.kill_slot(d);
                            return;
                        }
                    }
                }
            }
            if elem.elem_ty == ScalarType::F64 {
                arrays::emit_elem_addr_rdi(
                    self.buf,
                    elem,
                    self.arr_frame,
                    self.alloc,
                    self.st.rax_if_holds(elem.idx),
                );
                if let Some(xr) = self.alloc.xmm_of(d) {
                    f64::emit_movsd_load_rdi(self.buf, xr);
                } else {
                    f64::emit_movsd_load_rdi(self.buf, XmmReg::XMM0);
                    f64::emit_store_xmm(self.buf, XmmReg::XMM0, d, self.alloc);
                }
                self.st.set_rax(elem.idx);
                if elem.bounds == kava_lower::BoundsCheck::Checked {
                    self.st.clobber_flags();
                } else {
                    self.st.kill_flags_for(d);
                }
                return;
            }
        }
        arrays::emit_elem_addr_rdi(
            self.buf,
            elem,
            self.arr_frame,
            self.alloc,
            self.st.rax_if_holds(elem.idx),
        );
        self.st.clear_rax();
        if let Some(d) = dst {
            arrays::emit_elem_load_rax(self.buf, elem.elem_ty);
            emit_store_rax(self.buf, d, self.alloc);
            self.st.set_rax(d);
            if elem.bounds == kava_lower::BoundsCheck::Checked {
                self.st.clobber_flags();
            } else {
                self.st.kill_flags_for(d);
            }
        } else {
            self.st.set_rax(elem.idx);
            if elem.bounds == kava_lower::BoundsCheck::Checked {
                self.st.clobber_flags();
            }
        }
    }

    fn emit_array_set(&mut self, elem: ElemAddr, val: FrameSlot) {
        let oob_label = self.arr_frame.oob_label;
        if let (Some(ptr_reg), Some(idx_reg)) = (elem.hoisted_ptr, self.alloc.home_of(elem.idx)) {
            let direct_check = match (elem.bounds, elem.hoisted_len) {
                (kava_lower::BoundsCheck::Proven, _) => Some(None),
                (kava_lower::BoundsCheck::Checked, Some(lr)) => Some(Some(lr)),
                (kava_lower::BoundsCheck::Checked, None) => None,
            };
            if let Some(len_reg) = direct_check {
                if let Some(val_reg) = self.alloc.home_of(val) {
                    if let Some(lr) = len_reg {
                        arrays::emit_direct_bounds_check(self.buf, idx_reg, lr, oob_label);
                        self.st.clobber_flags();
                    }
                    arrays::emit_direct_elem_store(
                        self.buf,
                        val_reg,
                        elem.elem_ty,
                        ptr_reg,
                        idx_reg,
                    );
                    return;
                } else if elem.elem_ty == ScalarType::F64 {
                    if let Some(xr) = self.alloc.xmm_of(val) {
                        if let Some(lr) = len_reg {
                            arrays::emit_direct_bounds_check(self.buf, idx_reg, lr, oob_label);
                            self.st.clobber_flags();
                        }
                        arrays::emit_direct_f64_store(self.buf, xr, ptr_reg, idx_reg);
                        return;
                    }
                }
            }
        }
        arrays::emit_elem_addr_rdi(
            self.buf,
            elem,
            self.arr_frame,
            self.alloc,
            self.st.rax_if_holds(elem.idx),
        );
        if elem.elem_ty == ScalarType::F64 {
            if let Some(xr) = self.alloc.xmm_of(val) {
                f64::emit_movsd_store_rdi(self.buf, xr);
            } else {
                f64::emit_load_xmm(self.buf, XmmReg::XMM0, val, self.alloc);
                f64::emit_movsd_store_rdi(self.buf, XmmReg::XMM0);
            }
            self.st.set_rax(elem.idx);
        } else {
            if elem.idx != val {
                emit_load_rax(self.buf, val, self.alloc);
            }
            arrays::emit_elem_store_rax(self.buf, elem.elem_ty);
            self.st.set_rax(val);
        }
        if elem.bounds == kava_lower::BoundsCheck::Checked {
            self.st.clobber_flags();
        }
    }

    fn emit_array_push(&mut self, array: ArrayRef, elem_ty: ScalarType, val: FrameSlot) {
        arrays::emit_load_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.arr_frame.arr_base_slot,
        );
        self.buf.emit_bytes(&[0xbf]); // mov edi, elem_size
        self.buf.emit_u32(elem_ty.byte_size());
        if let Some(reg) = self.alloc.home_of(val) {
            self.buf.mov_rr(Gpr::R10, reg.gpr());
        } else if let Some(xr) = self.alloc.xmm_of(val) {
            self.buf.movq_r_xmm(Gpr::R10, xr);
        } else {
            let disp = -i32::try_from(val.offset_bytes()).expect("slot fits i32");
            self.buf.mov_r_mbase(Gpr::R10, Gpr::Rbp, disp);
        }
        self.buf.call(self.ctx.push_label);
        self.st.clobber_all();
    }

    fn emit_expect(
        &mut self,
        rel: Relation,
        fmt: ValueFmt,
        lhs: FrameSlot,
        rhs: FrameSlot,
        loc: (usize, usize),
    ) {
        let fail_label = self.buf.new_label();
        let ok_label = self.buf.new_label();
        match fmt {
            ValueFmt::String => {
                if self.st.rax_if_holds(lhs).is_none() {
                    emit_load_rax(self.buf, lhs, self.alloc);
                }
                emit_load_rcx(self.buf, rhs, self.alloc);
                self.buf.call(self.ctx.str_eq);
                self.buf.emit_bytes(&[0x84, 0xc0]); // test al, al
                let fail_cc = if rel == Relation::Equal { Cc::E } else { Cc::Ne };
                self.buf.jcc(fail_cc, fail_label);
            }
            ValueFmt::Scalar(_) | ValueFmt::Enum(_) => {
                emit_branch_if_false(
                    self.buf,
                    CmpSpec {
                        rel,
                        ty: fmt.scalar_type(),
                        lhs,
                        rhs: Rhs::Slot(rhs),
                    },
                    self.alloc,
                    self.st.rax_if_holds(lhs),
                    fail_label,
                );
            }
        }
        self.buf.jmp(ok_label);
        self.buf.bind_label(fail_label);

        // Save `lhs` and `rhs` on the stack before `emit_write_literal` /
        // `print` clobber caller-saved home registers (`r8`, `rsi`).
        emit_load_rax(self.buf, rhs, self.alloc);
        self.buf.push_r(Gpr::Rax);
        emit_load_rax(self.buf, lhs, self.alloc);
        self.buf.push_r(Gpr::Rax);
        let prefix = expect_prefix(loc.0, loc.1);
        emit_write_literal(self.buf, 2, prefix.as_bytes(), &mut self.ctx.data_blobs);
        self.buf.pop_r(Gpr::Rax);
        emit_print_rax(self.buf, fmt, 2, false, self.ctx);
        emit_write_literal(
            self.buf,
            2,
            rel.expect_middle().as_bytes(),
            &mut self.ctx.data_blobs,
        );
        self.buf.pop_r(Gpr::Rax);
        emit_print_rax(self.buf, fmt, 2, false, self.ctx);
        emit_write_literal(self.buf, 2, b"\n", &mut self.ctx.data_blobs);
        self.buf.emit_bytes(&[0xb8]);
        self.buf.emit_u32(60);
        self.buf.emit_bytes(&[0xbf]);
        self.buf
            .emit_u32(u32::try_from(FAILURE_STATUS).expect("status fits u32"));
        self.buf.emit_bytes(&[0x0f, 0x05]);

        self.buf.bind_label(ok_label);
        self.st.clobber_all();
    }

    fn emit_push_args(&mut self, arg_slots: &[FrameSlot]) {
        for slot in arg_slots {
            if let Some(reg) = self.alloc.home_of(*slot) {
                self.buf.push_r(reg.gpr());
            } else if let Some(xr) = self.alloc.xmm_of(*slot) {
                self.buf.movq_r_xmm(Gpr::Rax, xr);
                self.buf.push_r(Gpr::Rax);
            } else {
                let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
                self.buf.emit_bytes(&[0xff, 0xb5]); // push qword [rbp - slot]
                self.buf.emit_bytes(&disp.to_le_bytes());
            }
        }
    }

    fn emit_call(&mut self, dst: Option<FrameSlot>, func: FuncId, arg_slots: &[FrameSlot]) {
        self.emit_push_args(arg_slots);
        self.buf.call(self.ctx.func_labels[func.index()]);
        if !arg_slots.is_empty() {
            let bytes = u32::try_from(arg_slots.len() * 8).expect("arg bytes fit u32");
            self.buf.emit_bytes(&[0x48, 0x81, 0xc4]); // add rsp, bytes
            self.buf.emit_u32(bytes);
        }
        self.st.clobber_all();
        if let Some(d) = dst {
            emit_store_rax(self.buf, d, self.alloc);
            self.st.set_rax(d);
        }
    }

    fn emit_call_multi(
        &mut self,
        dsts: &[Option<FrameSlot>],
        func: FuncId,
        arg_slots: &[FrameSlot],
    ) {
        let ret_disp = self.layout.ret_buf_disp();
        // Push hidden return-buffer pointer FIRST so existing params stay at
        // `[rbp + 16 + (n_params - 1 - p) * 8]` and ret_ptr sits at
        // `[rbp + 16 + n_params * 8]`.
        self.buf.lea_r_rbp(Gpr::Rax, ret_disp);
        self.buf.push_r(Gpr::Rax);
        self.emit_push_args(arg_slots);
        self.buf.call(self.ctx.func_labels[func.index()]);
        let bytes = u32::try_from((arg_slots.len() + 1) * 8).expect("arg bytes fit u32");
        self.buf.emit_bytes(&[0x48, 0x81, 0xc4]); // add rsp, bytes
        self.buf.emit_u32(bytes);
        self.st.clobber_all();
        for (i, dst_opt) in dsts.iter().enumerate() {
            if let Some(d) = *dst_opt {
                let elem_disp = ret_disp + i32::try_from(i * 8).expect("ret disp fits i32");
                self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbp, elem_disp);
                emit_store_rax(self.buf, d, self.alloc);
            }
        }
    }

    fn emit_draw_line(&mut self, coords: [FrameSlot; 4]) {
        emit_write_literal(self.buf, 1, LINE_PREFIX.as_bytes(), &mut self.ctx.data_blobs);
        for (k, slot) in coords.iter().enumerate() {
            emit_load_rax(self.buf, *slot, self.alloc);
            self.buf.emit_bytes(&[0xbf]);
            self.buf.emit_u32(1);
            self.buf.emit_bytes(&[0x41, 0xb9]);
            self.buf.emit_u32(u32::from(k == 3));
            self.buf.call(self.ctx.print_f64);
            if k < 3 {
                emit_write_literal(self.buf, 1, b" ", &mut self.ctx.data_blobs);
            }
        }
        self.st.clobber_all();
    }

    fn emit_draw_background(&mut self, color: FrameSlot) {
        // Save `color` before `emit_write_literal` clobbers `rsi`.
        emit_load_rax(self.buf, color, self.alloc);
        self.buf.push_r(Gpr::Rax);
        emit_write_literal(
            self.buf,
            1,
            BACKGROUND_PREFIX.as_bytes(),
            &mut self.ctx.data_blobs,
        );
        self.buf.pop_r(Gpr::Rax);
        self.buf.emit_bytes(&[0xbf]);
        self.buf.emit_u32(1);
        self.buf.emit_bytes(&[0x41, 0xb9]);
        self.buf.emit_u32(1);
        self.buf.call(self.ctx.print_str);
        self.st.clobber_all();
    }

    fn emit_draw_stroke(&mut self, color: FrameSlot, width: FrameSlot) {
        // Save `color` before `emit_write_literal` / `print_f64` clobber `r8`/`rsi`.
        emit_load_rax(self.buf, color, self.alloc);
        self.buf.push_r(Gpr::Rax);
        emit_load_rax(self.buf, width, self.alloc);
        self.buf.push_r(Gpr::Rax);
        emit_write_literal(
            self.buf,
            1,
            STROKE_PREFIX.as_bytes(),
            &mut self.ctx.data_blobs,
        );
        self.buf.pop_r(Gpr::Rax);
        self.buf.emit_bytes(&[0xbf]);
        self.buf.emit_u32(1);
        self.buf.emit_bytes(&[0x41, 0xb9]);
        self.buf.emit_u32(0);
        self.buf.call(self.ctx.print_f64);
        emit_write_literal(self.buf, 1, b" ", &mut self.ctx.data_blobs);
        self.buf.pop_r(Gpr::Rax);
        self.buf.emit_bytes(&[0xbf]);
        self.buf.emit_u32(1);
        self.buf.emit_bytes(&[0x41, 0xb9]);
        self.buf.emit_u32(1);
        self.buf.call(self.ctx.print_str);
        self.st.clobber_all();
    }

    fn emit_one(&mut self, instr: &Instr) {
        let arr_base = self.arr_frame.arr_base_slot;
        match instr {
            Instr::MovImm64 { dst, bits } => {
                if *bits == 0 {
                    if let Some(d) = self.alloc.xmm_of(*dst) {
                        f64::emit_xorpd_zero(self.buf, d);
                        self.st.kill_slot(*dst);
                        return;
                    }
                }
                self.buf.mov_ri64(Gpr::Rax, *bits);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::ConstString { dst, idx } => {
                let label = self.ctx.string_labels[*idx as usize];
                self.buf.emit_rel32(&[0x48, 0x8d, 0x05], label); // lea rax, [rip + label]
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::StringConcat { dst, lhs, rhs } => {
                if self.st.rax_if_holds(*lhs).is_none() {
                    emit_load_rax(self.buf, *lhs, self.alloc);
                }
                emit_load_rcx(self.buf, *rhs, self.alloc);
                self.buf.call(self.ctx.str_concat);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.clobber_flags();
            }
            Instr::StringLen { dst, src } => {
                if self.st.rax_if_holds(*src).is_none() {
                    emit_load_rax(self.buf, *src, self.alloc);
                }
                self.buf.emit_bytes(&[0x48, 0x8b, 0x00]); // mov rax, [rax]
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::ToString { dst, fmt, src } => self.emit_to_string(*dst, *fmt, *src),
            Instr::Copy { dst, src } => self.emit_copy(*dst, *src),
            Instr::LoadGlobal { dst, id } => {
                self.buf.mov_ri64(Gpr::Rbx, global_vaddr(id.index()));
                self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 0);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::StoreGlobal { id, src } => {
                if self.st.rax_if_holds(*src).is_none() {
                    emit_load_rax(self.buf, *src, self.alloc);
                    self.st.set_rax(*src);
                }
                self.buf.mov_ri64(Gpr::Rbx, global_vaddr(id.index()));
                self.buf.mov_mbase_r(Gpr::Rbx, 0, Gpr::Rax);
            }
            Instr::Binary {
                dst,
                op,
                ty,
                lhs,
                rhs,
                overflow,
            } => self.emit_binary_instr(
                *dst,
                BinarySpec {
                    op: *op,
                    ty: *ty,
                    lhs: *lhs,
                    rhs: *rhs,
                    overflow: *overflow,
                },
            ),
            Instr::Select {
                dst,
                rel,
                ty,
                lhs,
                rhs,
                then_val,
                else_val,
            } => self.emit_select_instr(
                *dst,
                SelectSpec {
                    rel: *rel,
                    ty: *ty,
                    lhs: *lhs,
                    rhs: *rhs,
                    then_val: *then_val,
                    else_val: *else_val,
                },
            ),
            Instr::F64Binary { dst, op, lhs, rhs } => {
                f64::emit_f64_binary_direct(self.buf, *op, *lhs, *rhs, *dst, self.alloc);
                self.st.kill_slot(*dst);
            }
            Instr::F64Negate { dst, val } => {
                f64::emit_f64_negate(self.buf, *val, self.alloc);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.clobber_flags();
            }
            Instr::Sqrt { dst, val } => {
                f64::emit_f64_sqrt_direct(self.buf, *val, *dst, self.alloc);
                self.st.kill_slot(*dst);
            }
            Instr::ToF64 { dst, from, val } => {
                f64::emit_to_f64(self.buf, *from, *val, self.alloc);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.clobber_flags();
            }
            Instr::RoundToI64 { dst, rounding, val } => {
                f64::emit_round_to_i64(
                    self.buf,
                    *rounding,
                    *val,
                    self.alloc,
                    self.ctx.trap_labels[Trap::NoI64.index()],
                );
                self.st.clobber_all();
                if let Some(d) = *dst {
                    emit_store_rax(self.buf, d, self.alloc);
                    self.st.set_rax(d);
                }
            }
            Instr::InitArray {
                id,
                elem_ty,
                elem_slots,
            } => self.emit_init_array(*id, *elem_ty, elem_slots),
            Instr::HoistArray {
                array,
                ptr_reg,
                len_reg,
            } => {
                arrays::emit_hoist_array(
                    self.buf,
                    *array,
                    *ptr_reg,
                    *len_reg,
                    self.ctx.global_count,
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
            } => self.emit_array_get(
                *dst,
                ElemAddr {
                    array: *array,
                    elem_ty: *elem_ty,
                    idx: *idx,
                    bounds: *bounds,
                    hoisted_ptr: *hoisted_ptr,
                    hoisted_len: *hoisted_len,
                },
            ),
            Instr::ArrayLen {
                dst,
                array,
                hoisted_len,
            } => {
                if let Some(lr) = *hoisted_len {
                    arrays::emit_load_hoisted_len_rax(self.buf, lr);
                } else {
                    arrays::emit_load_header_rbx(self.buf, *array, self.ctx.global_count, arr_base);
                    self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8);
                }
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::ArrayHandle { dst, array } => {
                arrays::emit_load_header_rbx(self.buf, *array, self.ctx.global_count, arr_base);
                self.buf.mov_rr(Gpr::Rax, Gpr::Rbx);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::ArraySet {
                array,
                elem_ty,
                idx,
                val,
                bounds,
                hoisted_ptr,
                hoisted_len,
            } => self.emit_array_set(
                ElemAddr {
                    array: *array,
                    elem_ty: *elem_ty,
                    idx: *idx,
                    bounds: *bounds,
                    hoisted_ptr: *hoisted_ptr,
                    hoisted_len: *hoisted_len,
                },
                *val,
            ),
            Instr::ArrayPush {
                array,
                elem_ty,
                val,
            } => self.emit_array_push(*array, *elem_ty, *val),
            Instr::Expect {
                rel,
                fmt,
                lhs,
                rhs,
                line,
                column,
            } => self.emit_expect(*rel, *fmt, *lhs, *rhs, (*line, *column)),
            Instr::Call {
                dst,
                func,
                arg_slots,
            } => self.emit_call(*dst, *func, arg_slots),
            Instr::CallMulti {
                dsts,
                func,
                arg_slots,
            } => self.emit_call_multi(dsts, *func, arg_slots),
            Instr::CallPrint { fmt, slot, newline } => {
                if self.st.rax_if_holds(*slot).is_none() {
                    emit_load_rax(self.buf, *slot, self.alloc);
                }
                emit_print_rax(self.buf, *fmt, 1, *newline, self.ctx);
                self.st.clobber_all();
            }
            Instr::Line { x1, y1, x2, y2 } => self.emit_draw_line([*x1, *y1, *x2, *y2]),
            Instr::Background { color } => self.emit_draw_background(*color),
            Instr::Stroke { color, width } => self.emit_draw_stroke(*color, *width),
        }
    }
}

fn emit_instrs(
    buf: &mut CodeBuf,
    instrs: &[Instr],
    layout: FrameLayout,
    alloc: &RegAlloc,
    ctx: &mut EmitCtx<'_>,
) -> BlockState {
    let arr_frame = ArrFrame {
        global_count: ctx.global_count,
        arr_base_slot: layout.arr_base_slot().offset_bytes(),
        oob_label: ctx.trap_labels[Trap::IndexOutOfBounds.index()],
    };
    let mut emitter = BlockEmitter {
        buf,
        layout,
        alloc,
        ctx,
        arr_frame,
        st: BlockState::default(),
    };
    for instr in instrs {
        emitter.emit_one(instr);
    }
    emitter.st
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
                    CmpSpec {
                        rel: *rel,
                        ty: *ty,
                        lhs: *lhs,
                        rhs: *rhs,
                    },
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
