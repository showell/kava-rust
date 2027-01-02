use kava_check::{ArgExpr, ArrayExpr, ScalarExpr, ToStringType};
use kava_vocab::{F64Op, Id, IntegerType, ScalarType};

use crate::cond::{lower_bool_val, lower_cond};
use crate::layout::{is_slot_type, leaf_scalar_types, type_word_count, EnumLayout, RecordLayout};
use crate::lower_match::lower_match_expr_flat;
use crate::lower_slot::{
    array_expr_is_slot, emit_slot_array_get_flat, emit_slot_get_flat, field_range_u32,
    lower_into_slot, lower_slot_array_expr, lower_to_slot_ref, pure_slot_array_field_range,
    pure_slot_var_range, SlotArraySlice,
};
use crate::{
    ArrayRef, BoundsCheck, LowerArg, LowerCtx, LoweredArray, Op, OverflowCheck, SlotRef, Stmt,
    ToStringFmt, ValueId, Var,
};

fn pure_var_field_range(
    expr: &ScalarExpr,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> Option<(Var, usize, Vec<ScalarType>)> {
    match expr {
        ScalarExpr::Var { var, ty } => {
            if is_slot_type(*ty, layouts, enum_layouts) {
                return None;
            }
            Some((*var, 0, leaf_scalar_types(*ty, layouts, enum_layouts)))
        }
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            field_ty,
        } => {
            let (var, base_offset, _) = pure_var_field_range(base, layouts, enum_layouts)?;
            let (start, _) = layouts[record_id.index()].field_ranges[*field_index];
            Some((
                var,
                base_offset + start as usize,
                leaf_scalar_types(*field_ty, layouts, enum_layouts),
            ))
        }
        ScalarExpr::Literal { .. }
        | ScalarExpr::Bool(_)
        | ScalarExpr::EnumVariant { .. }
        | ScalarExpr::StringLiteral(_)
        | ScalarExpr::Binary { .. }
        | ScalarExpr::F64Binary { .. }
        | ScalarExpr::F64Negate(_)
        | ScalarExpr::Sqrt(_)
        | ScalarExpr::ToF64 { .. }
        | ScalarExpr::RoundToI64 { .. }
        | ScalarExpr::RoundToU8 { .. }
        | ScalarExpr::Widen { .. }
        | ScalarExpr::If { .. }
        | ScalarExpr::Block { .. }
        | ScalarExpr::Call { .. }
        | ScalarExpr::ArrayGet { .. }
        | ScalarExpr::ArrayLen { .. }
        | ScalarExpr::StringConcat { .. }
        | ScalarExpr::StringLen(_)
        | ScalarExpr::ToString { .. }
        | ScalarExpr::RecordLit { .. }
        | ScalarExpr::RecordUpdate { .. }
        | ScalarExpr::MatchBind { .. }
        | ScalarExpr::Match { .. }
        | ScalarExpr::AffineBinary { .. }
        | ScalarExpr::AffineScale { .. }
        | ScalarExpr::AffineNegate { .. }
        | ScalarExpr::AffineDot { .. }
        | ScalarExpr::AffineCross { .. }
        | ScalarExpr::AffineNorm { .. } => None,
    }
}

fn pure_array_field_range<'a>(
    expr: &'a ScalarExpr,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> Option<(ArrayRef, &'a ScalarExpr, usize, Vec<ScalarType>)> {
    match expr {
        ScalarExpr::ArrayGet {
            array,
            elem_ty,
            index,
        } => {
            if is_slot_type(*elem_ty, layouts, enum_layouts) {
                return None;
            }
            Some((
                *array,
                index.as_ref(),
                0,
                leaf_scalar_types(*elem_ty, layouts, enum_layouts),
            ))
        }
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            field_ty,
        } => {
            let (array, index, base_offset, _) =
                pure_array_field_range(base, layouts, enum_layouts)?;
            let (start, _) = layouts[record_id.index()].field_ranges[*field_index];
            Some((
                array,
                index,
                base_offset + start as usize,
                leaf_scalar_types(*field_ty, layouts, enum_layouts),
            ))
        }
        ScalarExpr::Literal { .. }
        | ScalarExpr::Bool(_)
        | ScalarExpr::EnumVariant { .. }
        | ScalarExpr::StringLiteral(_)
        | ScalarExpr::Var { .. }
        | ScalarExpr::Binary { .. }
        | ScalarExpr::F64Binary { .. }
        | ScalarExpr::F64Negate(_)
        | ScalarExpr::Sqrt(_)
        | ScalarExpr::ToF64 { .. }
        | ScalarExpr::RoundToI64 { .. }
        | ScalarExpr::RoundToU8 { .. }
        | ScalarExpr::Widen { .. }
        | ScalarExpr::If { .. }
        | ScalarExpr::Block { .. }
        | ScalarExpr::Call { .. }
        | ScalarExpr::ArrayLen { .. }
        | ScalarExpr::StringConcat { .. }
        | ScalarExpr::StringLen(_)
        | ScalarExpr::ToString { .. }
        | ScalarExpr::RecordLit { .. }
        | ScalarExpr::RecordUpdate { .. }
        | ScalarExpr::MatchBind { .. }
        | ScalarExpr::Match { .. }
        | ScalarExpr::AffineBinary { .. }
        | ScalarExpr::AffineScale { .. }
        | ScalarExpr::AffineNegate { .. }
        | ScalarExpr::AffineDot { .. }
        | ScalarExpr::AffineCross { .. }
        | ScalarExpr::AffineNorm { .. } => None,
    }
}

fn emit_array_gets(
    slots: &[ArrayRef],
    leaf_tys: Vec<ScalarType>,
    idx: ValueId,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    assert_eq!(slots.len(), leaf_tys.len());
    slots
        .iter()
        .copied()
        .zip(leaf_tys)
        .enumerate()
        .map(|(col_i, (slot, sty))| {
            let id = ctx.values.push(sty);
            out.push(Stmt::Def(
                id,
                Op::ArrayGet {
                    array: slot,
                    elem_ty: sty,
                    index: idx,
                    bounds: if col_i == 0 {
                        BoundsCheck::Checked
                    } else {
                        BoundsCheck::Proven
                    },
                },
            ));
            id
        })
        .collect()
}

fn lower_array_expr(
    expr: &ArrayExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    let ptr_ty = ScalarType::Int(IntegerType::U64);
    match expr {
        ArrayExpr::Ref(r) => ctx
            .tables
            .array_slots(*r)
            .into_iter()
            .map(|slot| {
                let id = ctx.values.push(ptr_ty);
                out.push(Stmt::Def(id, Op::ArrayHandle(slot)));
                id
            })
            .collect(),
        ArrayExpr::If {
            cond,
            then_arr,
            else_arr,
        } => {
            let lowered_cond = lower_cond(cond, ctx, out);
            let mut then_stmts = Vec::new();
            let then_vals = lower_array_expr(then_arr, ctx, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_vals = lower_array_expr(else_arr, ctx, &mut else_stmts);
            assert_eq!(then_vals.len(), else_vals.len());
            if then_vals.len() == 1 {
                let dst = ctx.values.push(ptr_ty);
                out.push(Stmt::IfElse {
                    cond: lowered_cond,
                    then_stmts,
                    then_result: then_vals[0],
                    else_stmts,
                    else_result: else_vals[0],
                    dst,
                });
                vec![dst]
            } else {
                let tmp_vars: Vec<Var> = (0..then_vals.len())
                    .map(|_| ctx.frame.mint(ptr_ty))
                    .collect();
                for (&tv, val) in tmp_vars.iter().zip(then_vals) {
                    then_stmts.push(Stmt::StoreVar(tv, val));
                }
                for (&tv, val) in tmp_vars.iter().zip(else_vals) {
                    else_stmts.push(Stmt::StoreVar(tv, val));
                }
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
                });
                tmp_vars
                    .into_iter()
                    .map(|tv| {
                        let id = ctx.values.push(ptr_ty);
                        out.push(Stmt::Def(id, Op::LoadVar(tv)));
                        id
                    })
                    .collect()
            }
        }
    }
}

pub(crate) fn lower_args(
    args: &[ArgExpr],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<LowerArg> {
    let mut lowered = Vec::new();
    for arg in args {
        match arg {
            ArgExpr::Scalar(expr) => {
                let ty = expr.ty();
                if is_slot_type(ty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                    let (mut slot, mut offset) = lower_to_slot_ref(expr, ctx, out);
                    // Always snapshot `SlotRef::Global` so `SlotRef::Param` in callees
                    // never aliases a mutable global across any call or argument order.
                    if matches!(slot, SlotRef::Global(_)) {
                        let words = type_word_count(ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                        let snap = ctx.frame.mint_slot(words);
                        out.push(Stmt::SlotCopy {
                            dst: snap,
                            dst_off: 0,
                            src: slot,
                            src_off: offset,
                            len: words,
                        });
                        slot = snap;
                        offset = 0;
                    }
                    lowered.push(LowerArg::Slot { slot, offset });
                } else {
                    for v in lower_expr(expr, ctx, out) {
                        lowered.push(LowerArg::Scalar(v));
                    }
                }
            }
            ArgExpr::Array(arr_expr) => {
                if array_expr_is_slot(arr_expr, ctx) {
                    let v = lower_slot_array_expr(arr_expr, ctx, out);
                    lowered.push(LowerArg::SlotArrayHandle(v));
                } else {
                    for v in lower_array_expr(arr_expr, ctx, out) {
                        lowered.push(LowerArg::ArrayHandle(v));
                    }
                }
            }
        }
    }
    lowered
}

fn emit_f64_bin(
    op: F64Op,
    left: ValueId,
    right: ValueId,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let id = ctx.values.push(ScalarType::F64);
    out.push(Stmt::Def(id, Op::F64Binary { op, left, right }));
    id
}

pub(crate) fn lower_val(
    expr: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let vals = lower_expr(expr, ctx, out);
    assert_eq!(vals.len(), 1, "expected 1-leaf scalar expression");
    vals[0]
}

pub(crate) fn lower_expr(
    expr: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    match expr {
        ScalarExpr::Literal { ty, bits } => {
            let id = ctx.values.push(*ty);
            out.push(Stmt::Def(id, Op::ConstBits(*bits)));
            vec![id]
        }
        ScalarExpr::Bool(b) => vec![lower_bool_val(b, ctx, out)],
        ScalarExpr::EnumVariant {
            enum_id,
            tag,
            payload,
        } => {
            let EnumLayout::Flat {
                leaves,
                variant_field_slots,
                ..
            } = &ctx.tables.enum_layouts[enum_id.index()]
            else {
                unreachable!("flat enum expected in lower_expr");
            };
            let leaves = leaves.clone();
            let field_slots = variant_field_slots[usize::from(*tag)].clone();
            let tag_val = ctx.values.push(ScalarType::Int(IntegerType::U8));
            out.push(Stmt::Def(tag_val, Op::ConstBits(u64::from(*tag))));
            if leaves.len() == 1 {
                return vec![tag_val];
            }
            let mut result: Vec<Option<ValueId>> = vec![None; leaves.len()];
            result[0] = Some(tag_val);
            assert_eq!(payload.len(), field_slots.len());
            for (fexpr, slots) in payload.iter().zip(&field_slots) {
                let vals = lower_expr(fexpr, ctx, out);
                assert_eq!(vals.len(), slots.len());
                for (&slot_idx, val) in slots.iter().zip(vals) {
                    result[slot_idx] = Some(val);
                }
            }
            result
                .into_iter()
                .enumerate()
                .map(|(i, v)| match v {
                    Some(id) => id,
                    None => {
                        let z = ctx.values.push(leaves[i]);
                        out.push(Stmt::Def(z, Op::ConstBits(0)));
                        z
                    }
                })
                .collect()
        }
        ScalarExpr::StringLiteral(s) => {
            let idx = ctx.strings.intern(s);
            let id = ctx.values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(id, Op::ConstString(idx)));
            vec![id]
        }
        ScalarExpr::Var { var, ty } => {
            let slots = ctx.tables.var_slots(*var);
            let leaf_tys = leaf_scalar_types(*ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            assert_eq!(slots.len(), leaf_tys.len());
            slots
                .into_iter()
                .zip(leaf_tys)
                .map(|(slot, sty)| {
                    let id = ctx.values.push(sty);
                    out.push(Stmt::Def(id, Op::LoadVar(slot)));
                    id
                })
                .collect()
        }
        ScalarExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            let l = lower_val(left, ctx, out);
            let r = lower_val(right, ctx, out);
            let id = ctx.values.push(ScalarType::Int(*ty));
            out.push(Stmt::Def(
                id,
                Op::Binary {
                    op: *op,
                    ty: *ty,
                    left: l,
                    right: r,
                    overflow: OverflowCheck::Checked,
                },
            ));
            vec![id]
        }
        ScalarExpr::F64Binary { op, left, right } => {
            let l = lower_val(left, ctx, out);
            let r = lower_val(right, ctx, out);
            let id = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(
                id,
                Op::F64Binary {
                    op: *op,
                    left: l,
                    right: r,
                },
            ));
            vec![id]
        }
        ScalarExpr::F64Negate(inner) => {
            let v = lower_val(inner, ctx, out);
            let id = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::F64Negate(v)));
            vec![id]
        }
        ScalarExpr::Sqrt(inner) => {
            let v = lower_val(inner, ctx, out);
            let id = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::Sqrt(v)));
            vec![id]
        }
        ScalarExpr::ToF64 { from, value } => {
            let v = lower_val(value, ctx, out);
            let id = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(
                id,
                Op::ToF64 {
                    from: *from,
                    value: v,
                },
            ));
            vec![id]
        }
        ScalarExpr::RoundToI64 { rounding, value } => {
            let v = lower_val(value, ctx, out);
            let id = ctx.values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(
                id,
                Op::RoundToI64 {
                    rounding: *rounding,
                    value: v,
                },
            ));
            vec![id]
        }
        ScalarExpr::RoundToU8 { value } => {
            let v = lower_val(value, ctx, out);
            let id = ctx.values.push(ScalarType::Int(IntegerType::U8));
            out.push(Stmt::Def(id, Op::RoundToU8 { value: v }));
            vec![id]
        }
        ScalarExpr::Widen { to: _, value } => {
            vec![lower_val(value, ctx, out)]
        }
        ScalarExpr::ArrayGet {
            array,
            elem_ty,
            index,
        } => {
            let idx = lower_val(index, ctx, out);
            let slots = ctx.tables.array_slots(*array);
            let leaf_tys = leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            emit_array_gets(&slots, leaf_tys, idx, ctx, out)
        }
        ScalarExpr::ArrayLen { array } => {
            let id = ctx.values.push(ScalarType::Int(IntegerType::I64));
            match ctx.tables.lowered_array(*array) {
                LoweredArray::Flat(slots) => out.push(Stmt::Def(id, Op::ArrayLen(slots[0]))),
                LoweredArray::Slot(sarr, _) => out.push(Stmt::Def(id, Op::SlotArrayLen(sarr))),
            }
            vec![id]
        }
        ScalarExpr::StringConcat { left, right } => {
            let l = lower_val(left, ctx, out);
            let r = lower_val(right, ctx, out);
            let id = ctx.values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(id, Op::StringConcat { left: l, right: r }));
            vec![id]
        }
        ScalarExpr::StringLen(inner) => {
            let s = lower_val(inner, ctx, out);
            let id = ctx.values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(id, Op::StringLen(s)));
            vec![id]
        }
        ScalarExpr::ToString { ty, value } => {
            let v = lower_val(value, ctx, out);
            let fmt = match *ty {
                ToStringType::Scalar(s) => ToStringFmt::Scalar(s),
                ToStringType::Bool => ToStringFmt::Enum(ctx.bool_enum_table()),
                ToStringType::Enum(id) => {
                    ToStringFmt::Enum(u32::try_from(id.index()).expect("enum id fits u32"))
                }
            };
            let id = ctx.values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(id, Op::ToString { fmt, value: v }));
            vec![id]
        }
        ScalarExpr::RecordLit { record_id, fields } => {
            let layout = &ctx.tables.layouts[record_id.index()];
            let mut result: Vec<ValueId> = vec![ValueId::from_index(0); layout.leaves.len()];
            let mut filled = vec![false; layout.leaves.len()];
            for (field_idx, fexpr) in fields {
                let vals = lower_expr(fexpr, ctx, out);
                let (start, end) = layout.field_ranges[*field_idx];
                let (s, e) = (start as usize, end as usize);
                assert_eq!(vals.len(), e - s);
                result[s..e].copy_from_slice(&vals);
                filled[s..e].fill(true);
            }
            assert!(filled.iter().all(|&b| b), "all record fields initialized");
            result
        }
        ScalarExpr::RecordUpdate {
            record_id,
            base,
            updates,
        } => {
            let mut result = lower_expr(base, ctx, out);
            let layout = &ctx.tables.layouts[record_id.index()];
            for (field_idx, fexpr) in updates {
                let vals = lower_expr(fexpr, ctx, out);
                let (start, end) = layout.field_ranges[*field_idx];
                let (s, e) = (start as usize, end as usize);
                assert_eq!(vals.len(), e - s);
                result[s..e].copy_from_slice(&vals);
            }
            result
        }
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            field_ty,
        } => {
            if let Some((slot, offset)) = pure_slot_var_range(expr, ctx) {
                return emit_slot_get_flat(slot, offset, *field_ty, ctx, out);
            }
            if let Some((sarr, layout, index, offset)) = pure_slot_array_field_range(expr, ctx) {
                let idx = lower_val(index, ctx, out);
                return emit_slot_array_get_flat(
                    SlotArraySlice {
                        array: sarr,
                        layout,
                        idx,
                        base_off: offset,
                    },
                    *field_ty,
                    ctx,
                    out,
                );
            }
            if is_slot_type(base.ty(), ctx.tables.layouts, ctx.tables.enum_layouts) {
                let (base_slot, base_off) = lower_to_slot_ref(base, ctx, out);
                let (start, _) = field_range_u32(ctx.tables.layouts, *record_id, *field_index);
                return emit_slot_get_flat(base_slot, base_off + start, *field_ty, ctx, out);
            }
            if let Some((var, offset, leaf_tys)) =
                pure_var_field_range(expr, ctx.tables.layouts, ctx.tables.enum_layouts)
            {
                let slots = ctx.tables.var_slots(var);
                return slots[offset..offset + leaf_tys.len()]
                    .iter()
                    .copied()
                    .zip(leaf_tys)
                    .map(|(slot, sty)| {
                        let id = ctx.values.push(sty);
                        out.push(Stmt::Def(id, Op::LoadVar(slot)));
                        id
                    })
                    .collect();
            }
            if let Some((array, index, offset, leaf_tys)) =
                pure_array_field_range(expr, ctx.tables.layouts, ctx.tables.enum_layouts)
            {
                let idx = lower_val(index, ctx, out);
                let slots = ctx.tables.array_slots(array);
                return emit_array_gets(
                    &slots[offset..offset + leaf_tys.len()],
                    leaf_tys,
                    idx,
                    ctx,
                    out,
                );
            }
            let base_vals = lower_expr(base, ctx, out);
            let (start, end) = ctx.tables.layouts[record_id.index()].field_ranges[*field_index];
            base_vals[start as usize..end as usize].to_vec()
        }
        ScalarExpr::If {
            ty,
            cond,
            then_expr,
            else_expr,
        } => {
            let leaf_tys = leaf_scalar_types(*ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            let lowered_cond = lower_cond(cond, ctx, out);
            if leaf_tys.len() == 1 {
                let mut then_stmts = Vec::new();
                let then_result = lower_val(then_expr, ctx, &mut then_stmts);
                let mut else_stmts = Vec::new();
                let else_result = lower_val(else_expr, ctx, &mut else_stmts);
                let dst = ctx.values.push(leaf_tys[0]);
                out.push(Stmt::IfElse {
                    cond: lowered_cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                });
                vec![dst]
            } else {
                let tmp_vars: Vec<Var> = leaf_tys.iter().map(|&sty| ctx.frame.mint(sty)).collect();
                let mut then_stmts = Vec::new();
                let then_vals = lower_expr(then_expr, ctx, &mut then_stmts);
                for (&tv, val) in tmp_vars.iter().zip(then_vals) {
                    then_stmts.push(Stmt::StoreVar(tv, val));
                }
                let mut else_stmts = Vec::new();
                let else_vals = lower_expr(else_expr, ctx, &mut else_stmts);
                for (&tv, val) in tmp_vars.iter().zip(else_vals) {
                    else_stmts.push(Stmt::StoreVar(tv, val));
                }
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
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
        }
        ScalarExpr::Block { binds, tail } => {
            for (id, bty, val_expr) in binds {
                if is_slot_type(*bty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                    let b_words = type_word_count(*bty, ctx.tables.layouts, ctx.tables.enum_layouts);
                    let owned = ctx.frame.mint_slot(b_words);
                    lower_into_slot(val_expr, owned, 0, ctx, out);
                    ctx.match_slot_binds.insert(*id, (owned, 0));
                } else {
                    let vals = lower_expr(val_expr, ctx, out);
                    ctx.match_binds.insert(*id, vals);
                }
            }
            let res = lower_expr(tail, ctx, out);
            for (id, bty, _) in binds {
                if is_slot_type(*bty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                    ctx.match_slot_binds.remove(id);
                } else {
                    ctx.match_binds.remove(id);
                }
            }
            res
        }
        ScalarExpr::Call { func, ty, args } => {
            let lowered_args = lower_args(args, ctx, out);
            let leaf_tys = leaf_scalar_types(*ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            if leaf_tys.len() == 1 {
                let id = ctx.values.push(leaf_tys[0]);
                out.push(Stmt::Def(
                    id,
                    Op::Call {
                        func: *func,
                        args: lowered_args,
                    },
                ));
                vec![id]
            } else {
                let dsts: Vec<ValueId> = leaf_tys.iter().map(|&sty| ctx.values.push(sty)).collect();
                out.push(Stmt::CallMulti {
                    dsts: dsts.clone(),
                    func: *func,
                    args: lowered_args,
                });
                dsts
            }
        }
        ScalarExpr::MatchBind { id, .. } => ctx.match_binds[id].clone(),
        ScalarExpr::Match {
            enum_id,
            ty,
            scrutinee,
            arms,
        } => lower_match_expr_flat(*enum_id, *ty, scrutinee, arms, ctx, out),
        ScalarExpr::AffineBinary {
            op,
            left,
            right,
            ..
        } => {
            let l = lower_expr(left, ctx, out);
            let r = lower_expr(right, ctx, out);
            assert_eq!(l.len(), r.len());
            l.into_iter()
                .zip(r)
                .map(|(lv, rv)| emit_f64_bin(*op, lv, rv, ctx, out))
                .collect()
        }
        ScalarExpr::AffineScale {
            op,
            scalar_first,
            vec,
            scalar,
            ..
        } => {
            let (v, s) = if *scalar_first {
                let s = lower_val(scalar, ctx, out);
                let v = lower_expr(vec, ctx, out);
                (v, s)
            } else {
                let v = lower_expr(vec, ctx, out);
                let s = lower_val(scalar, ctx, out);
                (v, s)
            };
            v.into_iter()
                .map(|vi| {
                    let (left, right) = if *scalar_first { (s, vi) } else { (vi, s) };
                    emit_f64_bin(*op, left, right, ctx, out)
                })
                .collect()
        }
        ScalarExpr::AffineNegate { inner, .. } => {
            let v = lower_expr(inner, ctx, out);
            v.into_iter()
                .map(|vi| {
                    let id = ctx.values.push(ScalarType::F64);
                    out.push(Stmt::Def(id, Op::F64Negate(vi)));
                    id
                })
                .collect()
        }
        ScalarExpr::AffineDot { left, right } => {
            let l = lower_expr(left, ctx, out);
            let r = lower_expr(right, ctx, out);
            assert!(l.len() == r.len() && (l.len() == 2 || l.len() == 3));
            let mut acc = emit_f64_bin(F64Op::Mul, l[0], r[0], ctx, out);
            for (&lv, &rv) in l[1..].iter().zip(&r[1..]) {
                let prod = emit_f64_bin(F64Op::Mul, lv, rv, ctx, out);
                acc = emit_f64_bin(F64Op::Add, acc, prod, ctx, out);
            }
            vec![acc]
        }
        ScalarExpr::AffineCross { left, right, .. } => {
            let l = lower_expr(left, ctx, out);
            let r = lower_expr(right, ctx, out);
            assert_eq!(l.len(), 3);
            assert_eq!(r.len(), 3);
            let x1 = emit_f64_bin(F64Op::Mul, l[1], r[2], ctx, out);
            let x2 = emit_f64_bin(F64Op::Mul, l[2], r[1], ctx, out);
            let cx = emit_f64_bin(F64Op::Sub, x1, x2, ctx, out);
            let y1 = emit_f64_bin(F64Op::Mul, l[2], r[0], ctx, out);
            let y2 = emit_f64_bin(F64Op::Mul, l[0], r[2], ctx, out);
            let cy = emit_f64_bin(F64Op::Sub, y1, y2, ctx, out);
            let z1 = emit_f64_bin(F64Op::Mul, l[0], r[1], ctx, out);
            let z2 = emit_f64_bin(F64Op::Mul, l[1], r[0], ctx, out);
            let cz = emit_f64_bin(F64Op::Sub, z1, z2, ctx, out);
            vec![cx, cy, cz]
        }
        ScalarExpr::AffineNorm { inner } => {
            let v = lower_expr(inner, ctx, out);
            assert!(v.len() == 2 || v.len() == 3);
            let mut acc = emit_f64_bin(F64Op::Mul, v[0], v[0], ctx, out);
            for &vi in &v[1..] {
                let sq = emit_f64_bin(F64Op::Mul, vi, vi, ctx, out);
                acc = emit_f64_bin(F64Op::Add, acc, sq, ctx, out);
            }
            let res = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(res, Op::Sqrt(acc)));
            vec![res]
        }
    }
}
