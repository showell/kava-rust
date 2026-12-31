use kava_lower::{ArrayGlobalId, ArrayRef};
use kava_vocab::{Id, ScalarType, Trap, HEAP_BUDGET};

use crate::arith::{emit_load_rax, emit_store_rax};
use crate::arrays::{self, ElemAddr};
use crate::elf::{array_header_vaddr, DATA_VADDR, HEAP_BYTES, HEAP_USED_VADDR};
use crate::emit_instr::BlockEmitter;
use crate::encode::Cc;
use crate::f64;
use crate::regs::{FrameSlot, Gpr, XmmReg};

impl BlockEmitter<'_, '_> {
    pub(crate) fn emit_init_array(
        &mut self,
        id: ArrayGlobalId,
        elem_ty: ScalarType,
        elem_slots: &[FrameSlot],
    ) {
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

    pub(crate) fn emit_array_get(&mut self, dst: Option<FrameSlot>, elem: ElemAddr) {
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
                            dst_reg.gpr(),
                            elem.elem_ty,
                            ptr_reg.gpr(),
                            idx_reg.gpr(),
                        );
                        self.st.kill_slot(d);
                        return;
                    } else if elem.elem_ty == ScalarType::F64 {
                        if let Some(xr) = self.alloc.xmm_of(d) {
                            if let Some(lr) = len_reg {
                                arrays::emit_direct_bounds_check(self.buf, idx_reg, lr, oob_label);
                                self.st.clobber_flags();
                            }
                            arrays::emit_direct_f64_load(
                                self.buf,
                                xr,
                                ptr_reg.gpr(),
                                idx_reg.gpr(),
                            );
                            self.st.kill_slot(d);
                            return;
                        }
                    }
                }
            }
            if elem.hoisted_ptr.is_none() && elem.bounds == kava_lower::BoundsCheck::Proven {
                arrays::emit_load_ptr_rdi(
                    self.buf,
                    elem.array,
                    self.arr_frame.global_count,
                    self.arr_frame.arr_base_slot,
                );
                let idx_gpr = if let Some(idx_reg) = self.alloc.home_of(elem.idx) {
                    idx_reg.gpr()
                } else {
                    if self.st.rax_if_holds(elem.idx).is_none() {
                        emit_load_rax(self.buf, elem.idx, self.alloc);
                    }
                    self.st.set_rax(elem.idx);
                    Gpr::Rax
                };
                if elem.elem_ty == ScalarType::F64 {
                    if let Some(xr) = self.alloc.xmm_of(d) {
                        arrays::emit_direct_f64_load(self.buf, xr, Gpr::Rdi, idx_gpr);
                    } else {
                        arrays::emit_direct_f64_load(self.buf, XmmReg::XMM0, Gpr::Rdi, idx_gpr);
                        f64::emit_store_xmm(self.buf, XmmReg::XMM0, d, self.alloc);
                    }
                    self.st.kill_slot(d);
                    return;
                } else if let Some(dst_reg) = self.alloc.home_of(d) {
                    arrays::emit_direct_elem_load(
                        self.buf,
                        dst_reg.gpr(),
                        elem.elem_ty,
                        Gpr::Rdi,
                        idx_gpr,
                    );
                    self.st.kill_slot(d);
                    return;
                } else {
                    arrays::emit_direct_elem_load(
                        self.buf,
                        Gpr::Rax,
                        elem.elem_ty,
                        Gpr::Rdi,
                        idx_gpr,
                    );
                    emit_store_rax(self.buf, d, self.alloc);
                    self.st.set_rax(d);
                    self.st.kill_flags_for(d);
                    return;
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

    pub(crate) fn emit_array_set(&mut self, elem: ElemAddr, val: FrameSlot) {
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
                        val_reg.gpr(),
                        elem.elem_ty,
                        ptr_reg.gpr(),
                        idx_reg.gpr(),
                    );
                    return;
                } else if elem.elem_ty == ScalarType::F64 {
                    if let Some(xr) = self.alloc.xmm_of(val) {
                        if let Some(lr) = len_reg {
                            arrays::emit_direct_bounds_check(self.buf, idx_reg, lr, oob_label);
                            self.st.clobber_flags();
                        }
                        arrays::emit_direct_f64_store(
                            self.buf,
                            xr,
                            ptr_reg.gpr(),
                            idx_reg.gpr(),
                        );
                        return;
                    }
                }
            }
        }
        if elem.hoisted_ptr.is_none()
            && elem.bounds == kava_lower::BoundsCheck::Proven
            && (elem.elem_ty == ScalarType::F64
                || self.alloc.home_of(elem.idx).is_some()
                || self.alloc.home_of(val).is_some()
                || elem.idx == val)
        {
            arrays::emit_load_ptr_rdi(
                self.buf,
                elem.array,
                self.arr_frame.global_count,
                self.arr_frame.arr_base_slot,
            );
            let idx_gpr = if let Some(idx_reg) = self.alloc.home_of(elem.idx) {
                idx_reg.gpr()
            } else {
                if self.st.rax_if_holds(elem.idx).is_none() {
                    emit_load_rax(self.buf, elem.idx, self.alloc);
                }
                self.st.set_rax(elem.idx);
                Gpr::Rax
            };
            if elem.elem_ty == ScalarType::F64 {
                if let Some(xr) = self.alloc.xmm_of(val) {
                    arrays::emit_direct_f64_store(self.buf, xr, Gpr::Rdi, idx_gpr);
                } else {
                    f64::emit_load_xmm(self.buf, XmmReg::XMM0, val, self.alloc);
                    arrays::emit_direct_f64_store(self.buf, XmmReg::XMM0, Gpr::Rdi, idx_gpr);
                }
                return;
            } else if let Some(val_reg) = self.alloc.home_of(val) {
                arrays::emit_direct_elem_store(
                    self.buf,
                    val_reg.gpr(),
                    elem.elem_ty,
                    Gpr::Rdi,
                    idx_gpr,
                );
                return;
            } else {
                if self.st.rax_if_holds(val).is_none() {
                    emit_load_rax(self.buf, val, self.alloc);
                }
                arrays::emit_direct_elem_store(
                    self.buf,
                    Gpr::Rax,
                    elem.elem_ty,
                    Gpr::Rdi,
                    idx_gpr,
                );
                self.st.set_rax(val);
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

    pub(crate) fn emit_array_pop(
        &mut self,
        array: kava_lower::ArrayRef,
        elem_ty: ScalarType,
        bounds: kava_lower::BoundsCheck,
    ) {
        arrays::emit_load_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.arr_frame.arr_base_slot,
        );
        self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8); // rax = len
        if bounds == kava_lower::BoundsCheck::Checked {
            self.buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
            self.buf.jcc(Cc::E, self.arr_frame.oob_label);
        }
        self.buf.emit_bytes(&[0x48, 0x83, 0xe8, 0x01]); // sub rax, 1
        self.buf.mov_mbase_r(Gpr::Rbx, 8, Gpr::Rax);
        self.buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
        self.buf
            .emit_bytes(&[0x48, 0x83, 0x29, elem_ty.byte_size() as u8]); // sub qword [rcx], elem_size
        self.st.clear_rax();
        self.st.clobber_flags();
    }

    pub(crate) fn emit_array_clear(&mut self, array: kava_lower::ArrayRef, elem_ty: ScalarType) {
        let skip_unmap = self.buf.new_label();
        arrays::emit_load_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.arr_frame.arr_base_slot,
        );
        self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8); // rax = len
        self.buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x08, 0, 0, 0, 0]); // mov qword [rbx+8], 0
        let shift = elem_ty.byte_shift() as u8;
        if shift > 0 {
            self.buf.emit_bytes(&[0x48, 0xc1, 0xe0, shift]); // shl rax, shift
        }
        self.buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
        self.buf.emit_bytes(&[0x48, 0x29, 0x01]); // sub qword [rcx], rax

        // If the buffer was mmap-allocated (outside BSS) and is large, release
        // it to the OS and reset ptr/cap; smaller buffers stay warm for reuse.
        self.buf.mov_r_mbase(Gpr::Rdi, Gpr::Rbx, 0);
        self.buf.emit_bytes(&[0x48, 0x85, 0xff]); // test rdi, rdi
        self.buf.jcc(Cc::E, skip_unmap);
        self.buf.mov_rr(Gpr::Rax, Gpr::Rdi);
        self.buf.mov_ri64(Gpr::Rcx, DATA_VADDR);
        self.buf.emit_bytes(&[0x48, 0x29, 0xc8]); // sub rax, rcx
        self.buf.mov_ri64(Gpr::Rcx, HEAP_BYTES);
        self.buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
        self.buf.jcc(Cc::B, skip_unmap);
        self.buf.mov_r_mbase(Gpr::Rsi, Gpr::Rbx, 16); // cap
        if shift > 0 {
            self.buf.emit_bytes(&[0x48, 0xc1, 0xe6, shift]); // shl rsi, shift
        }
        self.buf.mov_ri64(Gpr::Rcx, arrays::UNMAP_ON_CLEAR_BYTES);
        self.buf.cmp_rr(Gpr::Rsi, Gpr::Rcx);
        self.buf.jcc(Cc::B, skip_unmap);
        self.buf.emit_bytes(&[0x48, 0xc7, 0x03, 0, 0, 0, 0]); // mov qword [rbx+0], 0
        self.buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10, 0, 0, 0, 0]); // mov qword [rbx+16], 0
        self.buf.emit_bytes(&[0xb8]);
        self.buf.emit_u32(11); // sys_munmap
        self.buf.emit_bytes(&[0x0f, 0x05]); // syscall
        self.buf.bind_label(skip_unmap);

        self.st.clobber_all();
    }

    pub(crate) fn emit_array_push(&mut self, array: ArrayRef, elem_ty: ScalarType, val: FrameSlot) {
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
}
