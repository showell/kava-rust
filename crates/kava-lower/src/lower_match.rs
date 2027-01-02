use kava_check::{EnumId, MatchExprArm, ScalarExpr, ValueType};
use kava_vocab::{Id, IntegerType, ScalarType};

use crate::layout::{is_slot_type, leaf_scalar_types, EnumLayout};
use crate::lower_expr::lower_expr;
use crate::lower_slot::{emit_slot_get_flat, lower_into_slot, lower_to_owned_slot_ref};
use crate::{emit_match_dispatch, LowerCtx, Op, SlotRef, Stmt, ValueId, Var};

fn lower_match_arms<F>(
    enum_id: EnumId,
    scrutinee: &ScalarExpr,
    arms: &[MatchExprArm],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
    mut emit_arm_value: F,
) where
    F: FnMut(&ScalarExpr, &mut LowerCtx<'_, '_>, &mut Vec<Stmt>),
{
    match ctx.tables.enum_layouts[enum_id.index()].clone() {
        EnumLayout::Flat {
            variant_field_slots,
            ..
        } => {
            let scrut_vals = lower_expr(scrutinee, ctx, out);
            let scrut_tag = scrut_vals[0];
            let mut lowered_arms: Vec<Vec<Stmt>> = Vec::with_capacity(arms.len());
            for (tag, arm) in arms.iter().enumerate() {
                let field_slots = &variant_field_slots[tag];
                assert_eq!(arm.bindings.len(), field_slots.len());
                for (&bind_opt, slots) in arm.bindings.iter().zip(field_slots) {
                    if let Some(bind_id) = bind_opt {
                        let vals: Vec<ValueId> = slots.iter().map(|&s| scrut_vals[s]).collect();
                        ctx.match_binds.insert(bind_id, vals);
                    }
                }
                let mut arm_stmts = Vec::new();
                emit_arm_value(&arm.value, ctx, &mut arm_stmts);
                for &bind_opt in &arm.bindings {
                    if let Some(bind_id) = bind_opt {
                        ctx.match_binds.remove(&bind_id);
                    }
                }
                lowered_arms.push(arm_stmts);
            }
            emit_match_dispatch(scrut_tag, lowered_arms, ctx.values, out);
        }
        EnumLayout::Slot {
            variant_field_ranges,
            ..
        } => {
            let (scrut_slot, scrut_off) = lower_to_owned_slot_ref(scrutinee, ctx, out);
            let u8_ty = ScalarType::Int(IntegerType::U8);
            let scrut_tag = ctx.values.push(u8_ty);
            out.push(Stmt::Def(
                scrut_tag,
                Op::SlotGetWord {
                    src: scrut_slot,
                    offset: scrut_off,
                    ty: u8_ty,
                },
            ));
            let mut lowered_arms: Vec<Vec<Stmt>> = Vec::with_capacity(arms.len());
            for (tag, arm) in arms.iter().enumerate() {
                let ranges = &variant_field_ranges[tag];
                let field_tys = ctx.tables.enums[enum_id.index()].variants[tag].fields.clone();
                let mut arm_stmts = Vec::new();
                for ((&bind_opt, &(f_start, f_end)), fty) in
                    arm.bindings.iter().zip(ranges).zip(&field_tys)
                {
                    if let Some(bind_id) = bind_opt {
                        if is_slot_type(*fty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                            let b_slot = ctx.frame.mint_slot(f_end - f_start);
                            arm_stmts.push(Stmt::SlotCopy {
                                dst: b_slot,
                                dst_off: 0,
                                src: scrut_slot,
                                src_off: scrut_off + f_start,
                                len: f_end - f_start,
                            });
                            ctx.match_slot_binds.insert(bind_id, (b_slot, 0));
                        } else {
                            let vals = emit_slot_get_flat(
                                scrut_slot,
                                scrut_off + f_start,
                                *fty,
                                ctx,
                                &mut arm_stmts,
                            );
                            ctx.match_binds.insert(bind_id, vals);
                        }
                    }
                }
                emit_arm_value(&arm.value, ctx, &mut arm_stmts);
                for (&bind_opt, fty) in arm.bindings.iter().zip(&field_tys) {
                    if let Some(bind_id) = bind_opt {
                        if is_slot_type(*fty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                            ctx.match_slot_binds.remove(&bind_id);
                        } else {
                            ctx.match_binds.remove(&bind_id);
                        }
                    }
                }
                lowered_arms.push(arm_stmts);
            }
            emit_match_dispatch(scrut_tag, lowered_arms, ctx.values, out);
        }
    }
}

pub(crate) fn lower_match_expr_flat(
    enum_id: EnumId,
    ty: ValueType,
    scrutinee: &ScalarExpr,
    arms: &[MatchExprArm],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    let leaf_tys = leaf_scalar_types(ty, ctx.tables.layouts, ctx.tables.enum_layouts);
    let tmp_vars: Vec<Var> = leaf_tys.iter().map(|&sty| ctx.frame.mint(sty)).collect();
    lower_match_arms(enum_id, scrutinee, arms, ctx, out, |val_expr, ctx, arm_stmts| {
        let arm_vals = lower_expr(val_expr, ctx, arm_stmts);
        assert_eq!(arm_vals.len(), tmp_vars.len());
        for (&tv, val) in tmp_vars.iter().zip(arm_vals) {
            arm_stmts.push(Stmt::StoreVar(tv, val));
        }
    });
    tmp_vars
        .into_iter()
        .zip(leaf_tys)
        .map(|(tv, sty)| {
            let id = ctx.values.push(sty);
            out.push(Stmt::Def(id, Op::LoadVar(tv)));
            id
        })
        .collect()
}

pub(crate) fn lower_match_expr_slot(
    enum_id: EnumId,
    scrutinee: &ScalarExpr,
    arms: &[MatchExprArm],
    dst: (SlotRef, u32),
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) {
    lower_match_arms(enum_id, scrutinee, arms, ctx, out, |val_expr, ctx, arm_stmts| {
        lower_into_slot(val_expr, dst.0, dst.1, ctx, arm_stmts);
    });
}
