use kava_lower::{LowerProgram, Op, Stmt};
use kava_vocab::Id;

use crate::ir::{Block, BlockId, Instr, Program, Term};

fn slot_bytes(index: usize) -> u32 {
    u32::try_from((index + 1) * 8).expect("stack slot fits in u32")
}

pub(crate) fn select(program: &LowerProgram) -> Program {
    let total_slots = program.global_count + program.value_count;
    let raw_bytes = total_slots * 8;
    // Keep rsp 16-byte aligned (entry starts at rsp % 16 == 0 under Linux ABI).
    let frame_bytes = u32::try_from((raw_bytes + 15) & !15).expect("frame fits in u32");

    let overflow_block = BlockId::from_index(1);
    let mut entry_body = vec![Instr::Prologue { frame_bytes }];

    for stmt in &program.stmts {
        match stmt {
            Stmt::Def(val, op) => {
                let dst_slot = slot_bytes(program.global_count + val.index());
                match op {
                    Op::ConstI64(imm) => {
                        entry_body.push(Instr::MovImm64 { imm: *imm });
                        entry_body.push(Instr::StoreValue { slot: dst_slot });
                    }
                    Op::LoadGlobal(g) => {
                        entry_body.push(Instr::LoadGlobal {
                            slot: slot_bytes(g.index()),
                        });
                        entry_body.push(Instr::StoreValue { slot: dst_slot });
                    }
                    Op::AddI64(l, r) => {
                        entry_body.push(Instr::AddChecked {
                            lhs_slot: slot_bytes(program.global_count + l.index()),
                            rhs_slot: slot_bytes(program.global_count + r.index()),
                            overflow: overflow_block,
                        });
                        entry_body.push(Instr::StoreValue { slot: dst_slot });
                    }
                }
            }
            Stmt::StoreGlobal(g, val) => {
                entry_body.push(Instr::LoadValue {
                    slot: slot_bytes(program.global_count + val.index()),
                });
                entry_body.push(Instr::StoreGlobal {
                    slot: slot_bytes(g.index()),
                });
            }
            Stmt::PrintI64(val) => {
                entry_body.push(Instr::CallPrintI64 {
                    slot: slot_bytes(program.global_count + val.index()),
                });
            }
        }
    }

    Program {
        blocks: vec![
            Block {
                body: entry_body,
                term: Term::ExitSuccess,
            },
            Block {
                body: vec![Instr::TrapOverflow],
                term: Term::Unreachable,
            },
        ],
    }
}
