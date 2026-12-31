use crate::elf::{F64_DIGITS_VADDR, F64_KEPT_VADDR, F64_LIMBS_VADDR, F64_OUT_VADDR};
use crate::encode::{Cc, CodeBuf};
use crate::regs::Gpr;

fn emit_write_lit_and_maybe_nl(
    buf: &mut CodeBuf,
    text: &[u8],
    data_blobs: &mut Vec<(usize, Vec<u8>)>,
) {
    // r10d = fd, [rsp+20] = nl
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
    buf.jcc(Cc::E, skip_nl);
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

    // Save callee-saved regs (stack frame: 32 bytes for locals:
    // [rsp] power, [rsp+4] sign, [rsp+8] overflowed, [rsp+12] used, [rsp+16] count, [rsp+20] nl)
    buf.push_r(Gpr::Rbx);
    buf.push_r(Gpr::R12);
    buf.push_r(Gpr::R13);
    buf.push_r(Gpr::R14);
    buf.emit_bytes(&[0x48, 0x83, 0xec, 0x20]); // sub rsp, 32

    // Save fd in r10d, nl in [rsp+20] (syscall clobbers r11 with RFLAGS).
    buf.emit_bytes(&[0x41, 0x89, 0xfa]); // mov r10d, edi
    buf.emit_bytes(&[0x44, 0x89, 0x4c, 0x24, 0x14]); // mov [rsp+20], r9d

    // sign = rax >> 63 -> r12d, [rsp+4]
    buf.mov_rr(Gpr::R12, Gpr::Rax);
    buf.emit_bytes(&[0x49, 0xc1, 0xec, 0x3f]); // shr r12, 63
    buf.emit_bytes(&[0x44, 0x89, 0x64, 0x24, 0x04]); // mov [rsp+4], r12d

    // biased = (rax >> 52) & 0x7ff -> ebx
    buf.mov_rr(Gpr::Rbx, Gpr::Rax);
    buf.emit_bytes(&[0x48, 0xc1, 0xeb, 0x34]); // shr rbx, 52
    buf.emit_bytes(&[0x81, 0xe3]);
    buf.emit_u32(0x7ff); // and ebx, 0x7ff

    // frac = rax & 0x000f_ffff_ffff_ffff -> r13
    buf.mov_ri64(Gpr::Rcx, 0x000f_ffff_ffff_ffff);
    buf.mov_rr(Gpr::R13, Gpr::Rax);
    buf.emit_bytes(&[0x49, 0x21, 0xcd]); // and r13, rcx

    // Check biased == 0x7ff
    buf.emit_bytes(&[0x81, 0xfb]);
    buf.emit_u32(0x7ff);
    buf.jcc(Cc::Ne, not_inf_nan);
    buf.emit_bytes(&[0x4d, 0x85, 0xed]); // test r13, r13
    buf.jcc(Cc::E, is_inf);
    emit_write_lit_and_maybe_nl(buf, b"nan", data_blobs);
    buf.jmp(done);
    buf.bind_label(is_inf);
    buf.emit_bytes(&[0x45, 0x85, 0xe4]); // test r12d, r12d
    buf.jcc(Cc::E, is_pos_inf);
    emit_write_lit_and_maybe_nl(buf, b"-inf", data_blobs);
    buf.jmp(done);
    buf.bind_label(is_pos_inf);
    emit_write_lit_and_maybe_nl(buf, b"inf", data_blobs);
    buf.jmp(done);

    buf.bind_label(not_inf_nan);
    // Check biased == 0 && frac == 0
    buf.emit_bytes(&[0x85, 0xdb]); // test ebx, ebx
    buf.jcc(Cc::Ne, not_zero);
    buf.emit_bytes(&[0x4d, 0x85, 0xed]); // test r13, r13
    buf.jcc(Cc::Ne, not_zero);
    buf.emit_bytes(&[0x45, 0x85, 0xe4]); // test r12d, r12d
    buf.jcc(Cc::E, is_pos_zero);
    emit_write_lit_and_maybe_nl(buf, b"-0.0000000000000000e+00", data_blobs);
    buf.jmp(done);
    buf.bind_label(is_pos_zero);
    emit_write_lit_and_maybe_nl(buf, b"0.0000000000000000e+00", data_blobs);
    buf.jmp(done);

    buf.bind_label(not_zero);
    // mant in r13, power in [rsp] (i32) and r12d
    buf.emit_bytes(&[0x85, 0xdb]);
    buf.jcc(Cc::Ne, normal_mant);
    buf.emit_bytes(&[0x41, 0xbc]); // mov r12d, -1074
    buf.emit_bytes(&(-1074i32).to_le_bytes());
    buf.jmp(mant_done);
    buf.bind_label(normal_mant);
    buf.mov_ri64(Gpr::Rcx, 1u64 << 52);
    buf.emit_bytes(&[0x49, 0x09, 0xcd]); // or r13, rcx
    buf.emit_bytes(&[0x41, 0x89, 0xdc]); // mov r12d, ebx
    buf.emit_bytes(&[0x41, 0x81, 0xec]); // sub r12d, 1075
    buf.emit_u32(1075);
    buf.bind_label(mant_done);
    buf.emit_bytes(&[0x44, 0x89, 0x24, 0x24]); // mov [rsp], r12d (power)

    // Convert r13 (mant) into base-10000 u32 limbs at F64_LIMBS_VADDR; used in r14d
    buf.mov_ri64(Gpr::Rbx, F64_LIMBS_VADDR);
    buf.emit_bytes(&[0x45, 0x31, 0xf6]); // xor r14d, r14d (used = 0)
    buf.mov_rr(Gpr::Rax, Gpr::R13);
    buf.emit_bytes(&[0xb9]);
    buf.emit_u32(10_000); // mov ecx, 10000
    buf.bind_label(limb_loop);
    buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
    buf.jcc(Cc::E, limb_done);
    buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
    buf.emit_bytes(&[0x48, 0xf7, 0xf1]); // div rcx -> rax=q, rdx=r
    buf.emit_bytes(&[0x42, 0x89, 0x14, 0xb3]); // mov [rbx + r14*4], edx
    buf.emit_bytes(&[0x41, 0xff, 0xc6]); // inc r14d
    buf.jmp(limb_loop);
    buf.bind_label(limb_done);

    // factor in r13d (2 or 5), iter count in esi
    buf.emit_bytes(&[0x45, 0x85, 0xe4]); // test r12d, r12d
    buf.jcc(Cc::S, neg_power);
    buf.emit_bytes(&[0x41, 0xbd]); // mov r13d, 2
    buf.emit_u32(2);
    buf.emit_bytes(&[0x44, 0x89, 0xe6]); // mov esi, r12d
    buf.jmp(pow_setup_done);
    buf.bind_label(neg_power);
    buf.emit_bytes(&[0x41, 0xbd]); // mov r13d, 5
    buf.emit_u32(5);
    buf.emit_bytes(&[0x44, 0x89, 0xe6]); // mov esi, r12d
    buf.emit_bytes(&[0xf7, 0xde]); // neg esi
    buf.bind_label(pow_setup_done);

    buf.emit_bytes(&[0x41, 0xbc]); // mov r12d, 10000
    buf.emit_u32(10_000);
    buf.bind_label(pow_loop);
    buf.emit_bytes(&[0x85, 0xf6]); // test esi, esi
    buf.jcc(Cc::E, pow_done);
    // carry in r8d, k in edi
    buf.emit_bytes(&[0x45, 0x31, 0xc0]); // xor r8d, r8d
    buf.emit_bytes(&[0x31, 0xff]); // xor edi, edi
    buf.bind_label(inner_loop);
    buf.emit_bytes(&[0x44, 0x39, 0xf7]); // cmp edi, r14d
    buf.jcc(Cc::Ae, inner_done);
    buf.emit_bytes(&[0x8b, 0x04, 0xbb]); // mov eax, [rbx + rdi*4]
    buf.emit_bytes(&[0x41, 0x0f, 0xaf, 0xc5]); // imul eax, r13d
    buf.emit_bytes(&[0x44, 0x01, 0xc0]); // add eax, r8d
    buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
    buf.emit_bytes(&[0x41, 0xf7, 0xf4]); // div r12d -> eax=carry, edx=rem
    buf.emit_bytes(&[0x89, 0x14, 0xbb]); // mov [rbx + rdi*4], edx
    buf.emit_bytes(&[0x41, 0x89, 0xc0]); // mov r8d, eax
    buf.emit_bytes(&[0xff, 0xc7]); // inc edi
    buf.jmp(inner_loop);
    buf.bind_label(inner_done);
    buf.emit_bytes(&[0x45, 0x85, 0xc0]); // test r8d, r8d
    buf.jcc(Cc::E, no_carry);
    buf.emit_bytes(&[0x46, 0x89, 0x04, 0xb3]); // mov [rbx + r14*4], r8d
    buf.emit_bytes(&[0x41, 0xff, 0xc6]); // inc r14d
    buf.bind_label(no_carry);
    buf.emit_bytes(&[0xff, 0xce]); // dec esi
    buf.jmp(pow_loop);
    buf.bind_label(pow_done);

    // Format limbs to F64_DIGITS_VADDR (r13 = digits base), count in r12d
    buf.mov_ri64(Gpr::R13, F64_DIGITS_VADDR);
    buf.emit_bytes(&[0x45, 0x31, 0xe4]); // xor r12d, r12d (count = 0)
    // Top limb: edi = r14d - 1, esi = [rbx + rdi*4]
    buf.emit_bytes(&[0x44, 0x89, 0xf7]); // mov edi, r14d
    buf.emit_bytes(&[0xff, 0xcf]); // dec edi
    buf.emit_bytes(&[0x8b, 0x34, 0xbb]); // mov esi, [rbx + rdi*4]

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
    buf.jcc(Cc::B, top_100);
    emit_limb_digit(buf, 1000);
    buf.bind_label(top_100);
    buf.emit_bytes(&[0x81, 0xfe]);
    buf.emit_u32(100);
    buf.jcc(Cc::B, top_10);
    emit_limb_digit(buf, 100);
    buf.bind_label(top_10);
    buf.emit_bytes(&[0x81, 0xfe]);
    buf.emit_u32(10);
    buf.jcc(Cc::B, top_1);
    emit_limb_digit(buf, 10);
    buf.bind_label(top_1);
    emit_limb_digit(buf, 1);

    // Remaining limbs: edi = r14d - 2 down to 0
    buf.emit_bytes(&[0x44, 0x89, 0xf7]); // mov edi, r14d
    buf.emit_bytes(&[0x83, 0xef, 0x02]); // sub edi, 2
    buf.bind_label(rem_loop);
    buf.emit_bytes(&[0x85, 0xff]); // test edi, edi
    buf.jcc(Cc::S, rem_done);
    buf.emit_bytes(&[0x8b, 0x34, 0xbb]); // mov esi, [rbx + rdi*4]
    for div in [1000u32, 100, 10, 1] {
        emit_limb_digit(buf, div);
    }
    buf.emit_bytes(&[0xff, 0xcf]); // dec edi
    buf.jmp(rem_loop);
    buf.bind_label(rem_done);

    // sticky in r8d = any digits[18..r12d] != 0
    buf.emit_bytes(&[0x45, 0x31, 0xc0]); // xor r8d, r8d
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(18);
    buf.bind_label(sticky_loop);
    buf.emit_bytes(&[0x44, 0x39, 0xe7]); // cmp edi, r12d
    buf.jcc(Cc::Ae, sticky_done);
    buf.emit_bytes(&[0x41, 0x80, 0x7c, 0x3d, 0x00, 0x00]); // cmp byte [r13 + rdi], 0
    let not_nz = buf.new_label();
    buf.jcc(Cc::E, not_nz);
    buf.emit_bytes(&[0x41, 0xb8]);
    buf.emit_u32(1);
    buf.bind_label(not_nz);
    buf.emit_bytes(&[0xff, 0xc7]); // inc edi
    buf.jmp(sticky_loop);
    buf.bind_label(sticky_done);

    // Copy 17 digits (0-padded) into F64_KEPT_VADDR (r14)
    buf.mov_ri64(Gpr::R14, F64_KEPT_VADDR);
    buf.emit_bytes(&[0x31, 0xff]); // xor edi, edi
    buf.bind_label(copy_loop);
    buf.emit_bytes(&[0x83, 0xff, 0x11]); // cmp edi, 17
    buf.jcc(Cc::Ae, copy_done);
    buf.emit_bytes(&[0x44, 0x39, 0xe7]); // cmp edi, r12d
    buf.jcc(Cc::Ae, copy_zero);
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x44, 0x3d, 0x00]); // movzx eax, byte [r13 + rdi]
    buf.jmp(copy_store);
    buf.bind_label(copy_zero);
    buf.emit_bytes(&[0x31, 0xc0]);
    buf.bind_label(copy_store);
    buf.emit_bytes(&[0x41, 0x88, 0x04, 0x3e]); // mov [r14 + rdi], al
    buf.emit_bytes(&[0xff, 0xc7]); // inc edi
    buf.jmp(copy_loop);
    buf.bind_label(copy_done);

    // Round up check: [rsp+8] = overflowed (0)
    buf.emit_bytes(&[0xc7, 0x44, 0x24, 0x08, 0x00, 0x00, 0x00, 0x00]);
    buf.emit_bytes(&[0x41, 0x83, 0xfc, 0x11]); // cmp r12d, 17
    buf.jcc(Cc::Be, round_check_done);
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x45, 0x11]); // movzx eax, byte [r13 + 17] (d17)
    buf.emit_bytes(&[0x83, 0xf8, 0x05]); // cmp eax, 5
    buf.jcc(Cc::A, round_up);
    buf.jcc(Cc::B, round_check_done);
    // d17 == 5: round up if sticky != 0 or (kept[16] & 1) != 0
    buf.emit_bytes(&[0x45, 0x85, 0xc0]); // test r8d, r8d
    buf.jcc(Cc::Ne, round_up);
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x46, 0x10]); // movzx eax, byte [r14 + 16]
    buf.emit_bytes(&[0xa8, 0x01]); // test al, 1
    buf.jcc(Cc::E, round_check_done);

    buf.bind_label(round_up);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(16);
    buf.bind_label(round_loop);
    buf.emit_bytes(&[0x85, 0xff]); // test edi, edi
    buf.jcc(Cc::S, round_overflow);
    buf.emit_bytes(&[0x41, 0x80, 0x3c, 0x3e, 0x09]); // cmp byte [r14 + rdi], 9
    let not_nine = buf.new_label();
    buf.jcc(Cc::Ne, not_nine);
    buf.emit_bytes(&[0x41, 0xc6, 0x04, 0x3e, 0x00]); // mov byte [r14 + rdi], 0
    buf.emit_bytes(&[0xff, 0xcf]); // dec edi
    buf.jmp(round_loop);
    buf.bind_label(not_nine);
    buf.emit_bytes(&[0x41, 0xfe, 0x04, 0x3e]); // inc byte [r14 + rdi]
    buf.jmp(round_done);
    buf.bind_label(round_overflow);
    buf.emit_bytes(&[0xc7, 0x44, 0x24, 0x08, 0x01, 0x00, 0x00, 0x00]); // overflowed = 1
    buf.emit_bytes(&[0x41, 0xc6, 0x06, 0x01]); // mov byte [r14], 1
    buf.bind_label(round_done);
    buf.bind_label(round_check_done);

    // exponent in r12d = count - 1 + (power < 0 ? power : 0) + overflowed
    buf.emit_bytes(&[0x41, 0xff, 0xcc]); // dec r12d
    buf.emit_bytes(&[0x8b, 0x04, 0x24]); // mov eax, [rsp] (power)
    buf.emit_bytes(&[0x85, 0xc0]);
    buf.jcc(Cc::Ns, no_neg_pow);
    buf.emit_bytes(&[0x41, 0x01, 0xc4]); // add r12d, eax
    buf.bind_label(no_neg_pow);
    buf.emit_bytes(&[0x44, 0x03, 0x64, 0x24, 0x08]); // add r12d, [rsp+8] (overflowed)

    // Assemble output string at F64_OUT_VADDR (rsi = start, rdi = cursor)
    buf.mov_ri64(Gpr::Rsi, F64_OUT_VADDR);
    buf.mov_rr(Gpr::Rdi, Gpr::Rsi);
    buf.emit_bytes(&[0x83, 0x7c, 0x24, 0x04, 0x00]); // cmp dword [rsp+4], 0 (sign)
    buf.jcc(Cc::E, no_sign_out);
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
    buf.jcc(Cc::Ae, frac_done);
    buf.emit_bytes(&[0x41, 0x0f, 0xb6, 0x04, 0x0e]); // movzx eax, byte [r14 + rcx]
    buf.emit_bytes(&[0x04, b'0']);
    buf.emit_bytes(&[0x88, 0x07]);
    buf.emit_bytes(&[0x48, 0xff, 0xc7]);
    buf.emit_bytes(&[0xff, 0xc1]);
    buf.jmp(frac_loop);
    buf.bind_label(frac_done);
    // 'e' + sign
    buf.emit_bytes(&[0xc6, 0x07, b'e']);
    buf.emit_bytes(&[0x45, 0x85, 0xe4]); // test r12d, r12d
    buf.jcc(Cc::Ns, exp_pos);
    buf.emit_bytes(&[0xc6, 0x47, 0x01, b'-']);
    buf.emit_bytes(&[0x41, 0xf7, 0xdc]); // neg r12d
    let exp_sign_done = buf.new_label();
    buf.jmp(exp_sign_done);
    buf.bind_label(exp_pos);
    buf.emit_bytes(&[0xc6, 0x47, 0x01, b'+']);
    buf.bind_label(exp_sign_done);
    buf.emit_bytes(&[0x48, 0x83, 0xc7, 0x02]);
    // hundreds digit if >= 100
    buf.emit_bytes(&[0x44, 0x89, 0xe0]); // mov eax, r12d
    buf.emit_bytes(&[0x3d]);
    buf.emit_u32(100);
    buf.jcc(Cc::B, exp_lt_100);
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
    buf.jcc(Cc::E, no_nl_out);
    buf.emit_bytes(&[0xc6, 0x07, b'\n']);
    buf.emit_bytes(&[0x48, 0xff, 0xc7]);
    buf.bind_label(no_nl_out);
    // sys_write(r10d, rsi, rdi - rsi)
    buf.mov_rr(Gpr::Rdx, Gpr::Rdi);
    buf.emit_bytes(&[0x48, 0x29, 0xf2]); // sub rdx, rsi
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x44, 0x89, 0xd7]); // mov edi, r10d
    buf.emit_bytes(&[0x0f, 0x05]);

    buf.bind_label(done);
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]); // add rsp, 32
    buf.pop_r(Gpr::R14);
    buf.pop_r(Gpr::R13);
    buf.pop_r(Gpr::R12);
    buf.pop_r(Gpr::Rbx);
}
