use kava_lower::{
    BoundsCheck, FuncId, SlotArrayGlobalId, SlotArrayLayout, SlotArrayRef, SlotLocalId, SlotRef,
};
use kava_vocab::{Id, PrimaryMap, HEAP_BUDGET};

use crate::arith::{emit_load_rax, emit_store_rax};
use crate::arrays::emit_munmap_if_mmap;
use crate::elf::{slot_array_header_vaddr, DATA_VADDR, HEAP_BYTES, HEAP_USED_VADDR};
use crate::emit_instr::BlockEmitter;
use crate::encode::{Cc, CodeBuf};
use crate::ir::CallArg;
use crate::regs::{rex, FrameLayout, FrameSlot, Gpr};

const UNMAP_ON_CLEAR_BYTES: u64 = 65536;

#[derive(Copy, Clone)]
pub(crate) struct SlotFuncMeta<'a> {
    pub(crate) slot_local_offsets: &'a PrimaryMap<SlotLocalId, u32>,
    pub(crate) slot_frame_bytes: u64,
    pub(crate) slot_fp_disp: i32,
    pub(crate) ret_slot_disp: i32,
}

fn add_r_imm32(buf: &mut CodeBuf, reg: Gpr, imm: i32) {
    if imm == 0 {
        return;
    }
    let p = rex(true, false, false, reg.is_ext());
    buf.emit_bytes(&[p, 0x81, 0xc0 | reg.low_bits()]);
    buf.emit_bytes(&imm.to_le_bytes());
}

pub(crate) struct SlotArrayGetArgs {
    pub(crate) array: SlotArrayRef,
    pub(crate) sa_layout: SlotArrayLayout,
    pub(crate) idx: FrameSlot,
    pub(crate) src_off: u32,
    pub(crate) dst: SlotRef,
    pub(crate) dst_off: u32,
    pub(crate) len: u32,
    pub(crate) bounds: BoundsCheck,
}

pub(crate) fn emit_slot_array_header_rbx(
    buf: &mut CodeBuf,
    array: SlotArrayRef,
    global_count: usize,
    array_count: usize,
    layout: FrameLayout,
) {
    match array {
        SlotArrayRef::Global(id) => {
            buf.mov_ri64(Gpr::Rbx, slot_array_header_vaddr(global_count, array_count, id));
        }
        SlotArrayRef::Param(id) => {
            let disp =
                -i32::try_from(layout.slot_array_param(id).offset_bytes()).expect("slot fits i32");
            buf.mov_r_mbase(Gpr::Rbx, Gpr::Rbp, disp);
        }
    }
}

/// Shared `memmove`-safe 64-bit word copy: `rdi = dst`, `rsi = src`, `rcx = word_count`.
/// Clobbers `rax`, `rcx`, `rdi`, `rsi`; preserves `rbx`, `rbp`, `r12-r15`, all XMM regs.
/// Always leaves DF = 0 (`cld`).
pub(crate) fn emit_slot_copy_body(buf: &mut CodeBuf) {
    let fwd = buf.new_label();
    let done = buf.new_label();

    buf.emit_bytes(&[0x48, 0x85, 0xc9]); // test rcx, rcx
    buf.jcc(Cc::E, done);
    buf.cmp_rr(Gpr::Rdi, Gpr::Rsi);
    buf.jcc(Cc::E, done);
    buf.jcc(Cc::B, fwd);

    // Check overlap: if dst >= src + rcx * 8, forward copy is safe.
    buf.lea_sib(Gpr::Rax, Gpr::Rsi, Gpr::Rcx, 3); // rax = src + len * 8
    buf.cmp_rr(Gpr::Rdi, Gpr::Rax);
    buf.jcc(Cc::Ae, fwd);

    // Overlapping backward copy: point rsi/rdi at the last qword, std, rep movsq, cld.
    buf.emit_bytes(&[0x48, 0x83, 0xe8, 0x08]); // sub rax, 8
    buf.mov_rr(Gpr::Rsi, Gpr::Rax);
    buf.lea_sib(Gpr::Rdi, Gpr::Rdi, Gpr::Rcx, 3);
    buf.emit_bytes(&[0x48, 0x83, 0xef, 0x08]); // sub rdi, 8
    buf.emit_bytes(&[0xfd]); // std
    buf.emit_bytes(&[0xf3, 0x48, 0xa5]); // rep movsq
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xc3]); // ret

    buf.bind_label(fwd);
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xf3, 0x48, 0xa5]); // rep movsq

    buf.bind_label(done);
    buf.emit_bytes(&[0xc3]);
}

/// Shared `SlotArray` push: `rbx = header`, `rdi = elem_words`, `r10 = elem_byte_size`, `rsi = src_ptr`.
/// Preserves `r12-r15`, `rbp`, and all XMM regs.
pub(crate) fn emit_slot_array_push_body(buf: &mut CodeBuf, oom_label: usize) {
    let no_grow = buf.new_label();
    let has_cap = buf.new_label();
    let alloc_go = buf.new_label();

    // Charge `r10` (`elem_byte_size`) against `HEAP_USED_VADDR` / `HEAP_BUDGET`.
    buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
    buf.mov_r_mbase(Gpr::Rax, Gpr::Rcx, 0);
    buf.emit_bytes(&[0x4c, 0x01, 0xd0]); // add rax, r10
    buf.jcc(Cc::B, oom_label);
    buf.mov_ri64(Gpr::R8, HEAP_BUDGET);
    buf.cmp_rr(Gpr::Rax, Gpr::R8);
    buf.jcc(Cc::A, oom_label);
    buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);

    buf.push_r(Gpr::R12);
    buf.push_r(Gpr::R13);
    buf.push_r(Gpr::R14);
    buf.push_r(Gpr::Rbx);

    // r12 = elem_words * 8 (stride_bytes), r13 = src_ptr, r14 = header.
    buf.mov_rr(Gpr::R12, Gpr::Rdi);
    buf.emit_bytes(&[0x49, 0xc1, 0xe4, 0x03]); // shl r12, 3
    buf.mov_rr(Gpr::R13, Gpr::Rsi);
    buf.mov_rr(Gpr::R14, Gpr::Rbx);

    buf.mov_r_mbase(Gpr::Rax, Gpr::R14, 8); // len
    buf.mov_r_mbase(Gpr::Rcx, Gpr::R14, 16); // cap
    buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
    buf.jcc(Cc::Ne, no_grow);

    buf.emit_bytes(&[0x48, 0x85, 0xc9]); // test rcx, rcx
    buf.jcc(Cc::Ne, has_cap);
    buf.emit_bytes(&[0xb9]); // mov ecx, 4
    buf.emit_u32(4);
    buf.jmp(alloc_go);

    buf.bind_label(has_cap);
    buf.emit_bytes(&[0x48, 0xd1, 0xe1]); // shl rcx, 1

    buf.bind_label(alloc_go);
    buf.mov_rr(Gpr::Rbx, Gpr::Rcx); // save new_cap across sys_mmap
    buf.mov_rr(Gpr::Rsi, Gpr::Rcx);
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xf4]); // imul rsi, r12 (new_cap * stride_bytes)
    buf.emit_bytes(&[0x31, 0xff]); // xor edi, edi
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(3); // PROT_READ | PROT_WRITE
    buf.emit_bytes(&[0x41, 0xba]);
    buf.emit_u32(0x22); // MAP_PRIVATE | MAP_ANONYMOUS
    buf.mov_ri64(Gpr::R8, u64::MAX);
    buf.emit_bytes(&[0x45, 0x31, 0xc9]); // xor r9d, r9d
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(9); // sys_mmap
    buf.emit_bytes(&[0x0f, 0x05]);
    buf.mov_ri64(Gpr::Rcx, (-4095i64) as u64);
    buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
    buf.jcc(Cc::Ae, oom_label);

    // Copy existing `len * stride_bytes / 8` qwords from old_ptr to new_ptr (rax).
    buf.mov_rr(Gpr::Rdi, Gpr::Rax);
    buf.mov_r_mbase(Gpr::Rsi, Gpr::R14, 0);
    buf.mov_r_mbase(Gpr::Rcx, Gpr::R14, 8);
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xcc]); // imul rcx, r12
    buf.emit_bytes(&[0x48, 0xc1, 0xe9, 0x03]); // shr rcx, 3
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xf3, 0x48, 0xa5]); // rep movsq

    // Replace header ptr/cap and munmap old buffer if mmap-allocated.
    buf.mov_r_mbase(Gpr::Rdi, Gpr::R14, 0);
    buf.mov_r_mbase(Gpr::Rsi, Gpr::R14, 16);
    buf.mov_mbase_r(Gpr::R14, 0, Gpr::Rax);
    buf.mov_mbase_r(Gpr::R14, 16, Gpr::Rbx);
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xf4]); // imul rsi, r12
    emit_munmap_if_mmap(buf);

    buf.bind_label(no_grow);
    buf.mov_r_mbase(Gpr::Rdi, Gpr::R14, 8); // len
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xfc]); // imul rdi, r12
    buf.emit_bytes(&[0x49, 0x03, 0x7e, 0x00]); // add rdi, [r14]
    buf.mov_rr(Gpr::Rsi, Gpr::R13);
    buf.mov_rr(Gpr::Rcx, Gpr::R12);
    buf.emit_bytes(&[0x48, 0xc1, 0xe9, 0x03]); // shr rcx, 3
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xf3, 0x48, 0xa5]); // rep movsq

    buf.emit_bytes(&[0x49, 0xff, 0x46, 0x08]); // inc qword [r14 + 8]

    buf.pop_r(Gpr::Rbx);
    buf.pop_r(Gpr::R14);
    buf.pop_r(Gpr::R13);
    buf.pop_r(Gpr::R12);
    buf.emit_bytes(&[0xc3]);
}

impl BlockEmitter<'_, '_> {
    fn emit_slot_array_elem_addr_rdi(
        &mut self,
        array: SlotArrayRef,
        sa_layout: SlotArrayLayout,
        idx: FrameSlot,
        bounds: BoundsCheck,
    ) {
        emit_slot_array_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.ctx.array_count,
            self.layout,
        );
        if self.st.rax_if_holds(idx).is_none() {
            emit_load_rax(self.buf, idx, self.alloc);
        }
        if bounds == BoundsCheck::Checked {
            self.buf.emit_bytes(&[0x48, 0x3b, 0x43, 0x08]); // cmp rax, [rbx + 8]
            self.buf.jcc(Cc::Ae, self.arr_frame.oob_label);
        }
        let stride_bytes = u64::from(sa_layout.elem_words) * 8;
        self.buf.mov_ri64(Gpr::Rcx, stride_bytes);
        self.buf.mov_rr(Gpr::Rdi, Gpr::Rax);
        self.buf.emit_bytes(&[0x48, 0x0f, 0xaf, 0xf9]); // imul rdi, rcx
        self.buf.emit_bytes(&[0x48, 0x03, 0x3b]); // add rdi, [rbx]
    }

    /// Computes the 64-bit byte address of `slot[word_off]` directly into `dst_gpr`.
    /// Touches ONLY `dst_gpr` (and flags when `off_bytes > 0`); preserves all other regs.
    pub(crate) fn emit_slot_addr(&mut self, dst_gpr: Gpr, slot: SlotRef, word_off: u32) {
        let off_bytes = u64::from(word_off) * 8;
        match slot {
            SlotRef::Global(sg) => {
                self.buf
                    .mov_ri64(dst_gpr, *self.ctx.slot_global_vaddrs.get(sg) + off_bytes);
            }
            SlotRef::Local(sl) => {
                self.buf
                    .mov_r_mbase(dst_gpr, Gpr::Rbp, self.slot_meta.slot_fp_disp);
                let total = u64::from(*self.slot_meta.slot_local_offsets.get(sl)) + off_bytes;
                if total > 0 {
                    let imm = i32::try_from(total).expect("slot local byte offset fits i32");
                    add_r_imm32(self.buf, dst_gpr, imm);
                }
            }
            SlotRef::Param(sp) => {
                let disp = -i32::try_from(self.layout.slot_param(sp).offset_bytes())
                    .expect("slot fits i32");
                self.buf.mov_r_mbase(dst_gpr, Gpr::Rbp, disp);
                if off_bytes > 0 {
                    let imm = i32::try_from(off_bytes).expect("slot offset fits i32");
                    add_r_imm32(self.buf, dst_gpr, imm);
                }
            }
            SlotRef::Ret => {
                self.buf
                    .mov_r_mbase(dst_gpr, Gpr::Rbp, self.slot_meta.ret_slot_disp);
                if off_bytes > 0 {
                    let imm = i32::try_from(off_bytes).expect("slot offset fits i32");
                    add_r_imm32(self.buf, dst_gpr, imm);
                }
            }
        }
    }

    pub(crate) fn emit_slot_get_word(&mut self, dst: FrameSlot, src: SlotRef, offset: u32) {
        self.emit_slot_addr(Gpr::Rbx, src, offset);
        self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 0);
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.set_rax(dst);
        self.st.clobber_flags();
    }

    pub(crate) fn emit_slot_set_word(&mut self, dst: SlotRef, offset: u32, val: FrameSlot) {
        if self.st.rax_if_holds(val).is_none() {
            emit_load_rax(self.buf, val, self.alloc);
            self.st.set_rax(val);
        }
        self.emit_slot_addr(Gpr::Rbx, dst, offset);
        self.buf.mov_mbase_r(Gpr::Rbx, 0, Gpr::Rax);
        self.st.clobber_flags();
    }

    pub(crate) fn emit_slot_copy(
        &mut self,
        dst: SlotRef,
        dst_off: u32,
        src: SlotRef,
        src_off: u32,
        len: u32,
    ) {
        self.emit_slot_addr(Gpr::Rdi, dst, dst_off);
        self.emit_slot_addr(Gpr::Rsi, src, src_off);
        self.buf.mov_ri64(Gpr::Rcx, u64::from(len));
        self.buf.call(self.ctx.slot_copy_label);
        self.st.clobber_all();
    }

    pub(crate) fn emit_slot_zero(&mut self, dst: SlotRef, offset: u32, len: u32) {
        self.emit_slot_addr(Gpr::Rdi, dst, offset);
        self.buf.emit_bytes(&[0x31, 0xc0]); // xor eax, eax
        self.buf.mov_ri64(Gpr::Rcx, u64::from(len));
        self.buf.emit_bytes(&[0xfc]); // cld
        self.buf.emit_bytes(&[0xf3, 0x48, 0xab]); // rep stosq
        self.st.clobber_all();
    }

    pub(crate) fn emit_slot_array_get_word(
        &mut self,
        dst: Option<FrameSlot>,
        array: SlotArrayRef,
        sa_layout: SlotArrayLayout,
        idx: FrameSlot,
        word_offset: u32,
        bounds: BoundsCheck,
    ) {
        self.emit_slot_array_elem_addr_rdi(array, sa_layout, idx, bounds);
        self.st.clear_rax();
        if let Some(d) = dst {
            let disp = i32::try_from(u64::from(word_offset) * 8).expect("word disp fits i32");
            self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rdi, disp);
            emit_store_rax(self.buf, d, self.alloc);
            self.st.set_rax(d);
        }
        self.st.clobber_flags();
    }

    pub(crate) fn emit_slot_array_len(&mut self, dst: FrameSlot, array: SlotArrayRef) {
        emit_slot_array_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.ctx.array_count,
            self.layout,
        );
        self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8);
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.set_rax(dst);
        self.st.kill_flags_for(dst);
    }

    pub(crate) fn emit_slot_array_handle(&mut self, dst: FrameSlot, array: SlotArrayRef) {
        emit_slot_array_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.ctx.array_count,
            self.layout,
        );
        self.buf.mov_rr(Gpr::Rax, Gpr::Rbx);
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.set_rax(dst);
        self.st.kill_flags_for(dst);
    }

    pub(crate) fn emit_slot_array_get(&mut self, args: SlotArrayGetArgs) {
        self.emit_slot_array_elem_addr_rdi(args.array, args.sa_layout, args.idx, args.bounds);
        if args.src_off > 0 {
            let imm = i32::try_from(u64::from(args.src_off) * 8).expect("src_off fits i32");
            add_r_imm32(self.buf, Gpr::Rdi, imm);
        }
        self.buf.mov_rr(Gpr::Rsi, Gpr::Rdi);
        self.emit_slot_addr(Gpr::Rdi, args.dst, args.dst_off);
        self.buf.mov_ri64(Gpr::Rcx, u64::from(args.len));
        self.buf.call(self.ctx.slot_copy_label);
        self.st.clobber_all();
    }

    pub(crate) fn emit_slot_array_set(
        &mut self,
        array: SlotArrayRef,
        sa_layout: SlotArrayLayout,
        idx: FrameSlot,
        src: SlotRef,
        src_off: u32,
        bounds: BoundsCheck,
    ) {
        self.emit_slot_array_elem_addr_rdi(array, sa_layout, idx, bounds);
        self.emit_slot_addr(Gpr::Rsi, src, src_off);
        self.buf.mov_ri64(Gpr::Rcx, u64::from(sa_layout.elem_words));
        self.buf.call(self.ctx.slot_copy_label);
        self.st.clobber_all();
    }

    pub(crate) fn emit_slot_array_push(
        &mut self,
        array: SlotArrayRef,
        sa_layout: SlotArrayLayout,
        src: SlotRef,
        src_off: u32,
    ) {
        emit_slot_array_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.ctx.array_count,
            self.layout,
        );
        self.emit_slot_addr(Gpr::Rsi, src, src_off);
        self.buf.mov_ri64(Gpr::Rdi, u64::from(sa_layout.elem_words));
        self.buf.mov_ri64(Gpr::R10, u64::from(sa_layout.elem_byte_size));
        self.buf.call(self.ctx.slot_array_push_label);
        self.st.clobber_all();
    }

    pub(crate) fn emit_slot_array_pop(
        &mut self,
        array: SlotArrayRef,
        sa_layout: SlotArrayLayout,
        bounds: BoundsCheck,
    ) {
        emit_slot_array_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.ctx.array_count,
            self.layout,
        );
        self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8);
        if bounds == BoundsCheck::Checked {
            self.buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
            self.buf.jcc(Cc::E, self.arr_frame.oob_label);
        }
        self.buf.emit_bytes(&[0x48, 0x83, 0xe8, 0x01]); // sub rax, 1
        self.buf.mov_mbase_r(Gpr::Rbx, 8, Gpr::Rax);
        self.buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
        self.buf.mov_ri64(Gpr::Rdx, u64::from(sa_layout.elem_byte_size));
        self.buf.emit_bytes(&[0x48, 0x29, 0x11]); // sub qword [rcx], rdx
        self.st.clear_rax();
        self.st.clobber_flags();
    }

    pub(crate) fn emit_slot_array_clear(
        &mut self,
        array: SlotArrayRef,
        sa_layout: SlotArrayLayout,
    ) {
        emit_slot_array_header_rbx(
            self.buf,
            array,
            self.ctx.global_count,
            self.ctx.array_count,
            self.layout,
        );
        self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8); // len
        self.buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x08, 0, 0, 0, 0]); // len = 0
        self.buf.mov_ri64(Gpr::Rdx, u64::from(sa_layout.elem_byte_size));
        self.buf.emit_bytes(&[0x48, 0x0f, 0xaf, 0xc2]); // imul rax, rdx
        self.buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
        self.buf.emit_bytes(&[0x48, 0x29, 0x01]); // sub qword [rcx], rax

        // Unmap large mmap-backed buffer when cap * stride_bytes >= UNMAP_ON_CLEAR_BYTES.
        let skip_unmap = self.buf.new_label();
        self.buf.mov_r_mbase(Gpr::Rdi, Gpr::Rbx, 0); // ptr
        self.buf.mov_r_mbase(Gpr::Rsi, Gpr::Rbx, 16); // cap
        self.buf
            .mov_ri64(Gpr::Rcx, u64::from(sa_layout.elem_words) * 8);
        self.buf.emit_bytes(&[0x48, 0x0f, 0xaf, 0xf1]); // imul rsi, rcx
        self.buf.mov_ri64(Gpr::Rcx, UNMAP_ON_CLEAR_BYTES);
        self.buf.cmp_rr(Gpr::Rsi, Gpr::Rcx);
        self.buf.jcc(Cc::B, skip_unmap);
        self.buf.emit_bytes(&[0x48, 0x85, 0xff]); // test rdi, rdi
        self.buf.jcc(Cc::E, skip_unmap);
        self.buf.mov_rr(Gpr::Rax, Gpr::Rdi);
        self.buf.mov_ri64(Gpr::Rcx, DATA_VADDR);
        self.buf.emit_bytes(&[0x48, 0x29, 0xc8]); // sub rax, rcx
        self.buf.mov_ri64(Gpr::Rcx, HEAP_BYTES);
        self.buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
        self.buf.jcc(Cc::B, skip_unmap);
        self.buf.emit_bytes(&[0x48, 0xc7, 0x03, 0, 0, 0, 0]); // ptr = 0
        self.buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10, 0, 0, 0, 0]); // cap = 0
        self.buf.emit_bytes(&[0xb8]);
        self.buf.emit_u32(11); // sys_munmap
        self.buf.emit_bytes(&[0x0f, 0x05]);
        self.buf.bind_label(skip_unmap);
        self.st.clobber_all();
    }

    pub(crate) fn emit_init_slot_array(
        &mut self,
        id: SlotArrayGlobalId,
        sa_layout: SlotArrayLayout,
    ) {
        self.emit_slot_array_clear(SlotArrayRef::Global(id), sa_layout);
    }

    pub(crate) fn emit_call_slot(
        &mut self,
        func: FuncId,
        args: &[CallArg],
        ret_dst: SlotRef,
        ret_dst_off: u32,
    ) {
        // Push hidden sret pointer FIRST, matching `emit_call_multi` convention.
        self.emit_slot_addr(Gpr::Rax, ret_dst, ret_dst_off);
        self.buf.push_r(Gpr::Rax);
        self.emit_push_args(args);
        self.buf.call(self.ctx.func_labels[func.index()]);
        let bytes = u32::try_from((args.len() + 1) * 8).expect("arg bytes fit u32");
        self.buf.emit_bytes(&[0x48, 0x81, 0xc4]); // add rsp, bytes
        self.buf.emit_u32(bytes);
        self.st.clobber_all();
    }
}
