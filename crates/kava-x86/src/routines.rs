use kava_vocab::{Id, Trap, DEPTH_LIMIT};

use crate::encode::CodeBuf;
use crate::ir::{Instr, Program};

fn emit_load_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x8b, 0x85]); // mov rax, [rbp - slot]
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_store_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x89, 0x85]); // mov [rbp - slot], rax
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_add_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x03, 0x85]); // add rax, [rbp - slot]
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_sub_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x2b, 0x85]); // sub rax, [rbp - slot]
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_cmp_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x3b, 0x85]); // cmp rax, [rbp - slot]
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_instrs(
    buf: &mut CodeBuf,
    instrs: &[Instr],
    func_labels: &[usize],
    print_label: usize,
    overflow_label: usize,
) {
    for instr in instrs {
        match instr {
            Instr::MovImm64 { imm } => {
                buf.emit_bytes(&[0x48, 0xb8]); // mov rax, imm64
                buf.emit_i64(*imm);
            }
            Instr::LoadGlobal { slot } | Instr::LoadLocal { slot } | Instr::LoadValue { slot } => {
                emit_load_rbp_slot(buf, *slot);
            }
            Instr::StoreGlobal { slot } | Instr::StoreValue { slot } => {
                emit_store_rbp_slot(buf, *slot);
            }
            Instr::AddChecked { lhs_slot, rhs_slot } => {
                emit_load_rbp_slot(buf, *lhs_slot);
                emit_add_rbp_slot(buf, *rhs_slot);
                buf.emit_rel32(&[0x0f, 0x80], overflow_label); // jo overflow
            }
            Instr::SubChecked { lhs_slot, rhs_slot } => {
                emit_load_rbp_slot(buf, *lhs_slot);
                emit_sub_rbp_slot(buf, *rhs_slot);
                buf.emit_rel32(&[0x0f, 0x80], overflow_label); // jo overflow
            }
            Instr::IfElse {
                lhs_slot,
                rhs_slot,
                then_body,
                then_result_slot,
                else_body,
                else_result_slot,
                dst_slot,
            } => {
                let else_label = buf.new_label();
                let after_label = buf.new_label();
                emit_load_rbp_slot(buf, *lhs_slot);
                emit_cmp_rbp_slot(buf, *rhs_slot);
                buf.emit_rel32(&[0x0f, 0x8d], else_label); // jge else_label
                emit_instrs(buf, then_body, func_labels, print_label, overflow_label);
                emit_load_rbp_slot(buf, *then_result_slot);
                emit_store_rbp_slot(buf, *dst_slot);
                buf.emit_rel32(&[0xe9], after_label); // jmp after_label
                buf.bind_label(else_label);
                emit_instrs(buf, else_body, func_labels, print_label, overflow_label);
                emit_load_rbp_slot(buf, *else_result_slot);
                emit_store_rbp_slot(buf, *dst_slot);
                buf.bind_label(after_label);
            }
            Instr::While {
                cond_body,
                lhs_slot,
                rhs_slot,
                body,
            } => {
                let loop_label = buf.new_label();
                let after_label = buf.new_label();
                buf.bind_label(loop_label);
                emit_instrs(buf, cond_body, func_labels, print_label, overflow_label);
                emit_load_rbp_slot(buf, *lhs_slot);
                emit_cmp_rbp_slot(buf, *rhs_slot);
                buf.emit_rel32(&[0x0f, 0x8d], after_label); // jge after_label
                emit_instrs(buf, body, func_labels, print_label, overflow_label);
                buf.emit_rel32(&[0xe9], loop_label); // jmp loop_label
                buf.bind_label(after_label);
            }
            Instr::Call { func, arg_slot } => {
                let disp = -i32::try_from(*arg_slot).expect("slot fits i32");
                buf.emit_bytes(&[0x48, 0x8b, 0xbd]); // mov rdi, [rbp - arg_slot]
                buf.emit_bytes(&disp.to_le_bytes());
                buf.emit_rel32(&[0xe8], func_labels[func.index()]); // call func
            }
            Instr::CallPrintI64 { slot } => {
                emit_load_rbp_slot(buf, *slot);
                buf.emit_rel32(&[0xe8], print_label); // call print_i64
            }
        }
    }
}

fn emit_print_i64_body(buf: &mut CodeBuf) {
    let pos_label = buf.new_label();
    let loop_label = buf.new_label();
    let no_sign_label = buf.new_label();

    buf.emit_bytes(&[0x48, 0x83, 0xec, 0x20]); // sub rsp, 32
    buf.emit_bytes(&[0x49, 0x89, 0xc0]); // mov r8, rax
    buf.emit_bytes(&[0x48, 0x8d, 0x74, 0x24, 0x20]); // lea rsi, [rsp + 32]
    buf.emit_bytes(&[0x48, 0xff, 0xce]); // dec rsi
    buf.emit_bytes(&[0xc6, 0x06, b'\n']); // mov byte [rsi], '\n'
    buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
    buf.emit_rel32(&[0x0f, 0x89], pos_label); // jns pos_label
    buf.emit_bytes(&[0x48, 0xf7, 0xd8]); // neg rax

    buf.bind_label(pos_label);
    buf.emit_bytes(&[0xb9]); // mov ecx, 10
    buf.emit_u32(10);

    buf.bind_label(loop_label);
    buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
    buf.emit_bytes(&[0x48, 0xf7, 0xf1]); // div rcx
    buf.emit_bytes(&[0x80, 0xc2, b'0']); // add dl, '0'
    buf.emit_bytes(&[0x48, 0xff, 0xce]); // dec rsi
    buf.emit_bytes(&[0x88, 0x16]); // mov [rsi], dl
    buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
    buf.emit_rel32(&[0x0f, 0x85], loop_label); // jnz loop_label

    buf.emit_bytes(&[0x4d, 0x85, 0xc0]); // test r8, r8
    buf.emit_rel32(&[0x0f, 0x89], no_sign_label); // jns no_sign_label
    buf.emit_bytes(&[0x48, 0xff, 0xce]); // dec rsi
    buf.emit_bytes(&[0xc6, 0x06, b'-']); // mov byte [rsi], '-'

    buf.bind_label(no_sign_label);
    buf.emit_bytes(&[0x48, 0x8d, 0x54, 0x24, 0x20]); // lea rdx, [rsp + 32]
    buf.emit_bytes(&[0x48, 0x29, 0xf2]); // sub rdx, rsi
    buf.emit_bytes(&[0xb8]); // mov eax, 1 (sys_write)
    buf.emit_u32(1);
    buf.emit_bytes(&[0xbf]); // mov edi, 1 (stdout)
    buf.emit_u32(1);
    buf.emit_bytes(&[0x0f, 0x05]); // syscall
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]); // add rsp, 32
}

fn emit_trap_routine(buf: &mut CodeBuf, trap: Trap) {
    let msg = trap.text().as_bytes();
    let msg_len = u32::try_from(msg.len()).expect("msg len fits u32");
    let msg_label = buf.new_label();

    buf.emit_bytes(&[0xb8]); // mov eax, 1 (sys_write)
    buf.emit_u32(1);
    buf.emit_bytes(&[0xbf]); // mov edi, 2 (stderr)
    buf.emit_u32(2);
    buf.emit_rel32(&[0x48, 0x8d, 0x35], msg_label); // lea rsi, [rip + msg]
    buf.emit_bytes(&[0xba]); // mov edx, msg_len
    buf.emit_u32(msg_len);
    buf.emit_bytes(&[0x0f, 0x05]); // syscall

    buf.emit_bytes(&[0xb8]); // mov eax, 60 (sys_exit)
    buf.emit_u32(60);
    buf.emit_bytes(&[0xbf]); // mov edi, status
    buf.emit_u32(u32::try_from(trap.status()).expect("status fits u32"));
    buf.emit_bytes(&[0x0f, 0x05]); // syscall

    buf.bind_label(msg_label);
    buf.emit_bytes(msg);
}

pub(crate) fn encode(program: &Program) -> Vec<u8> {
    let mut buf = CodeBuf::new();
    let func_labels: Vec<usize> = (0..program.funcs.len()).map(|_| buf.new_label()).collect();
    let print_label = buf.new_label();
    let overflow_label = buf.new_label();
    let depth_label = buf.new_label();

    // _start entry
    buf.emit_bytes(&[0x45, 0x31, 0xff]); // xor r15d, r15d (recursion depth = 0)
    buf.emit_bytes(&[0x48, 0x89, 0xe5]); // mov rbp, rsp
    buf.emit_bytes(&[0x48, 0x81, 0xec]); // sub rsp, main_frame_bytes
    buf.emit_u32(program.main_frame_bytes);
    emit_instrs(&mut buf, &program.main_body, &func_labels, print_label, overflow_label);
    buf.emit_bytes(&[0xb8]); // mov eax, 60 (sys_exit)
    buf.emit_u32(60);
    buf.emit_bytes(&[0x31, 0xff]); // xor edi, edi
    buf.emit_bytes(&[0x0f, 0x05]); // syscall

    // User functions: param in rdi, return in rax, depth counter in r15
    for (i, func) in program.funcs.iter().enumerate() {
        buf.bind_label(func_labels[i]);
        buf.emit_bytes(&[0x49, 0xff, 0xc7]); // inc r15
        buf.emit_bytes(&[0x49, 0x81, 0xff]); // cmp r15, DEPTH_LIMIT
        buf.emit_u32(DEPTH_LIMIT);
        buf.emit_rel32(&[0x0f, 0x8d], depth_label); // jge depth_label
        buf.emit_bytes(&[0x55]); // push rbp
        buf.emit_bytes(&[0x48, 0x89, 0xe5]); // mov rbp, rsp
        buf.emit_bytes(&[0x48, 0x81, 0xec]); // sub rsp, frame_bytes
        buf.emit_u32(func.frame_bytes);
        let disp = -i32::try_from(func.param_slot).expect("slot fits i32");
        buf.emit_bytes(&[0x48, 0x89, 0xbd]); // mov [rbp - param_slot], rdi
        buf.emit_bytes(&disp.to_le_bytes());

        emit_instrs(&mut buf, &func.body, &func_labels, print_label, overflow_label);

        emit_load_rbp_slot(&mut buf, func.ret_slot);
        buf.emit_bytes(&[0x48, 0x89, 0xec]); // mov rsp, rbp
        buf.emit_bytes(&[0x5d]); // pop rbp
        buf.emit_bytes(&[0x49, 0xff, 0xcf]); // dec r15
        buf.emit_bytes(&[0xc3]); // ret
    }

    buf.bind_label(print_label);
    emit_print_i64_body(&mut buf);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(overflow_label);
    emit_trap_routine(&mut buf, Trap::I64Overflow);

    buf.bind_label(depth_label);
    emit_trap_routine(&mut buf, Trap::CallTooDeep);

    buf.finish()
}
