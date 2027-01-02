use kava_check::{PrintableType, Stmt as CheckedStmt};
use kava_vocab::{BinOp, FailKind, Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::cond::lower_cond;
use crate::layout::leaf_scalar_types;
use crate::lower_expr::{lower_args, lower_expr, lower_val};
use crate::{
    ArrayRef, BoundsCheck, Cond, LoopFacts, LowerCtx, Op, OverflowCheck, Stmt, ValueFmt, ValueId,
    Var, VarFrame,
};

fn lower_value_fmt(ty: PrintableType, ctx: &mut LowerCtx<'_, '_>) -> ValueFmt {
    match ty {
        PrintableType::Scalar(s) => ValueFmt::Scalar(s),
        PrintableType::Bool => ValueFmt::Enum(ctx.bool_enum_table()),
        PrintableType::Enum(id) => {
            ValueFmt::Enum(u32::try_from(id.index()).expect("enum id fits u32"))
        }
        PrintableType::String => ValueFmt::String,
    }
}

fn emit_for_step(idx_var: Var, ty: IntegerType, ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) {
    let scalar_ty = ScalarType::Int(ty);
    let cur_step = ctx.values.push(scalar_ty);
    out.push(Stmt::Def(cur_step, Op::LoadVar(idx_var)));
    let one_step = ctx.values.push(scalar_ty);
    out.push(Stmt::Def(one_step, Op::ConstBits(1)));
    let next_step = ctx.values.push(scalar_ty);
    out.push(Stmt::Def(
        next_step,
        Op::Binary {
            op: BinOp::Add,
            ty,
            left: cur_step,
            right: one_step,
            // Guard `index < end` guarantees `index + 1 <= end <= ty::MAX`.
            overflow: OverflowCheck::Proven,
        },
    ));
    out.push(Stmt::StoreVar(idx_var, next_step));
}

/// Lowers large exhaustive `match` statements (`> 8` variants) as a balanced
/// binary decision tree on `scrut_tag < pivot`, keeping nesting depth at
/// `ceil(log2(N)) <= 8` for 256-variant enums while staying 100% exhaustive.
fn lower_match_tree(
    scrut_tag: ValueId,
    base_tag: usize,
    mut arms: Vec<Vec<Stmt>>,
    values: &mut PrimaryMap<ValueId, ScalarType>,
) -> Vec<Stmt> {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    if arms.len() <= 1 {
        return arms.pop().unwrap_or_default();
    }
    if arms.len() == 2 {
        let else_stmts = arms.pop().unwrap_or_default();
        let then_stmts = arms.pop().unwrap_or_default();
        let tag_val = values.push(u8_ty);
        return vec![
            Stmt::Def(tag_val, Op::ConstBits(base_tag as u64)),
            Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: scrut_tag,
                    right: tag_val,
                },
                then_stmts,
                else_stmts,
            },
        ];
    }
    let mid = arms.len() / 2;
    let right_arms = arms.split_off(mid);
    let pivot = base_tag + mid;
    let pivot_val = values.push(u8_ty);
    let then_stmts = lower_match_tree(scrut_tag, base_tag, arms, values);
    let else_stmts = lower_match_tree(scrut_tag, pivot, right_arms, values);
    vec![
        Stmt::Def(pivot_val, Op::ConstBits(pivot as u64)),
        Stmt::IfStmt {
            cond: Cond::Compare {
                rel: Relation::Less,
                ty: u8_ty,
                left: scrut_tag,
                right: pivot_val,
            },
            then_stmts,
            else_stmts,
        },
    ]
}

pub(crate) fn emit_match_dispatch(
    scrut_tag: ValueId,
    mut lowered_arms: Vec<Vec<Stmt>>,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    if lowered_arms.len() > 8 {
        out.extend(lower_match_tree(scrut_tag, 0, lowered_arms, values));
    } else if let Some(mut cur_else) = lowered_arms.pop() {
        for (tag, arm_body) in lowered_arms.into_iter().enumerate().rev() {
            let tag_val = values.push(u8_ty);
            let check_stmt = Stmt::Def(tag_val, Op::ConstBits(tag as u64));
            let if_stmt = Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: scrut_tag,
                    right: tag_val,
                },
                then_stmts: arm_body,
                else_stmts: cur_else,
            };
            cur_else = vec![check_stmt, if_stmt];
        }
        out.extend(cur_else);
    }
}

pub(crate) fn lower_stmts(
    stmts_in: &[CheckedStmt],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) {
    for stmt in stmts_in {
        match stmt {
            CheckedStmt::Bind(var, expr) | CheckedStmt::Assign(var, expr) => {
                let vals = lower_expr(expr, ctx, out);
                let slots = ctx.tables.var_slots(*var);
                assert_eq!(vals.len(), slots.len());
                for (slot, val) in slots.into_iter().zip(vals) {
                    out.push(Stmt::StoreVar(slot, val));
                }
            }
            CheckedStmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                let slots = ctx.tables.array_slots(ArrayRef::Global(*id));
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(slots.len(), leaf_tys.len());
                let mut columns: Vec<Vec<ValueId>> = (0..leaf_tys.len())
                    .map(|_| Vec::with_capacity(elements.len()))
                    .collect();
                for e in elements {
                    let vals = lower_expr(e, ctx, out);
                    assert_eq!(vals.len(), leaf_tys.len());
                    for (col, val) in columns.iter_mut().zip(vals) {
                        col.push(val);
                    }
                }
                if matches!(ctx.frame, VarFrame::Local(_)) {
                    for (&slot, &sty) in slots.iter().zip(&leaf_tys) {
                        out.push(Stmt::ArrayClear {
                            array: slot,
                            elem_ty: sty,
                        });
                    }
                    for elem_i in 0..elements.len() {
                        for ((&slot, &sty), col) in slots.iter().zip(&leaf_tys).zip(&columns) {
                            out.push(Stmt::ArrayPush {
                                array: slot,
                                elem_ty: sty,
                                value: col[elem_i],
                            });
                        }
                    }
                } else {
                    for ((slot, sty), col_elems) in slots.into_iter().zip(leaf_tys).zip(columns) {
                        let ArrayRef::Global(gid) = slot else {
                            unreachable!("InitArray only targets global arrays");
                        };
                        out.push(Stmt::InitArray {
                            id: gid,
                            elem_ty: sty,
                            elements: col_elems,
                        });
                    }
                }
            }
            CheckedStmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
            } => {
                let idx = lower_val(index, ctx, out);
                let vals = lower_expr(value, ctx, out);
                let slots = ctx.tables.array_slots(*array);
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(vals.len(), slots.len());
                assert_eq!(vals.len(), leaf_tys.len());
                for (col_i, ((slot, sty), val)) in
                    slots.into_iter().zip(leaf_tys).zip(vals).enumerate()
                {
                    out.push(Stmt::ArraySet {
                        array: slot,
                        elem_ty: sty,
                        index: idx,
                        value: val,
                        bounds: if col_i == 0 {
                            BoundsCheck::Checked
                        } else {
                            BoundsCheck::Proven
                        },
                    });
                }
            }
            CheckedStmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                let vals = lower_expr(value, ctx, out);
                let slots = ctx.tables.array_slots(*array);
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(vals.len(), slots.len());
                assert_eq!(vals.len(), leaf_tys.len());
                for ((slot, sty), val) in slots.into_iter().zip(leaf_tys).zip(vals) {
                    out.push(Stmt::ArrayPush {
                        array: slot,
                        elem_ty: sty,
                        value: val,
                    });
                }
            }
            CheckedStmt::ArrayPop { array, elem_ty } => {
                let slots = ctx.tables.array_slots(*array);
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(slots.len(), leaf_tys.len());
                for (col_i, (slot, sty)) in slots.into_iter().zip(leaf_tys).enumerate() {
                    out.push(Stmt::ArrayPop {
                        array: slot,
                        elem_ty: sty,
                        bounds: if col_i == 0 {
                            BoundsCheck::Checked
                        } else {
                            BoundsCheck::Proven
                        },
                    });
                }
            }
            CheckedStmt::ArrayClear { array, elem_ty } => {
                let slots = ctx.tables.array_slots(*array);
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(slots.len(), leaf_tys.len());
                for (slot, sty) in slots.into_iter().zip(leaf_tys) {
                    out.push(Stmt::ArrayClear {
                        array: slot,
                        elem_ty: sty,
                    });
                }
            }
            CheckedStmt::While { cond, body } => {
                let mut cond_stmts = Vec::new();
                let lowered_cond = lower_cond(cond, ctx, &mut cond_stmts);
                let mut lowered_body = Vec::new();
                let prev_step = ctx.for_step.take();
                lower_stmts(body, ctx, &mut lowered_body);
                ctx.for_step = prev_step;
                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    facts: LoopFacts::empty(),
                });
            }
            CheckedStmt::ForRange {
                index,
                ty,
                lo,
                hi,
                body,
            } => {
                let scalar_ty = ScalarType::Int(*ty);
                let idx_var = ctx.tables.var_slots(*index)[0];
                let end = ctx.frame.mint(scalar_ty);
                let lo_val = lower_val(lo, ctx, out);
                out.push(Stmt::StoreVar(idx_var, lo_val));
                let hi_val = lower_val(hi, ctx, out);
                out.push(Stmt::StoreVar(end, hi_val));

                let mut cond_stmts = Vec::new();
                let cur_cond = ctx.values.push(scalar_ty);
                cond_stmts.push(Stmt::Def(cur_cond, Op::LoadVar(idx_var)));
                let end_cond = ctx.values.push(scalar_ty);
                cond_stmts.push(Stmt::Def(end_cond, Op::LoadVar(end)));
                let lowered_cond = Cond::Compare {
                    rel: Relation::Less,
                    ty: scalar_ty,
                    left: cur_cond,
                    right: end_cond,
                };

                let mut lowered_body = Vec::new();
                let prev_step = ctx.for_step.replace((idx_var, *ty));
                lower_stmts(body, ctx, &mut lowered_body);
                ctx.for_step = prev_step;
                emit_for_step(idx_var, *ty, ctx, &mut lowered_body);

                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    facts: LoopFacts::empty(),
                });
            }
            CheckedStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let lowered_cond = lower_cond(cond, ctx, out);
                let mut then_stmts = Vec::new();
                lower_stmts(then_body, ctx, &mut then_stmts);
                let mut else_stmts = Vec::new();
                lower_stmts(else_body, ctx, &mut else_stmts);
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
                });
            }
            CheckedStmt::Match {
                enum_id,
                scrutinee,
                arms,
            } => {
                let scrut_vals = lower_expr(scrutinee, ctx, out);
                let scrut_tag = scrut_vals[0];
                let enum_layout = &ctx.tables.enum_layouts[enum_id.index()];
                let mut lowered_arms: Vec<Vec<Stmt>> = Vec::with_capacity(arms.len());
                for (tag, arm) in arms.iter().enumerate() {
                    let mut body = Vec::new();
                    let field_slots = &enum_layout.variant_field_slots[tag];
                    assert_eq!(arm.bindings.len(), field_slots.len());
                    for (&binding_opt, slots) in arm.bindings.iter().zip(field_slots) {
                        if let Some(binding_var) = binding_opt {
                            let var_slots = ctx.tables.var_slots(binding_var);
                            assert_eq!(var_slots.len(), slots.len());
                            for (vslot, &enum_slot) in var_slots.into_iter().zip(slots) {
                                body.push(Stmt::StoreVar(vslot, scrut_vals[enum_slot]));
                            }
                        }
                    }
                    lower_stmts(&arm.body, ctx, &mut body);
                    lowered_arms.push(body);
                }
                emit_match_dispatch(scrut_tag, lowered_arms, ctx.values, out);
            }
            CheckedStmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                let l = lower_val(left, ctx, out);
                let r = lower_val(right, ctx, out);
                let fmt = lower_value_fmt(*ty, ctx);
                out.push(Stmt::Expect {
                    rel: *rel,
                    fmt,
                    left: l,
                    right: r,
                    line: *line,
                    column: *column,
                });
            }
            CheckedStmt::Ensure {
                cond,
                msg,
                line,
                column,
            } => {
                let lowered_cond = lower_cond(cond, ctx, out);
                let mut fail_stmts = Vec::new();
                let m = lower_val(msg, ctx, &mut fail_stmts);
                fail_stmts.push(Stmt::Fail {
                    kind: FailKind::Ensure,
                    msg: m,
                    line: *line,
                    column: *column,
                });
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts: Vec::new(),
                    else_stmts: fail_stmts,
                });
            }
            CheckedStmt::Fail { msg, line, column } => {
                let m = lower_val(msg, ctx, out);
                out.push(Stmt::Fail {
                    kind: FailKind::Fail,
                    msg: m,
                    line: *line,
                    column: *column,
                });
            }
            CheckedStmt::Return(expr) => {
                let vals = match expr {
                    Some(e) => lower_expr(e, ctx, out),
                    None => Vec::new(),
                };
                for &(gid, sty) in ctx.local_array_clears {
                    out.push(Stmt::ArrayClear {
                        array: ArrayRef::Global(gid),
                        elem_ty: sty,
                    });
                }
                out.push(Stmt::Return(vals));
            }
            CheckedStmt::Break => out.push(Stmt::Break),
            CheckedStmt::Continue => {
                if let Some((idx_var, ty)) = ctx.for_step {
                    emit_for_step(idx_var, ty, ctx, out);
                }
                out.push(Stmt::Continue);
            }
            CheckedStmt::CallVoid { func, args } => {
                let lowered_args = lower_args(args, ctx, out);
                out.push(Stmt::CallVoid {
                    func: *func,
                    args: lowered_args,
                });
            }
            CheckedStmt::Print { ty, value, newline } => {
                let fmt = lower_value_fmt(*ty, ctx);
                let lowered_val = lower_val(value, ctx, out);
                out.push(Stmt::Print {
                    fmt,
                    value: lowered_val,
                    newline: *newline,
                });
            }
            CheckedStmt::Line { x1, y1, x2, y2 } => {
                let x1 = lower_val(x1, ctx, out);
                let y1 = lower_val(y1, ctx, out);
                let x2 = lower_val(x2, ctx, out);
                let y2 = lower_val(y2, ctx, out);
                out.push(Stmt::Line { x1, y1, x2, y2 });
            }
            CheckedStmt::WriteBin { kind, value } => {
                let value = lower_val(value, ctx, out);
                out.push(Stmt::WriteBin { kind: *kind, value });
            }
            CheckedStmt::WriteFlush => out.push(Stmt::WriteFlush),
        }
    }
}
