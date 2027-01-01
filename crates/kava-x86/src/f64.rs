use kava_vocab::{F64Op, IntegerType, Relation, Rounding, I64_MIN_F64, I64_UPPER_F64};

use crate::arith::emit_load_rax;
use crate::encode::{Cc, CodeBuf};
use crate::regs::{rex, FrameSlot, Gpr, RegAlloc, XmmReg};

fn emit_sse_rr(buf: &mut CodeBuf, prefix: u8, opcode: u8, dst: XmmReg, src: XmmReg) {
    buf.emit_bytes(&[prefix]);
    if dst.is_ext() || src.is_ext() {
        buf.emit_bytes(&[rex(false, dst.is_ext(), false, src.is_ext())]);
    }
    buf.emit_bytes(&[0x0f, opcode, 0xc0 | (dst.low_bits() << 3) | src.low_bits()]);
}

fn emit_sse_rm_rbp(buf: &mut CodeBuf, prefix: u8, opcode: u8, reg: XmmReg, disp: i32) {
    buf.emit_bytes(&[prefix]);
    if reg.is_ext() {
        buf.emit_bytes(&[0x44]); // REX.R
    }
    buf.emit_bytes(&[0x0f, opcode, 0x85 | (reg.low_bits() << 3)]);
    buf.emit_bytes(&disp.to_le_bytes());
}

pub(crate) fn emit_movapd_rr(buf: &mut CodeBuf, dst: XmmReg, src: XmmReg) {
    if dst != src {
        emit_sse_rr(buf, 0x66, 0x28, dst, src);
    }
}

pub(crate) fn emit_xorpd_zero(buf: &mut CodeBuf, dst: XmmReg) {
    emit_sse_rr(buf, 0x66, 0x57, dst, dst);
}

pub(crate) fn emit_load_xmm(buf: &mut CodeBuf, dst: XmmReg, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(xr) = alloc.xmm_of(slot) {
        emit_movapd_rr(buf, dst, xr);
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        emit_sse_rm_rbp(buf, 0xf2, 0x10, dst, disp); // movsd xmm, [rbp - slot]
    }
}

pub(crate) fn emit_store_xmm(buf: &mut CodeBuf, src: XmmReg, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(xr) = alloc.xmm_of(slot) {
        emit_movapd_rr(buf, xr, src);
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        emit_sse_rm_rbp(buf, 0xf2, 0x11, src, disp); // movsd [rbp - slot], xmm
    }
}

pub(crate) fn emit_load_xmm_param(buf: &mut CodeBuf, dst: XmmReg, src_off: i32) {
    emit_sse_rm_rbp(buf, 0xf2, 0x10, dst, src_off); // movsd xmm, [rbp + src_off]
}

fn emit_sse_op_slot(
    buf: &mut CodeBuf,
    prefix: u8,
    opcode: u8,
    dst: XmmReg,
    slot: FrameSlot,
    alloc: &RegAlloc,
) {
    if let Some(xr) = alloc.xmm_of(slot) {
        emit_sse_rr(buf, prefix, opcode, dst, xr);
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        emit_sse_rm_rbp(buf, prefix, opcode, dst, disp);
    }
}

pub(crate) fn emit_movsd_load_rdi(buf: &mut CodeBuf, dst: XmmReg) {
    buf.emit_bytes(&[0xf2]);
    if dst.is_ext() {
        buf.emit_bytes(&[0x44]);
    }
    buf.emit_bytes(&[0x0f, 0x10, 0x07 | (dst.low_bits() << 3)]); // movsd xmm, [rdi]
}

pub(crate) fn emit_movsd_store_rdi(buf: &mut CodeBuf, src: XmmReg) {
    buf.emit_bytes(&[0xf2]);
    if src.is_ext() {
        buf.emit_bytes(&[0x44]);
    }
    buf.emit_bytes(&[0x0f, 0x11, 0x07 | (src.low_bits() << 3)]); // movsd [rdi], xmm
}

fn f64_opcode(op: F64Op) -> u8 {
    match op {
        F64Op::Add => 0x58,
        F64Op::Sub => 0x5c,
        F64Op::Mul => 0x59,
        F64Op::Div => 0x5e,
    }
}

/// Emits `dst = lhs <op> rhs` directly in SSE2 registers/memory without GPR round-trips.
pub(crate) fn emit_f64_binary_direct(
    buf: &mut CodeBuf,
    op: F64Op,
    lhs: FrameSlot,
    rhs: FrameSlot,
    dst: FrameSlot,
    alloc: &RegAlloc,
) {
    let insn = f64_opcode(op);
    if let Some(d) = alloc.xmm_of(dst) {
        if alloc.xmm_of(lhs) == Some(d) {
            emit_sse_op_slot(buf, 0xf2, insn, d, rhs, alloc);
        } else if alloc.xmm_of(rhs) == Some(d) {
            if matches!(op, F64Op::Add | F64Op::Mul) {
                emit_sse_op_slot(buf, 0xf2, insn, d, lhs, alloc);
            } else {
                emit_load_xmm(buf, XmmReg::XMM0, lhs, alloc);
                emit_sse_rr(buf, 0xf2, insn, XmmReg::XMM0, d);
                emit_movapd_rr(buf, d, XmmReg::XMM0);
            }
        } else {
            emit_load_xmm(buf, d, lhs, alloc);
            emit_sse_op_slot(buf, 0xf2, insn, d, rhs, alloc);
        }
    } else {
        emit_load_xmm(buf, XmmReg::XMM0, lhs, alloc);
        emit_sse_op_slot(buf, 0xf2, insn, XmmReg::XMM0, rhs, alloc);
        emit_store_xmm(buf, XmmReg::XMM0, dst, alloc);
    }
}

/// Emits `dst = sqrt(val)` directly in SSE2 registers/memory.
pub(crate) fn emit_f64_sqrt_direct(
    buf: &mut CodeBuf,
    val: FrameSlot,
    dst: FrameSlot,
    alloc: &RegAlloc,
) {
    if let Some(d) = alloc.xmm_of(dst) {
        emit_sse_op_slot(buf, 0xf2, 0x51, d, val, alloc); // sqrtsd d, val
    } else {
        emit_sse_op_slot(buf, 0xf2, 0x51, XmmReg::XMM0, val, alloc); // sqrtsd xmm0, val
        emit_store_xmm(buf, XmmReg::XMM0, dst, alloc);
    }
}

pub(crate) fn emit_f64_negate(buf: &mut CodeBuf, val: FrameSlot, alloc: &RegAlloc) {
    emit_load_rax(buf, val, alloc);
    buf.mov_ri64(Gpr::Rcx, i64::MIN as u64);
    buf.emit_bytes(&[0x48, 0x31, 0xc8]); // xor rax, rcx
}

pub(crate) fn emit_to_f64(buf: &mut CodeBuf, from: IntegerType, val: FrameSlot, alloc: &RegAlloc) {
    emit_load_rax(buf, val, alloc);
    if from.is_signed() {
        buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2a, 0xc0]); // cvtsi2sd xmm0, rax
    } else {
        let non_neg = buf.new_label();
        let done = buf.new_label();
        buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
        buf.jcc(Cc::Ns, non_neg);
        // High bit set: halve with low bit kept, convert, double.
        buf.mov_rr(Gpr::Rcx, Gpr::Rax);
        buf.emit_bytes(&[0x48, 0xd1, 0xe8]); // shr rax, 1
        buf.emit_bytes(&[0x83, 0xe1, 0x01]); // and ecx, 1
        buf.emit_bytes(&[0x48, 0x09, 0xc8]); // or rax, rcx
        buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2a, 0xc0]); // cvtsi2sd xmm0, rax
        buf.emit_bytes(&[0xf2, 0x0f, 0x58, 0xc0]); // addsd xmm0, xmm0
        buf.jmp(done);
        buf.bind_label(non_neg);
        buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2a, 0xc0]); // cvtsi2sd xmm0, rax
        buf.bind_label(done);
    }
    buf.movq_r_xmm(Gpr::Rax, XmmReg::XMM0);
}

pub(crate) fn emit_round_to_i64(
    buf: &mut CodeBuf,
    rounding: Rounding,
    val: FrameSlot,
    alloc: &RegAlloc,
    no_i64_label: usize,
) {
    emit_load_xmm(buf, XmmReg::XMM0, val, alloc);
    // Check x >= -2^63 (jb traps both < -2^63 and NaN since NaN sets CF=1).
    buf.mov_ri64(Gpr::Rcx, I64_MIN_F64.to_bits());
    buf.movq_xmm_r(XmmReg::XMM1, Gpr::Rcx);
    buf.emit_bytes(&[0x66, 0x0f, 0x2e, 0xc1]); // ucomisd xmm0, xmm1
    buf.jcc(Cc::B, no_i64_label);
    // Check x < 2^63 (jae traps >= 2^63 and +inf).
    buf.mov_ri64(Gpr::Rcx, I64_UPPER_F64.to_bits());
    buf.movq_xmm_r(XmmReg::XMM1, Gpr::Rcx);
    buf.emit_bytes(&[0x66, 0x0f, 0x2e, 0xc1]); // ucomisd xmm0, xmm1
    buf.jcc(Cc::Ae, no_i64_label);
    if matches!(rounding, Rounding::TiesToEven) {
        buf.emit_bytes(&[0x66, 0x0f, 0x3a, 0x0b, 0xc0, 0x00]); // roundsd xmm0, xmm0, 0 (ties to even)
    }
    buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2c, 0xc0]); // cvttsd2si rax, xmm0
}

pub(crate) fn emit_round_to_u8(
    buf: &mut CodeBuf,
    val: FrameSlot,
    alloc: &RegAlloc,
    no_u8_label: usize,
) {
    emit_load_xmm(buf, XmmReg::XMM0, val, alloc);
    buf.emit_bytes(&[0x66, 0x0f, 0x3a, 0x0b, 0xc0, 0x00]); // roundsd xmm0, xmm0, 0 (ties to even)
    // Check r >= 0.0 (jb traps < 0.0 and NaN since NaN sets CF=1).
    buf.emit_bytes(&[0x66, 0x0f, 0x57, 0xc9]); // xorpd xmm1, xmm1 (0.0)
    buf.emit_bytes(&[0x66, 0x0f, 0x2e, 0xc1]); // ucomisd xmm0, xmm1
    buf.jcc(Cc::B, no_u8_label);
    // Check r <= 255.0 (ja traps > 255.0 and +inf; NaN already trapped).
    buf.mov_ri64(Gpr::Rcx, kava_vocab::U8_MAX_F64.to_bits());
    buf.movq_xmm_r(XmmReg::XMM1, Gpr::Rcx);
    buf.emit_bytes(&[0x66, 0x0f, 0x2e, 0xc1]); // ucomisd xmm0, xmm1
    buf.jcc(Cc::A, no_u8_label);
    buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2c, 0xc0]); // cvttsd2si rax, xmm0
}

/// Converts `f64` in `val` to IEEE-754 `f32` bit pattern in `eax` (zero-extended to `rax`).
pub(crate) fn emit_f64_to_f32_bits(buf: &mut CodeBuf, val: FrameSlot, alloc: &RegAlloc) {
    emit_load_xmm(buf, XmmReg::XMM0, val, alloc);
    buf.emit_bytes(&[0xf2, 0x0f, 0x5a, 0xc0]); // cvtsd2ss xmm0, xmm0
    buf.emit_bytes(&[0x66, 0x0f, 0x7e, 0xc0]); // movd eax, xmm0
}

pub(crate) fn emit_f64_branch_if_false(
    buf: &mut CodeBuf,
    rel: Relation,
    lhs: FrameSlot,
    rhs: FrameSlot,
    alloc: &RegAlloc,
    target: usize,
) {
    let emit_ucomi = |buf: &mut CodeBuf, a: FrameSlot, b: FrameSlot| {
        if let Some(ar) = alloc.xmm_of(a) {
            emit_sse_op_slot(buf, 0x66, 0x2e, ar, b, alloc);
        } else {
            emit_load_xmm(buf, XmmReg::XMM0, a, alloc);
            emit_sse_op_slot(buf, 0x66, 0x2e, XmmReg::XMM0, b, alloc);
        }
    };
    match rel {
        Relation::Greater => {
            emit_ucomi(buf, lhs, rhs);
            buf.jcc(Cc::Be, target); // NaN -> CF=1 -> taken
        }
        Relation::GreaterEqual => {
            emit_ucomi(buf, lhs, rhs);
            buf.jcc(Cc::B, target);
        }
        Relation::Less => {
            emit_ucomi(buf, rhs, lhs);
            buf.jcc(Cc::Be, target);
        }
        Relation::LessEqual => {
            emit_ucomi(buf, rhs, lhs);
            buf.jcc(Cc::B, target);
        }
        Relation::Equal => {
            emit_ucomi(buf, lhs, rhs);
            buf.jcc(Cc::P, target); // unordered -> false
            buf.jcc(Cc::Ne, target);
        }
        Relation::NotEqual => {
            let ok = buf.new_label();
            emit_ucomi(buf, lhs, rhs);
            buf.jcc(Cc::P, ok); // unordered -> true
            buf.jcc(Cc::E, target);
            buf.bind_label(ok);
        }
    }
}
