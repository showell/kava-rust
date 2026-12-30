use kava_lower::{Cond, LowerProgram, Op, Stmt};
use kava_vocab::Id;

use crate::ir::{Func, Instr, Program};

fn slot_bytes(index: usize) -> u32 {
    u32::try_from((index + 1) * 8).expect("stack slot fits in u32")
}

fn align16(slots: usize) -> u32 {
    let raw = slots * 8;
    u32::try_from((raw + 15) & !15).expect("frame fits in u32")
}

fn select_stmts(stmts: &[Stmt], val_base: usize, param_slot: Option<u32>, out: &mut Vec<Instr>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(val, op) => {
                let dst_slot = slot_bytes(val_base + val.index());
                match op {
                    Op::ConstI64(imm) => {
                        out.push(Instr::MovImm64 { imm: *imm });
                        out.push(Instr::StoreValue { slot: dst_slot });
                    }
                    Op::LoadGlobal(g) => {
                        out.push(Instr::LoadGlobal {
                            slot: slot_bytes(g.index()),
                        });
                        out.push(Instr::StoreValue { slot: dst_slot });
                    }
                    Op::LoadLocal(_) => {
                        out.push(Instr::LoadLocal {
                            slot: param_slot.expect("LoadLocal only inside function"),
                        });
                        out.push(Instr::StoreValue { slot: dst_slot });
                    }
                    Op::AddI64(l, r) => {
                        out.push(Instr::AddChecked {
                            lhs_slot: slot_bytes(val_base + l.index()),
                            rhs_slot: slot_bytes(val_base + r.index()),
                        });
                        out.push(Instr::StoreValue { slot: dst_slot });
                    }
                    Op::SubI64(l, r) => {
                        out.push(Instr::SubChecked {
                            lhs_slot: slot_bytes(val_base + l.index()),
                            rhs_slot: slot_bytes(val_base + r.index()),
                        });
                        out.push(Instr::StoreValue { slot: dst_slot });
                    }
                    Op::Call(func, arg) => {
                        out.push(Instr::Call {
                            func: *func,
                            arg_slot: slot_bytes(val_base + arg.index()),
                        });
                        out.push(Instr::StoreValue { slot: dst_slot });
                    }
                }
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                let (lhs_slot, rhs_slot) = match cond {
                    Cond::LessI64(l, r) => (
                        slot_bytes(val_base + l.index()),
                        slot_bytes(val_base + r.index()),
                    ),
                };
                let mut then_body = Vec::new();
                select_stmts(then_stmts, val_base, param_slot, &mut then_body);
                let mut else_body = Vec::new();
                select_stmts(else_stmts, val_base, param_slot, &mut else_body);
                out.push(Instr::IfElse {
                    lhs_slot,
                    rhs_slot,
                    then_body,
                    then_result_slot: slot_bytes(val_base + then_result.index()),
                    else_body,
                    else_result_slot: slot_bytes(val_base + else_result.index()),
                    dst_slot: slot_bytes(val_base + dst.index()),
                });
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
            } => {
                let mut cond_body = Vec::new();
                select_stmts(cond_stmts, val_base, param_slot, &mut cond_body);
                let (lhs_slot, rhs_slot) = match cond {
                    Cond::LessI64(l, r) => (
                        slot_bytes(val_base + l.index()),
                        slot_bytes(val_base + r.index()),
                    ),
                };
                let mut lowered_body = Vec::new();
                select_stmts(body, val_base, param_slot, &mut lowered_body);
                out.push(Instr::While {
                    cond_body,
                    lhs_slot,
                    rhs_slot,
                    body: lowered_body,
                });
            }
            Stmt::StoreGlobal(g, val) => {
                out.push(Instr::LoadValue {
                    slot: slot_bytes(val_base + val.index()),
                });
                out.push(Instr::StoreGlobal {
                    slot: slot_bytes(g.index()),
                });
            }
            Stmt::PrintI64(val) => {
                out.push(Instr::CallPrintI64 {
                    slot: slot_bytes(val_base + val.index()),
                });
            }
        }
    }
}

pub(crate) fn select(program: &LowerProgram) -> Program {
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let param_slot = slot_bytes(0);
        let mut body = Vec::new();
        select_stmts(&func.body, 1, Some(param_slot), &mut body);
        funcs.push(Func {
            frame_bytes: align16(1 + func.value_count),
            param_slot,
            body,
            ret_slot: slot_bytes(1 + func.ret.index()),
        });
    }

    let mut main_body = Vec::new();
    select_stmts(&program.stmts, program.global_count, None, &mut main_body);

    Program {
        funcs,
        main_frame_bytes: align16(program.global_count + program.main_value_count),
        main_body,
    }
}
