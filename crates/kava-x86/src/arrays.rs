use kava_lower::{ArrayRef, BoundsCheck};
use kava_vocab::{Id, IntegerType, ScalarType, HEAP_BUDGET};

use crate::arith::emit_load_rax;
use crate::elf::{array_header_vaddr, DATA_VADDR, HEAP_BYTES, HEAP_USED_VADDR};
use crate::encode::{Cc, CodeBuf};
use crate::regs::{rex, FrameSlot, Gpr, HoistReg, HomeReg, RegAlloc, XmmReg};

// Loads array data pointer (`header->ptr`) into `rdi`. For global arrays whose
// header address fits in signed 32 bits, emits a single `mov rdi, [disp32]`.
pub(crate) fn emit_load_ptr_rdi(
    buf: &mut CodeBuf,
    array: ArrayRef,
    global_count: usize,
    arr_base_slot: u32,
) {
    if let ArrayRef::Global(id) = array {
        let vaddr = array_header_vaddr(global_count, id.index());
        if let Ok(addr32) = i32::try_from(vaddr) {
            buf.mov_r_mabs32(Gpr::Rdi, addr32);
            return;
        }
    }
    emit_load_header_rbx(buf, array, global_count, arr_base_slot);
    buf.mov_r_mbase(Gpr::Rdi, Gpr::Rbx, 0);
}

// Loads header pointer into rbx.
pub(crate) fn emit_load_header_rbx(
    buf: &mut CodeBuf,
    array: ArrayRef,
    global_count: usize,
    arr_base_slot: u32,
) {
    match array {
        ArrayRef::Global(id) => {
            buf.mov_ri64(Gpr::Rbx, array_header_vaddr(global_count, id.index()));
        }
        ArrayRef::Param(id) => {
            let slot = arr_base_slot + u32::try_from(id.index()).expect("id fits u32") * 8;
            let disp = -i32::try_from(slot).expect("slot fits i32");
            buf.mov_r_mbase(Gpr::Rbx, Gpr::Rbp, disp);
        }
    }
}

pub(crate) fn emit_hoist_array(
    buf: &mut CodeBuf,
    array: ArrayRef,
    ptr_reg: Option<HoistReg>,
    len_reg: Option<HoistReg>,
    global_count: usize,
    arr_base_slot: u32,
) {
    emit_load_header_rbx(buf, array, global_count, arr_base_slot);
    if let Some(pr) = ptr_reg {
        buf.mov_r_mbase(pr.gpr(), Gpr::Rbx, 0);
    }
    if let Some(lr) = len_reg {
        buf.mov_r_mbase(lr.gpr(), Gpr::Rbx, 8);
    }
}

pub(crate) fn emit_load_hoisted_len_rax(buf: &mut CodeBuf, lr: HoistReg) {
    buf.mov_rr(Gpr::Rax, lr.gpr());
}

#[derive(Copy, Clone)]
pub(crate) struct ElemAddr {
    pub(crate) array: ArrayRef,
    pub(crate) elem_ty: ScalarType,
    pub(crate) idx: FrameSlot,
    pub(crate) bounds: BoundsCheck,
    pub(crate) hoisted_ptr: Option<HoistReg>,
    pub(crate) hoisted_len: Option<HoistReg>,
}

#[derive(Copy, Clone)]
pub(crate) struct ArrFrame {
    pub(crate) global_count: usize,
    pub(crate) arr_base_slot: u32,
    pub(crate) oob_label: usize,
}

// Computes element address in rdi = ptr + idx * elem_size, bounds-checked against len
// unless `kava-lower` already proved `0 <= idx < len`.
pub(crate) fn emit_elem_addr_rdi(
    buf: &mut CodeBuf,
    elem: ElemAddr,
    frame: ArrFrame,
    alloc: &RegAlloc,
    rax_holds: Option<FrameSlot>,
) {
    let ElemAddr {
        array,
        elem_ty,
        idx,
        bounds,
        hoisted_ptr,
        hoisted_len,
    } = elem;
    let loaded_header = match (hoisted_ptr, bounds == BoundsCheck::Checked, hoisted_len) {
        (None, _, _) | (_, true, None) => {
            emit_load_header_rbx(buf, array, frame.global_count, frame.arr_base_slot);
            true
        }
        _ => false,
    };
    if rax_holds != Some(idx) {
        emit_load_rax(buf, idx, alloc); // rax = idx
    }
    if bounds == BoundsCheck::Checked {
        if let Some(lr) = hoisted_len {
            buf.cmp_rr(Gpr::Rax, lr.gpr());
        } else {
            debug_assert!(loaded_header);
            buf.emit_bytes(&[0x48, 0x3b, 0x43, 0x08]); // cmp rax, [rbx + 8] (len)
        }
        buf.jcc(Cc::Ae, frame.oob_label); // catches negative + >= len
    }
    let scale_bits = elem_ty.byte_shift() as u8;
    if let Some(pr) = hoisted_ptr {
        buf.lea_sib(Gpr::Rdi, pr.gpr(), Gpr::Rax, scale_bits);
    } else {
        debug_assert!(loaded_header);
        buf.mov_r_mbase(Gpr::Rdi, Gpr::Rbx, 0); // mov rdi, [rbx] (ptr)
        buf.lea_sib(Gpr::Rdi, Gpr::Rdi, Gpr::Rax, scale_bits);
    }
}

pub(crate) fn emit_elem_load_rax(buf: &mut CodeBuf, elem_ty: ScalarType) {
    match elem_ty {
        ScalarType::Int(IntegerType::U8) => buf.emit_bytes(&[0x48, 0x0f, 0xb6, 0x07]), // movzx rax, byte [rdi]
        ScalarType::Int(IntegerType::U32) => buf.emit_bytes(&[0x8b, 0x07]), // mov eax, [rdi]
        ScalarType::Int(IntegerType::I32) => buf.emit_bytes(&[0x48, 0x63, 0x07]), // movsxd rax, [rdi]
        ScalarType::Int(IntegerType::U64 | IntegerType::I64) | ScalarType::F64 => {
            buf.emit_bytes(&[0x48, 0x8b, 0x07])
        } // mov rax, [rdi]
    }
}

pub(crate) fn emit_elem_store_rax(buf: &mut CodeBuf, elem_ty: ScalarType) {
    match elem_ty {
        ScalarType::Int(IntegerType::U8) => buf.emit_bytes(&[0x88, 0x07]), // mov [rdi], al
        ScalarType::Int(IntegerType::U32 | IntegerType::I32) => buf.emit_bytes(&[0x89, 0x07]), // mov [rdi], eax
        ScalarType::Int(IntegerType::U64 | IntegerType::I64) | ScalarType::F64 => {
            buf.emit_bytes(&[0x48, 0x89, 0x07])
        } // mov [rdi], rax
    }
}

fn elem_scale_bits(elem_ty: ScalarType) -> u8 {
    elem_ty.byte_shift() as u8
}

pub(crate) fn emit_direct_bounds_check(
    buf: &mut CodeBuf,
    idx_reg: HomeReg,
    len_reg: HoistReg,
    oob_label: usize,
) {
    let pair_start = buf.pos();
    buf.cmp_rr(idx_reg.gpr(), len_reg.gpr());
    buf.jcc_within_32b(pair_start, Cc::Ae, oob_label);
}

pub(crate) fn emit_direct_elem_load(
    buf: &mut CodeBuf,
    dst_gpr: Gpr,
    elem_ty: ScalarType,
    ptr_gpr: Gpr,
    idx_gpr: Gpr,
) {
    assert!(!matches!(ptr_gpr, Gpr::Rsp | Gpr::R12 | Gpr::Rbp | Gpr::R13));
    assert!(idx_gpr != Gpr::Rsp);
    let sib = (elem_scale_bits(elem_ty) << 6) | (idx_gpr.low_bits() << 3) | ptr_gpr.low_bits();
    let modrm = 0x04 | (dst_gpr.low_bits() << 3);
    match elem_ty {
        ScalarType::Int(IntegerType::U8) => {
            let prefix = rex(true, dst_gpr.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
            buf.emit_bytes(&[prefix, 0x0f, 0xb6, modrm, sib]); // movzx dst, byte [ptr+idx]
        }
        ScalarType::Int(IntegerType::U32) => {
            let prefix = rex(false, dst_gpr.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
            if prefix != 0x40 {
                buf.emit_bytes(&[prefix]);
            }
            buf.emit_bytes(&[0x8b, modrm, sib]); // mov dst_32, [ptr+idx*4]
        }
        ScalarType::Int(IntegerType::I32) => {
            let prefix = rex(true, dst_gpr.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
            buf.emit_bytes(&[prefix, 0x63, modrm, sib]); // movsxd dst, [ptr+idx*4]
        }
        ScalarType::Int(IntegerType::U64 | IntegerType::I64) | ScalarType::F64 => {
            let prefix = rex(true, dst_gpr.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
            buf.emit_bytes(&[prefix, 0x8b, modrm, sib]); // mov dst, [ptr+idx*8]
        }
    }
}

pub(crate) fn emit_direct_elem_store(
    buf: &mut CodeBuf,
    val_gpr: Gpr,
    elem_ty: ScalarType,
    ptr_gpr: Gpr,
    idx_gpr: Gpr,
) {
    assert!(!matches!(ptr_gpr, Gpr::Rsp | Gpr::R12 | Gpr::Rbp | Gpr::R13));
    assert!(idx_gpr != Gpr::Rsp);
    let sib = (elem_scale_bits(elem_ty) << 6) | (idx_gpr.low_bits() << 3) | ptr_gpr.low_bits();
    let modrm = 0x04 | (val_gpr.low_bits() << 3);
    match elem_ty {
        ScalarType::Int(IntegerType::U8) => {
            // Always emit REX so `rsi`/`rdi` encode `sil`/`dil` rather than `dh`/`bh`.
            let prefix = rex(false, val_gpr.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
            buf.emit_bytes(&[prefix, 0x88, modrm, sib]); // mov [ptr+idx], val_b
        }
        ScalarType::Int(IntegerType::U32 | IntegerType::I32) => {
            let prefix = rex(false, val_gpr.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
            if prefix != 0x40 {
                buf.emit_bytes(&[prefix]);
            }
            buf.emit_bytes(&[0x89, modrm, sib]); // mov [ptr+idx*4], val_32
        }
        ScalarType::Int(IntegerType::U64 | IntegerType::I64) | ScalarType::F64 => {
            let prefix = rex(true, val_gpr.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
            buf.emit_bytes(&[prefix, 0x89, modrm, sib]); // mov [ptr+idx*8], val
        }
    }
}

pub(crate) fn emit_direct_f64_load(
    buf: &mut CodeBuf,
    dst: XmmReg,
    ptr_gpr: Gpr,
    idx_gpr: Gpr,
) {
    assert!(!matches!(ptr_gpr, Gpr::Rsp | Gpr::R12 | Gpr::Rbp | Gpr::R13));
    assert!(idx_gpr != Gpr::Rsp);
    let sib = (3u8 << 6) | (idx_gpr.low_bits() << 3) | ptr_gpr.low_bits();
    let modrm = 0x04 | (dst.low_bits() << 3);
    let prefix = rex(false, dst.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
    buf.emit_bytes(&[0xf2]);
    if prefix != 0x40 {
        buf.emit_bytes(&[prefix]);
    }
    buf.emit_bytes(&[0x0f, 0x10, modrm, sib]); // movsd dst, [ptr+idx*8]
}

pub(crate) fn emit_direct_f64_store(
    buf: &mut CodeBuf,
    src: XmmReg,
    ptr_gpr: Gpr,
    idx_gpr: Gpr,
) {
    assert!(!matches!(ptr_gpr, Gpr::Rsp | Gpr::R12 | Gpr::Rbp | Gpr::R13));
    assert!(idx_gpr != Gpr::Rsp);
    let sib = (3u8 << 6) | (idx_gpr.low_bits() << 3) | ptr_gpr.low_bits();
    let modrm = 0x04 | (src.low_bits() << 3);
    let prefix = rex(false, src.is_ext(), idx_gpr.is_ext(), ptr_gpr.is_ext());
    buf.emit_bytes(&[0xf2]);
    if prefix != 0x40 {
        buf.emit_bytes(&[prefix]);
    }
    buf.emit_bytes(&[0x0f, 0x11, modrm, sib]); // movsd [ptr+idx*8], src
}

// Bump allocator: rdi = requested byte size -> returns ptr in rax. Clobbers rcx, rdx.
pub(crate) fn emit_alloc_body(buf: &mut CodeBuf, oom_label: usize) {
    buf.mov_ri64(Gpr::Rcx, DATA_VADDR);
    buf.mov_r_mbase(Gpr::Rax, Gpr::Rcx, 0);
    // align up to 8
    buf.emit_bytes(&[0x48, 0x83, 0xc0, 0x07]);
    buf.emit_bytes(&[0x48, 0x83, 0xe0, 0xf8]);
    // rdx = rax + rdi (check wrap)
    buf.mov_rr(Gpr::Rdx, Gpr::Rax);
    buf.emit_bytes(&[0x48, 0x01, 0xfa]);
    buf.jcc(Cc::B, oom_label);
    // check rdx <= DATA_VADDR + HEAP_BYTES
    buf.mov_ri64(Gpr::R8, DATA_VADDR + HEAP_BYTES);
    buf.cmp_rr(Gpr::Rdx, Gpr::R8);
    buf.jcc(Cc::A, oom_label);
    buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rdx);
}

// Frees `rdi` (`rsi` bytes) via `sys_munmap` when `rdi` is a non-null `mmap`
// buffer (outside the static BSS arena `[DATA_VADDR, DATA_VADDR + HEAP_BYTES)`).
// Clobbers `rax`, `rcx`, `r11`; preserves `rbx`, `rbp`, `r12-r15`.
pub(crate) fn emit_munmap_if_mmap(buf: &mut CodeBuf) {
    let skip = buf.new_label();
    buf.emit_bytes(&[0x48, 0x85, 0xff]); // test rdi, rdi
    buf.jcc(Cc::E, skip);
    buf.mov_rr(Gpr::Rax, Gpr::Rdi);
    buf.mov_ri64(Gpr::Rcx, DATA_VADDR);
    buf.emit_bytes(&[0x48, 0x29, 0xc8]); // sub rax, rcx
    buf.mov_ri64(Gpr::Rcx, HEAP_BYTES);
    buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
    buf.jcc(Cc::B, skip);
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(11); // sys_munmap
    buf.emit_bytes(&[0x0f, 0x05]); // syscall
    buf.bind_label(skip);
}

// Clear unmaps mmap-backed buffers at or above this byte size so large
// temporary arrays return pages to the OS, while keeping smaller buffers warm
// for repeated clear-and-refill loops with zero syscalls.
const UNMAP_ON_CLEAR_BYTES: u64 = 65536;

// Given `rbx` pointing to an array header, releases its backing buffer via
// `sys_munmap` and resets `ptr`/`cap` to 0 when the buffer is large
// (`cap * elem_size >= UNMAP_ON_CLEAR_BYTES`) and was mmap-allocated.
pub(crate) fn emit_clear_unmap_if_large(buf: &mut CodeBuf, shift: u8) {
    assert!(shift <= 3);
    let skip_unmap = buf.new_label();
    buf.mov_r_mbase(Gpr::Rdi, Gpr::Rbx, 0);
    buf.mov_r_mbase(Gpr::Rsi, Gpr::Rbx, 16); // cap
    if shift > 0 {
        buf.emit_bytes(&[0x48, 0xc1, 0xe6, shift]); // shl rsi, shift
    }
    buf.mov_ri64(Gpr::Rcx, UNMAP_ON_CLEAR_BYTES);
    buf.cmp_rr(Gpr::Rsi, Gpr::Rcx);
    buf.jcc(Cc::B, skip_unmap);
    // Skip zeroing ptr/cap if buffer lives in the static BSS arena (InitArray).
    buf.emit_bytes(&[0x48, 0x85, 0xff]); // test rdi, rdi
    buf.jcc(Cc::E, skip_unmap);
    buf.mov_rr(Gpr::Rax, Gpr::Rdi);
    buf.mov_ri64(Gpr::Rcx, DATA_VADDR);
    buf.emit_bytes(&[0x48, 0x29, 0xc8]); // sub rax, rcx
    buf.mov_ri64(Gpr::Rcx, HEAP_BYTES);
    buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
    buf.jcc(Cc::B, skip_unmap);
    buf.emit_bytes(&[0x48, 0xc7, 0x03, 0, 0, 0, 0]); // mov qword [rbx+0], 0
    buf.emit_bytes(&[0x48, 0xc7, 0x43, 0x10, 0, 0, 0, 0]); // mov qword [rbx+16], 0
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(11); // sys_munmap
    buf.emit_bytes(&[0x0f, 0x05]); // syscall
    buf.bind_label(skip_unmap);
}

// rbx = header, rdi = elem_size, r10 = val. Preserves r12-r15.
// All dynamic growth uses `sys_mmap` and releases replaced mmap buffers via
// `sys_munmap` so repeated push/clear cycles cannot exhaust the fixed BSS arena.
pub(crate) fn emit_push_body(buf: &mut CodeBuf, oom_label: usize) {
    let no_grow = buf.new_label();
    let has_cap = buf.new_label();
    let alloc_go = buf.new_label();
    let store_u8 = buf.new_label();
    let store_u32 = buf.new_label();
    let store_done = buf.new_label();

    // Enforce exact shared logical heap budget before growing or storing.
    buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
    buf.mov_r_mbase(Gpr::Rax, Gpr::Rcx, 0);
    buf.emit_bytes(&[0x48, 0x01, 0xf8]); // add rax, rdi
    buf.jcc(Cc::B, oom_label);
    buf.mov_ri64(Gpr::R8, HEAP_BUDGET);
    buf.cmp_rr(Gpr::Rax, Gpr::R8);
    buf.jcc(Cc::A, oom_label);
    buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);

    // Save callee-saved regs r12 (elem_size), r13 (val), r14 (header).
    buf.push_r(Gpr::R12);
    buf.push_r(Gpr::R13);
    buf.push_r(Gpr::R14);

    buf.mov_rr(Gpr::R12, Gpr::Rdi);
    buf.mov_rr(Gpr::R13, Gpr::R10);
    buf.mov_rr(Gpr::R14, Gpr::Rbx);

    // rax = len, rcx = cap
    buf.mov_r_mbase(Gpr::Rax, Gpr::R14, 8);
    buf.mov_r_mbase(Gpr::Rcx, Gpr::R14, 16);
    buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
    buf.jcc(Cc::Ne, no_grow);

    // new_cap = if cap == 0 { 4 } else { cap * 2 }
    buf.emit_bytes(&[0x48, 0x85, 0xc9]); // test rcx, rcx
    buf.jcc(Cc::Ne, has_cap);
    buf.emit_bytes(&[0xb9]); // mov ecx, 4
    buf.emit_u32(4);
    buf.jmp(alloc_go);

    buf.bind_label(has_cap);
    buf.emit_bytes(&[0x48, 0xd1, 0xe1]); // shl rcx, 1

    buf.bind_label(alloc_go);
    buf.mov_rr(Gpr::Rbx, Gpr::Rcx); // save new_cap; sys_mmap preserves rbx
    buf.mov_rr(Gpr::Rsi, Gpr::Rcx);
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xf4]); // imul rsi, r12 (len bytes)
    buf.emit_bytes(&[0x31, 0xff]); // xor edi, edi (addr = NULL)
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(3); // PROT_READ | PROT_WRITE
    buf.emit_bytes(&[0x41, 0xba]);
    buf.emit_u32(0x22); // MAP_PRIVATE | MAP_ANONYMOUS
    buf.mov_ri64(Gpr::R8, u64::MAX); // fd = -1
    buf.emit_bytes(&[0x45, 0x31, 0xc9]); // xor r9d, r9d (offset = 0)
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(9); // sys_mmap
    buf.emit_bytes(&[0x0f, 0x05]); // syscall
    buf.mov_ri64(Gpr::Rcx, (-4095i64) as u64);
    buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
    buf.jcc(Cc::Ae, oom_label);

    // Copy len * elem_size bytes from old_ptr ([r14]) to new_ptr (rax).
    buf.mov_rr(Gpr::Rdi, Gpr::Rax);
    buf.mov_r_mbase(Gpr::Rsi, Gpr::R14, 0);
    buf.mov_r_mbase(Gpr::Rcx, Gpr::R14, 8);
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xcc]); // imul rcx, r12
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xf3, 0xa4]); // rep movsb

    // Save old_ptr & old_cap before updating header, then munmap if old buffer was mmap'd.
    buf.mov_r_mbase(Gpr::Rdi, Gpr::R14, 0);
    buf.mov_r_mbase(Gpr::Rsi, Gpr::R14, 16);
    buf.mov_mbase_r(Gpr::R14, 0, Gpr::Rax);
    buf.mov_mbase_r(Gpr::R14, 16, Gpr::Rbx);
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xf4]); // imul rsi, r12
    emit_munmap_if_mmap(buf);

    buf.bind_label(no_grow);
    // rdi = ptr + len * elem_size, rax = val.
    buf.mov_r_mbase(Gpr::Rdi, Gpr::R14, 8);
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xfc]); // imul rdi, r12
    buf.emit_bytes(&[0x49, 0x03, 0x7e, 0x00]); // add rdi, [r14]
    buf.mov_rr(Gpr::Rax, Gpr::R13);

    buf.emit_bytes(&[0x49, 0x83, 0xfc, 0x01]); // cmp r12, 1
    buf.jcc(Cc::E, store_u8);
    buf.emit_bytes(&[0x49, 0x83, 0xfc, 0x04]); // cmp r12, 4
    buf.jcc(Cc::E, store_u32);
    buf.mov_mbase_r(Gpr::Rdi, 0, Gpr::Rax);
    buf.jmp(store_done);

    buf.bind_label(store_u8);
    buf.emit_bytes(&[0x88, 0x07]); // mov [rdi], al
    buf.jmp(store_done);

    buf.bind_label(store_u32);
    buf.emit_bytes(&[0x89, 0x07]); // mov [rdi], eax

    buf.bind_label(store_done);
    buf.emit_bytes(&[0x49, 0xff, 0x46, 0x08]); // inc qword [r14 + 8]

    buf.pop_r(Gpr::R14);
    buf.pop_r(Gpr::R13);
    buf.pop_r(Gpr::R12);
}
