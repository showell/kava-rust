use kava_vocab::Trap;

use crate::encode::CodeBuf;
use crate::ir::{Instr, Program, Term};

// mov rax, [rbp - slot]  (slot > 0)
fn emit_load_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x8b, 0x85]);
    buf.emit_bytes(&disp.to_le_bytes());
}

// mov [rbp - slot], rax  (slot > 0)
fn emit_store_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x89, 0x85]);
    buf.emit_bytes(&disp.to_le_bytes());
}

// add rax, [rbp - slot]
fn emit_add_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x03, 0x85]);
    buf.emit_bytes(&disp.to_le_bytes());
}

// Prints signed i64 in rax followed by '\n' to stdout via sys_write.
fn emit_print_i64_body(buf: &mut CodeBuf) {
    let pos_label = buf.new_label();
    let loop_label = buf.new_label();
    let no_sign_label = buf.new_label();

    // sub rsp, 32
    buf.emit_bytes(&[0x48, 0x83, 0xec, 0x20]);
    // mov r8, rax          (save original value for sign)
    buf.emit_bytes(&[0x49, 0x89, 0xc0]);
    // lea rsi, [rsp + 32]  (cursor at end of buffer)
    buf.emit_bytes(&[0x48, 0x8d, 0x74, 0x24, 0x20]);
    // dec rsi; mov byte [rsi], '\n'
    buf.emit_bytes(&[0x48, 0xff, 0xce]);
    buf.emit_bytes(&[0xc6, 0x06, b'\n']);
    // test rax, rax; jns pos_label
    buf.emit_bytes(&[0x48, 0x85, 0xc0]);
    buf.emit_rel32(&[0x0f, 0x89], pos_label);
    // neg rax (wraps i64::MIN to unsigned 0x8000_0000_0000_0000)
    buf.emit_bytes(&[0x48, 0xf7, 0xd8]);

    buf.bind_label(pos_label);
    // mov ecx, 10
    buf.emit_bytes(&[0xb9]);
    buf.emit_u32(10);

    buf.bind_label(loop_label);
    // xor edx, edx; div rcx
    buf.emit_bytes(&[0x31, 0xd2]);
    buf.emit_bytes(&[0x48, 0xf7, 0xf1]);
    // add dl, '0'; dec rsi; mov [rsi], dl
    buf.emit_bytes(&[0x80, 0xc2, b'0']);
    buf.emit_bytes(&[0x48, 0xff, 0xce]);
    buf.emit_bytes(&[0x88, 0x16]);
    // test rax, rax; jnz loop_label
    buf.emit_bytes(&[0x48, 0x85, 0xc0]);
    buf.emit_rel32(&[0x0f, 0x85], loop_label);

    // test r8, r8; jns no_sign_label
    buf.emit_bytes(&[0x4d, 0x85, 0xc0]);
    buf.emit_rel32(&[0x0f, 0x89], no_sign_label);
    // dec rsi; mov byte [rsi], '-'
    buf.emit_bytes(&[0x48, 0xff, 0xce]);
    buf.emit_bytes(&[0xc6, 0x06, b'-']);

    buf.bind_label(no_sign_label);
    // lea rdx, [rsp + 32]; sub rdx, rsi
    buf.emit_bytes(&[0x48, 0x8d, 0x54, 0x24, 0x20]);
    buf.emit_bytes(&[0x48, 0x29, 0xf2]);
    // mov eax, 1 (sys_write); mov edi, 1 (stdout); syscall
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0x0f, 0x05]);
    // add rsp, 32
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]);
}

// Writes Trap::I64Overflow message to stderr and exits with Trap::I64Overflow status.
fn emit_trap_overflow(buf: &mut CodeBuf) {
    let msg = Trap::I64Overflow.text().as_bytes();
    let msg_len = u32::try_from(msg.len()).expect("msg len fits u32");
    let msg_label = buf.new_label();

    // mov eax, 1 (sys_write); mov edi, 2 (stderr)
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(1);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(2);
    // lea rsi, [rip + msg_label]
    buf.emit_rel32(&[0x48, 0x8d, 0x35], msg_label);
    // mov edx, msg_len; syscall
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(msg_len);
    buf.emit_bytes(&[0x0f, 0x05]);

    // mov eax, 60 (sys_exit); mov edi, status; syscall
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(60);
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(u32::try_from(Trap::I64Overflow.status()).expect("status fits u32"));
    buf.emit_bytes(&[0x0f, 0x05]);

    buf.bind_label(msg_label);
    buf.emit_bytes(msg);
}

fn emit_exit_zero(buf: &mut CodeBuf) {
    // mov eax, 60 (sys_exit); xor edi, edi; syscall
    buf.emit_bytes(&[0xb8]);
    buf.emit_u32(60);
    buf.emit_bytes(&[0x31, 0xff]);
    buf.emit_bytes(&[0x0f, 0x05]);
}

pub(crate) fn encode(program: &Program) -> Vec<u8> {
    let mut buf = CodeBuf::new();
    let block_labels: Vec<usize> = (0..program.blocks.len()).map(|_| buf.new_label()).collect();
    let print_label = buf.new_label();

    for (i, block) in program.blocks.iter().enumerate() {
        buf.bind_label(block_labels[i]);
        for instr in &block.body {
            match *instr {
                Instr::Prologue { frame_bytes } => {
                    // mov rbp, rsp; sub rsp, frame_bytes
                    buf.emit_bytes(&[0x48, 0x89, 0xe5]);
                    buf.emit_bytes(&[0x48, 0x81, 0xec]);
                    buf.emit_u32(frame_bytes);
                }
                Instr::MovImm64 { imm } => {
                    buf.emit_bytes(&[0x48, 0xb8]);
                    buf.emit_i64(imm);
                }
                Instr::LoadGlobal { slot } | Instr::LoadValue { slot } => {
                    emit_load_rbp_slot(&mut buf, slot);
                }
                Instr::StoreGlobal { slot } | Instr::StoreValue { slot } => {
                    emit_store_rbp_slot(&mut buf, slot);
                }
                Instr::AddChecked {
                    lhs_slot,
                    rhs_slot,
                    overflow,
                } => {
                    emit_load_rbp_slot(&mut buf, lhs_slot);
                    emit_add_rbp_slot(&mut buf, rhs_slot);
                    use kava_vocab::Id;
                    buf.emit_rel32(&[0x0f, 0x80], block_labels[overflow.index()]); // jo overflow
                }
                Instr::CallPrintI64 { slot } => {
                    emit_load_rbp_slot(&mut buf, slot);
                    buf.emit_rel32(&[0xe8], print_label); // call print_i64
                }
                Instr::TrapOverflow => emit_trap_overflow(&mut buf),
            }
        }
        match block.term {
            Term::ExitSuccess => emit_exit_zero(&mut buf),
            Term::Unreachable => {}
        }
    }

    buf.bind_label(print_label);
    emit_print_i64_body(&mut buf);
    buf.emit_bytes(&[0xc3]); // ret

    buf.finish()
}
