use kava_lower::{Cond, LowerProgram, Op, Stmt, Var};
use kava_vocab::{Id, IntegerType, Relation};

use crate::ir::{Func, Instr, Program};

fn slot_bytes(index: usize) -> u32 {
    u32::try_from((index + 1) * 8).expect("stack slot fits in u32")
}

fn align16(slots: usize) -> u32 {
    let raw = slots * 8;
    u32::try_from((raw + 15) & !15).expect("frame fits in u32")
}

fn select_cond(cond: &Cond, val_base: usize) -> (Relation, IntegerType, u32, u32) {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => (
            *rel,
            *ty,
            slot_bytes(val_base + left.index()),
            slot_bytes(val_base + right.index()),
        ),
    }
}

fn select_stmts(stmts: &[Stmt], val_base: usize, out: &mut Vec<Instr>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(val, op) => {
                let dst_slot = slot_bytes(val_base + val.index());
                match op {
                    Op::ConstBits(bits) => {
                        out.push(Instr::MovImm64 { bits: *bits });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::LoadVar(Var::Global(g)) => {
                        out.push(Instr::LoadSlot {
                            slot: slot_bytes(g.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::LoadVar(Var::Local(l)) => {
                        out.push(Instr::LoadSlot {
                            slot: slot_bytes(l.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::Binary {
                        op,
                        ty,
                        left,
                        right,
                    } => {
                        out.push(Instr::Binary {
                            op: *op,
                            ty: *ty,
                            lhs_slot: slot_bytes(val_base + left.index()),
                            rhs_slot: slot_bytes(val_base + right.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::Call { func, args } => {
                        out.push(Instr::Call {
                            func: *func,
                            arg_slots: args.iter().map(|a| slot_bytes(val_base + a.index())).collect(),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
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
                let (rel, ty, lhs_slot, rhs_slot) = select_cond(cond, val_base);
                let mut then_body = Vec::new();
                select_stmts(then_stmts, val_base, &mut then_body);
                let mut else_body = Vec::new();
                select_stmts(else_stmts, val_base, &mut else_body);
                out.push(Instr::IfElse {
                    rel,
                    ty,
                    lhs_slot,
                    rhs_slot,
                    then_body,
                    then_result_slot: slot_bytes(val_base + then_result.index()),
                    else_body,
                    else_result_slot: slot_bytes(val_base + else_result.index()),
                    dst_slot: slot_bytes(val_base + dst.index()),
                });
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                let (rel, ty, lhs_slot, rhs_slot) = select_cond(cond, val_base);
                let mut then_body = Vec::new();
                select_stmts(then_stmts, val_base, &mut then_body);
                let mut else_body = Vec::new();
                select_stmts(else_stmts, val_base, &mut else_body);
                out.push(Instr::IfStmt {
                    rel,
                    ty,
                    lhs_slot,
                    rhs_slot,
                    then_body,
                    else_body,
                });
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
            } => {
                let mut cond_body = Vec::new();
                select_stmts(cond_stmts, val_base, &mut cond_body);
                let (rel, ty, lhs_slot, rhs_slot) = select_cond(cond, val_base);
                let mut lowered_body = Vec::new();
                select_stmts(body, val_base, &mut lowered_body);
                out.push(Instr::While {
                    cond_body,
                    rel,
                    ty,
                    lhs_slot,
                    rhs_slot,
                    body: lowered_body,
                });
            }
            Stmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                out.push(Instr::Expect {
                    rel: *rel,
                    ty: *ty,
                    lhs_slot: slot_bytes(val_base + left.index()),
                    rhs_slot: slot_bytes(val_base + right.index()),
                    line: *line,
                    column: *column,
                });
            }
            Stmt::StoreVar(Var::Global(g), val) => {
                out.push(Instr::LoadSlot {
                    slot: slot_bytes(val_base + val.index()),
                });
                out.push(Instr::StoreSlot {
                    slot: slot_bytes(g.index()),
                });
            }
            Stmt::StoreVar(Var::Local(l), val) => {
                out.push(Instr::LoadSlot {
                    slot: slot_bytes(val_base + val.index()),
                });
                out.push(Instr::StoreSlot {
                    slot: slot_bytes(l.index()),
                });
            }
            Stmt::Return(val) => {
                out.push(Instr::Return {
                    slot: val.map(|v| slot_bytes(val_base + v.index())),
                });
            }
            Stmt::CallVoid { func, args } => {
                out.push(Instr::Call {
                    func: *func,
                    arg_slots: args.iter().map(|a| slot_bytes(val_base + a.index())).collect(),
                });
            }
            Stmt::Print { ty, value } => {
                out.push(Instr::CallPrint {
                    ty: *ty,
                    slot: slot_bytes(val_base + value.index()),
                });
            }
        }
    }
}

pub(crate) fn select(program: &LowerProgram) -> Program {
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let mut body = Vec::new();
        select_stmts(&func.body, func.local_count, &mut body);
        funcs.push(Func {
            param_count: func.param_count,
            frame_bytes: align16(func.local_count + func.value_count),
            body,
        });
    }

    let mut main_body = Vec::new();
    select_stmts(&program.stmts, program.global_count, &mut main_body);

    Program {
        funcs,
        main_frame_bytes: align16(program.global_count + program.main_value_count),
        main_body,
    }
}
