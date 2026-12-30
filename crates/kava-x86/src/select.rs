use kava_lower::{LowerArg, LowerProgram, Cond, Op, ParamSlot, Stmt, Var};
use kava_vocab::{Id, Relation, ScalarType};

use crate::ir::{Func, Instr, Program};

fn slot_bytes(index: usize) -> u32 {
    u32::try_from((index + 1) * 8).expect("stack slot fits in u32")
}

fn align16(slots: usize) -> u32 {
    let raw = slots * 8;
    u32::try_from((raw + 15) & !15).expect("frame fits in u32")
}

fn select_cond(cond: &Cond, val_base: usize) -> (Relation, ScalarType, u32, u32) {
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

fn select_args(args: &[LowerArg], val_base: usize) -> Vec<u32> {
    args.iter()
        .map(|arg| match arg {
            LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) => slot_bytes(val_base + v.index()),
        })
        .collect()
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
                    Op::F64Binary { op, left, right } => {
                        out.push(Instr::F64Binary {
                            op: *op,
                            lhs_slot: slot_bytes(val_base + left.index()),
                            rhs_slot: slot_bytes(val_base + right.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::F64Negate(v) => {
                        out.push(Instr::F64Negate {
                            val_slot: slot_bytes(val_base + v.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::Sqrt(v) => {
                        out.push(Instr::Sqrt {
                            val_slot: slot_bytes(val_base + v.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::ToF64 { from, value } => {
                        out.push(Instr::ToF64 {
                            from: *from,
                            val_slot: slot_bytes(val_base + value.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::RoundToI64 { rounding, value } => {
                        out.push(Instr::RoundToI64 {
                            rounding: *rounding,
                            val_slot: slot_bytes(val_base + value.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::ArrayGet {
                        array,
                        elem_ty,
                        index,
                    } => {
                        out.push(Instr::ArrayGet {
                            array: *array,
                            elem_ty: *elem_ty,
                            idx_slot: slot_bytes(val_base + index.index()),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::ArrayLen(array) => {
                        out.push(Instr::ArrayLen { array: *array });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::ArrayHandle(array) => {
                        out.push(Instr::ArrayHandle { array: *array });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                    Op::Call { func, args } => {
                        out.push(Instr::Call {
                            func: *func,
                            arg_slots: select_args(args, val_base),
                        });
                        out.push(Instr::StoreSlot { slot: dst_slot });
                    }
                }
            }
            Stmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                out.push(Instr::InitArray {
                    id: *id,
                    elem_ty: *elem_ty,
                    elem_slots: elements.iter().map(|e| slot_bytes(val_base + e.index())).collect(),
                });
            }
            Stmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
            } => {
                out.push(Instr::ArraySet {
                    array: *array,
                    elem_ty: *elem_ty,
                    idx_slot: slot_bytes(val_base + index.index()),
                    val_slot: slot_bytes(val_base + value.index()),
                });
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                out.push(Instr::ArrayPush {
                    array: *array,
                    elem_ty: *elem_ty,
                    val_slot: slot_bytes(val_base + value.index()),
                });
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
                    arg_slots: select_args(args, val_base),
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
        // Frame layout: [0..local_count] locals, [local_count..+array_param_count] array param hdr ptrs,
        // then IntValue temporaries.
        let arr_base = func.local_count;
        let val_base = func.local_count + func.array_param_count;
        let param_slots = func
            .params
            .iter()
            .map(|p| match p {
                ParamSlot::Scalar(id) => slot_bytes(id.index()),
                ParamSlot::Array(id) => slot_bytes(arr_base + id.index()),
            })
            .collect();
        let mut body = Vec::new();
        select_stmts(&func.body, val_base, &mut body);
        funcs.push(Func {
            param_slots,
            arr_base_slot: slot_bytes(arr_base),
            frame_bytes: align16(val_base + func.value_count),
            body,
        });
    }

    let mut main_body = Vec::new();
    select_stmts(&program.stmts, program.global_count, &mut main_body);

    Program {
        array_count: program.array_count,
        funcs,
        main_frame_bytes: align16(program.global_count + program.main_value_count),
        main_body,
    }
}
