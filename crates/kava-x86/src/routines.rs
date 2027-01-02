use kava_lower::{SlotGlobalId, SlotLocalId};
use kava_vocab::{PrimaryMap, Trap, DEPTH_LIMIT, HEAP_BUDGET, SLOT_STACK_BYTES, STRING_HEADER_BYTES};

use crate::arith::emit_store_rax;
use crate::arrays;
use crate::elf::{
    slot_globals_base_vaddr, DATA_VADDR, HEAP_USED_VADDR, SLOT_SP_VADDR, STDOUT_BUF_CAP,
    STDOUT_BUF_VADDR, STDOUT_POS_VADDR,
};
use crate::emit::{emit_blocks, emit_write_literal, DataBlobs, EmitBlocksSpec, EmitCtx};
use crate::emit_slots::{emit_slot_array_push_body, emit_slot_copy_body, SlotFuncMeta};
use crate::encode::{Cc, CodeBuf};
use crate::f64;
use crate::f64_print;
use crate::ir::Program;
use crate::opt::allocate_func;
use crate::regs::{Gpr, RegAlloc};

/// Flushes any bytes staged in `STDOUT_BUF_VADDR[0..STDOUT_POS]` to fd 1.
/// Pure GPR code; preserves `rbx`, `rbp`, `rsp`, `r9`, `r10`, `r12-r15`, and all XMM regs.
fn emit_flush_stdout_and_write_all(buf: &mut CodeBuf, write_all_label: usize) {
    let done = buf.new_label();
    buf.mov_ri64(Gpr::R8, STDOUT_POS_VADDR);
    buf.mov_r_mbase(Gpr::Rdx, Gpr::R8, 0); // rdx = pos
    buf.emit_bytes(&[0x48, 0x85, 0xd2]); // test rdx, rdx
    buf.jcc(Cc::E, done);
    buf.emit_bytes(&[0x31, 0xc0]); // xor eax, eax
    buf.mov_mbase_r(Gpr::R8, 0, Gpr::Rax); // STDOUT_POS = 0
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(1); // mov edi, 1 (stdout)
    buf.mov_ri64(Gpr::Rsi, STDOUT_BUF_VADDR);

    // Shared write_all tail: writes `rdx` bytes from `rsi` to `edi`,
    // retrying EINTR and short writes while stopping on hard errors.
    buf.bind_label(write_all_label);
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1); // mov eax, 1 (sys_write)
    buf.emit_bytes(&[0x0f, 0x05]); // syscall
    buf.emit_bytes(&[0x48, 0x83, 0xf8, 0xfc]); // cmp rax, -4 (EINTR)
    buf.jcc(Cc::E, write_all_label);
    buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
    buf.jcc(Cc::Le, done);
    buf.emit_bytes(&[0x48, 0x01, 0xc6]); // add rsi, rax
    buf.emit_bytes(&[0x48, 0x29, 0xc2]); // sub rdx, rax
    buf.jcc(Cc::Ne, write_all_label);

    buf.bind_label(done);
    buf.emit_bytes(&[0xc3]);
}

/// Writes `rdx` bytes from `rsi` to file descriptor `edi`.
/// Buffers fd 1 into the 8 KiB static staging buffer; flushes stdout before
/// writing to any other fd (e.g. stderr for traps and `expect` failures).
/// Pure GPR code; preserves `rbx`, `rbp`, `rsp`, `r9`, `r10`, `r12-r15`, and all XMM regs.
fn emit_write_bytes_body(buf: &mut CodeBuf, flush_stdout: usize, write_all: usize) {
    let ret_label = buf.new_label();
    let unbuffered = buf.new_label();
    let direct_stdout = buf.new_label();
    let copy_to_buf = buf.new_label();

    // if len == 0 { return; }
    buf.emit_bytes(&[0x48, 0x85, 0xd2]); // test rdx, rdx
    buf.jcc(Cc::E, ret_label);

    // if fd != 1 { flush_stdout(); write_all(fd, src, len); return; }
    buf.emit_bytes(&[0x83, 0xff, 0x01]); // cmp edi, 1
    buf.jcc(Cc::Ne, unbuffered);

    // fd == 1: check whether len <= STDOUT_BUF_CAP - pos
    buf.mov_ri64(Gpr::R8, STDOUT_POS_VADDR);
    buf.mov_r_mbase(Gpr::Rcx, Gpr::R8, 0); // rcx = pos
    buf.mov_ri64(Gpr::Rax, STDOUT_BUF_CAP);
    buf.emit_bytes(&[0x48, 0x29, 0xc8]); // sub rax, rcx (remaining)
    buf.cmp_rr(Gpr::Rdx, Gpr::Rax);
    buf.jcc(Cc::Be, copy_to_buf);

    // Flush staged bytes before copying or bypassing.
    buf.push_r(Gpr::Rsi);
    buf.push_r(Gpr::Rdx);
    buf.call(flush_stdout);
    buf.pop_r(Gpr::Rdx);
    buf.pop_r(Gpr::Rsi);

    // If len > STDOUT_BUF_CAP, write directly to fd 1.
    buf.mov_ri64(Gpr::Rax, STDOUT_BUF_CAP);
    buf.cmp_rr(Gpr::Rdx, Gpr::Rax);
    buf.jcc(Cc::A, direct_stdout);

    // pos is now 0; reload r8 and fall into copy_to_buf.
    buf.mov_ri64(Gpr::R8, STDOUT_POS_VADDR);
    buf.emit_bytes(&[0x31, 0xc9]); // xor ecx, ecx (pos = 0)

    buf.bind_label(copy_to_buf);
    buf.mov_ri64(Gpr::Rdi, STDOUT_BUF_VADDR);
    buf.emit_bytes(&[0x48, 0x01, 0xcf]); // add rdi, rcx (dst = buf + pos)
    buf.mov_rr(Gpr::Rax, Gpr::Rcx);
    buf.emit_bytes(&[0x48, 0x01, 0xd0]); // add rax, rdx (new_pos = pos + len)
    buf.mov_mbase_r(Gpr::R8, 0, Gpr::Rax);
    buf.mov_rr(Gpr::Rcx, Gpr::Rdx);
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xf3, 0xa4]); // rep movsb
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(unbuffered);
    buf.push_r(Gpr::Rdi);
    buf.push_r(Gpr::Rsi);
    buf.push_r(Gpr::Rdx);
    buf.call(flush_stdout);
    buf.pop_r(Gpr::Rdx);
    buf.pop_r(Gpr::Rsi);
    buf.pop_r(Gpr::Rdi);
    buf.jmp(write_all);

    buf.bind_label(direct_stdout);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(1); // mov edi, 1
    buf.jmp(write_all);

    buf.bind_label(ret_label);
    buf.emit_bytes(&[0xc3]);
}

fn emit_print_int_body(buf: &mut CodeBuf, signed: bool, write_bytes: usize) {
    let no_nl = buf.new_label();
    let pos_label = buf.new_label();
    let loop_label = buf.new_label();
    let no_sign = buf.new_label();

    buf.emit_bytes(&[0x48, 0x83, 0xec, 0x20]);
    buf.emit_bytes(&[0x41, 0x89, 0xfa]);
    buf.emit_bytes(&[0x49, 0x89, 0xc0]);
    buf.emit_bytes(&[0x48, 0x8d, 0x74, 0x24, 0x20]);

    buf.emit_bytes(&[0x45, 0x85, 0xc9]);
    buf.emit_rel32(&[0x0f, 0x84], no_nl);
    buf.emit_bytes(&[0x48, 0xff, 0xce]);
    buf.emit_bytes(&[0xc6, 0x06, b'\n']);
    buf.bind_label(no_nl);

    if signed {
        buf.emit_bytes(&[0x48, 0x85, 0xc0]);
        buf.emit_rel32(&[0x0f, 0x89], pos_label);
        buf.emit_bytes(&[0x48, 0xf7, 0xd8]);
        buf.bind_label(pos_label);
    }

    buf.emit_bytes(&[0xb9]);
    buf.emit_u32(10);
    buf.bind_label(loop_label);
    buf.emit_bytes(&[0x31, 0xd2]);
    buf.emit_bytes(&[0x48, 0xf7, 0xf1]);
    buf.emit_bytes(&[0x80, 0xc2, b'0']);
    buf.emit_bytes(&[0x48, 0xff, 0xce]);
    buf.emit_bytes(&[0x88, 0x16]);
    buf.emit_bytes(&[0x48, 0x85, 0xc0]);
    buf.emit_rel32(&[0x0f, 0x85], loop_label);

    if signed {
        buf.emit_bytes(&[0x4d, 0x85, 0xc0]);
        buf.emit_rel32(&[0x0f, 0x89], no_sign);
        buf.emit_bytes(&[0x48, 0xff, 0xce]);
        buf.emit_bytes(&[0xc6, 0x06, b'-']);
        buf.bind_label(no_sign);
    }

    buf.emit_bytes(&[0x48, 0x8d, 0x54, 0x24, 0x20]);
    buf.emit_bytes(&[0x48, 0x29, 0xf2]);
    buf.emit_bytes(&[0x44, 0x89, 0xd7]); // mov edi, r10d
    buf.call(write_bytes);
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]);
}

/// Prints a length-prefixed UTF-8 string `[len: u64][bytes...]` pointed to by
/// `rax`, to `edi` (`fd`), followed by `\n` if `r9d != 0`.
fn emit_print_str_body(buf: &mut CodeBuf, write_bytes: usize, data_blobs: &mut DataBlobs) {
    let skip_write = buf.new_label();
    let done = buf.new_label();
    let nl_label = data_blobs.intern(buf, b"\n");

    buf.emit_bytes(&[0x41, 0x89, 0xfa]); // mov r10d, edi (save fd)
    buf.emit_bytes(&[0x48, 0x8b, 0x10]); // mov rdx, [rax]
    buf.emit_bytes(&[0x48, 0x85, 0xd2]); // test rdx, rdx
    buf.jcc(Cc::E, skip_write);
    buf.emit_bytes(&[0x48, 0x8d, 0x70, 0x08]); // lea rsi, [rax + 8]
    buf.call(write_bytes); // edi already holds fd; preserves r9 and r10

    buf.bind_label(skip_write);
    buf.emit_bytes(&[0x45, 0x85, 0xc9]); // test r9d, r9d
    buf.jcc(Cc::E, done);
    buf.emit_bytes(&[0x44, 0x89, 0xd7]); // mov edi, r10d
    buf.emit_rel32(&[0x48, 0x8d, 0x35], nl_label); // lea rsi, [rip + nl]
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(1);
    buf.call(write_bytes);

    buf.bind_label(done);
}

/// Byte-wise equality of two length-prefixed strings (`rax` and `rcx`).
/// Returns `eax = 1` if equal, `0` otherwise. Uses ONLY `rax`, `rcx`, `rdx`,
/// `rdi`, preserving every `HomeReg` (`r12`..`r14`, `r8`, `rsi`) and `HoistReg`.
fn emit_str_eq_body(buf: &mut CodeBuf) {
    let eq_label = buf.new_label();
    let ne_label = buf.new_label();
    let loop_label = buf.new_label();

    buf.emit_bytes(&[0x48, 0x39, 0xc8]); // cmp rax, rcx
    buf.jcc(Cc::E, eq_label);
    buf.emit_bytes(&[0x48, 0x8b, 0x10]); // mov rdx, [rax]
    buf.emit_bytes(&[0x48, 0x3b, 0x11]); // cmp rdx, [rcx]
    buf.jcc(Cc::Ne, ne_label);
    buf.emit_bytes(&[0x48, 0x85, 0xd2]); // test rdx, rdx
    buf.jcc(Cc::E, eq_label);
    buf.emit_bytes(&[0x48, 0x8d, 0x78, 0x08]); // lea rdi, [rax + 8]
    buf.emit_bytes(&[0x48, 0x83, 0xc1, 0x08]); // add rcx, 8

    buf.bind_label(loop_label);
    buf.emit_bytes(&[0x48, 0xff, 0xca]); // dec rdx
    buf.emit_bytes(&[0x0f, 0xb6, 0x04, 0x17]); // movzx eax, byte ptr [rdi + rdx]
    buf.emit_bytes(&[0x3a, 0x04, 0x11]); // cmp al, byte ptr [rcx + rdx]
    buf.jcc(Cc::Ne, ne_label);
    buf.emit_bytes(&[0x48, 0x85, 0xd2]); // test rdx, rdx
    buf.jcc(Cc::Ne, loop_label);

    buf.bind_label(eq_label);
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(ne_label);
    buf.emit_bytes(&[0x31, 0xc0]); // xor eax, eax
    buf.emit_bytes(&[0xc3]);
}

/// Allocates a heap string `[len: u64][bytes...]` copied from `rsi` (`rdx` bytes),
/// charging `STRING_HEADER_BYTES + rdx` against `HEAP_BUDGET`.
/// Returns `rax = new_str_ptr`. Preserves `r12-r15` and `rbx`.
fn emit_alloc_str_body(buf: &mut CodeBuf, alloc_label: usize, oom_label: usize) {
    buf.push_r(Gpr::R12);
    buf.push_r(Gpr::R13);
    buf.push_r(Gpr::R14);

    buf.mov_rr(Gpr::R12, Gpr::Rsi);
    buf.mov_rr(Gpr::R13, Gpr::Rdx);
    buf.mov_rr(Gpr::R14, Gpr::Rdx);
    buf.emit_bytes(&[0x49, 0x83, 0xc6, STRING_HEADER_BYTES as u8]); // add r14, 8
    buf.jcc(Cc::B, oom_label);

    // Charge r14 against HEAP_USED_VADDR / HEAP_BUDGET
    buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
    buf.mov_r_mbase(Gpr::Rax, Gpr::Rcx, 0);
    buf.emit_bytes(&[0x4c, 0x01, 0xf0]); // add rax, r14
    buf.jcc(Cc::B, oom_label);
    buf.mov_ri64(Gpr::R8, HEAP_BUDGET);
    buf.cmp_rr(Gpr::Rax, Gpr::R8);
    buf.jcc(Cc::A, oom_label);
    buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);

    buf.mov_rr(Gpr::Rdi, Gpr::R14);
    buf.call(alloc_label); // rax = dst, preserves r12..r14, rbx
    buf.mov_mbase_r(Gpr::Rax, 0, Gpr::R13); // [rax] = len

    buf.emit_bytes(&[0x48, 0x8d, 0x78, 0x08]); // lea rdi, [rax + 8]
    buf.mov_rr(Gpr::Rsi, Gpr::R12);
    buf.mov_rr(Gpr::Rcx, Gpr::R13);
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xf3, 0xa4]); // rep movsb (preserves rax)

    buf.pop_r(Gpr::R14);
    buf.pop_r(Gpr::R13);
    buf.pop_r(Gpr::R12);
    buf.emit_bytes(&[0xc3]);
}

/// Concatenates two length-prefixed strings (`rax` and `rcx`).
/// Returns `rax = new_str_ptr` (or the non-empty operand if one is empty).
/// Preserves `r12-r15` and `rbx`.
fn emit_str_concat_body(buf: &mut CodeBuf, alloc_label: usize, oom_label: usize) {
    let a_nonempty = buf.new_label();
    let both_nonempty = buf.new_label();

    buf.emit_bytes(&[0x4c, 0x8b, 0x10]); // mov r10, [rax]
    buf.emit_bytes(&[0x4d, 0x85, 0xd2]); // test r10, r10
    buf.jcc(Cc::Ne, a_nonempty);
    buf.mov_rr(Gpr::Rax, Gpr::Rcx);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(a_nonempty);
    buf.emit_bytes(&[0x4c, 0x8b, 0x19]); // mov r11, [rcx]
    buf.emit_bytes(&[0x4d, 0x85, 0xdb]); // test r11, r11
    buf.jcc(Cc::Ne, both_nonempty);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(both_nonempty);
    buf.push_r(Gpr::R12);
    buf.push_r(Gpr::R13);
    buf.push_r(Gpr::R14);
    buf.push_r(Gpr::Rbx);

    buf.mov_rr(Gpr::R12, Gpr::Rax); // a
    buf.mov_rr(Gpr::R13, Gpr::Rcx); // b
    buf.mov_rr(Gpr::R14, Gpr::R10); // r14 = a_len
    buf.emit_bytes(&[0x4d, 0x01, 0xde]); // add r14, r11 (total = a_len + b_len)
    buf.jcc(Cc::B, oom_label);

    buf.mov_rr(Gpr::Rdi, Gpr::R14);
    buf.emit_bytes(&[0x48, 0x83, 0xc7, STRING_HEADER_BYTES as u8]); // add rdi, 8
    buf.jcc(Cc::B, oom_label);

    buf.mov_ri64(Gpr::Rcx, HEAP_USED_VADDR);
    buf.mov_r_mbase(Gpr::Rax, Gpr::Rcx, 0);
    buf.emit_bytes(&[0x48, 0x01, 0xf8]); // add rax, rdi
    buf.jcc(Cc::B, oom_label);
    buf.mov_ri64(Gpr::R8, HEAP_BUDGET);
    buf.cmp_rr(Gpr::Rax, Gpr::R8);
    buf.jcc(Cc::A, oom_label);
    buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);

    buf.call(alloc_label); // rax = dst, preserves rbx, r12..r14
    buf.mov_rr(Gpr::Rbx, Gpr::Rax);
    buf.mov_mbase_r(Gpr::Rbx, 0, Gpr::R14); // [rbx] = total

    // Copy A bytes into [rbx + 8..]
    buf.emit_bytes(&[0x48, 0x8d, 0x7b, 0x08]); // lea rdi, [rbx + 8]
    buf.emit_bytes(&[0x49, 0x8d, 0x74, 0x24, 0x08]); // lea rsi, [r12 + 8]
    buf.emit_bytes(&[0x49, 0x8b, 0x0c, 0x24]); // mov rcx, [r12]
    buf.emit_bytes(&[0xfc]); // cld
    buf.emit_bytes(&[0xf3, 0xa4]); // rep movsb

    // Copy B bytes into [rdi..]
    buf.emit_bytes(&[0x49, 0x8d, 0x75, 0x08]); // lea rsi, [r13 + 8]
    buf.mov_r_mbase(Gpr::Rcx, Gpr::R13, 0);
    buf.emit_bytes(&[0xf3, 0xa4]); // rep movsb

    buf.mov_rr(Gpr::Rax, Gpr::Rbx);
    buf.pop_r(Gpr::Rbx);
    buf.pop_r(Gpr::R14);
    buf.pop_r(Gpr::R13);
    buf.pop_r(Gpr::R12);
    buf.emit_bytes(&[0xc3]);
}

/// Formats an integer (`rax = value`, `r9d = signed ? 1 : 0`) into a new heap string.
/// Returns `rax = new_str_ptr`. Preserves `r12-r15` and `rbx`.
fn emit_int_to_str_body(buf: &mut CodeBuf, alloc_str: usize) {
    let pos_label = buf.new_label();
    let loop_label = buf.new_label();
    let no_sign = buf.new_label();

    buf.emit_bytes(&[0x48, 0x83, 0xec, 0x20]); // sub rsp, 32
    buf.emit_bytes(&[0x49, 0x89, 0xc0]); // mov r8, rax
    buf.emit_bytes(&[0x48, 0x8d, 0x74, 0x24, 0x20]); // lea rsi, [rsp + 32]

    buf.emit_bytes(&[0x45, 0x85, 0xc9]); // test r9d, r9d
    buf.jcc(Cc::E, pos_label);
    buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
    buf.jcc(Cc::Ns, pos_label);
    buf.emit_bytes(&[0x48, 0xf7, 0xd8]); // neg rax
    buf.bind_label(pos_label);

    buf.emit_bytes(&[0xb9]);
    buf.emit_u32(10);
    buf.bind_label(loop_label);
    buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
    buf.emit_bytes(&[0x48, 0xf7, 0xf1]); // div rcx
    buf.emit_bytes(&[0x80, 0xc2, b'0']); // add dl, '0'
    buf.emit_bytes(&[0x48, 0xff, 0xce]); // dec rsi
    buf.emit_bytes(&[0x88, 0x16]); // mov [rsi], dl
    buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
    buf.jcc(Cc::Ne, loop_label);

    buf.emit_bytes(&[0x45, 0x85, 0xc9]); // test r9d, r9d
    buf.jcc(Cc::E, no_sign);
    buf.emit_bytes(&[0x4d, 0x85, 0xc0]); // test r8, r8
    buf.jcc(Cc::Ns, no_sign);
    buf.emit_bytes(&[0x48, 0xff, 0xce]); // dec rsi
    buf.emit_bytes(&[0xc6, 0x06, b'-']); // mov byte [rsi], '-'
    buf.bind_label(no_sign);

    buf.emit_bytes(&[0x48, 0x8d, 0x54, 0x24, 0x20]); // lea rdx, [rsp + 32]
    buf.emit_bytes(&[0x48, 0x29, 0xf2]); // sub rdx, rsi
    buf.call(alloc_str); // rsi = ptr, rdx = len -> rax = str_ptr
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]); // add rsp, 32
    buf.emit_bytes(&[0xc3]);
}

pub(crate) fn encode(program: &Program) -> Vec<u8> {
    let mut buf = CodeBuf::new();
    let func_labels: Vec<usize> = (0..program.funcs.len()).map(|_| buf.new_label()).collect();
    let flush_stdout = buf.new_label();
    let write_all = buf.new_label();
    let write_bytes = buf.new_label();
    let print_signed = buf.new_label();
    let print_unsigned = buf.new_label();
    let format_f64 = buf.new_label();
    let print_f64 = buf.new_label();
    let print_str = buf.new_label();
    let str_eq = buf.new_label();
    let alloc_str = buf.new_label();
    let str_concat = buf.new_label();
    let int_to_str = buf.new_label();
    let f64_to_str = buf.new_label();
    let alloc_label = buf.new_label();
    let push_label = buf.new_label();
    let slot_copy_label = buf.new_label();
    let slot_array_push_label = buf.new_label();
    let trap_labels: Vec<usize> = Trap::ALL.iter().map(|_| buf.new_label()).collect();
    let mut data_blobs = DataBlobs::default();
    let string_labels: Vec<usize> = program
        .strings
        .iter()
        .map(|s| data_blobs.intern_string(&mut buf, s))
        .collect();

    let mut slot_global_vaddrs: PrimaryMap<SlotGlobalId, u64> = PrimaryMap::new();
    let mut cur_vaddr = slot_globals_base_vaddr(
        program.global_count,
        program.array_count,
        program.slot_array_count,
    );
    for (_, &words) in program.slot_global_words.iter() {
        slot_global_vaddrs.push(cur_vaddr);
        cur_vaddr += u64::from(words) * 8;
    }
    let slot_stack_base = cur_vaddr;
    let slot_stack_top = if program.uses_slot_stack {
        slot_stack_base + SLOT_STACK_BYTES
    } else {
        slot_stack_base
    };
    let heap_start = slot_stack_top;

    let mut ctx = EmitCtx {
        enum_tables: &program.enum_tables,
        string_labels: &string_labels,
        global_count: program.global_count,
        array_count: program.array_count,
        slot_global_vaddrs: &slot_global_vaddrs,
        func_labels: &func_labels,
        flush_stdout,
        write_bytes,
        print_signed,
        print_unsigned,
        print_f64,
        print_str,
        str_eq,
        str_concat,
        int_to_str,
        f64_to_str,
        alloc_label,
        push_label,
        slot_copy_label,
        slot_array_push_label,
        trap_labels: &trap_labels,
        data_blobs,
    };

    buf.emit_bytes(&[0x45, 0x31, 0xff]); // xor r15d, r15d (depth = 0)
    buf.mov_ri64(Gpr::Rcx, DATA_VADDR);
    buf.mov_ri64(Gpr::Rax, heap_start);
    buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);
    if program.uses_slot_stack {
        buf.mov_ri64(Gpr::Rcx, SLOT_SP_VADDR);
        buf.mov_ri64(Gpr::Rax, slot_stack_top);
        buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);
    }
    buf.mov_rr(Gpr::Rbp, Gpr::Rsp);
    buf.emit_bytes(&[0x48, 0x81, 0xec]);
    buf.emit_u32(program.main_layout.frame_bytes());
    let empty_alloc = RegAlloc::empty();
    let empty_slot_locals: PrimaryMap<SlotLocalId, u32> = PrimaryMap::new();
    let main_slot_meta = SlotFuncMeta {
        slot_local_offsets: &empty_slot_locals,
        slot_frame_bytes: 0,
        slot_fp_disp: 0,
        ret_slot_disp: 0,
    };
    emit_blocks(
        &mut buf,
        EmitBlocksSpec {
            blocks: &program.main_blocks,
            layout: program.main_layout,
            n_params: 0,
            slot_meta: main_slot_meta,
            alloc: &empty_alloc,
        },
        &mut ctx,
    );

    for (i, func) in program.funcs.iter().enumerate() {
        let alloc = allocate_func(func);
        buf.bind_label(func_labels[i]);
        buf.emit_bytes(&[0x49, 0xff, 0xc7]);
        buf.emit_bytes(&[0x49, 0x81, 0xff]);
        buf.emit_u32(DEPTH_LIMIT);
        buf.jcc(Cc::G, trap_labels[Trap::CallTooDeep.index()]);
        buf.push_r(Gpr::Rbp);
        buf.mov_rr(Gpr::Rbp, Gpr::Rsp);
        buf.emit_bytes(&[0x48, 0x81, 0xec]);
        buf.emit_u32(func.layout.frame_bytes());
        for &reg in alloc.used_regs() {
            buf.push_r(reg.gpr()); // push r12..r14 (below frame_bytes)
        }
        let slot_fp_disp = func
            .layout
            .slot_fp()
            .map_or(0, |s| -i32::try_from(s.offset_bytes()).expect("slot fits i32"));
        let ret_slot_disp = func
            .layout
            .ret_slot_ptr()
            .map_or(0, |s| -i32::try_from(s.offset_bytes()).expect("slot fits i32"));
        if func.slot_frame_bytes > 0 {
            buf.mov_ri64(Gpr::Rcx, SLOT_SP_VADDR);
            buf.mov_r_mbase(Gpr::Rax, Gpr::Rcx, 0);
            buf.mov_ri64(Gpr::Rdx, slot_stack_base + func.slot_frame_bytes);
            buf.cmp_rr(Gpr::Rax, Gpr::Rdx);
            buf.jcc(Cc::B, trap_labels[Trap::CallTooDeep.index()]);
            buf.mov_ri64(Gpr::Rdx, func.slot_frame_bytes);
            buf.emit_bytes(&[0x48, 0x29, 0xd0]); // sub rax, rdx
            buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);
            buf.mov_mbase_r(Gpr::Rbp, slot_fp_disp, Gpr::Rax);
            // Zero-initialize local slot frame.
            buf.mov_rr(Gpr::Rdi, Gpr::Rax);
            buf.emit_bytes(&[0x31, 0xc0]); // xor eax, eax
            buf.mov_ri64(Gpr::Rcx, func.slot_frame_bytes / 8);
            buf.emit_bytes(&[0xfc]); // cld
            buf.emit_bytes(&[0xf3, 0x48, 0xab]); // rep stosq
        }
        let n_params = func.param_slots.len();
        if func.has_ret_slot {
            let ret_ptr_off =
                i32::try_from(16 + n_params * 8).expect("ret_ptr offset fits i32");
            buf.mov_r_mbase(Gpr::Rax, Gpr::Rbp, ret_ptr_off);
            buf.mov_mbase_r(Gpr::Rbp, ret_slot_disp, Gpr::Rax);
        }
        for (p, &dst_slot) in func.param_slots.iter().enumerate() {
            let src_off = i32::try_from(16 + (n_params - 1 - p) * 8).expect("param off fits i32");
            if let Some(xr) = alloc.xmm_of(dst_slot) {
                f64::emit_load_xmm_param(&mut buf, xr, src_off);
            } else {
                buf.emit_bytes(&[0x48, 0x8b, 0x85]); // mov rax, [rbp + src_off]
                buf.emit_bytes(&src_off.to_le_bytes());
                emit_store_rax(&mut buf, dst_slot, &alloc);
            }
        }
        let slot_meta = SlotFuncMeta {
            slot_local_offsets: &func.slot_local_offsets,
            slot_frame_bytes: func.slot_frame_bytes,
            slot_fp_disp,
            ret_slot_disp,
        };

        emit_blocks(
            &mut buf,
            EmitBlocksSpec {
                blocks: &func.blocks,
                layout: func.layout,
                n_params,
                slot_meta,
                alloc: &alloc,
            },
            &mut ctx,
        );
    }

    buf.bind_label(flush_stdout);
    emit_flush_stdout_and_write_all(&mut buf, write_all);

    buf.bind_label(write_bytes);
    emit_write_bytes_body(&mut buf, flush_stdout, write_all);

    buf.bind_label(print_signed);
    emit_print_int_body(&mut buf, true, write_bytes);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_unsigned);
    emit_print_int_body(&mut buf, false, write_bytes);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(format_f64);
    f64_print::emit_format_f64_body(&mut buf, &mut ctx.data_blobs);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_f64);
    f64_print::emit_print_f64_body(&mut buf, format_f64, write_bytes, &mut ctx.data_blobs);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_str);
    emit_print_str_body(&mut buf, write_bytes, &mut ctx.data_blobs);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(str_eq);
    emit_str_eq_body(&mut buf);

    let oom_label = trap_labels[Trap::OutOfMemory.index()];
    buf.bind_label(alloc_str);
    emit_alloc_str_body(&mut buf, alloc_label, oom_label);

    buf.bind_label(str_concat);
    emit_str_concat_body(&mut buf, alloc_label, oom_label);

    buf.bind_label(int_to_str);
    emit_int_to_str_body(&mut buf, alloc_str);

    buf.bind_label(f64_to_str);
    f64_print::emit_f64_to_str_body(&mut buf, format_f64, alloc_str);

    buf.bind_label(alloc_label);
    arrays::emit_alloc_body(&mut buf, trap_labels[Trap::OutOfMemory.index()]);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(push_label);
    arrays::emit_push_body(&mut buf, trap_labels[Trap::OutOfMemory.index()]);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(slot_copy_label);
    emit_slot_copy_body(&mut buf);

    buf.bind_label(slot_array_push_label);
    emit_slot_array_push_body(&mut buf, trap_labels[Trap::OutOfMemory.index()]);

    for trap in Trap::ALL {
        assert!(!trap.text().is_empty());
        buf.bind_label(trap_labels[trap.index()]);
        emit_write_literal(
            &mut buf,
            2,
            trap.text().as_bytes(),
            write_bytes,
            &mut ctx.data_blobs,
        );
        buf.emit_bytes(&[0xb8]);
        buf.emit_u32(60);
        buf.emit_bytes(&[0xbf]);
        buf.emit_u32(u32::try_from(trap.status()).expect("status fits u32"));
        buf.emit_bytes(&[0x0f, 0x05]);
    }

    for (label, bytes) in ctx.data_blobs.into_entries() {
        buf.bind_label(label);
        buf.emit_bytes(&bytes);
    }

    buf.finish()
}
