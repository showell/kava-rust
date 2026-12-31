use kava_lower::OverflowCheck;
use kava_vocab::{BinOp, IntegerType, Relation, ScalarType, Trap};

use crate::encode::CodeBuf;
use crate::f64::emit_f64_branch_if_false;
use crate::ir::Rhs;
use crate::regs::{rex, FrameSlot, HomeReg, RegAlloc};

pub(crate) fn emit_load_rax(buf: &mut CodeBuf, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(reg) = alloc.home_of(slot) {
        let rex = if reg.is_ext() { 0x4c } else { 0x48 };
        buf.emit_bytes(&[rex, 0x89, 0xc0 | (reg.low_bits() << 3)]); // mov rax, home
    } else if let Some(xr) = alloc.xmm_of(slot) {
        let p = rex(true, xr.is_ext(), false, false);
        buf.emit_bytes(&[0x66, p, 0x0f, 0x7e, 0xc0 | (xr.low_bits() << 3)]); // movq rax, xmm
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        buf.emit_bytes(&[0x48, 0x8b, 0x85]); // mov rax, [rbp - slot]
        buf.emit_bytes(&disp.to_le_bytes());
    }
}

pub(crate) fn emit_load_rcx(buf: &mut CodeBuf, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(reg) = alloc.home_of(slot) {
        let rex = if reg.is_ext() { 0x4c } else { 0x48 };
        buf.emit_bytes(&[rex, 0x89, 0xc1 | (reg.low_bits() << 3)]); // mov rcx, home
    } else if let Some(xr) = alloc.xmm_of(slot) {
        let p = rex(true, xr.is_ext(), false, false);
        buf.emit_bytes(&[0x66, p, 0x0f, 0x7e, 0xc1 | (xr.low_bits() << 3)]); // movq rcx, xmm
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        buf.emit_bytes(&[0x48, 0x8b, 0x8d]); // mov rcx, [rbp - slot]
        buf.emit_bytes(&disp.to_le_bytes());
    }
}

pub(crate) fn emit_store_rax(buf: &mut CodeBuf, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(reg) = alloc.home_of(slot) {
        let rex = if reg.is_ext() { 0x49 } else { 0x48 };
        buf.emit_bytes(&[rex, 0x89, 0xc0 | reg.low_bits()]); // mov home, rax
    } else if let Some(xr) = alloc.xmm_of(slot) {
        let p = rex(true, xr.is_ext(), false, false);
        buf.emit_bytes(&[0x66, p, 0x0f, 0x6e, 0xc0 | (xr.low_bits() << 3)]); // movq xmm, rax
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        buf.emit_bytes(&[0x48, 0x89, 0x85]); // mov [rbp - slot], rax
        buf.emit_bytes(&disp.to_le_bytes());
    }
}

fn emit_cmp_rax(buf: &mut CodeBuf, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(reg) = alloc.home_of(slot) {
        let rex = if reg.is_ext() { 0x4c } else { 0x48 };
        buf.emit_bytes(&[rex, 0x39, 0xc0 | (reg.low_bits() << 3)]); // cmp rax, home
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        buf.emit_bytes(&[0x48, 0x3b, 0x85]); // cmp rax, [rbp - slot]
        buf.emit_bytes(&disp.to_le_bytes());
    }
}

fn emit_narrow_bounds_check(buf: &mut CodeBuf, ty: IntegerType, overflow_label: usize) {
    match ty {
        IntegerType::U8 | IntegerType::U32 => {
            buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, max
            buf.emit_i64(i64::try_from(ty.max_unsigned()).expect("narrow max fits i64"));
            buf.emit_bytes(&[0x48, 0x39, 0xc8]); // cmp rax, rcx
            buf.emit_rel32(&[0x0f, 0x87], overflow_label); // ja overflow
        }
        IntegerType::I32 => {
            buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, i32::MIN
            buf.emit_i64(ty.min_bits() as i64);
            buf.emit_bytes(&[0x48, 0x39, 0xc8]); // cmp rax, rcx
            buf.emit_rel32(&[0x0f, 0x8c], overflow_label); // jl overflow
            buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, i32::MAX
            buf.emit_i64(ty.max_unsigned() as i64);
            buf.emit_bytes(&[0x48, 0x39, 0xc8]); // cmp rax, rcx
            buf.emit_rel32(&[0x0f, 0x8f], overflow_label); // jg overflow
        }
        IntegerType::U64 | IntegerType::I64 => {}
    }
}

fn emit_load_rax_rhs(buf: &mut CodeBuf, rhs: Rhs, alloc: &RegAlloc) {
    match rhs {
        Rhs::Slot(slot) => emit_load_rax(buf, slot, alloc),
        Rhs::Imm32(v) if v >= 0 => {
            buf.emit_bytes(&[0xb8]); // mov eax, imm32 (zero-extends, preserves flags)
            buf.emit_bytes(&v.to_le_bytes());
        }
        Rhs::Imm32(v) => {
            buf.emit_bytes(&[0x48, 0xc7, 0xc0]); // mov rax, sign_ext(imm32) (preserves flags)
            buf.emit_bytes(&v.to_le_bytes());
        }
    }
}

fn emit_load_rcx_rhs(buf: &mut CodeBuf, rhs: Rhs, alloc: &RegAlloc) {
    match rhs {
        Rhs::Slot(slot) => emit_load_rcx(buf, slot, alloc),
        Rhs::Imm32(v) if v >= 0 => {
            buf.emit_bytes(&[0xb9]); // mov ecx, imm32 (zero-extends, preserves flags)
            buf.emit_bytes(&v.to_le_bytes());
        }
        Rhs::Imm32(v) => {
            buf.emit_bytes(&[0x48, 0xc7, 0xc1]); // mov rcx, sign_ext(imm32) (preserves flags)
            buf.emit_bytes(&v.to_le_bytes());
        }
    }
}

fn emit_cmp_rax_rhs(buf: &mut CodeBuf, rhs: Rhs, alloc: &RegAlloc) {
    match rhs {
        Rhs::Slot(slot) => emit_cmp_rax(buf, slot, alloc),
        Rhs::Imm32(v) if (-128..=127).contains(&v) => {
            buf.emit_bytes(&[0x48, 0x83, 0xf8, v as u8]); // cmp rax, imm8
        }
        Rhs::Imm32(v) => {
            buf.emit_bytes(&[0x48, 0x3d]); // cmp rax, sign_ext(imm32)
            buf.emit_bytes(&v.to_le_bytes());
        }
    }
}

fn emit_cmp_home_rhs(buf: &mut CodeBuf, lhs_reg: HomeReg, rhs: Rhs, alloc: &RegAlloc) -> bool {
    match rhs {
        Rhs::Slot(s) => {
            let Some(rhs_reg) = alloc.home_of(s) else {
                return false;
            };
            let prefix = rex(true, rhs_reg.is_ext(), false, lhs_reg.is_ext());
            let modrm = 0xc0 | (rhs_reg.low_bits() << 3) | lhs_reg.low_bits();
            buf.emit_bytes(&[prefix, 0x39, modrm]); // cmp lhs_reg, rhs_reg
            true
        }
        Rhs::Imm32(v) if (-128..=127).contains(&v) => {
            let prefix = rex(true, false, false, lhs_reg.is_ext());
            buf.emit_bytes(&[prefix, 0x83, 0xf8 | lhs_reg.low_bits(), v as u8]); // cmp lhs_reg, imm8
            true
        }
        Rhs::Imm32(v) => {
            let prefix = rex(true, false, false, lhs_reg.is_ext());
            buf.emit_bytes(&[prefix, 0x81, 0xf8 | lhs_reg.low_bits()]); // cmp lhs_reg, imm32
            buf.emit_bytes(&v.to_le_bytes());
            true
        }
    }
}

/// Emits `dst = lhs <op> rhs` directly in `HomeReg`s for `U32`/`I64` `Add`/`Sub`.
/// Returns `false` if operands do not qualify so the caller falls back to `rax`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn try_emit_direct_add_sub(
    buf: &mut CodeBuf,
    op: BinOp,
    ty: IntegerType,
    lhs: FrameSlot,
    rhs: Rhs,
    dst: FrameSlot,
    overflow_check: OverflowCheck,
    alloc: &RegAlloc,
    trap_labels: &[usize],
) -> bool {
    if op == BinOp::Mul && ty == IntegerType::I64 {
        let (Some(dst_reg), Some(lhs_reg), Rhs::Imm32(v)) =
            (alloc.home_of(dst), alloc.home_of(lhs), rhs)
        else {
            return false;
        };
        let pair_start = buf.pos();
        let prefix = rex(true, dst_reg.is_ext(), false, lhs_reg.is_ext());
        let modrm = 0xc0 | (dst_reg.low_bits() << 3) | lhs_reg.low_bits();
        if (-128..=127).contains(&v) {
            buf.emit_bytes(&[prefix, 0x6b, modrm, v as u8]); // imul dst, lhs, imm8
        } else {
            buf.emit_bytes(&[prefix, 0x69, modrm]); // imul dst, lhs, imm32
            buf.emit_bytes(&v.to_le_bytes());
        }
        if overflow_check == OverflowCheck::Checked {
            let ov_label = trap_labels[Trap::Overflow(ty).index()];
            buf.emit_jcc_within_32b(pair_start, &[0x0f, 0x80], ov_label);
        }
        return true;
    }
    if !matches!((op, ty), (BinOp::Add | BinOp::Sub, IntegerType::U32 | IntegerType::I64)) {
        return false;
    }
    let (Some(dst_reg), Some(lhs_reg)) = (alloc.home_of(dst), alloc.home_of(lhs)) else {
        return false;
    };
    if lhs_reg != dst_reg && matches!(rhs, Rhs::Slot(r) if alloc.home_of(r) == Some(dst_reg)) {
        return false;
    }
    let rhs_reg = match rhs {
        Rhs::Slot(r) => match alloc.home_of(r) {
            Some(hr) => Some(hr),
            None => return false,
        },
        Rhs::Imm32(_) => None,
    };

    let wide = ty == IntegerType::I64;
    if lhs_reg != dst_reg {
        let prefix = rex(wide, lhs_reg.is_ext(), false, dst_reg.is_ext());
        let modrm = 0xc0 | (lhs_reg.low_bits() << 3) | dst_reg.low_bits();
        if wide || prefix != 0x40 {
            buf.emit_bytes(&[prefix]);
        }
        buf.emit_bytes(&[0x89, modrm]); // mov dst_reg, lhs_reg
    }
    let pair_start = buf.pos();
    match rhs_reg {
        Some(rr) => {
            let prefix = rex(wide, rr.is_ext(), false, dst_reg.is_ext());
            let modrm = 0xc0 | (rr.low_bits() << 3) | dst_reg.low_bits();
            let opc = if op == BinOp::Add { 0x01 } else { 0x29 };
            if wide || prefix != 0x40 {
                buf.emit_bytes(&[prefix]);
            }
            buf.emit_bytes(&[opc, modrm]); // add/sub dst_reg, rhs_reg
        }
        None => {
            let Rhs::Imm32(v) = rhs else { unreachable!() };
            let prefix = rex(wide, false, false, dst_reg.is_ext());
            let modrm_ext = if op == BinOp::Add { 0xc0 } else { 0xe8 };
            if wide || prefix != 0x40 {
                buf.emit_bytes(&[prefix]);
            }
            if (-128..=127).contains(&v) {
                buf.emit_bytes(&[0x83, modrm_ext | dst_reg.low_bits(), v as u8]);
            } else {
                buf.emit_bytes(&[0x81, modrm_ext | dst_reg.low_bits()]);
                buf.emit_bytes(&v.to_le_bytes());
            }
        }
    }
    if overflow_check == OverflowCheck::Checked {
        let ov_label = trap_labels[Trap::Overflow(ty).index()];
        let jcc = if wide { 0x80 } else { 0x82 }; // jo (i64) / jb (u32)
        buf.emit_jcc_within_32b(pair_start, &[0x0f, jcc], ov_label);
    }
    true
}

/// Shared predicate between `facts.rs` and `emit_binary`: true iff `Div`/`Rem`
/// takes the unsigned shift/magic-multiply fast path (which never clobbers `r8`/`rsi`).
pub(crate) fn is_fast_i64_div_rem(
    op: BinOp,
    ty: IntegerType,
    rhs: Rhs,
    overflow: OverflowCheck,
) -> bool {
    ty == IntegerType::I64
        && matches!(op, BinOp::Div | BinOp::Rem)
        && overflow == OverflowCheck::NonNegDiv
        && matches!(rhs, Rhs::Imm32(v) if v > 0)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_binary(
    buf: &mut CodeBuf,
    op: BinOp,
    ty: IntegerType,
    lhs: FrameSlot,
    rhs: Rhs,
    overflow_check: OverflowCheck,
    alloc: &RegAlloc,
    rax_holds: Option<FrameSlot>,
    trap_labels: &[usize],
) {
    let overflow = trap_labels[Trap::Overflow(ty).index()];
    let div0 = trap_labels[Trap::DivisionByZero.index()];
    let check_ov = overflow_check == OverflowCheck::Checked;
    if rax_holds != Some(lhs) {
        emit_load_rax(buf, lhs, alloc);
    }
    if let Rhs::Imm32(v) = rhs {
        if ty == IntegerType::U32 && op == BinOp::Add {
            if (-128..=127).contains(&v) {
                buf.emit_bytes(&[0x83, 0xc0, v as u8]); // add eax, imm8
            } else {
                buf.emit_bytes(&[0x05]); // add eax, imm32
                buf.emit_bytes(&v.to_le_bytes());
            }
            if check_ov {
                buf.emit_rel32(&[0x0f, 0x82], overflow);
            }
            return;
        }
        if ty == IntegerType::U32 && op == BinOp::Sub {
            if (-128..=127).contains(&v) {
                buf.emit_bytes(&[0x83, 0xe8, v as u8]); // sub eax, imm8
            } else {
                buf.emit_bytes(&[0x2d]); // sub eax, imm32
                buf.emit_bytes(&v.to_le_bytes());
            }
            if check_ov {
                buf.emit_rel32(&[0x0f, 0x82], overflow);
            }
            return;
        }
        if ty == IntegerType::I64 && op == BinOp::Add {
            if (-128..=127).contains(&v) {
                buf.emit_bytes(&[0x48, 0x83, 0xc0, v as u8]); // add rax, imm8
            } else {
                buf.emit_bytes(&[0x48, 0x05]); // add rax, imm32
                buf.emit_bytes(&v.to_le_bytes());
            }
            if check_ov {
                buf.emit_rel32(&[0x0f, 0x80], overflow);
            }
            return;
        }
        if ty == IntegerType::I64 && op == BinOp::Sub {
            if (-128..=127).contains(&v) {
                buf.emit_bytes(&[0x48, 0x83, 0xe8, v as u8]); // sub rax, imm8
            } else {
                buf.emit_bytes(&[0x48, 0x2d]); // sub rax, imm32
                buf.emit_bytes(&v.to_le_bytes());
            }
            if check_ov {
                buf.emit_rel32(&[0x0f, 0x80], overflow);
            }
            return;
        }
        if ty == IntegerType::I64 && op == BinOp::Mul {
            if (-128..=127).contains(&v) {
                buf.emit_bytes(&[0x48, 0x6b, 0xc0, v as u8]); // imul rax, rax, imm8
            } else {
                buf.emit_bytes(&[0x48, 0x69, 0xc0]); // imul rax, rax, imm32
                buf.emit_bytes(&v.to_le_bytes());
            }
            if check_ov {
                buf.emit_rel32(&[0x0f, 0x80], overflow);
            }
            return;
        }
        if is_fast_i64_div_rem(op, ty, rhs, overflow_check) {
            let d = v as u64;
            if d == 1 {
                if op == BinOp::Rem {
                    buf.emit_bytes(&[0x31, 0xc0]); // xor eax, eax
                }
                return;
            }
            if d.is_power_of_two() {
                if op == BinOp::Div {
                    let k = d.trailing_zeros() as u8;
                    buf.emit_bytes(&[0x48, 0xc1, 0xe8, k]); // shr rax, k
                } else {
                    let mask = (d - 1) as i32;
                    if mask <= 127 {
                        buf.emit_bytes(&[0x48, 0x83, 0xe0, mask as u8]); // and rax, imm8
                    } else {
                        buf.emit_bytes(&[0x48, 0x25]); // and rax, imm32
                        buf.emit_bytes(&mask.to_le_bytes());
                    }
                }
                return;
            }
            // Non-negative 63-bit dividend (`0 <= rax <= i64::MAX`) divided by `d >= 3`:
            // `l = ceil(log2(d))`, `shift = l - 1`, `m = ceil(2^(64 + shift) / d)`.
            // Exact for all `0 <= x < 2^63` because `x * (m*d - 2^(64+shift)) < 2^63 * d <= 2^(64+shift)`.
            let l = 64 - (d - 1).leading_zeros();
            let shift = (l - 1) as u8;
            let m = (((1u128 << (64 + u32::from(shift))) + u128::from(d) - 1) / u128::from(d))
                as u64;
            if op == BinOp::Rem {
                buf.emit_bytes(&[0x48, 0x89, 0xc7]); // mov rdi, rax
            }
            buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, m
            buf.emit_i64(m as i64);
            buf.emit_bytes(&[0x48, 0xf7, 0xe1]); // mul rcx -> rdx = high64(rax * m)
            if shift > 0 {
                buf.emit_bytes(&[0x48, 0xc1, 0xea, shift]); // shr rdx, shift -> q
            }
            if op == BinOp::Div {
                buf.emit_bytes(&[0x48, 0x89, 0xd0]); // mov rax, rdx
            } else {
                if v <= 127 {
                    buf.emit_bytes(&[0x48, 0x6b, 0xd2, v as u8]); // imul rdx, rdx, imm8
                } else {
                    buf.emit_bytes(&[0x48, 0x69, 0xd2]); // imul rdx, rdx, imm32
                    buf.emit_bytes(&v.to_le_bytes());
                }
                buf.emit_bytes(&[0x48, 0x29, 0xd7]); // sub rdi, rdx
                buf.emit_bytes(&[0x48, 0x89, 0xf8]); // mov rax, rdi
            }
            return;
        }
    }
    emit_load_rcx_rhs(buf, rhs, alloc);

    match (op, ty.is_signed()) {
        (BinOp::Add, false) if ty == IntegerType::U32 => {
            let pair_start = buf.pos();
            buf.emit_bytes(&[0x01, 0xc8]); // add eax, ecx (zero-extends to rax)
            if check_ov {
                buf.emit_jcc_within_32b(pair_start, &[0x0f, 0x82], overflow); // jc overflow
            }
        }
        (BinOp::Sub, false) if ty == IntegerType::U32 => {
            let pair_start = buf.pos();
            buf.emit_bytes(&[0x29, 0xc8]); // sub eax, ecx (zero-extends to rax)
            if check_ov {
                buf.emit_jcc_within_32b(pair_start, &[0x0f, 0x82], overflow); // jc overflow
            }
        }
        (BinOp::Mul, false) if ty == IntegerType::U32 => {
            let pair_start = buf.pos();
            buf.emit_bytes(&[0xf7, 0xe1]); // mul ecx -> edx:eax (zero-extends eax)
            buf.emit_jcc_within_32b(pair_start, &[0x0f, 0x80], overflow); // jo overflow (edx != 0)
        }
        (BinOp::Div, false) if ty == IntegerType::U32 => {
            buf.emit_bytes(&[0x85, 0xc9]); // test ecx, ecx
            buf.emit_rel32(&[0x0f, 0x84], div0);
            buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
            buf.emit_bytes(&[0xf7, 0xf1]); // div ecx (zero-extends eax)
        }
        (BinOp::Rem, false) if ty == IntegerType::U32 => {
            buf.emit_bytes(&[0x85, 0xc9]); // test ecx, ecx
            buf.emit_rel32(&[0x0f, 0x84], div0);
            buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
            buf.emit_bytes(&[0xf7, 0xf1]); // div ecx
            buf.emit_bytes(&[0x89, 0xd0]); // mov eax, edx (zero-extends to rax)
        }
        (BinOp::Add, true) => {
            buf.emit_bytes(&[0x48, 0x01, 0xc8]);
            if check_ov {
                if ty == IntegerType::I64 {
                    buf.emit_rel32(&[0x0f, 0x80], overflow);
                } else {
                    emit_narrow_bounds_check(buf, ty, overflow);
                }
            }
        }
        (BinOp::Sub, true) => {
            buf.emit_bytes(&[0x48, 0x29, 0xc8]);
            if check_ov {
                if ty == IntegerType::I64 {
                    buf.emit_rel32(&[0x0f, 0x80], overflow);
                } else {
                    emit_narrow_bounds_check(buf, ty, overflow);
                }
            }
        }
        (BinOp::Mul, true) => {
            buf.emit_bytes(&[0x48, 0x0f, 0xaf, 0xc1]);
            if check_ov {
                if ty == IntegerType::I64 {
                    buf.emit_rel32(&[0x0f, 0x80], overflow);
                } else {
                    emit_narrow_bounds_check(buf, ty, overflow);
                }
            }
        }
        (BinOp::Add, false) => {
            buf.emit_bytes(&[0x48, 0x01, 0xc8]);
            if ty == IntegerType::U64 {
                buf.emit_rel32(&[0x0f, 0x82], overflow);
            } else {
                emit_narrow_bounds_check(buf, ty, overflow);
            }
        }
        (BinOp::Sub, false) => {
            buf.emit_bytes(&[0x48, 0x29, 0xc8]);
            buf.emit_rel32(&[0x0f, 0x82], overflow);
        }
        (BinOp::Mul, false) => {
            buf.emit_bytes(&[0x48, 0xf7, 0xe1]);
            buf.emit_rel32(&[0x0f, 0x80], overflow);
            if ty != IntegerType::U64 {
                emit_narrow_bounds_check(buf, ty, overflow);
            }
        }
        (BinOp::Div, true) => {
            let ok_label = buf.new_label();
            let min_v = ty.min_bits() as i64;
            buf.emit_bytes(&[0x48, 0x85, 0xc9]);
            buf.emit_rel32(&[0x0f, 0x84], div0);
            buf.emit_bytes(&[0x48, 0x83, 0xf9, 0xff]);
            buf.emit_rel32(&[0x0f, 0x85], ok_label);
            buf.emit_bytes(&[0x49, 0xb8]);
            buf.emit_i64(min_v);
            buf.emit_bytes(&[0x4c, 0x39, 0xc0]);
            buf.emit_rel32(&[0x0f, 0x84], overflow);
            buf.bind_label(ok_label);
            buf.emit_bytes(&[0x48, 0x99]);
            buf.emit_bytes(&[0x48, 0xf7, 0xf9]);
        }
        (BinOp::Rem, true) => {
            let not_neg1 = buf.new_label();
            let done_label = buf.new_label();
            buf.emit_bytes(&[0x48, 0x85, 0xc9]);
            buf.emit_rel32(&[0x0f, 0x84], div0);
            buf.emit_bytes(&[0x48, 0x83, 0xf9, 0xff]);
            buf.emit_rel32(&[0x0f, 0x85], not_neg1);
            buf.emit_bytes(&[0x31, 0xc0]);
            buf.emit_rel32(&[0xe9], done_label);
            buf.bind_label(not_neg1);
            buf.emit_bytes(&[0x48, 0x99]);
            buf.emit_bytes(&[0x48, 0xf7, 0xf9]);
            buf.emit_bytes(&[0x48, 0x89, 0xd0]);
            buf.bind_label(done_label);
        }
        (BinOp::Div, false) => {
            buf.emit_bytes(&[0x48, 0x85, 0xc9]);
            buf.emit_rel32(&[0x0f, 0x84], div0);
            buf.emit_bytes(&[0x31, 0xd2]);
            buf.emit_bytes(&[0x48, 0xf7, 0xf1]);
        }
        (BinOp::Rem, false) => {
            buf.emit_bytes(&[0x48, 0x85, 0xc9]);
            buf.emit_rel32(&[0x0f, 0x84], div0);
            buf.emit_bytes(&[0x31, 0xd2]);
            buf.emit_bytes(&[0x48, 0xf7, 0xf1]);
            buf.emit_bytes(&[0x48, 0x89, 0xd0]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_branch_if_false(
    buf: &mut CodeBuf,
    rel: Relation,
    ty: ScalarType,
    lhs: FrameSlot,
    rhs: Rhs,
    alloc: &RegAlloc,
    rax_holds: Option<FrameSlot>,
    target: usize,
) {
    let it = match ty {
        ScalarType::F64 => {
            let Rhs::Slot(rhs_slot) = rhs else {
                unreachable!("f64 branch never uses Imm32");
            };
            emit_f64_branch_if_false(buf, rel, lhs, rhs_slot, alloc, target);
            return;
        }
        ScalarType::Int(it) => it,
    };
    let opcode = match (rel, it.is_signed()) {
        (Relation::Equal, _) => 0x85,
        (Relation::NotEqual, _) => 0x84,
        (Relation::Less, true) => 0x8d,
        (Relation::LessEqual, true) => 0x8f,
        (Relation::Greater, true) => 0x8e,
        (Relation::GreaterEqual, true) => 0x8c,
        (Relation::Less, false) => 0x83,
        (Relation::LessEqual, false) => 0x87,
        (Relation::Greater, false) => 0x86,
        (Relation::GreaterEqual, false) => 0x82,
    };
    let pair_start = buf.pos();
    let used_direct = alloc
        .home_of(lhs)
        .is_some_and(|hr| emit_cmp_home_rhs(buf, hr, rhs, alloc));
    if !used_direct {
        if rax_holds != Some(lhs) {
            emit_load_rax(buf, lhs, alloc);
        }
        let cmp_start = buf.pos();
        emit_cmp_rax_rhs(buf, rhs, alloc);
        buf.emit_jcc_within_32b(cmp_start, &[0x0f, opcode], target);
        return;
    }
    buf.emit_jcc_within_32b(pair_start, &[0x0f, opcode], target);
}

fn cmov_opcode(rel: Relation, signed: bool) -> u8 {
    match (rel, signed) {
        (Relation::Equal, _) => 0x44,
        (Relation::NotEqual, _) => 0x45,
        (Relation::Less, true) => 0x4c,
        (Relation::LessEqual, true) => 0x4e,
        (Relation::Greater, true) => 0x4f,
        (Relation::GreaterEqual, true) => 0x4d,
        (Relation::Less, false) => 0x42,
        (Relation::LessEqual, false) => 0x46,
        (Relation::Greater, false) => 0x47,
        (Relation::GreaterEqual, false) => 0x43,
    }
}

/// Emits `dst = (lhs <rel> rhs) ? then_val : else_val` directly into `dst`'s
/// `HomeReg`, skipping `cmp` when `skip_cmp` is true (EFLAGS already holds
/// the result of comparing `(lhs, rhs)` at the same integer type).
#[allow(clippy::too_many_arguments)]
pub(crate) fn try_emit_direct_select(
    buf: &mut CodeBuf,
    rel: Relation,
    ty: IntegerType,
    lhs: FrameSlot,
    rhs: Rhs,
    then_val: Rhs,
    else_val: Rhs,
    dst: FrameSlot,
    alloc: &RegAlloc,
    skip_cmp: bool,
) -> bool {
    let Some(dst_reg) = alloc.home_of(dst) else {
        return false;
    };
    let cmov_op = cmov_opcode(rel, ty.is_signed());
    match (else_val, then_val) {
        (Rhs::Slot(e), Rhs::Slot(t)) if alloc.home_of(e) == Some(dst_reg) => {
            let Some(then_reg) = alloc.home_of(t) else {
                return false;
            };
            if !skip_cmp {
                let Some(lhs_reg) = alloc.home_of(lhs) else {
                    return false;
                };
                if !emit_cmp_home_rhs(buf, lhs_reg, rhs, alloc) {
                    return false;
                }
            }
            if then_reg != dst_reg {
                let prefix = rex(true, dst_reg.is_ext(), false, then_reg.is_ext());
                let modrm = 0xc0 | (dst_reg.low_bits() << 3) | then_reg.low_bits();
                buf.emit_bytes(&[prefix, 0x0f, cmov_op, modrm]); // cmov<cc> dst_reg, then_reg
            }
            true
        }
        (Rhs::Imm32(e), Rhs::Imm32(t)) if e >= 0 && t >= 0 => {
            if !skip_cmp {
                let Some(lhs_reg) = alloc.home_of(lhs) else {
                    return false;
                };
                if !emit_cmp_home_rhs(buf, lhs_reg, rhs, alloc) {
                    return false;
                }
            }
            if dst_reg.is_ext() {
                buf.emit_bytes(&[rex(false, false, false, true)]);
            }
            buf.emit_bytes(&[0xb8 | dst_reg.low_bits()]); // mov dst_reg_32, e (preserves flags)
            buf.emit_bytes(&e.to_le_bytes());
            buf.emit_bytes(&[0xb9]); // mov ecx, t (preserves flags)
            buf.emit_bytes(&t.to_le_bytes());
            let prefix = rex(true, dst_reg.is_ext(), false, false);
            let modrm = 0xc1 | (dst_reg.low_bits() << 3);
            buf.emit_bytes(&[prefix, 0x0f, cmov_op, modrm]); // cmov<cc> dst_reg, rcx
            true
        }
        _ => false,
    }
}

/// Branchless integer select: `rax = (lhs <rel> rhs) ? then_val : else_val`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_select(
    buf: &mut CodeBuf,
    rel: Relation,
    ty: IntegerType,
    lhs: FrameSlot,
    rhs: Rhs,
    then_val: Rhs,
    else_val: Rhs,
    alloc: &RegAlloc,
    rax_holds: Option<FrameSlot>,
    skip_cmp: bool,
) {
    if !skip_cmp {
        let used_direct = alloc
            .home_of(lhs)
            .is_some_and(|hr| emit_cmp_home_rhs(buf, hr, rhs, alloc));
        if !used_direct {
            if rax_holds != Some(lhs) {
                emit_load_rax(buf, lhs, alloc);
            }
            emit_cmp_rax_rhs(buf, rhs, alloc);
        }
    }
    emit_load_rax_rhs(buf, else_val, alloc);
    emit_load_rcx_rhs(buf, then_val, alloc);
    let cmov_op = cmov_opcode(rel, ty.is_signed());
    buf.emit_bytes(&[0x48, 0x0f, cmov_op, 0xc1]); // cmov<cc> rax, rcx
}
