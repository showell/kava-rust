use kava_vocab::{F64Op, IntegerType, Relation, Rounding};

use crate::arith::emit_load_rax;
use crate::elf::DATA_VADDR;
use crate::encode::CodeBuf;
use crate::regs::{rex, FrameSlot, RegAlloc, XmmReg};

// BSS layout at DATA_VADDR:
//   +0..+8:      heap bump pointer (u64)
//   +8..+808:    f64 printer limbs (200 * u32)
//   +1024..+2624: f64 printer digits buffer
//   +3072..+3136: f64 printer kept[0..17] + out[32..64]
//   +4096..:     global array headers (see arrays.rs)
pub(crate) const F64_LIMBS_VADDR: u64 = DATA_VADDR + 8;
const F64_DIGITS_VADDR: u64 = DATA_VADDR + 1024;
const F64_KEPT_VADDR: u64 = DATA_VADDR + 3072;
const F64_OUT_VADDR: u64 = DATA_VADDR + 3104;
pub(crate) const ARRAY_HEADERS_OFFSET: u64 = 4096;

fn emit_sse_rr(buf: &mut CodeBuf, prefix: u8, opcode: u8, dst: u8, src: u8) {
    buf.emit_bytes(&[prefix]);
    if dst >= 8 || src >= 8 {
        buf.emit_bytes(&[rex(false, dst >= 8, false, src >= 8)]);
    }
    buf.emit_bytes(&[0x0f, opcode, 0xc0 | ((dst & 7) << 3) | (src & 7)]);
}

fn emit_sse_rm_rbp(buf: &mut CodeBuf, prefix: u8, opcode: u8, reg: u8, disp: i32) {
    buf.emit_bytes(&[prefix]);
    if reg >= 8 {
        buf.emit_bytes(&[0x44]); // REX.R
    }
    buf.emit_bytes(&[0x0f, opcode, 0x85 | ((reg & 7) << 3)]);
    buf.emit_bytes(&disp.to_le_bytes());
}

pub(crate) fn emit_movapd_rr(buf: &mut CodeBuf, dst: u8, src: u8) {
    if dst != src {
        emit_sse_rr(buf, 0x66, 0x28, dst, src);
    }
}

pub(crate) fn emit_xorpd_zero(buf: &mut CodeBuf, dst: XmmReg) {
    emit_sse_rr(buf, 0x66, 0x57, dst.num(), dst.num());
}

pub(crate) fn emit_load_xmm(buf: &mut CodeBuf, dst: u8, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(xr) = alloc.xmm_of(slot) {
        emit_movapd_rr(buf, dst, xr.num());
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        emit_sse_rm_rbp(buf, 0xf2, 0x10, dst, disp); // movsd xmm, [rbp - slot]
    }
}

pub(crate) fn emit_store_xmm(buf: &mut CodeBuf, src: u8, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(xr) = alloc.xmm_of(slot) {
        emit_movapd_rr(buf, xr.num(), src);
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        emit_sse_rm_rbp(buf, 0xf2, 0x11, src, disp); // movsd [rbp - slot], xmm
    }
}

pub(crate) fn emit_load_xmm_param(buf: &mut CodeBuf, dst: XmmReg, src_off: i32) {
    emit_sse_rm_rbp(buf, 0xf2, 0x10, dst.num(), src_off); // movsd xmm, [rbp + src_off]
}

fn emit_sse_op_slot(buf: &mut CodeBuf, prefix: u8, opcode: u8, dst: u8, slot: FrameSlot, alloc: &RegAlloc) {
    if let Some(xr) = alloc.xmm_of(slot) {
        emit_sse_rr(buf, prefix, opcode, dst, xr.num());
    } else {
        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
        emit_sse_rm_rbp(buf, prefix, opcode, dst, disp);
    }
}

pub(crate) fn emit_movsd_load_rdi(buf: &mut CodeBuf, dst: u8) {
    buf.emit_bytes(&[0xf2]);
    if dst >= 8 {
        buf.emit_bytes(&[0x44]);
    }
    buf.emit_bytes(&[0x0f, 0x10, 0x07 | ((dst & 7) << 3)]); // movsd xmm, [rdi]
}

pub(crate) fn emit_movsd_store_rdi(buf: &mut CodeBuf, src: u8) {
    buf.emit_bytes(&[0xf2]);
    if src >= 8 {
        buf.emit_bytes(&[0x44]);
    }
    buf.emit_bytes(&[0x0f, 0x11, 0x07 | ((src & 7) << 3)]); // movsd [rdi], xmm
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
        let d_num = d.num();
        if alloc.xmm_of(lhs) == Some(d) {
            emit_sse_op_slot(buf, 0xf2, insn, d_num, rhs, alloc);
        } else if alloc.xmm_of(rhs) == Some(d) {
            if matches!(op, F64Op::Add | F64Op::Mul) {
                emit_sse_op_slot(buf, 0xf2, insn, d_num, lhs, alloc);
            } else {
                emit_load_xmm(buf, 0, lhs, alloc);
                emit_sse_rr(buf, 0xf2, insn, 0, d_num);
                emit_movapd_rr(buf, d_num, 0);
            }
        } else {
            emit_load_xmm(buf, d_num, lhs, alloc);
            emit_sse_op_slot(buf, 0xf2, insn, d_num, rhs, alloc);
        }
    } else {
        emit_load_xmm(buf, 0, lhs, alloc);
        emit_sse_op_slot(buf, 0xf2, insn, 0, rhs, alloc);
        emit_store_xmm(buf, 0, dst, alloc);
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
        emit_sse_op_slot(buf, 0xf2, 0x51, d.num(), val, alloc); // sqrtsd d, val
    } else {
        emit_sse_op_slot(buf, 0xf2, 0x51, 0, val, alloc); // sqrtsd xmm0, val
        emit_store_xmm(buf, 0, dst, alloc);
    }
}

pub(crate) fn emit_f64_binary(
    buf: &mut CodeBuf,
    op: F64Op,
    lhs: FrameSlot,
    rhs: FrameSlot,
    alloc: &RegAlloc,
) {
    emit_load_xmm(buf, 0, lhs, alloc);
    emit_sse_op_slot(buf, 0xf2, f64_opcode(op), 0, rhs, alloc);
    buf.emit_bytes(&[0x66, 0x48, 0x0f, 0x7e, 0xc0]); // movq rax, xmm0
}

pub(crate) fn emit_f64_negate(buf: &mut CodeBuf, val: FrameSlot, alloc: &RegAlloc) {
    emit_load_rax(buf, val, alloc);
    buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, 0x8000_0000_0000_0000
    buf.emit_i64(i64::MIN);
    buf.emit_bytes(&[0x48, 0x31, 0xc8]); // xor rax, rcx
}

pub(crate) fn emit_f64_sqrt(buf: &mut CodeBuf, val: FrameSlot, alloc: &RegAlloc) {
    emit_sse_op_slot(buf, 0xf2, 0x51, 0, val, alloc); // sqrtsd xmm0, val
    buf.emit_bytes(&[0x66, 0x48, 0x0f, 0x7e, 0xc0]); // movq rax, xmm0
}

pub(crate) fn emit_to_f64(buf: &mut CodeBuf, from: IntegerType, val: FrameSlot, alloc: &RegAlloc) {
    emit_load_rax(buf, val, alloc);
    if from.is_signed() {
        buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2a, 0xc0]); // cvtsi2sd xmm0, rax
    } else {
        let non_neg = buf.new_label();
        let done = buf.new_label();
        buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
        buf.emit_rel32(&[0x0f, 0x89], non_neg); // jns non_neg
        // High bit set: halve with low bit kept, convert, double.
        buf.emit_bytes(&[0x48, 0x89, 0xc1]); // mov rcx, rax
        buf.emit_bytes(&[0x48, 0xd1, 0xe8]); // shr rax, 1
        buf.emit_bytes(&[0x83, 0xe1, 0x01]); // and ecx, 1
        buf.emit_bytes(&[0x48, 0x09, 0xc8]); // or rax, rcx
        buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2a, 0xc0]); // cvtsi2sd xmm0, rax
        buf.emit_bytes(&[0xf2, 0x0f, 0x58, 0xc0]); // addsd xmm0, xmm0
        buf.emit_rel32(&[0xe9], done);
        buf.bind_label(non_neg);
        buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2a, 0xc0]); // cvtsi2sd xmm0, rax
        buf.bind_label(done);
    }
    buf.emit_bytes(&[0x66, 0x48, 0x0f, 0x7e, 0xc0]); // movq rax, xmm0
}

pub(crate) fn emit_round_to_i64(
    buf: &mut CodeBuf,
    rounding: Rounding,
    val: FrameSlot,
    alloc: &RegAlloc,
    no_i64_label: usize,
) {
    emit_load_xmm(buf, 0, val, alloc);
    // Check x >= -2^63 (jb traps both < -2^63 and NaN since NaN sets CF=1).
    buf.emit_bytes(&[0x48, 0xb9]);
    buf.emit_i64((-9223372036854775808.0f64).to_bits() as i64);
    buf.emit_bytes(&[0x66, 0x48, 0x0f, 0x6e, 0xc9]); // movq xmm1, rcx
    buf.emit_bytes(&[0x66, 0x0f, 0x2e, 0xc1]); // ucomisd xmm0, xmm1
    buf.emit_rel32(&[0x0f, 0x82], no_i64_label); // jb no_i64
    // Check x < 2^63 (jae traps >= 2^63 and +inf).
    buf.emit_bytes(&[0x48, 0xb9]);
    buf.emit_i64(9223372036854775808.0f64.to_bits() as i64);
    buf.emit_bytes(&[0x66, 0x48, 0x0f, 0x6e, 0xc9]); // movq xmm1, rcx
    buf.emit_bytes(&[0x66, 0x0f, 0x2e, 0xc1]); // ucomisd xmm0, xmm1
    buf.emit_rel32(&[0x0f, 0x83], no_i64_label); // jae no_i64
    if matches!(rounding, Rounding::TiesToEven) {
        buf.emit_bytes(&[0x66, 0x0f, 0x3a, 0x0b, 0xc0, 0x00]); // roundsd xmm0, xmm0, 0 (ties to even)
    }
    buf.emit_bytes(&[0xf2, 0x48, 0x0f, 0x2c, 0xc0]); // cvttsd2si rax, xmm0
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
            emit_sse_op_slot(buf, 0x66, 0x2e, ar.num(), b, alloc);
        } else {
            emit_load_xmm(buf, 0, a, alloc);
            emit_sse_op_slot(buf, 0x66, 0x2e, 0, b, alloc);
        }
    };
    match rel {
        Relation::Greater => {
            emit_ucomi(buf, lhs, rhs);
            buf.emit_rel32(&[0x0f, 0x86], target); // jbe target (NaN -> CF=1 -> taken)
        }
        Relation::GreaterEqual => {
            emit_ucomi(buf, lhs, rhs);
            buf.emit_rel32(&[0x0f, 0x82], target); // jb target
        }
        Relation::Less => {
            emit_ucomi(buf, rhs, lhs);
            buf.emit_rel32(&[0x0f, 0x86], target); // jbe target
        }
        Relation::LessEqual => {
            emit_ucomi(buf, rhs, lhs);
            buf.emit_rel32(&[0x0f, 0x82], target); // jb target
        }
        Relation::Equal => {
            emit_ucomi(buf, lhs, rhs);
            buf.emit_rel32(&[0x0f, 0x8a], target); // jp target (unordered -> false)
            buf.emit_rel32(&[0x0f, 0x85], target); // jne target
        }
        Relation::NotEqual => {
            let ok = buf.new_label();
            emit_ucomi(buf, lhs, rhs);
            buf.emit_rel32(&[0x0f, 0x8a], ok); // jp ok (unordered -> true)
            buf.emit_rel32(&[0x0f, 0x84], target); // je target
            buf.bind_label(ok);
        }
    }
}

fn emit_write_lit_and_maybe_nl(
    buf: &mut CodeBuf,
    text: &[u8],
    data_blobs: &mut Vec<(usize, Vec<u8>)>,
) {
    // r10d = fd, r11d = nl
    let lit = buf.new_label();
    let nl = buf.new_label();
    let skip_nl = buf.new_label();
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1); // sys_write
    buf.emit_bytes(&[0x44, 0x89, 0xd7]); // mov edi, r10d
    buf.emit_rel32(&[0x48, 0x8d, 0x35], lit); // lea rsi, [rip + lit]
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(u32::try_from(text.len()).expect("lit fits u32"));
    buf.emit_bytes(&[0x0f, 0x05]);
    data_blobs.push((lit, text.to_vec()));

    buf.emit_bytes(&[0x83, 0x7c, 0x24, 0x14, 0x00]); // cmp dword [rsp+20], 0 (nl)
    buf.emit_rel32(&[0x0f, 0x84], skip_nl);
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x44, 0x89, 0xd7]);
    buf.emit_rel32(&[0x48, 0x8d, 0x35], nl);
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x0f, 0x05]);
    data_blobs.push((nl, b"\n".to_vec()));
    buf.bind_label(skip_nl);
}

// ABI: rax = f64 bits, edi = fd, r9d = nl (0 or 1). Preserves r12-r15 and rbx.
pub(crate) fn emit_print_f64_body(buf: &mut CodeBuf, data_blobs: &mut Vec<(usize, Vec<u8>)>) {
    let done = buf.new_label();
    let not_inf_nan = buf.new_label();
    let is_inf = buf.new_label();
    let is_pos_inf = buf.new_label();
    let not_zero = buf.new_label();
    let is_pos_zero = buf.new_label();
    let normal_mant = buf.new_label();
    let mant_done = buf.new_label();
    let limb_loop = buf.new_label();
    let limb_done = buf.new_label();
    let neg_power = buf.new_label();
    let pow_setup_done = buf.new_label();
    let pow_loop = buf.new_label();
    let pow_done = buf.new_label();
    let inner_loop = buf.new_label();
    let inner_done = buf.new_label();
    let no_carry = buf.new_label();
    let top_100 = buf.new_label();
    let top_10 = buf.new_label();
    let top_1 = buf.new_label();
    let rem_loop = buf.new_label();
    let rem_done = buf.new_label();
    let sticky_loop = buf.new_label();
    let sticky_done = buf.new_label();
    let copy_loop = buf.new_label();
    let copy_zero = buf.new_label();
    let copy_store = buf.new_label();
    let copy_done = buf.new_label();
    let round_check_done = buf.new_label();
    let round_up = buf.new_label();
    let round_loop = buf.new_label();
    let round_overflow = buf.new_label();
    let round_done = buf.new_label();
    let no_neg_pow = buf.new_label();
    let no_sign_out = buf.new_label();
    let frac_loop = buf.new_label();
    let frac_done = buf.new_label();
    let exp_pos = buf.new_label();
    let exp_lt_100 = buf.new_label();
    let no_nl_out = buf.new_label();

    // Save callee-saved regs (stack frame: 32 bytes for locals: [rsp] power, [rsp+4] sign, [rsp+8] overflowed, [rsp+12] used, [rsp+16] count)
    buf.emit_bytes(&[0x53]); // push rbx
    buf.emit_bytes(&[0x41, 0x54]); // push r12
    buf.emit_bytes(&[0x41, 0x55]); // push r13
    buf.emit_bytes(&[0x41, 0x56]); // push r14
    buf.emit_bytes(&[0x48, 0x83, 0xec, 0x20]); // sub rsp, 32

    // Save fd in r10d, nl in [rsp+20] (syscall clobbers r11 with RFLAGS).
    buf.emit_bytes(&[0x41, 0x89, 0xfa]); // mov r10d, edi
    buf.emit_bytes(&[0x44, 0x89, 0x4c, 0x24, 0x14]); // mov [rsp+20], r9d

    // sign = rax >> 63 -> r12d, [rsp+4]
    buf.emit_bytes(&[0x49, 0x89, 0xc4]); // mov r12, rax
    buf.emit_bytes(&[0x49, 0xc1, 0xec, 0x3f]); // shr r12, 63
    buf.emit_bytes(&[0x44, 0x89, 0x64, 0x24, 0x04]); // mov [rsp+4], r12d

    // biased = (rax >> 52) & 0x7ff -> ebx
    buf.emit_bytes(&[0x48, 0x89, 0xc3]); // mov rbx, rax
    buf.emit_bytes(&[0x48, 0xc1, 0xeb, 0x34]); // shr rbx, 52
    buf.emit_bytes(&[0x81, 0xe3]);
    buf.emit_u32(0x7ff); // and ebx, 0x7ff

    // frac = rax & 0x000f_ffff_ffff_ffff -> r13
    buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, mask
    buf.emit_i64(0x000f_ffff_ffff_ffff);
    buf.emit_bytes(&[0x49, 0x89, 0xc5]); // mov r13, rax
    buf.emit_bytes(&[0x49, 0x21, 0xcd]); // and r13, rcx

    // Check biased == 0x7ff
    buf.emit_bytes(&[0x81, 0xfb]);
    buf.emit_u32(0x7ff);
    buf.emit_rel32(&[0x0f, 0x85], not_inf_nan);
    buf.emit_bytes(&[0x4d, 0x85, 0xed]); // test r13, r13
    buf.emit_rel32(&[0x0f, 0x84], is_inf);
    emit_write_lit_and_maybe_nl(buf, b"nan", data_blobs);
    buf.emit_rel32(&[0xe9], done);
    buf.bind_label(is_inf);
    buf.emit_bytes(&[0x45, 0x85, 0xe4]); // test r12d, r12d
    buf.emit_rel32(&[0x0f, 0x84], is_pos_inf);
    emit_write_lit_and_maybe_nl(buf, b"-inf", data_blobs);
    buf.emit_rel32(&[0xe9], done);
    buf.bind_label(is_pos_inf);
    emit_write_lit_and_maybe_nl(buf, b"inf", data_blobs);
    buf.emit_rel32(&[0xe9], done);

    buf.bind_label(not_inf_nan);
    // Check biased == 0 && frac == 0
    buf.emit_bytes(&[0x85, 0xdb]); // test ebx, ebx
    buf.emit_rel32(&[0x0f, 0x85], not_zero);
    buf.emit_bytes(&[0x4d, 0x85, 0xed]); // test r13, r13
    buf.emit_rel32(&[0x0f, 0x85], not_zero);
    buf.emit_bytes(&[0x45, 0x85, 0xe4]); // test r12d, r12d
    buf.emit_rel32(&[0x0f, 0x84], is_pos_zero);
    emit_write_lit_and_maybe_nl(buf, b"-0.0000000000000000e+00", data_blobs);
    buf.emit_rel32(&[0xe9], done);
    buf.bind_label(is_pos_zero);
    emit_write_lit_and_maybe_nl(buf, b"0.0000000000000000e+00", data_blobs);
    buf.emit_rel32(&[0xe9], done);

    buf.bind_label(not_zero);
    // mant in r13, power in [rsp] (i32) and r12d
    buf.emit_bytes(&[0x85, 0xdb]);
    buf.emit_rel32(&[0x0f, 0x85], normal_mant);
    buf.emit_bytes(&[0x41, 0xbc]); // mov r12d, -1074
    buf.emit_bytes(&(-1074i32).to_le_bytes());
    buf.emit_rel32(&[0xe9], mant_done);
    buf.bind_label(normal_mant);
    buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, 1<<52
    buf.emit_i64(1i64 << 52);
    buf.emit_bytes(&[0x49, 0x09, 0xcd]); // or r13, rcx
    buf.emit_bytes(&[0x41, 0x89, 0xdc]); // mov r12d, ebx
    buf.emit_bytes(&[0x41, 0x81, 0xec]); // sub r12d, 1075
    buf.emit_u32(1075);
    buf.bind_label(mant_done);
    buf.emit_bytes(&[0x44, 0x89, 0x24, 0x24]); // mov [rsp], r12d (power)

    // Convert r13 (mant) into base-10000 u32 limbs at F64_LIMBS_VADDR; used in r14d
    buf.emit_bytes(&[0x48, 0xbb]);
    buf.emit_i64(F64_LIMBS_VADDR as i64);
    buf.emit_bytes(&[0x45, 0x31, 0xf6]); // xor r14d, r14d (used = 0)
    buf.emit_bytes(&[0x4c, 0x89, 0xe8]); // mov rax, r13
    buf.emit_bytes(&[0xb9]);
    buf.emit_u32(10_000); // mov ecx, 10000
    buf.bind_label(limb_loop);
    buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
    buf.emit_rel32(&[0x0f, 0x84], limb_done);
    buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
    buf.emit_bytes(&[0x48, 0xf7, 0xf1]); // div rcx -> rax=q, rdx=r
    buf.emit_bytes(&[0x42, 0x89, 0x14, 0xb3]); // mov [rbx + r14*4], edx
    buf.emit_bytes(&[0x41, 0xff, 0xc6]); // inc r14d
    buf.emit_rel32(&[0xe9], limb_loop);
    buf.bind_label(limb_done);

    // factor in r13d (2 or 5), iter count in esi
    buf.emit_bytes(&[0x45, 0x85, 0xe4]); // test r12d, r12d
    buf.emit_rel32(&[0x0f, 0x88], neg_power);
    buf.emit_bytes(&[0x41, 0xbd]); // mov r13d, 2
    buf.emit_u32(2);
    buf.emit_bytes(&[0x44, 0x89, 0xe6]); // mov esi, r12d
    buf.emit_rel32(&[0xe9], pow_setup_done);
    buf.bind_label(neg_power);
    buf.emit_bytes(&[0x41, 0xbd]); // mov r13d, 5
    buf.emit_u32(5);
    buf.emit_bytes(&[0x44, 0x89, 0xe6]); // mov esi, r12d
    buf.emit_bytes(&[0xf7, 0xde]); // neg esi
    buf.bind_label(pow_setup_done);

    // Note: keep r10d=fd, r11d=nl untouched! Save them? No, we don't touch r10/r11 here!
    buf.emit_bytes(&[0x41, 0xbc]); // mov r12d, 10000
    buf.emit_u32(10_000);
    buf.bind_label(pow_loop);
    buf.emit_bytes(&[0x85, 0xf6]); // test esi, esi
    buf.emit_rel32(&[0x0f, 0x84], pow_done);
    // carry in r8d, k in edi
    buf.emit_bytes(&[0x45, 0x31, 0xc0]); // xor r8d, r8d
    buf.emit_bytes(&[0x31, 0xff]); // xor edi, edi
    buf.bind_label(inner_loop);
    buf.emit_bytes(&[0x44, 0x39, 0xf7]); // cmp edi, r14d
    buf.emit_rel32(&[0x0f, 0x83], inner_done); // jae inner_done
    buf.emit_bytes(&[0x8b, 0x04, 0xbb]); // mov eax, [rbx + rdi*4]
    buf.emit_bytes(&[0x41, 0x0f, 0xaf, 0xc5]); // imul eax, r13d
    buf.emit_bytes(&[0x44, 0x01, 0xc0]); // add eax, r8d
    buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
    buf.emit_bytes(&[0x41, 0xf7, 0xf4]); // div r12d -> eax=carry, edx=rem
    buf.emit_bytes(&[0x89, 0x14, 0xbb]); // mov [rbx + rdi*4], edx
    buf.emit_bytes(&[0x41, 0x89, 0xc0]); // mov r8d, eax
    buf.emit_bytes(&[0xff, 0xc7]); // inc edi
    buf.emit_rel32(&[0xe9], inner_loop);
    buf.bind_label(inner_done);
    buf.emit_bytes(&[0x45, 0x85, 0xc0]); // test r8d, r8d
    buf.emit_rel32(&[0x0f, 0x84], no_carry);
    buf.emit_bytes(&[0x46, 0x89, 0x04, 0xb3]); // mov [rbx + r14*4], r8d
    buf.emit_bytes(&[0x41, 0xff, 0xc6]); // inc r14d
    buf.bind_label(no_carry);
    buf.emit_bytes(&[0xff, 0xce]); // dec esi
    buf.emit_rel32(&[0xe9], pow_loop);
    buf.bind_label(pow_done);

    // Format limbs to F64_DIGITS_VADDR (r13 = digits base), count in r12d
    buf.emit_bytes(&[0x49, 0xbd]);
    buf.emit_i64(F64_DIGITS_VADDR as i64);
    buf.emit_bytes(&[0x45, 0x31, 0xe4]); // xor r12d, r12d (count = 0)
    // Top limb: edi = r14d - 1, eax = [rbx + rdi*4]
    buf.emit_bytes(&[0x44, 0x89, 0xf7]); // mov edi, r14d
    buf.emit_bytes(&[0xff, 0xcf]); // dec edi
    buf.emit_bytes(&[0x8b, 0x34, 0xbb]); // mov esi, [rbx + rdi*4]

    // Helper: emit digit of esi / div % 10 into [r13 + r12] and inc r12d
    let emit_limb_digit = |buf: &mut CodeBuf, div: u32| {
        buf.emit_bytes(&[0x89, 0xf0]); // mov eax, esi
        buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
        buf.emit_bytes(&[0xb9]);
        buf.emit_u32(div);
        buf.emit_bytes(&[0xf7, 0xf1]); // div ecx -> eax = esi/div
        buf.emit_bytes(&[0x31, 0xd2]);
        buf.emit_bytes(&[0xb9]);
        buf.emit_u32(10);
        buf.emit_bytes(&[0xf7, 0xf1]); // div ecx -> edx = digit
        buf.emit_bytes(&[0x43, 0x88, 0x54, 0x25, 0x00]); // mov [r13 + r12], dl
        buf.emit_bytes(&[0x41, 0xff, 0xc4]); // inc r12d
    };

    buf.emit_bytes(&[0x81, 0xfe]);
    buf.emit_u32(1000);
    buf.emit_rel32(&[0x0f, 0x82], top_100);
    emit_limb_digit(buf, 1000);
    buf.bind_label(top_100);
    buf.emit_bytes(&[0x81, 0xfe]);
    buf.emit_u32(100);
    buf.emit_rel32(&[0x0f, 0x82], top_10);
    emit_limb_digit(buf, 100);
    buf.bind_label(top_10);
    buf.emit_bytes(&[0x81, 0xfe]);
    buf.emit_u32(10);
    buf.emit_rel32(&[0x0f, 0x82], top_1);
    emit_limb_digit(buf, 10);
    buf.bind_label(top_1);
    emit_limb_digit(buf, 1);

    // Remaining limbs: edi = r14d - 2 down to 0
    buf.emit_bytes(&[0x44, 0x89, 0xf7]); // mov edi, r14d
    buf.emit_bytes(&[0x83, 0xef, 0x02]); // sub edi, 2
    buf.bind_label(rem_loop);
    buf.emit_bytes(&[0x85, 0xff]); // test edi, edi
    buf.emit_rel32(&[0x0f, 0x88], rem_done); // js rem_done
    buf.emit_bytes(&[0x8b, 0x34, 0xbb]); // mov esi, [rbx + rdi*4]
    for div in [1000u32, 100, 10, 1] {
        emit_limb_digit(buf, div);
    }
    buf.emit_bytes(&[0xff, 0xcf]); // dec edi
    buf.emit_rel32(&[0xe9], rem_loop);
    buf.bind_label(rem_done);

    // sticky in r8d = any digits[18..r12d] != 0
    buf.emit_bytes(&[0x45, 0x31, 0xc0]); // xor r8d, r8d
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(18);
    buf.bind_label(sticky_loop);
    buf.emit_bytes(&[0x44, 0x39, 0xe7]); // cmp edi, r12d
    buf.emit_rel32(&[0x0f, 0x83], sticky_done); // jae sticky_done
    buf.emit_bytes(&[0x41, 0x80, 0x7c, 0x3d, 0x00, 0x00]); // cmp byte [r13 + rdi], 0
    let not_nz = buf.new_label();
    buf.emit_rel32(&[0x0f, 0x84], not_nz);
    buf.emit_bytes(&[0x41, 0xb8]);
    buf.emit_u32(1);
    buf.bind_label(not_nz);
    buf.emit_bytes(&[0xff, 0xc7]); // inc edi
    buf.emit_rel32(&[0xe9], sticky_loop);
    buf.bind_label(sticky_done);

    // Copy 17 digits (0-padded) into F64_KEPT_VADDR (r14)
    buf.emit_bytes(&[0x49, 0xbe]);
    buf.emit_i64(F64_KEPT_VADDR as i64);
    buf.emit_bytes(&[0x31, 0xff]); // xor edi, edi
    buf.bind_label(copy_loop);
    buf.emit_bytes(&[0x83, 0xff, 0x11]); // cmp edi, 17
    buf.emit_rel32(&[0x0f, 0x83], copy_done);
    buf.emit_bytes(&[0x44, 0x39, 0xe7]); // cmp edi, r12d
    buf.emit_rel32(&[0x0f, 0x83], copy_zero);
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x44, 0x3d, 0x00]); // movzx eax, byte [r13 + rdi]
    buf.emit_rel32(&[0xe9], copy_store);
    buf.bind_label(copy_zero);
    buf.emit_bytes(&[0x31, 0xc0]);
    buf.bind_label(copy_store);
    buf.emit_bytes(&[0x41, 0x88, 0x04, 0x3e]); // mov [r14 + rdi], al
    buf.emit_bytes(&[0xff, 0xc7]); // inc edi
    buf.emit_rel32(&[0xe9], copy_loop);
    buf.bind_label(copy_done);

    // Round up check: [rsp+8] = overflowed (0)
    buf.emit_bytes(&[0xc7, 0x44, 0x24, 0x08, 0x00, 0x00, 0x00, 0x00]);
    buf.emit_bytes(&[0x41, 0x83, 0xfc, 0x11]); // cmp r12d, 17
    buf.emit_rel32(&[0x0f, 0x86], round_check_done); // jbe round_check_done
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x45, 0x11]); // movzx eax, byte [r13 + 17] (d17)
    buf.emit_bytes(&[0x83, 0xf8, 0x05]); // cmp eax, 5
    buf.emit_rel32(&[0x0f, 0x87], round_up); // ja round_up (d17 > 5)
    buf.emit_rel32(&[0x0f, 0x82], round_check_done); // jb round_check_done (d17 < 5)
    // d17 == 5: round up if sticky != 0 or (kept[16] & 1) != 0
    buf.emit_bytes(&[0x45, 0x85, 0xc0]); // test r8d, r8d
    buf.emit_rel32(&[0x0f, 0x85], round_up);
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x46, 0x10]); // movzx eax, byte [r14 + 16]
    buf.emit_bytes(&[0xa8, 0x01]); // test al, 1
    buf.emit_rel32(&[0x0f, 0x84], round_check_done);

    buf.bind_label(round_up);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(16);
    buf.bind_label(round_loop);
    buf.emit_bytes(&[0x85, 0xff]); // test edi, edi
    buf.emit_rel32(&[0x0f, 0x88], round_overflow); // js round_overflow
    buf.emit_bytes(&[0x41, 0x80, 0x3c, 0x3e, 0x09]); // cmp byte [r14 + rdi], 9
    let not_nine = buf.new_label();
    buf.emit_rel32(&[0x0f, 0x85], not_nine);
    buf.emit_bytes(&[0x41, 0xc6, 0x04, 0x3e, 0x00]); // mov byte [r14 + rdi], 0
    buf.emit_bytes(&[0xff, 0xcf]); // dec edi
    buf.emit_rel32(&[0xe9], round_loop);
    buf.bind_label(not_nine);
    buf.emit_bytes(&[0x41, 0xfe, 0x04, 0x3e]); // inc byte [r14 + rdi]
    buf.emit_rel32(&[0xe9], round_done);
    buf.bind_label(round_overflow);
    buf.emit_bytes(&[0xc7, 0x44, 0x24, 0x08, 0x01, 0x00, 0x00, 0x00]); // overflowed = 1
    buf.emit_bytes(&[0x41, 0xc6, 0x06, 0x01]); // mov byte [r14], 1
    buf.bind_label(round_done);
    buf.bind_label(round_check_done);

    // exponent in r12d = count - 1 + (power < 0 ? power : 0) + overflowed
    buf.emit_bytes(&[0x41, 0xff, 0xcc]); // dec r12d
    buf.emit_bytes(&[0x8b, 0x04, 0x24]); // mov eax, [rsp] (power)
    buf.emit_bytes(&[0x85, 0xc0]);
    buf.emit_rel32(&[0x0f, 0x89], no_neg_pow);
    buf.emit_bytes(&[0x41, 0x01, 0xc4]); // add r12d, eax
    buf.bind_label(no_neg_pow);
    buf.emit_bytes(&[0x44, 0x03, 0x64, 0x24, 0x08]); // add r12d, [rsp+8] (overflowed)

    // Assemble output string at F64_OUT_VADDR (rsi = start, rdi = cursor)
    buf.emit_bytes(&[0x48, 0xbe]);
    buf.emit_i64(F64_OUT_VADDR as i64);
    buf.emit_bytes(&[0x48, 0x89, 0xf7]); // mov rdi, rsi
    buf.emit_bytes(&[0x83, 0x7c, 0x24, 0x04, 0x00]); // cmp dword [rsp+4], 0 (sign)
    buf.emit_rel32(&[0x0f, 0x84], no_sign_out);
    buf.emit_bytes(&[0xc6, 0x07, b'-']);
    buf.emit_bytes(&[0x48, 0xff, 0xc7]); // inc rdi
    buf.bind_label(no_sign_out);
    // first digit + '.'
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x06]); // movzx eax, byte [r14]
    buf.emit_bytes(&[0x04, b'0']);
    buf.emit_bytes(&[0x88, 0x07]); // mov [rdi], al
    buf.emit_bytes(&[0xc6, 0x47, 0x01, b'.']);
    buf.emit_bytes(&[0x48, 0x83, 0xc7, 0x02]);
    // 16 frac digits
    buf.emit_bytes(&[0xb9]);
    buf.emit_u32(1);
    buf.bind_label(frac_loop);
    buf.emit_bytes(&[0x83, 0xf9, 0x11]); // cmp ecx, 17
    buf.emit_rel32(&[0x0f, 0x83], frac_done);
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x04, 0x0e]); // movzx eax, byte [r14 + rcx]
    buf.emit_bytes(&[0x04, b'0']);
    buf.emit_bytes(&[0x88, 0x07]);
    buf.emit_bytes(&[0x48, 0xff, 0xc7]);
    buf.emit_bytes(&[0xff, 0xc1]);
    buf.emit_rel32(&[0xe9], frac_loop);
    buf.bind_label(frac_done);
    // 'e' + sign
    buf.emit_bytes(&[0xc6, 0x07, b'e']);
    buf.emit_bytes(&[0x45, 0x85, 0xe4]); // test r12d, r12d
    buf.emit_rel32(&[0x0f, 0x89], exp_pos);
    buf.emit_bytes(&[0xc6, 0x47, 0x01, b'-']);
    buf.emit_bytes(&[0x41, 0xf7, 0xdc]); // neg r12d
    let exp_sign_done = buf.new_label();
    buf.emit_rel32(&[0xe9], exp_sign_done);
    buf.bind_label(exp_pos);
    buf.emit_bytes(&[0xc6, 0x47, 0x01, b'+']);
    buf.bind_label(exp_sign_done);
    buf.emit_bytes(&[0x48, 0x83, 0xc7, 0x02]);
    // hundreds digit if >= 100
    buf.emit_bytes(&[0x44, 0x89, 0xe0]); // mov eax, r12d
    buf.emit_bytes(&[0x3d]);
    buf.emit_u32(100);
    buf.emit_rel32(&[0x0f, 0x82], exp_lt_100);
    buf.emit_bytes(&[0x31, 0xd2]);
    buf.emit_bytes(&[0xb9]);
    buf.emit_u32(100);
    buf.emit_bytes(&[0xf7, 0xf1]); // eax=hundreds, edx=rest
    buf.emit_bytes(&[0x04, b'0']);
    buf.emit_bytes(&[0x88, 0x07]);
    buf.emit_bytes(&[0x48, 0xff, 0xc7]);
    buf.emit_bytes(&[0x41, 0x89, 0xd4]); // mov r12d, edx
    buf.bind_label(exp_lt_100);
    // tens + ones
    buf.emit_bytes(&[0x44, 0x89, 0xe0]); // mov eax, r12d
    buf.emit_bytes(&[0x31, 0xd2]);
    buf.emit_bytes(&[0xb9]);
    buf.emit_u32(10);
    buf.emit_bytes(&[0xf7, 0xf1]); // eax=tens, edx=ones
    buf.emit_bytes(&[0x04, b'0']);
    buf.emit_bytes(&[0x80, 0xc2, b'0']);
    buf.emit_bytes(&[0x88, 0x07]);
    buf.emit_bytes(&[0x88, 0x57, 0x01]);
    buf.emit_bytes(&[0x48, 0x83, 0xc7, 0x02]);
    // optional '\n'
    buf.emit_bytes(&[0x83, 0x7c, 0x24, 0x14, 0x00]); // cmp dword [rsp+20], 0 (nl)
    buf.emit_rel32(&[0x0f, 0x84], no_nl_out);
    buf.emit_bytes(&[0xc6, 0x07, b'\n']);
    buf.emit_bytes(&[0x48, 0xff, 0xc7]);
    buf.bind_label(no_nl_out);
    // sys_write(r10d, rsi, rdi - rsi)
    buf.emit_bytes(&[0x48, 0x89, 0xfa]); // mov rdx, rdi
    buf.emit_bytes(&[0x48, 0x29, 0xf2]); // sub rdx, rsi
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x44, 0x89, 0xd7]); // mov edi, r10d
    buf.emit_bytes(&[0x0f, 0x05]);

    buf.bind_label(done);
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]); // add rsp, 32
    buf.emit_bytes(&[0x41, 0x5e]); // pop r14
    buf.emit_bytes(&[0x41, 0x5d]); // pop r13
    buf.emit_bytes(&[0x41, 0x5c]); // pop r12
    buf.emit_bytes(&[0x5b]); // pop rbx
}
