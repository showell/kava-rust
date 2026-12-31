use kava_vocab::{Trap, DEPTH_LIMIT, HEAP_BUDGET, POLYGON_PREFIX, STRING_HEADER_BYTES};

use crate::arith::emit_store_rax;
use crate::arrays;
use crate::elf::{heap_start_vaddr, DATA_VADDR, HEAP_USED_VADDR};
use crate::emit::{emit_blocks, emit_write_literal, DataBlobs, EmitCtx};
use crate::encode::{Cc, CodeBuf};
use crate::f64;
use crate::f64_print;
use crate::ir::Program;
use crate::opt::allocate_func;
use crate::regs::{Gpr, RegAlloc};

fn emit_print_int_body(buf: &mut CodeBuf, signed: bool) {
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
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x44, 0x89, 0xd7]);
    buf.emit_bytes(&[0x0f, 0x05]);
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]);
}

/// Prints a length-prefixed UTF-8 string `[len: u64][bytes...]` pointed to by
/// `rax`, to `edi` (`fd`), followed by `\n` if `r9d != 0`.
fn emit_print_str_body(buf: &mut CodeBuf, data_blobs: &mut DataBlobs) {
    let skip_write = buf.new_label();
    let done = buf.new_label();
    let nl_label = data_blobs.intern(buf, b"\n");

    buf.emit_bytes(&[0x48, 0x8b, 0x10]); // mov rdx, [rax]
    buf.emit_bytes(&[0x48, 0x85, 0xd2]); // test rdx, rdx
    buf.jcc(Cc::E, skip_write);
    buf.emit_bytes(&[0x48, 0x8d, 0x70, 0x08]); // lea rsi, [rax + 8]
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1); // sys_write (rdi already holds fd)
    buf.emit_bytes(&[0x0f, 0x05]);

    buf.bind_label(skip_write);
    buf.emit_bytes(&[0x45, 0x85, 0xc9]); // test r9d, r9d
    buf.jcc(Cc::E, done);
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_rel32(&[0x48, 0x8d, 0x35], nl_label); // lea rsi, [rip + nl]
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x0f, 0x05]);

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

/// Emits `polygon <x0> <y0> <x1> <y1> ...\n` from two `f64[]` headers
/// (`rdi = xs_header_ptr`, `rsi = ys_header_ptr`). Traps `IndexOutOfBounds`
/// when `xs.length != ys.length`; silent no-op when `len < 3`.
/// Preserves `r12-r15` and `rbx`.
fn emit_draw_polygon_body(
    buf: &mut CodeBuf,
    print_f64: usize,
    oob_label: usize,
    data_blobs: &mut DataBlobs,
) {
    let loop_label = buf.new_label();
    let done = buf.new_label();

    buf.mov_r_mbase(Gpr::Rax, Gpr::Rdi, 8); // xs.len
    buf.mov_r_mbase(Gpr::Rcx, Gpr::Rsi, 8); // ys.len
    buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
    buf.jcc(Cc::Ne, oob_label);
    buf.emit_bytes(&[0x48, 0x83, 0xf8, 0x03]); // cmp rax, 3
    buf.jcc(Cc::B, done);

    buf.push_r(Gpr::Rbx);
    buf.push_r(Gpr::R13);
    buf.push_r(Gpr::R14);
    buf.mov_r_mbase(Gpr::Rbx, Gpr::Rdi, 0); // rbx = xs.ptr
    buf.mov_rr(Gpr::R13, Gpr::Rax); // r13 = remaining count (>= 3)
    buf.mov_r_mbase(Gpr::R14, Gpr::Rsi, 0); // r14 = ys.ptr

    emit_write_literal(buf, 1, POLYGON_PREFIX.as_bytes(), data_blobs);

    buf.bind_label(loop_label);
    emit_write_literal(buf, 1, b" ", data_blobs);
    buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 0);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x41, 0xb9]);
    buf.emit_u32(0);
    buf.call(print_f64);

    emit_write_literal(buf, 1, b" ", data_blobs);
    buf.mov_r_mbase(Gpr::Rax, Gpr::R14, 0);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x41, 0xb9]);
    buf.emit_u32(0);
    buf.call(print_f64);

    buf.emit_bytes(&[0x48, 0x83, 0xc3, 0x08]); // add rbx, 8
    buf.emit_bytes(&[0x49, 0x83, 0xc6, 0x08]); // add r14, 8
    buf.emit_bytes(&[0x49, 0xff, 0xcd]); // dec r13
    buf.jcc(Cc::Ne, loop_label);

    emit_write_literal(buf, 1, b"\n", data_blobs);
    buf.pop_r(Gpr::R14);
    buf.pop_r(Gpr::R13);
    buf.pop_r(Gpr::Rbx);

    buf.bind_label(done);
    buf.emit_bytes(&[0xc3]);
}

pub(crate) fn encode(program: &Program) -> Vec<u8> {
    let mut buf = CodeBuf::new();
    let func_labels: Vec<usize> = (0..program.funcs.len()).map(|_| buf.new_label()).collect();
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
    let draw_polygon = buf.new_label();
    let trap_labels: Vec<usize> = Trap::ALL.iter().map(|_| buf.new_label()).collect();
    let mut data_blobs = DataBlobs::default();
    let string_labels: Vec<usize> = program
        .strings
        .iter()
        .map(|s| data_blobs.intern_string(&mut buf, s))
        .collect();
    let mut ctx = EmitCtx {
        enum_tables: &program.enum_tables,
        string_labels: &string_labels,
        global_count: program.global_count,
        func_labels: &func_labels,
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
        draw_polygon,
        trap_labels: &trap_labels,
        data_blobs,
    };

    buf.emit_bytes(&[0x45, 0x31, 0xff]); // xor r15d, r15d (depth = 0)
    buf.mov_ri64(Gpr::Rcx, DATA_VADDR);
    buf.mov_ri64(Gpr::Rax, heap_start_vaddr(program.global_count, program.array_count));
    buf.mov_mbase_r(Gpr::Rcx, 0, Gpr::Rax);
    buf.mov_rr(Gpr::Rbp, Gpr::Rsp);
    buf.emit_bytes(&[0x48, 0x81, 0xec]);
    buf.emit_u32(program.main_layout.frame_bytes());
    let empty_alloc = RegAlloc::empty();
    emit_blocks(
        &mut buf,
        &program.main_blocks,
        program.main_layout,
        0,
        &empty_alloc,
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
        let n_params = func.param_slots.len();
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

        emit_blocks(
            &mut buf,
            &func.blocks,
            func.layout,
            n_params,
            &alloc,
            &mut ctx,
        );
    }

    buf.bind_label(print_signed);
    emit_print_int_body(&mut buf, true);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_unsigned);
    emit_print_int_body(&mut buf, false);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(format_f64);
    f64_print::emit_format_f64_body(&mut buf, &mut ctx.data_blobs);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_f64);
    f64_print::emit_print_f64_body(&mut buf, format_f64, &mut ctx.data_blobs);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_str);
    emit_print_str_body(&mut buf, &mut ctx.data_blobs);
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
    arrays::emit_push_body(&mut buf, alloc_label, trap_labels[Trap::OutOfMemory.index()]);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(draw_polygon);
    emit_draw_polygon_body(
        &mut buf,
        print_f64,
        trap_labels[Trap::IndexOutOfBounds.index()],
        &mut ctx.data_blobs,
    );

    for trap in Trap::ALL {
        buf.bind_label(trap_labels[trap.index()]);
        emit_write_literal(&mut buf, 2, trap.text().as_bytes(), &mut ctx.data_blobs);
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
