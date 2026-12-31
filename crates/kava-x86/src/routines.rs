use kava_vocab::{Trap, DEPTH_LIMIT};

use crate::arith::emit_store_rax;
use crate::arrays;
use crate::elf::DATA_VADDR;
use crate::emit::{emit_blocks, emit_write_literal, EmitCtx};
use crate::encode::CodeBuf;
use crate::f64;
use crate::ir::Program;
use crate::opt::allocate_func;
use crate::regs::{FrameSlot, RegAlloc};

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

pub(crate) fn encode(program: &Program) -> Vec<u8> {
    let mut buf = CodeBuf::new();
    let func_labels: Vec<usize> = (0..program.funcs.len()).map(|_| buf.new_label()).collect();
    let print_signed = buf.new_label();
    let print_unsigned = buf.new_label();
    let print_f64 = buf.new_label();
    let alloc_label = buf.new_label();
    let push_label = buf.new_label();
    let trap_labels: Vec<usize> = Trap::ALL.iter().map(|_| buf.new_label()).collect();
    let mut ctx = EmitCtx {
        global_count: program.global_count,
        func_labels: &func_labels,
        print_signed,
        print_unsigned,
        print_f64,
        alloc_label,
        push_label,
        trap_labels: &trap_labels,
        data_blobs: Vec::new(),
    };

    buf.emit_bytes(&[0x45, 0x31, 0xff]); // xor r15d, r15d (depth = 0)
    buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, DATA_VADDR
    buf.emit_i64(DATA_VADDR as i64);
    buf.emit_bytes(&[0x48, 0xb8]); // mov rax, heap_start_vaddr
    buf.emit_i64(arrays::heap_start_vaddr(program.global_count, program.array_count) as i64);
    buf.emit_bytes(&[0x48, 0x89, 0x01]); // mov [rcx], rax
    buf.emit_bytes(&[0x48, 0x89, 0xe5]); // mov rbp, rsp
    buf.emit_bytes(&[0x48, 0x81, 0xec]);
    buf.emit_u32(program.main_frame_bytes);
    let empty_alloc = RegAlloc::empty();
    emit_blocks(
        &mut buf,
        &program.main_blocks,
        FrameSlot::from_index(0),
        &empty_alloc,
        &mut ctx,
    );

    for (i, func) in program.funcs.iter().enumerate() {
        let alloc = allocate_func(func);
        buf.bind_label(func_labels[i]);
        buf.emit_bytes(&[0x49, 0xff, 0xc7]);
        buf.emit_bytes(&[0x49, 0x81, 0xff]);
        buf.emit_u32(DEPTH_LIMIT);
        buf.emit_rel32(&[0x0f, 0x8f], trap_labels[Trap::CallTooDeep.index()]);
        buf.emit_bytes(&[0x55]);
        buf.emit_bytes(&[0x48, 0x89, 0xe5]);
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
            func.layout.arr_base_slot(),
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

    buf.bind_label(print_f64);
    f64::emit_print_f64_body(&mut buf, &mut ctx.data_blobs);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(alloc_label);
    arrays::emit_alloc_body(&mut buf, trap_labels[Trap::OutOfMemory.index()]);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(push_label);
    arrays::emit_push_body(&mut buf, alloc_label, trap_labels[Trap::OutOfMemory.index()]);
    buf.emit_bytes(&[0xc3]);

    for trap in Trap::ALL {
        buf.bind_label(trap_labels[trap.index()]);
        emit_write_literal(&mut buf, 2, trap.text().as_bytes(), &mut ctx.data_blobs);
        buf.emit_bytes(&[0xb8]);
        buf.emit_u32(60);
        buf.emit_bytes(&[0xbf]);
        buf.emit_u32(u32::try_from(trap.status()).expect("status fits u32"));
        buf.emit_bytes(&[0x0f, 0x05]);
    }

    for (label, bytes) in ctx.data_blobs {
        buf.bind_label(label);
        buf.emit_bytes(&bytes);
    }

    buf.finish()
}
