use kava_vocab::{expect_prefix, BinOp, Id, IntegerType, Relation, Trap, DEPTH_LIMIT};

use crate::encode::CodeBuf;
use crate::ir::{Instr, Program};

fn emit_load_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x8b, 0x85]); // mov rax, [rbp - slot]
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_load_rcx_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x8b, 0x8d]); // mov rcx, [rbp - slot]
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_store_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x89, 0x85]); // mov [rbp - slot], rax
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_cmp_rbp_slot(buf: &mut CodeBuf, slot: u32) {
    let disp = -i32::try_from(slot).expect("slot fits i32");
    buf.emit_bytes(&[0x48, 0x3b, 0x85]); // cmp rax, [rbp - slot]
    buf.emit_bytes(&disp.to_le_bytes());
}

fn emit_write_literal(buf: &mut CodeBuf, fd: u32, text: &[u8], data_blobs: &mut Vec<(usize, Vec<u8>)>) {
    let label = buf.new_label();
    let len = u32::try_from(text.len()).expect("literal fits u32");
    buf.emit_bytes(&[0xb8]); // mov eax, 1 (sys_write)
    buf.emit_u32(1);
    buf.emit_bytes(&[0xbf]); // mov edi, fd
    buf.emit_u32(fd);
    buf.emit_rel32(&[0x48, 0x8d, 0x35], label); // lea rsi, [rip + label]
    buf.emit_bytes(&[0xba]); // mov edx, len
    buf.emit_u32(len);
    buf.emit_bytes(&[0x0f, 0x05]); // syscall
    data_blobs.push((label, text.to_vec()));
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
            buf.emit_i64(i64::from(i32::MIN));
            buf.emit_bytes(&[0x48, 0x39, 0xc8]); // cmp rax, rcx
            buf.emit_rel32(&[0x0f, 0x8c], overflow_label); // jl overflow
            buf.emit_bytes(&[0x48, 0xb9]); // mov rcx, i32::MAX
            buf.emit_i64(i64::from(i32::MAX));
            buf.emit_bytes(&[0x48, 0x39, 0xc8]); // cmp rax, rcx
            buf.emit_rel32(&[0x0f, 0x8f], overflow_label); // jg overflow
        }
        IntegerType::U64 | IntegerType::I64 => {}
    }
}

fn emit_binary(
    buf: &mut CodeBuf,
    op: BinOp,
    ty: IntegerType,
    lhs_slot: u32,
    rhs_slot: u32,
    trap_labels: &[usize],
) {
    let overflow = trap_labels[Trap::Overflow(ty).index()];
    let div0 = trap_labels[Trap::DivisionByZero.index()];
    emit_load_rbp_slot(buf, lhs_slot);
    emit_load_rcx_rbp_slot(buf, rhs_slot);

    match (op, ty.is_signed()) {
        (BinOp::Add, true) => {
            buf.emit_bytes(&[0x48, 0x01, 0xc8]); // add rax, rcx
            if ty == IntegerType::I64 {
                buf.emit_rel32(&[0x0f, 0x80], overflow); // jo overflow
            } else {
                emit_narrow_bounds_check(buf, ty, overflow);
            }
        }
        (BinOp::Sub, true) => {
            buf.emit_bytes(&[0x48, 0x29, 0xc8]); // sub rax, rcx
            if ty == IntegerType::I64 {
                buf.emit_rel32(&[0x0f, 0x80], overflow); // jo overflow
            } else {
                emit_narrow_bounds_check(buf, ty, overflow);
            }
        }
        (BinOp::Mul, true) => {
            buf.emit_bytes(&[0x48, 0x0f, 0xaf, 0xc1]); // imul rax, rcx
            if ty == IntegerType::I64 {
                buf.emit_rel32(&[0x0f, 0x80], overflow); // jo overflow
            } else {
                emit_narrow_bounds_check(buf, ty, overflow);
            }
        }
        (BinOp::Add, false) => {
            buf.emit_bytes(&[0x48, 0x01, 0xc8]); // add rax, rcx
            if ty == IntegerType::U64 {
                buf.emit_rel32(&[0x0f, 0x82], overflow); // jb/jc overflow
            } else {
                emit_narrow_bounds_check(buf, ty, overflow);
            }
        }
        (BinOp::Sub, false) => {
            buf.emit_bytes(&[0x48, 0x29, 0xc8]); // sub rax, rcx
            buf.emit_rel32(&[0x0f, 0x82], overflow); // jb/jc overflow
        }
        (BinOp::Mul, false) => {
            buf.emit_bytes(&[0x48, 0xf7, 0xe1]); // mul rcx (unsigned, sets OF/CF if high half != 0)
            if ty == IntegerType::U64 {
                buf.emit_rel32(&[0x0f, 0x80], overflow); // jo overflow
            } else {
                buf.emit_rel32(&[0x0f, 0x80], overflow);
                emit_narrow_bounds_check(buf, ty, overflow);
            }
        }
        (BinOp::Div, true) => {
            let ok_label = buf.new_label();
            let min_v = if ty == IntegerType::I32 { i64::from(i32::MIN) } else { i64::MIN };
            buf.emit_bytes(&[0x48, 0x85, 0xc9]); // test rcx, rcx
            buf.emit_rel32(&[0x0f, 0x84], div0); // jz div0
            buf.emit_bytes(&[0x48, 0x83, 0xf9, 0xff]); // cmp rcx, -1
            buf.emit_rel32(&[0x0f, 0x85], ok_label); // jne ok
            buf.emit_bytes(&[0x49, 0xb8]); // mov r8, min_v
            buf.emit_i64(min_v);
            buf.emit_bytes(&[0x4c, 0x39, 0xc0]); // cmp rax, r8
            buf.emit_rel32(&[0x0f, 0x84], overflow); // je overflow
            buf.bind_label(ok_label);
            buf.emit_bytes(&[0x48, 0x99]); // cqo
            buf.emit_bytes(&[0x48, 0xf7, 0xf9]); // idiv rcx
        }
        (BinOp::Rem, true) => {
            let not_neg1 = buf.new_label();
            let done_label = buf.new_label();
            buf.emit_bytes(&[0x48, 0x85, 0xc9]); // test rcx, rcx
            buf.emit_rel32(&[0x0f, 0x84], div0); // jz div0
            buf.emit_bytes(&[0x48, 0x83, 0xf9, 0xff]); // cmp rcx, -1
            buf.emit_rel32(&[0x0f, 0x85], not_neg1); // jne not_neg1
            buf.emit_bytes(&[0x31, 0xc0]); // xor eax, eax
            buf.emit_rel32(&[0xe9], done_label);
            buf.bind_label(not_neg1);
            buf.emit_bytes(&[0x48, 0x99]); // cqo
            buf.emit_bytes(&[0x48, 0xf7, 0xf9]); // idiv rcx
            buf.emit_bytes(&[0x48, 0x89, 0xd0]); // mov rax, rdx
            buf.bind_label(done_label);
        }
        (BinOp::Div, false) => {
            buf.emit_bytes(&[0x48, 0x85, 0xc9]); // test rcx, rcx
            buf.emit_rel32(&[0x0f, 0x84], div0); // jz div0
            buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
            buf.emit_bytes(&[0x48, 0xf7, 0xf1]); // div rcx
        }
        (BinOp::Rem, false) => {
            buf.emit_bytes(&[0x48, 0x85, 0xc9]); // test rcx, rcx
            buf.emit_rel32(&[0x0f, 0x84], div0); // jz div0
            buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
            buf.emit_bytes(&[0x48, 0xf7, 0xf1]); // div rcx
            buf.emit_bytes(&[0x48, 0x89, 0xd0]); // mov rax, rdx
        }
    }
}

fn emit_branch_if_false(
    buf: &mut CodeBuf,
    rel: Relation,
    ty: IntegerType,
    lhs_slot: u32,
    rhs_slot: u32,
    target: usize,
) {
    emit_load_rbp_slot(buf, lhs_slot);
    emit_cmp_rbp_slot(buf, rhs_slot);
    let opcode = match (rel, ty.is_signed()) {
        (Relation::Equal, _) => 0x85,                // jne
        (Relation::NotEqual, _) => 0x84,             // je
        (Relation::Less, true) => 0x8d,              // jge
        (Relation::LessEqual, true) => 0x8f,         // jg
        (Relation::Greater, true) => 0x8e,           // jle
        (Relation::GreaterEqual, true) => 0x8c,      // jl
        (Relation::Less, false) => 0x83,             // jae
        (Relation::LessEqual, false) => 0x87,        // ja
        (Relation::Greater, false) => 0x86,          // jbe
        (Relation::GreaterEqual, false) => 0x82,     // jb
    };
    buf.emit_rel32(&[0x0f, opcode], target);
}

fn emit_instrs(
    buf: &mut CodeBuf,
    instrs: &[Instr],
    func_labels: &[usize],
    print_signed: usize,
    print_unsigned: usize,
    trap_labels: &[usize],
    data_blobs: &mut Vec<(usize, Vec<u8>)>,
) {
    for instr in instrs {
        match instr {
            Instr::MovImm64 { bits } => {
                buf.emit_bytes(&[0x48, 0xb8]); // mov rax, imm64
                buf.emit_i64(*bits as i64);
            }
            Instr::LoadGlobal { slot } | Instr::LoadLocal { slot } | Instr::LoadValue { slot } => {
                emit_load_rbp_slot(buf, *slot);
            }
            Instr::StoreGlobal { slot } | Instr::StoreValue { slot } => {
                emit_store_rbp_slot(buf, *slot);
            }
            Instr::Binary {
                op,
                ty,
                lhs_slot,
                rhs_slot,
            } => {
                emit_binary(buf, *op, *ty, *lhs_slot, *rhs_slot, trap_labels);
            }
            Instr::IfElse {
                rel,
                ty,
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
                emit_branch_if_false(buf, *rel, *ty, *lhs_slot, *rhs_slot, else_label);
                emit_instrs(buf, then_body, func_labels, print_signed, print_unsigned, trap_labels, data_blobs);
                emit_load_rbp_slot(buf, *then_result_slot);
                emit_store_rbp_slot(buf, *dst_slot);
                buf.emit_rel32(&[0xe9], after_label);
                buf.bind_label(else_label);
                emit_instrs(buf, else_body, func_labels, print_signed, print_unsigned, trap_labels, data_blobs);
                emit_load_rbp_slot(buf, *else_result_slot);
                emit_store_rbp_slot(buf, *dst_slot);
                buf.bind_label(after_label);
            }
            Instr::IfStmt {
                rel,
                ty,
                lhs_slot,
                rhs_slot,
                then_body,
                else_body,
            } => {
                let else_label = buf.new_label();
                let after_label = buf.new_label();
                emit_branch_if_false(buf, *rel, *ty, *lhs_slot, *rhs_slot, else_label);
                emit_instrs(buf, then_body, func_labels, print_signed, print_unsigned, trap_labels, data_blobs);
                if else_body.is_empty() {
                    buf.bind_label(else_label);
                } else {
                    buf.emit_rel32(&[0xe9], after_label);
                    buf.bind_label(else_label);
                    emit_instrs(buf, else_body, func_labels, print_signed, print_unsigned, trap_labels, data_blobs);
                    buf.bind_label(after_label);
                }
            }
            Instr::While {
                cond_body,
                rel,
                ty,
                lhs_slot,
                rhs_slot,
                body,
            } => {
                let loop_label = buf.new_label();
                let after_label = buf.new_label();
                buf.bind_label(loop_label);
                emit_instrs(buf, cond_body, func_labels, print_signed, print_unsigned, trap_labels, data_blobs);
                emit_branch_if_false(buf, *rel, *ty, *lhs_slot, *rhs_slot, after_label);
                emit_instrs(buf, body, func_labels, print_signed, print_unsigned, trap_labels, data_blobs);
                buf.emit_rel32(&[0xe9], loop_label);
                buf.bind_label(after_label);
            }
            Instr::Expect {
                rel,
                ty,
                lhs_slot,
                rhs_slot,
                line,
                column,
            } => {
                let fail_label = buf.new_label();
                let ok_label = buf.new_label();
                let print_fn = if ty.is_signed() { print_signed } else { print_unsigned };
                emit_branch_if_false(buf, *rel, *ty, *lhs_slot, *rhs_slot, fail_label);
                buf.emit_rel32(&[0xe9], ok_label);
                buf.bind_label(fail_label);

                let prefix = expect_prefix(*line, *column);
                emit_write_literal(buf, 2, prefix.as_bytes(), data_blobs);
                emit_load_rbp_slot(buf, *lhs_slot);
                buf.emit_bytes(&[0xbf]); buf.emit_u32(2);
                buf.emit_bytes(&[0x41, 0xb9]); buf.emit_u32(0);
                buf.emit_rel32(&[0xe8], print_fn);
                emit_write_literal(buf, 2, rel.expect_middle().as_bytes(), data_blobs);
                emit_load_rbp_slot(buf, *rhs_slot);
                buf.emit_bytes(&[0xbf]); buf.emit_u32(2);
                buf.emit_bytes(&[0x41, 0xb9]); buf.emit_u32(0);
                buf.emit_rel32(&[0xe8], print_fn);
                emit_write_literal(buf, 2, b"\n", data_blobs);
                buf.emit_bytes(&[0xb8]); buf.emit_u32(60);
                buf.emit_bytes(&[0xbf]); buf.emit_u32(1);
                buf.emit_bytes(&[0x0f, 0x05]);

                buf.bind_label(ok_label);
            }
            Instr::Call { func, arg_slot } => {
                let disp = -i32::try_from(*arg_slot).expect("slot fits i32");
                buf.emit_bytes(&[0x48, 0x8b, 0xbd]); // mov rdi, [rbp - arg_slot]
                buf.emit_bytes(&disp.to_le_bytes());
                buf.emit_rel32(&[0xe8], func_labels[func.index()]);
            }
            Instr::CallPrint { ty, slot } => {
                let print_fn = if ty.is_signed() { print_signed } else { print_unsigned };
                emit_load_rbp_slot(buf, *slot);
                buf.emit_bytes(&[0xbf]); buf.emit_u32(1); // edi = stdout
                buf.emit_bytes(&[0x41, 0xb9]); buf.emit_u32(1); // r9d = newline
                buf.emit_rel32(&[0xe8], print_fn);
            }
        }
    }
}

// rax = value, edi = fd, r9d = newline flag (0 or 1). Preserves r15.
fn emit_print_int_body(buf: &mut CodeBuf, signed: bool) {
    let no_nl = buf.new_label();
    let pos_label = buf.new_label();
    let loop_label = buf.new_label();
    let no_sign = buf.new_label();

    buf.emit_bytes(&[0x48, 0x83, 0xec, 0x20]); // sub rsp, 32
    buf.emit_bytes(&[0x41, 0x89, 0xfa]); // mov r10d, edi (save fd)
    buf.emit_bytes(&[0x49, 0x89, 0xc0]); // mov r8, rax   (save original val)
    buf.emit_bytes(&[0x48, 0x8d, 0x74, 0x24, 0x20]); // lea rsi, [rsp + 32]

    buf.emit_bytes(&[0x45, 0x85, 0xc9]); // test r9d, r9d
    buf.emit_rel32(&[0x0f, 0x84], no_nl);
    buf.emit_bytes(&[0x48, 0xff, 0xce]); // dec rsi
    buf.emit_bytes(&[0xc6, 0x06, b'\n']);
    buf.bind_label(no_nl);

    if signed {
        buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
        buf.emit_rel32(&[0x0f, 0x89], pos_label);
        buf.emit_bytes(&[0x48, 0xf7, 0xd8]); // neg rax
        buf.bind_label(pos_label);
    }

    buf.emit_bytes(&[0xb9]); buf.emit_u32(10); // mov ecx, 10
    buf.bind_label(loop_label);
    buf.emit_bytes(&[0x31, 0xd2]); // xor edx, edx
    buf.emit_bytes(&[0x48, 0xf7, 0xf1]); // div rcx
    buf.emit_bytes(&[0x80, 0xc2, b'0']); // add dl, '0'
    buf.emit_bytes(&[0x48, 0xff, 0xce]); // dec rsi
    buf.emit_bytes(&[0x88, 0x16]); // mov [rsi], dl
    buf.emit_bytes(&[0x48, 0x85, 0xc0]); // test rax, rax
    buf.emit_rel32(&[0x0f, 0x85], loop_label);

    if signed {
        buf.emit_bytes(&[0x4d, 0x85, 0xc0]); // test r8, r8
        buf.emit_rel32(&[0x0f, 0x89], no_sign);
        buf.emit_bytes(&[0x48, 0xff, 0xce]); // dec rsi
        buf.emit_bytes(&[0xc6, 0x06, b'-']);
        buf.bind_label(no_sign);
    }

    buf.emit_bytes(&[0x48, 0x8d, 0x54, 0x24, 0x20]); // lea rdx, [rsp + 32]
    buf.emit_bytes(&[0x48, 0x29, 0xf2]); // sub rdx, rsi
    buf.emit_bytes(&[0xb8]); buf.emit_u32(1); // sys_write
    buf.emit_bytes(&[0x44, 0x89, 0xd7]); // mov edi, r10d (fd)
    buf.emit_bytes(&[0x0f, 0x05]); // syscall
    buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x20]); // add rsp, 32
}

pub(crate) fn encode(program: &Program) -> Vec<u8> {
    let mut buf = CodeBuf::new();
    let func_labels: Vec<usize> = (0..program.funcs.len()).map(|_| buf.new_label()).collect();
    let print_signed = buf.new_label();
    let print_unsigned = buf.new_label();
    let trap_labels: Vec<usize> = Trap::ALL.iter().map(|_| buf.new_label()).collect();
    let mut data_blobs: Vec<(usize, Vec<u8>)> = Vec::new();

    buf.emit_bytes(&[0x45, 0x31, 0xff]); // xor r15d, r15d
    buf.emit_bytes(&[0x48, 0x89, 0xe5]); // mov rbp, rsp
    buf.emit_bytes(&[0x48, 0x81, 0xec]); buf.emit_u32(program.main_frame_bytes);
    emit_instrs(&mut buf, &program.main_body, &func_labels, print_signed, print_unsigned, &trap_labels, &mut data_blobs);
    buf.emit_bytes(&[0xb8]); buf.emit_u32(60);
    buf.emit_bytes(&[0x31, 0xff]);
    buf.emit_bytes(&[0x0f, 0x05]);

    for (i, func) in program.funcs.iter().enumerate() {
        buf.bind_label(func_labels[i]);
        buf.emit_bytes(&[0x49, 0xff, 0xc7]); // inc r15
        buf.emit_bytes(&[0x49, 0x81, 0xff]); buf.emit_u32(DEPTH_LIMIT);
        buf.emit_rel32(&[0x0f, 0x8d], trap_labels[Trap::CallTooDeep.index()]);
        buf.emit_bytes(&[0x55]);
        buf.emit_bytes(&[0x48, 0x89, 0xe5]);
        buf.emit_bytes(&[0x48, 0x81, 0xec]); buf.emit_u32(func.frame_bytes);
        let disp = -i32::try_from(func.param_slot).expect("slot fits i32");
        buf.emit_bytes(&[0x48, 0x89, 0xbd]);
        buf.emit_bytes(&disp.to_le_bytes());

        emit_instrs(&mut buf, &func.body, &func_labels, print_signed, print_unsigned, &trap_labels, &mut data_blobs);

        emit_load_rbp_slot(&mut buf, func.ret_slot);
        buf.emit_bytes(&[0x48, 0x89, 0xec]);
        buf.emit_bytes(&[0x5d]);
        buf.emit_bytes(&[0x49, 0xff, 0xcf]);
        buf.emit_bytes(&[0xc3]);
    }

    buf.bind_label(print_signed);
    emit_print_int_body(&mut buf, true);
    buf.emit_bytes(&[0xc3]);

    buf.bind_label(print_unsigned);
    emit_print_int_body(&mut buf, false);
    buf.emit_bytes(&[0xc3]);

    for trap in Trap::ALL {
        buf.bind_label(trap_labels[trap.index()]);
        emit_write_literal(&mut buf, 2, trap.text().as_bytes(), &mut data_blobs);
        buf.emit_bytes(&[0xb8]); buf.emit_u32(60);
        buf.emit_bytes(&[0xbf]); buf.emit_u32(u32::try_from(trap.status()).expect("status fits u32"));
        buf.emit_bytes(&[0x0f, 0x05]);
    }

    for (label, bytes) in data_blobs {
        buf.bind_label(label);
        buf.emit_bytes(&bytes);
    }

    buf.finish()
}
