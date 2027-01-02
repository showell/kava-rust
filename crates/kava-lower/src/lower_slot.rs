use kava_check::{ArgExpr, ArrayExpr, BoolExpr, ScalarExpr, ValueType, Var};
use kava_vocab::{Id, IntegerType, ScalarType};

use crate::cond::lower_cond;
use crate::layout::{
    is_slot_type, leaf_scalar_types, type_word_count, EnumLayout, RecordLayout,
};
use crate::lower_expr::{lower_args, lower_expr, lower_val};
use crate::{
    BoundsCheck, LowerArg, LowerCtx, LoweredArray, LoweredSlotVar, Op, SlotArrayLayout,
    SlotArrayRef, SlotRef, Stmt, ValueId,
};

pub(crate) fn bool_expr_contains_call(cond: &BoolExpr) -> bool {
    match cond {
        BoolExpr::Literal(_) => false,
        BoolExpr::Value(e) => expr_contains_call(e),
        BoolExpr::Compare { left, right, .. } => {
            expr_contains_call(left) || expr_contains_call(right)
        }
        BoolExpr::Not(inner) => bool_expr_contains_call(inner),
        BoolExpr::And(a, b) | BoolExpr::Or(a, b) => {
            bool_expr_contains_call(a) || bool_expr_contains_call(b)
        }
    }
}

pub(crate) fn expr_contains_call(expr: &ScalarExpr) -> bool {
    match expr {
        ScalarExpr::Literal { .. }
        | ScalarExpr::StringLiteral(_)
        | ScalarExpr::Var { .. }
        | ScalarExpr::MatchBind { .. }
        | ScalarExpr::ArrayLen { .. } => false,
        ScalarExpr::Call { .. } => true,
        ScalarExpr::Bool(b) => bool_expr_contains_call(b),
        ScalarExpr::EnumVariant { payload, .. } => payload.iter().any(expr_contains_call),
        ScalarExpr::Binary { left, right, .. }
        | ScalarExpr::F64Binary { left, right, .. }
        | ScalarExpr::StringConcat { left, right }
        | ScalarExpr::AffineBinary { left, right, .. }
        | ScalarExpr::AffineDot { left, right }
        | ScalarExpr::AffineCross { left, right, .. } => {
            expr_contains_call(left) || expr_contains_call(right)
        }
        ScalarExpr::F64Negate(e)
        | ScalarExpr::Sqrt(e)
        | ScalarExpr::ToF64 { value: e, .. }
        | ScalarExpr::RoundToI64 { value: e, .. }
        | ScalarExpr::RoundToU8 { value: e }
        | ScalarExpr::Widen { value: e, .. }
        | ScalarExpr::StringLen(e)
        | ScalarExpr::ToString { value: e, .. }
        | ScalarExpr::FieldGet { base: e, .. }
        | ScalarExpr::ArrayGet { index: e, .. }
        | ScalarExpr::AffineNegate { inner: e, .. }
        | ScalarExpr::AffineNorm { inner: e } => expr_contains_call(e),
        ScalarExpr::AffineScale { vec, scalar, .. } => {
            expr_contains_call(vec) || expr_contains_call(scalar)
        }
        ScalarExpr::RecordLit { fields, .. } => {
            fields.iter().any(|(_, e)| expr_contains_call(e))
        }
        ScalarExpr::RecordUpdate { base, updates, .. } => {
            expr_contains_call(base) || updates.iter().any(|(_, e)| expr_contains_call(e))
        }
        ScalarExpr::If {
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            bool_expr_contains_call(cond)
                || expr_contains_call(then_expr)
                || expr_contains_call(else_expr)
        }
        ScalarExpr::Block { binds, tail } => {
            binds.iter().any(|(_, _, e)| expr_contains_call(e)) || expr_contains_call(tail)
        }
        ScalarExpr::Match {
            scrutinee, arms, ..
        } => expr_contains_call(scrutinee) || arms.iter().any(|a| expr_contains_call(&a.value)),
    }
}

fn bool_expr_mentions_var(cond: &BoolExpr, target: Var) -> bool {
    match cond {
        BoolExpr::Literal(_) => false,
        BoolExpr::Value(e) => expr_mentions_var(e, target),
        BoolExpr::Compare { left, right, .. } => {
            expr_mentions_var(left, target) || expr_mentions_var(right, target)
        }
        BoolExpr::Not(inner) => bool_expr_mentions_var(inner, target),
        BoolExpr::And(a, b) | BoolExpr::Or(a, b) => {
            bool_expr_mentions_var(a, target) || bool_expr_mentions_var(b, target)
        }
    }
}

fn expr_mentions_var(expr: &ScalarExpr, target: Var) -> bool {
    match expr {
        ScalarExpr::Literal { .. }
        | ScalarExpr::StringLiteral(_)
        | ScalarExpr::MatchBind { .. }
        | ScalarExpr::ArrayLen { .. } => false,
        ScalarExpr::Var { var, .. } => *var == target,
        ScalarExpr::Bool(b) => bool_expr_mentions_var(b, target),
        ScalarExpr::EnumVariant { payload, .. } => {
            payload.iter().any(|e| expr_mentions_var(e, target))
        }
        ScalarExpr::Binary { left, right, .. }
        | ScalarExpr::F64Binary { left, right, .. }
        | ScalarExpr::StringConcat { left, right }
        | ScalarExpr::AffineBinary { left, right, .. }
        | ScalarExpr::AffineDot { left, right }
        | ScalarExpr::AffineCross { left, right, .. } => {
            expr_mentions_var(left, target) || expr_mentions_var(right, target)
        }
        ScalarExpr::F64Negate(e)
        | ScalarExpr::Sqrt(e)
        | ScalarExpr::ToF64 { value: e, .. }
        | ScalarExpr::RoundToI64 { value: e, .. }
        | ScalarExpr::RoundToU8 { value: e }
        | ScalarExpr::Widen { value: e, .. }
        | ScalarExpr::StringLen(e)
        | ScalarExpr::ToString { value: e, .. }
        | ScalarExpr::FieldGet { base: e, .. }
        | ScalarExpr::ArrayGet { index: e, .. }
        | ScalarExpr::AffineNegate { inner: e, .. }
        | ScalarExpr::AffineNorm { inner: e } => expr_mentions_var(e, target),
        ScalarExpr::AffineScale { vec, scalar, .. } => {
            expr_mentions_var(vec, target) || expr_mentions_var(scalar, target)
        }
        ScalarExpr::RecordLit { fields, .. } => {
            fields.iter().any(|(_, e)| expr_mentions_var(e, target))
        }
        ScalarExpr::RecordUpdate { base, updates, .. } => {
            expr_mentions_var(base, target)
                || updates.iter().any(|(_, e)| expr_mentions_var(e, target))
        }
        ScalarExpr::If {
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            bool_expr_mentions_var(cond, target)
                || expr_mentions_var(then_expr, target)
                || expr_mentions_var(else_expr, target)
        }
        ScalarExpr::Block { binds, tail } => {
            binds.iter().any(|(_, _, e)| expr_mentions_var(e, target))
                || expr_mentions_var(tail, target)
        }
        ScalarExpr::Match {
            scrutinee, arms, ..
        } => {
            expr_mentions_var(scrutinee, target)
                || arms.iter().any(|a| expr_mentions_var(&a.value, target))
        }
        ScalarExpr::Call { args, .. } => args.iter().any(|a| match a {
            ArgExpr::Scalar(e) => expr_mentions_var(e, target),
            ArgExpr::Array(arr) => array_expr_mentions_var(arr, target),
        }),
    }
}

fn array_expr_mentions_var(expr: &ArrayExpr, target: Var) -> bool {
    match expr {
        ArrayExpr::Ref(_) => false,
        ArrayExpr::If {
            cond,
            then_arr,
            else_arr,
        } => {
            bool_expr_mentions_var(cond, target)
                || array_expr_mentions_var(then_arr, target)
                || array_expr_mentions_var(else_arr, target)
        }
    }
}

/// True if evaluating `expr` could read `target` directly or (for a `Global`) via a callee.
pub(crate) fn expr_may_read_slot_var(expr: &ScalarExpr, target: Var) -> bool {
    expr_mentions_var(expr, target)
        || (matches!(target, Var::Global(_)) && expr_contains_call(expr))
}

/// Walks a chain of `FieldGet`s rooted at a `Slot`-tier `Var` or `MatchBind`,
/// returning `(slot_ref, word_offset)` if the root lives in a `Slot(N)`.
pub(crate) fn pure_slot_var_range(
    expr: &ScalarExpr,
    ctx: &LowerCtx<'_, '_>,
) -> Option<(SlotRef, u32)> {
    match expr {
        ScalarExpr::Var { var, ty } => {
            if !is_slot_type(*ty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                return None;
            }
            match ctx.tables.slot_var(*var) {
                LoweredSlotVar::Slot(s) => Some((s, 0)),
                LoweredSlotVar::Flat => None,
            }
        }
        ScalarExpr::MatchBind { id, ty } => {
            if !is_slot_type(*ty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                return None;
            }
            ctx.match_slot_binds.get(id).copied()
        }
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            ..
        } => {
            let (slot, base_off) = pure_slot_var_range(base, ctx)?;
            let (start, _) = ctx.tables.layouts[record_id.index()].field_ranges[*field_index];
            Some((slot, base_off + start))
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
        | ScalarExpr::Match { .. }
        | ScalarExpr::AffineBinary { .. }
        | ScalarExpr::AffineScale { .. }
        | ScalarExpr::AffineNegate { .. }
        | ScalarExpr::AffineDot { .. }
        | ScalarExpr::AffineCross { .. }
        | ScalarExpr::AffineNorm { .. } => None,
    }
}

/// Walks a chain of `FieldGet`s rooted at a `SlotArray` `ArrayGet`, returning
/// `(slot_array_ref, layout, index_expr, word_offset)`.
pub(crate) fn pure_slot_array_field_range<'a>(
    expr: &'a ScalarExpr,
    ctx: &LowerCtx<'_, '_>,
) -> Option<(SlotArrayRef, SlotArrayLayout, &'a ScalarExpr, u32)> {
    match expr {
        ScalarExpr::ArrayGet {
            array,
            elem_ty,
            index,
        } => {
            if !is_slot_type(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                return None;
            }
            match ctx.tables.lowered_array(*array) {
                LoweredArray::Slot(sarr, layout) => Some((sarr, layout, index.as_ref(), 0)),
                LoweredArray::Flat(_) => None,
            }
        }
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            ..
        } => {
            let (sarr, layout, index, base_off) = pure_slot_array_field_range(base, ctx)?;
            let (start, _) = ctx.tables.layouts[record_id.index()].field_ranges[*field_index];
            Some((sarr, layout, index, base_off + start))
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

pub(crate) fn emit_slot_get_flat(
    src: SlotRef,
    base_off: u32,
    ty: ValueType,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    let leaf_tys = leaf_scalar_types(ty, ctx.tables.layouts, ctx.tables.enum_layouts);
    leaf_tys
        .into_iter()
        .enumerate()
        .map(|(i, sty)| {
            let id = ctx.values.push(sty);
            out.push(Stmt::Def(
                id,
                Op::SlotGetWord {
                    src,
                    offset: base_off + u32::try_from(i).expect("leaf offset fits u32"),
                    ty: sty,
                },
            ));
            id
        })
        .collect()
}

pub(crate) struct SlotArraySlice {
    pub(crate) array: SlotArrayRef,
    pub(crate) layout: SlotArrayLayout,
    pub(crate) idx: ValueId,
    pub(crate) base_off: u32,
}

pub(crate) fn emit_slot_array_get_flat(
    slice: SlotArraySlice,
    ty: ValueType,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    let leaf_tys = leaf_scalar_types(ty, ctx.tables.layouts, ctx.tables.enum_layouts);
    leaf_tys
        .into_iter()
        .enumerate()
        .map(|(i, sty)| {
            let id = ctx.values.push(sty);
            out.push(Stmt::Def(
                id,
                Op::SlotArrayGetWord {
                    array: slice.array,
                    layout: slice.layout,
                    index: slice.idx,
                    word_offset: slice.base_off + u32::try_from(i).expect("leaf offset fits u32"),
                    ty: sty,
                    bounds: if i == 0 {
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

pub(crate) fn emit_slot_set_flat(
    dst: SlotRef,
    base_off: u32,
    vals: &[ValueId],
    out: &mut Vec<Stmt>,
) {
    for (i, &val) in vals.iter().enumerate() {
        out.push(Stmt::SlotSetWord {
            dst,
            offset: base_off + u32::try_from(i).expect("leaf offset fits u32"),
            value: val,
        });
    }
}

pub(crate) fn lower_slot_array_expr(
    expr: &ArrayExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let ptr_ty = ScalarType::Int(IntegerType::U64);
    match expr {
        ArrayExpr::Ref(r) => {
            let LoweredArray::Slot(sarr, _) = ctx.tables.lowered_array(*r) else {
                unreachable!("expected slot array");
            };
            let id = ctx.values.push(ptr_ty);
            out.push(Stmt::Def(id, Op::SlotArrayHandle(sarr)));
            id
        }
        ArrayExpr::If {
            cond,
            then_arr,
            else_arr,
        } => {
            let lowered_cond = lower_cond(cond, ctx, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_slot_array_expr(then_arr, ctx, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_slot_array_expr(else_arr, ctx, &mut else_stmts);
            let dst = ctx.values.push(ptr_ty);
            out.push(Stmt::IfElse {
                cond: lowered_cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            });
            dst
        }
    }
}

pub(crate) fn array_expr_is_slot(expr: &ArrayExpr, ctx: &LowerCtx<'_, '_>) -> bool {
    match expr {
        ArrayExpr::Ref(r) => matches!(ctx.tables.lowered_array(*r), LoweredArray::Slot(_, _)),
        ArrayExpr::If { then_arr, .. } => array_expr_is_slot(then_arr, ctx),
    }
}

/// Lowers a `Slot`-tier expression directly into `dst[dst_off..dst_off+words]`.
/// Caller guarantees `dst` does not alias any read performed while evaluating `expr`.
pub(crate) fn lower_into_slot(
    expr: &ScalarExpr,
    dst: SlotRef,
    dst_off: u32,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) {
    let ty = expr.ty();
    let words = type_word_count(ty, ctx.tables.layouts, ctx.tables.enum_layouts);
    debug_assert!(is_slot_type(ty, ctx.tables.layouts, ctx.tables.enum_layouts));

    match expr {
        ScalarExpr::Var { var, .. } => {
            let LoweredSlotVar::Slot(src) = ctx.tables.slot_var(*var) else {
                unreachable!("slot var expected");
            };
            if src != dst || dst_off != 0 {
                out.push(Stmt::SlotCopy {
                    dst,
                    dst_off,
                    src,
                    src_off: 0,
                    len: words,
                });
            }
        }
        ScalarExpr::MatchBind { id, .. } => {
            let (src, src_off) = ctx.match_slot_binds[id];
            if src != dst || src_off != dst_off {
                out.push(Stmt::SlotCopy {
                    dst,
                    dst_off,
                    src,
                    src_off,
                    len: words,
                });
            }
        }
        ScalarExpr::RecordLit { record_id, fields } => {
            let field_ranges = ctx.tables.layouts[record_id.index()].field_ranges.clone();
            for (field_idx, fexpr) in fields {
                let (f_start, _) = field_ranges[*field_idx];
                let fty = fexpr.ty();
                if is_slot_type(fty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                    lower_into_slot(fexpr, dst, dst_off + f_start, ctx, out);
                } else {
                    let vals = lower_expr(fexpr, ctx, out);
                    emit_slot_set_flat(dst, dst_off + f_start, &vals, out);
                }
            }
        }
        ScalarExpr::RecordUpdate {
            record_id,
            base,
            updates,
        } => {
            lower_into_slot(base, dst, dst_off, ctx, out);
            let field_ranges = ctx.tables.layouts[record_id.index()].field_ranges.clone();
            for (field_idx, fexpr) in updates {
                let (f_start, _) = field_ranges[*field_idx];
                let fty = fexpr.ty();
                if is_slot_type(fty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                    lower_into_slot(fexpr, dst, dst_off + f_start, ctx, out);
                } else {
                    let vals = lower_expr(fexpr, ctx, out);
                    emit_slot_set_flat(dst, dst_off + f_start, &vals, out);
                }
            }
        }
        ScalarExpr::EnumVariant {
            enum_id,
            tag,
            payload,
        } => {
            let u8_ty = ScalarType::Int(IntegerType::U8);
            let tag_val = ctx.values.push(u8_ty);
            out.push(Stmt::Def(tag_val, Op::ConstBits(u64::from(*tag))));
            out.push(Stmt::SlotSetWord {
                dst,
                offset: dst_off,
                value: tag_val,
            });
            let EnumLayout::Slot {
                word_count,
                variant_field_ranges,
                ..
            } = &ctx.tables.enum_layouts[enum_id.index()]
            else {
                unreachable!("slot enum expected");
            };
            let total_words = *word_count;
            let ranges = variant_field_ranges[*tag as usize].clone();
            let mut payload_end: u32 = 1;
            for (fexpr, (f_start, f_end)) in payload.iter().zip(ranges) {
                let fty = fexpr.ty();
                if is_slot_type(fty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                    lower_into_slot(fexpr, dst, dst_off + f_start, ctx, out);
                } else {
                    let vals = lower_expr(fexpr, ctx, out);
                    emit_slot_set_flat(dst, dst_off + f_start, &vals, out);
                }
                payload_end = f_end;
            }
            if payload_end < total_words {
                out.push(Stmt::SlotZero {
                    dst,
                    offset: dst_off + payload_end,
                    len: total_words - payload_end,
                });
            }
        }
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            ..
        } => {
            if let Some((src, src_off)) = pure_slot_var_range(expr, ctx) {
                if src != dst || src_off != dst_off {
                    out.push(Stmt::SlotCopy {
                        dst,
                        dst_off,
                        src,
                        src_off,
                        len: words,
                    });
                }
                return;
            }
            if let Some((sarr, layout, index, src_off)) = pure_slot_array_field_range(expr, ctx) {
                let idx = lower_val(index, ctx, out);
                out.push(Stmt::SlotArrayGet {
                    array: sarr,
                    layout,
                    index: idx,
                    src_off,
                    dst,
                    dst_off,
                    len: words,
                    bounds: BoundsCheck::Checked,
                });
                return;
            }
            let (base_slot, base_off) = lower_to_slot_ref(base, ctx, out);
            let (f_start, _) = ctx.tables.layouts[record_id.index()].field_ranges[*field_index];
            out.push(Stmt::SlotCopy {
                dst,
                dst_off,
                src: base_slot,
                src_off: base_off + f_start,
                len: words,
            });
        }
        ScalarExpr::ArrayGet { array, index, .. } => {
            let idx = lower_val(index, ctx, out);
            let LoweredArray::Slot(sarr, layout) = ctx.tables.lowered_array(*array) else {
                unreachable!("slot array expected");
            };
            out.push(Stmt::SlotArrayGet {
                array: sarr,
                layout,
                index: idx,
                src_off: 0,
                dst,
                dst_off,
                len: layout.elem_words,
                bounds: BoundsCheck::Checked,
            });
        }
        ScalarExpr::If {
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            let lowered_cond = lower_cond(cond, ctx, out);
            let mut then_stmts = Vec::new();
            lower_into_slot(then_expr, dst, dst_off, ctx, &mut then_stmts);
            let mut else_stmts = Vec::new();
            lower_into_slot(else_expr, dst, dst_off, ctx, &mut else_stmts);
            out.push(Stmt::IfStmt {
                cond: lowered_cond,
                then_stmts,
                else_stmts,
            });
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
            lower_into_slot(tail, dst, dst_off, ctx, out);
            for (id, bty, _) in binds {
                if is_slot_type(*bty, ctx.tables.layouts, ctx.tables.enum_layouts) {
                    ctx.match_slot_binds.remove(id);
                } else {
                    ctx.match_binds.remove(id);
                }
            }
        }
        ScalarExpr::Match {
            enum_id,
            scrutinee,
            arms,
            ..
        } => {
            crate::lower_match::lower_match_expr_slot(
                *enum_id,
                scrutinee,
                arms,
                (dst, dst_off),
                ctx,
                out,
            );
        }
        ScalarExpr::Call { func, args, .. } => {
            let lowered_args = lower_args(args, ctx, out);
            let dst_aliased = lowered_args.iter().any(|a| {
                matches!(a, LowerArg::Slot { slot, .. } if *slot == dst)
            });
            if dst_aliased {
                let tmp = ctx.frame.mint_slot(words);
                out.push(Stmt::CallSlot {
                    func: *func,
                    args: lowered_args,
                    ret_dst: tmp,
                    ret_dst_off: 0,
                });
                out.push(Stmt::SlotCopy {
                    dst,
                    dst_off,
                    src: tmp,
                    src_off: 0,
                    len: words,
                });
            } else {
                out.push(Stmt::CallSlot {
                    func: *func,
                    args: lowered_args,
                    ret_dst: dst,
                    ret_dst_off: dst_off,
                });
            }
        }
        ScalarExpr::Literal { .. }
        | ScalarExpr::Bool(_)
        | ScalarExpr::StringLiteral(_)
        | ScalarExpr::Binary { .. }
        | ScalarExpr::F64Binary { .. }
        | ScalarExpr::F64Negate(_)
        | ScalarExpr::Sqrt(_)
        | ScalarExpr::ToF64 { .. }
        | ScalarExpr::RoundToI64 { .. }
        | ScalarExpr::RoundToU8 { .. }
        | ScalarExpr::Widen { .. }
        | ScalarExpr::ArrayLen { .. }
        | ScalarExpr::StringConcat { .. }
        | ScalarExpr::StringLen(_)
        | ScalarExpr::ToString { .. }
        | ScalarExpr::AffineBinary { .. }
        | ScalarExpr::AffineScale { .. }
        | ScalarExpr::AffineNegate { .. }
        | ScalarExpr::AffineDot { .. }
        | ScalarExpr::AffineCross { .. }
        | ScalarExpr::AffineNorm { .. } => {
            let vals = lower_expr(expr, ctx, out);
            emit_slot_set_flat(dst, dst_off, &vals, out);
        }
    }
}

/// Returns `(slot, offset)` for a `Slot`-tier expression without copying when it
/// already resides in a `SlotRef` (`Var`, `MatchBind`, or chained `FieldGet`).
pub(crate) fn lower_to_slot_ref(
    expr: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> (SlotRef, u32) {
    if let Some((slot, off)) = pure_slot_var_range(expr, ctx) {
        return (slot, off);
    }
    let words = type_word_count(expr.ty(), ctx.tables.layouts, ctx.tables.enum_layouts);
    let tmp = ctx.frame.mint_slot(words);
    lower_into_slot(expr, tmp, 0, ctx, out);
    (tmp, 0)
}

/// Materializes a `Slot`-tier expression into an owned fresh `Slot` if it is a
/// `SlotRef::Global` or mutable `Local` (used for `Match` scrutinees so arm
/// mutations cannot clobber extracted fields).
pub(crate) fn lower_to_owned_slot_ref(
    expr: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> (SlotRef, u32) {
    if let Some((slot, off)) = pure_slot_var_range(expr, ctx) {
        if matches!(slot, SlotRef::Param(_)) {
            return (slot, off);
        }
    }
    let words = type_word_count(expr.ty(), ctx.tables.layouts, ctx.tables.enum_layouts);
    let tmp = ctx.frame.mint_slot(words);
    lower_into_slot(expr, tmp, 0, ctx, out);
    (tmp, 0)
}

/// Helper used by `lower_expr` for `FieldGet` when the base is a flat record or
/// a slot record and the result is a flat `<= 16`-leaf type.
pub(crate) fn field_range_u32(layouts: &[RecordLayout], record_id: kava_check::RecordId, field_index: usize) -> (u32, u32) {
    layouts[record_id.index()].field_ranges[field_index]
}
