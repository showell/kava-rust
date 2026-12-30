use kava_lower::{ArrayRef, BoundsCheck};
use kava_vocab::{Id, IntegerType, ScalarType, HEAP_BUDGET};

use crate::arith::emit_load_rax;
use crate::elf::{DATA_VADDR, HEAP_BYTES};
use crate::encode::CodeBuf;
use crate::f64::ARRAY_HEADERS_OFFSET;
use crate::regs::{rex, FrameSlot, HoistReg, HomeReg, RegAlloc, XmmReg};

pub(crate) const ARRAY_HEADER_BYTES: u64 = 24; // [ptr: u64, len: u64, cap: u64]
pub(crate) const HEAP_USED_VADDR: u64 = DATA_VADDR + ARRAY_HEADERS_OFFSET - 8;

pub(crate) fn global_vaddr(id_index: usize) -> u64 {
    DATA_VADDR + ARRAY_HEADERS_OFFSET + (id_index as u64) * 8
}

pub(crate) fn array_header_vaddr(global_count: usize, id_index: usize) -> u64 {
    DATA_VADDR + ARRAY_HEADERS_OFFSET + (global_count as u64) * 8 + (id_index as u64) * ARRAY_HEADER_BYTES
}

pub(crate) fn heap_start_vaddr(global_count: usize, array_count: usize) -> u64 {
    DATA_VADDR + ARRAY_HEADERS_OFFSET + (global_count as u64) * 8 + (array_count as u64) * ARRAY_HEADER_BYTES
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
            buf.emit_bytes(&[0x48, 0xbb]); // mov rbx, imm64
            buf.emit_i64(array_header_vaddr(global_count, id.index()) as i64);
        }
        ArrayRef::Param(id) => {
            let slot = arr_base_slot + u32::try_from(id.index()).expect("id fits u32") * 8;
            let disp = -i32::try_from(slot).expect("slot fits i32");
            buf.emit_bytes(&[0x48, 0x8b, 0x9d]); // mov rbx, [rbp - slot]
            buf.emit_bytes(&disp.to_le_bytes());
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
        match pr {
            HoistReg::R9 => buf.emit_bytes(&[0x4c, 0x8b, 0x0b]),  // mov r9, [rbx]
            HoistReg::R10 => buf.emit_bytes(&[0x4c, 0x8b, 0x13]), // mov r10, [rbx]
            HoistReg::R11 => buf.emit_bytes(&[0x4c, 0x8b, 0x1b]), // mov r11, [rbx]
            HoistReg::Rsi => buf.emit_bytes(&[0x48, 0x8b, 0x33]), // mov rsi, [rbx]
        }
    }
    if let Some(lr) = len_reg {
        match lr {
            HoistReg::R9 => buf.emit_bytes(&[0x4c, 0x8b, 0x4b, 0x08]),  // mov r9, [rbx + 8]
            HoistReg::R10 => buf.emit_bytes(&[0x4c, 0x8b, 0x53, 0x08]), // mov r10, [rbx + 8]
            HoistReg::R11 => buf.emit_bytes(&[0x4c, 0x8b, 0x5b, 0x08]), // mov r11, [rbx + 8]
            HoistReg::Rsi => buf.emit_bytes(&[0x48, 0x8b, 0x73, 0x08]), // mov rsi, [rbx + 8]
        }
    }
}

pub(crate) fn emit_load_hoisted_len_rax(buf: &mut CodeBuf, lr: HoistReg) {
    match lr {
        HoistReg::R9 => buf.emit_bytes(&[0x4c, 0x89, 0xc8]),  // mov rax, r9
        HoistReg::R10 => buf.emit_bytes(&[0x4c, 0x89, 0xd0]), // mov rax, r10
        HoistReg::R11 => buf.emit_bytes(&[0x4c, 0x89, 0xd8]), // mov rax, r11
        HoistReg::Rsi => buf.emit_bytes(&[0x48, 0x89, 0xf0]), // mov rax, rsi
    }
}

// Computes element address in rdi = ptr + idx * elem_size, bounds-checked against len
// unless `kava-check` already proved `0 <= idx < len`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_elem_addr_rdi(
    buf: &mut CodeBuf,
    array: ArrayRef,
    elem_ty: ScalarType,
    idx: FrameSlot,
    bounds: BoundsCheck,
    hoisted_ptr: Option<HoistReg>,
    hoisted_len: Option<HoistReg>,
    global_count: usize,
    arr_base_slot: u32,
    alloc: &RegAlloc,
    rax_holds: Option<FrameSlot>,
    oob_label: usize,
) {
    let loaded_header = match (hoisted_ptr, bounds == BoundsCheck::Checked, hoisted_len) {
        (None, _, _) | (_, true, None) => {
            emit_load_header_rbx(buf, array, global_count, arr_base_slot);
            true
        }
        _ => false,
    };
    if rax_holds != Some(idx) {
        emit_load_rax(buf, idx, alloc); // rax = idx
    }
    if bounds == BoundsCheck::Checked {
        if let Some(lr) = hoisted_len {
            match lr {
                HoistReg::R9 => buf.emit_bytes(&[0x4c, 0x39, 0xc8]),  // cmp rax, r9
                HoistReg::R10 => buf.emit_bytes(&[0x4c, 0x39, 0xd0]), // cmp rax, r10
                HoistReg::R11 => buf.emit_bytes(&[0x4c, 0x39, 0xd8]), // cmp rax, r11
                HoistReg::Rsi => buf.emit_bytes(&[0x48, 0x39, 0xf0]), // cmp rax, rsi
            }
        } else {
            debug_assert!(loaded_header);
            buf.emit_bytes(&[0x48, 0x3b, 0x43, 0x08]); // cmp rax, [rbx + 8] (len)
        }
        buf.emit_rel32(&[0x0f, 0x83], oob_label); // jae oob (catches negative + >= len)
    }
    let scale_bits = match elem_ty.byte_size() {
        1 => 0u8,
        4 => 2u8,
        8 => 3u8,
        other => panic!("unsupported element byte size {other}"),
    };
    if let Some(pr) = hoisted_ptr {
        let (rex, base_low) = match pr {
            HoistReg::R9 => (0x49, 1),
            HoistReg::R10 => (0x49, 2),
            HoistReg::R11 => (0x49, 3),
            HoistReg::Rsi => (0x48, 6),
        };
        let sib = (scale_bits << 6) | base_low;
        buf.emit_bytes(&[rex, 0x8d, 0x3c, sib]); // lea rdi, [pr + rax*esz]
    } else {
        debug_assert!(loaded_header);
        buf.emit_bytes(&[0x48, 0x8b, 0x3b]); // mov rdi, [rbx] (ptr)
        let sib = (scale_bits << 6) | 7;
        buf.emit_bytes(&[0x48, 0x8d, 0x3c, sib]); // lea rdi, [rdi + rax*esz]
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
    match elem_ty.byte_size() {
        1 => 0,
        4 => 2,
        8 => 3,
        other => panic!("unsupported element byte size {other}"),
    }
}

pub(crate) fn emit_direct_bounds_check(
    buf: &mut CodeBuf,
    idx_reg: HomeReg,
    len_reg: HoistReg,
    oob_label: usize,
) {
    let pair_start = buf.pos();
    let prefix = rex(true, len_reg.is_ext(), false, idx_reg.is_ext());
    let modrm = 0xc0 | (len_reg.low_bits() << 3) | idx_reg.low_bits();
    buf.emit_bytes(&[prefix, 0x39, modrm]); // cmp idx_reg, len_reg
    buf.emit_jcc_within_32b(pair_start, &[0x0f, 0x83], oob_label); // jae oob
}

pub(crate) fn emit_direct_elem_load(
    buf: &mut CodeBuf,
    dst_reg: HomeReg,
    elem_ty: ScalarType,
    ptr_reg: HoistReg,
    idx_reg: HomeReg,
) {
    let sib = (elem_scale_bits(elem_ty) << 6) | (idx_reg.low_bits() << 3) | ptr_reg.low_bits();
    let modrm = 0x04 | (dst_reg.low_bits() << 3);
    match elem_ty {
        ScalarType::Int(IntegerType::U8) => {
            let prefix = rex(true, dst_reg.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
            buf.emit_bytes(&[prefix, 0x0f, 0xb6, modrm, sib]); // movzx dst, byte [ptr+idx]
        }
        ScalarType::Int(IntegerType::U32) => {
            let prefix = rex(false, dst_reg.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
            if prefix != 0x40 {
                buf.emit_bytes(&[prefix]);
            }
            buf.emit_bytes(&[0x8b, modrm, sib]); // mov dst_32, [ptr+idx*4]
        }
        ScalarType::Int(IntegerType::I32) => {
            let prefix = rex(true, dst_reg.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
            buf.emit_bytes(&[prefix, 0x63, modrm, sib]); // movsxd dst, [ptr+idx*4]
        }
        ScalarType::Int(IntegerType::U64 | IntegerType::I64) | ScalarType::F64 => {
            let prefix = rex(true, dst_reg.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
            buf.emit_bytes(&[prefix, 0x8b, modrm, sib]); // mov dst, [ptr+idx*8]
        }
    }
}

pub(crate) fn emit_direct_elem_store(
    buf: &mut CodeBuf,
    val_reg: HomeReg,
    elem_ty: ScalarType,
    ptr_reg: HoistReg,
    idx_reg: HomeReg,
) {
    let sib = (elem_scale_bits(elem_ty) << 6) | (idx_reg.low_bits() << 3) | ptr_reg.low_bits();
    let modrm = 0x04 | (val_reg.low_bits() << 3);
    match elem_ty {
        ScalarType::Int(IntegerType::U8) => {
            // Always emit REX so `rsi` encodes `sil` rather than `dh`.
            let prefix = rex(false, val_reg.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
            buf.emit_bytes(&[prefix, 0x88, modrm, sib]); // mov [ptr+idx], val_b
        }
        ScalarType::Int(IntegerType::U32 | IntegerType::I32) => {
            let prefix = rex(false, val_reg.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
            if prefix != 0x40 {
                buf.emit_bytes(&[prefix]);
            }
            buf.emit_bytes(&[0x89, modrm, sib]); // mov [ptr+idx*4], val_32
        }
        ScalarType::Int(IntegerType::U64 | IntegerType::I64) | ScalarType::F64 => {
            let prefix = rex(true, val_reg.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
            buf.emit_bytes(&[prefix, 0x89, modrm, sib]); // mov [ptr+idx*8], val
        }
    }
}

pub(crate) fn emit_direct_f64_load(
    buf: &mut CodeBuf,
    dst: XmmReg,
    ptr_reg: HoistReg,
    idx_reg: HomeReg,
) {
    let sib = (3u8 << 6) | (idx_reg.low_bits() << 3) | ptr_reg.low_bits();
    let modrm = 0x04 | (dst.low_bits() << 3);
    let prefix = rex(false, dst.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
    buf.emit_bytes(&[0xf2]);
    if prefix != 0x40 {
        buf.emit_bytes(&[prefix]);
    }
    buf.emit_bytes(&[0x0f, 0x10, modrm, sib]); // movsd dst, [ptr+idx*8]
}

pub(crate) fn emit_direct_f64_store(
    buf: &mut CodeBuf,
    src: XmmReg,
    ptr_reg: HoistReg,
    idx_reg: HomeReg,
) {
    let sib = (3u8 << 6) | (idx_reg.low_bits() << 3) | ptr_reg.low_bits();
    let modrm = 0x04 | (src.low_bits() << 3);
    let prefix = rex(false, src.is_ext(), idx_reg.is_ext(), ptr_reg.is_ext());
    buf.emit_bytes(&[0xf2]);
    if prefix != 0x40 {
        buf.emit_bytes(&[prefix]);
    }
    buf.emit_bytes(&[0x0f, 0x11, modrm, sib]); // movsd [ptr+idx*8], src
}

// Bump allocator: rdi = requested byte size -> returns ptr in rax. Clobbers rcx, rdx.
pub(crate) fn emit_alloc_body(buf: &mut CodeBuf, oom_label: usize) {
    // rcx = DATA_VADDR (holds heap_ptr at [DATA_VADDR])
    buf.emit_bytes(&[0x48, 0xb9]);
    buf.emit_i64(DATA_VADDR as i64);
    buf.emit_bytes(&[0x48, 0x8b, 0x01]); // mov rax, [rcx]
    // align up to 8
    buf.emit_bytes(&[0x48, 0x83, 0xc0, 0x07]);
    buf.emit_bytes(&[0x48, 0x83, 0xe0, 0xf8]);
    // rdx = rax + rdi (check wrap)
    buf.emit_bytes(&[0x48, 0x89, 0xc2]);
    buf.emit_bytes(&[0x48, 0x01, 0xfa]);
    buf.emit_rel32(&[0x0f, 0x82], oom_label); // jc oom
    // check rdx <= DATA_VADDR + HEAP_BYTES
    buf.emit_bytes(&[0x49, 0xb8]);
    buf.emit_i64((DATA_VADDR + HEAP_BYTES) as i64);
    buf.emit_bytes(&[0x4c, 0x39, 0xc2]); // cmp rdx, r8
    buf.emit_rel32(&[0x0f, 0x87], oom_label); // ja oom
    buf.emit_bytes(&[0x48, 0x89, 0x11]); // mov [rcx], rdx
}

// rbx = header, rdi = elem_size, r10 = val. Preserves r12-r15.
pub(crate) fn emit_push_body(buf: &mut CodeBuf, alloc_label: usize, oom_label: usize) {
    let no_grow = buf.new_label();
    let has_cap = buf.new_label();
    let alloc_go = buf.new_label();
    let store_u8 = buf.new_label();
    let store_u32 = buf.new_label();
    let store_done = buf.new_label();

    // Enforce exact shared logical heap budget before growing or storing.
    buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, HEAP_USED_VADDR
    buf.emit_i64(HEAP_USED_VADDR as i64);
    buf.emit_bytes(&[0x48, 0x8b, 0x01]); // mov rax, [rcx]
    buf.emit_bytes(&[0x48, 0x01, 0xf8]); // add rax, rdi
    buf.emit_rel32(&[0x0f, 0x82], oom_label); // jc oom
    buf.emit_bytes(&[0x49, 0xb8]); // mov r8, HEAP_BUDGET
    buf.emit_i64(HEAP_BUDGET as i64);
    buf.emit_bytes(&[0x4c, 0x39, 0xc0]); // cmp rax, r8
    buf.emit_rel32(&[0x0f, 0x87], oom_label); // ja oom
    buf.emit_bytes(&[0x48, 0x89, 0x01]); // mov [rcx], rax

    // Save callee-saved regs r12 (elem_size), r13 (val), r14 (header).
    buf.emit_bytes(&[0x41, 0x54]); // push r12
    buf.emit_bytes(&[0x41, 0x55]); // push r13
    buf.emit_bytes(&[0x41, 0x56]); // push r14

    buf.emit_bytes(&[0x49, 0x89, 0xfc]); // mov r12, rdi
    buf.emit_bytes(&[0x4d, 0x89, 0xd5]); // mov r13, r10
    buf.emit_bytes(&[0x49, 0x89, 0xde]); // mov r14, rbx

    // rax = len, rcx = cap
    buf.emit_bytes(&[0x49, 0x8b, 0x46, 0x08]); // mov rax, [r14 + 8]
    buf.emit_bytes(&[0x49, 0x8b, 0x4e, 0x10]); // mov rcx, [r14 + 16]
    buf.emit_bytes(&[0x48, 0x39, 0xc8]); // cmp rax, rcx
    buf.emit_rel32(&[0x0f, 0x85], no_grow); // jne no_grow

    // new_cap = if cap == 0 { 4 } else { cap * 2 }
    buf.emit_bytes(&[0x48, 0x85, 0xc9]); // test rcx, rcx
    buf.emit_rel32(&[0x0f, 0x85], has_cap);
    buf.emit_bytes(&[0xb9]); // mov ecx, 4
    buf.emit_u32(4);
    buf.emit_rel32(&[0xe9], alloc_go);

    buf.bind_label(has_cap);
    buf.emit_bytes(&[0x48, 0xd1, 0xe1]); // shl rcx, 1

    buf.bind_label(alloc_go);
    buf.emit_bytes(&[0x48, 0x89, 0xcb]); // mov rbx, rcx (save new_cap; alloc preserves rbx)
    buf.emit_bytes(&[0x48, 0x89, 0xcf]); // mov rdi, rcx
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xfc]); // imul rdi, r12
    buf.emit_rel32(&[0xe8], alloc_label); // rax = new_ptr

    // Copy len * elem_size bytes from old_ptr ([r14]) to new_ptr (rax).
    buf.emit_bytes(&[0x48, 0x89, 0xc7]); // mov rdi, rax
    buf.emit_bytes(&[0x49, 0x8b, 0x76, 0x00]); // mov rsi, [r14] (disp8=0 required for r14)
    buf.emit_bytes(&[0x49, 0x8b, 0x4e, 0x08]); // mov rcx, [r14 + 8]
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xcc]); // imul rcx, r12
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xf3, 0xa4]); // rep movsb

    // Update header: ptr = new_ptr, cap = new_cap.
    buf.emit_bytes(&[0x49, 0x89, 0x46, 0x00]); // mov [r14], rax
    buf.emit_bytes(&[0x49, 0x89, 0x5e, 0x10]); // mov [r14 + 16], rbx

    buf.bind_label(no_grow);
    // rdi = ptr + len * elem_size, rax = val.
    buf.emit_bytes(&[0x49, 0x8b, 0x7e, 0x08]); // mov rdi, [r14 + 8]
    buf.emit_bytes(&[0x49, 0x0f, 0xaf, 0xfc]); // imul rdi, r12
    buf.emit_bytes(&[0x49, 0x03, 0x7e, 0x00]); // add rdi, [r14]
    buf.emit_bytes(&[0x4c, 0x89, 0xe8]); // mov rax, r13

    buf.emit_bytes(&[0x49, 0x83, 0xfc, 0x01]); // cmp r12, 1
    buf.emit_rel32(&[0x0f, 0x84], store_u8);
    buf.emit_bytes(&[0x49, 0x83, 0xfc, 0x04]); // cmp r12, 4
    buf.emit_rel32(&[0x0f, 0x84], store_u32);
    buf.emit_bytes(&[0x48, 0x89, 0x07]); // mov [rdi], rax
    buf.emit_rel32(&[0xe9], store_done);

    buf.bind_label(store_u8);
    buf.emit_bytes(&[0x88, 0x07]); // mov [rdi], al
    buf.emit_rel32(&[0xe9], store_done);

    buf.bind_label(store_u32);
    buf.emit_bytes(&[0x89, 0x07]); // mov [rdi], eax

    buf.bind_label(store_done);
    buf.emit_bytes(&[0x49, 0xff, 0x46, 0x08]); // inc qword [r14 + 8]

    buf.emit_bytes(&[0x41, 0x5e]); // pop r14
    buf.emit_bytes(&[0x41, 0x5d]); // pop r13
    buf.emit_bytes(&[0x41, 0x5c]); // pop r12
}
