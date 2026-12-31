use kava_check::{BoolExpr, ScalarExpr, ValueType};
use kava_vocab::{Id, IntegerType, Relation, ScalarType};

use crate::{lower_expr, lower_val, Cond, LowerCtx, Op, Stmt, ValueId};

fn is_compound_eq(ty: ValueType, ctx: &LowerCtx<'_, '_>) -> bool {
    match ty {
        ValueType::Record(_) => true,
        ValueType::Enum(id) => ctx.tables.enums[id.index()].has_payload(),
        ValueType::Scalar(_) | ValueType::String => false,
    }
}

fn emit_cond_as_u8(cond: Cond, ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let one = ctx.values.push(u8_ty);
    let zero = ctx.values.push(u8_ty);
    let dst = ctx.values.push(u8_ty);
    out.push(Stmt::IfElse {
        cond,
        then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
        then_result: one,
        else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
        else_result: zero,
        dst,
    });
    dst
}

fn emit_u8_nonzero_cond(val: ValueId, ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) -> Cond {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let zero = ctx.values.push(u8_ty);
    out.push(Stmt::Def(zero, Op::ConstBits(0)));
    Cond::Compare {
        rel: Relation::NotEqual,
        ty: u8_ty,
        left: val,
        right: zero,
    }
}

fn lower_value_eq_cond(
    ty: ValueType,
    equal: bool,
    lvals: &[ValueId],
    rvals: &[ValueId],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    let rel = if equal {
        Relation::Equal
    } else {
        Relation::NotEqual
    };
    match ty {
        ValueType::Scalar(sty) => Cond::Compare {
            rel,
            ty: sty,
            left: lvals[0],
            right: rvals[0],
        },
        ValueType::String => Cond::StringEq {
            equal,
            left: lvals[0],
            right: rvals[0],
        },
        ValueType::Enum(id) => {
            if !ctx.tables.enums[id.index()].has_payload() {
                Cond::Compare {
                    rel,
                    ty: ScalarType::Int(IntegerType::U8),
                    left: lvals[0],
                    right: rvals[0],
                }
            } else {
                let val = lower_value_eq_val(ty, equal, lvals, rvals, ctx, out);
                emit_u8_nonzero_cond(val, ctx, out)
            }
        }
        ValueType::Record(id) => {
            if ctx.tables.records[id.index()].fields.len() == 1 {
                let fty = ctx.tables.records[id.index()].fields[0].ty;
                lower_value_eq_cond(fty, equal, lvals, rvals, ctx, out)
            } else {
                let val = lower_value_eq_val(ty, equal, lvals, rvals, ctx, out);
                emit_u8_nonzero_cond(val, ctx, out)
            }
        }
    }
}

fn lower_fields_eq_val(
    equal: bool,
    fields: &[(ValueType, Vec<ValueId>, Vec<ValueId>)],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let Some(((last_ty, last_l, last_r), init)) = fields.split_last() else {
        let val = ctx.values.push(u8_ty);
        out.push(Stmt::Def(val, Op::ConstBits(u64::from(equal))));
        return val;
    };
    let mut cur_stmts = Vec::new();
    let mut cur_val = lower_value_eq_val(*last_ty, equal, last_l, last_r, ctx, &mut cur_stmts);
    for (fty, fl, fr) in init.iter().rev() {
        let mut head_stmts = Vec::new();
        let cond = lower_value_eq_cond(*fty, equal, fl, fr, ctx, &mut head_stmts);
        let dst = ctx.values.push(u8_ty);
        let rest_stmts = std::mem::take(&mut cur_stmts);
        if equal {
            let zero = ctx.values.push(u8_ty);
            head_stmts.push(Stmt::IfElse {
                cond,
                then_stmts: rest_stmts,
                then_result: cur_val,
                else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                else_result: zero,
                dst,
            });
        } else {
            let one = ctx.values.push(u8_ty);
            head_stmts.push(Stmt::IfElse {
                cond,
                then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                then_result: one,
                else_stmts: rest_stmts,
                else_result: cur_val,
                dst,
            });
        }
        cur_stmts = head_stmts;
        cur_val = dst;
    }
    out.extend(cur_stmts);
    cur_val
}

fn lower_value_eq_val(
    ty: ValueType,
    equal: bool,
    lvals: &[ValueId],
    rvals: &[ValueId],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    match ty {
        ValueType::Scalar(_) | ValueType::String => {
            let cond = lower_value_eq_cond(ty, equal, lvals, rvals, ctx, out);
            emit_cond_as_u8(cond, ctx, out)
        }
        ValueType::Record(record_id) => {
            let def = &ctx.tables.records[record_id.index()];
            let layout = &ctx.tables.layouts[record_id.index()];
            let fields: Vec<(ValueType, Vec<ValueId>, Vec<ValueId>)> = def
                .fields
                .iter()
                .zip(&layout.field_ranges)
                .map(|(f, &(start, end))| (f.ty, lvals[start..end].to_vec(), rvals[start..end].to_vec()))
                .collect();
            lower_fields_eq_val(equal, &fields, ctx, out)
        }
        ValueType::Enum(enum_id) => {
            let def = &ctx.tables.enums[enum_id.index()];
            if !def.has_payload() {
                let cond = lower_value_eq_cond(ty, equal, lvals, rvals, ctx, out);
                return emit_cond_as_u8(cond, ctx, out);
            }
            let u8_ty = ScalarType::Int(IntegerType::U8);
            let layout = &ctx.tables.enum_layouts[enum_id.index()];
            let l_tag = lvals[0];
            let r_tag = rvals[0];

            let mut variant_branches: Vec<(Vec<Stmt>, ValueId)> =
                Vec::with_capacity(def.variants.len());
            for (tag, vdef) in def.variants.iter().enumerate() {
                let field_slots = &layout.variant_field_slots[tag];
                let fields: Vec<(ValueType, Vec<ValueId>, Vec<ValueId>)> = vdef
                    .fields
                    .iter()
                    .zip(field_slots)
                    .map(|(&fty, slots)| {
                        let fl: Vec<ValueId> = slots.iter().map(|&s| lvals[s]).collect();
                        let fr: Vec<ValueId> = slots.iter().map(|&s| rvals[s]).collect();
                        (fty, fl, fr)
                    })
                    .collect();
                let mut v_stmts = Vec::new();
                let v_val = lower_fields_eq_val(equal, &fields, ctx, &mut v_stmts);
                variant_branches.push((v_stmts, v_val));
            }

            let Some((mut same_stmts, mut same_val)) = variant_branches.pop() else {
                let val = ctx.values.push(u8_ty);
                out.push(Stmt::Def(val, Op::ConstBits(u64::from(equal))));
                return val;
            };
            if variant_branches.is_empty() {
                out.extend(same_stmts);
                return same_val;
            }
            for (tag, (v_stmts, v_val)) in variant_branches.into_iter().enumerate().rev() {
                let tag_c = ctx.values.push(u8_ty);
                let dst = ctx.values.push(u8_ty);
                let if_else = Stmt::IfElse {
                    cond: Cond::Compare {
                        rel: Relation::Equal,
                        ty: u8_ty,
                        left: l_tag,
                        right: tag_c,
                    },
                    then_stmts: v_stmts,
                    then_result: v_val,
                    else_stmts: same_stmts,
                    else_result: same_val,
                    dst,
                };
                same_stmts = vec![Stmt::Def(tag_c, Op::ConstBits(tag as u64)), if_else];
                same_val = dst;
            }

            let mismatch = ctx.values.push(u8_ty);
            let dst = ctx.values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: l_tag,
                    right: r_tag,
                },
                then_stmts: same_stmts,
                then_result: same_val,
                else_stmts: vec![Stmt::Def(mismatch, Op::ConstBits(u64::from(!equal)))],
                else_result: mismatch,
                dst,
            });
            dst
        }
    }
}

fn lower_compound_eq_val(
    ty: ValueType,
    equal: bool,
    left: &ScalarExpr,
    right: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let lvals = lower_expr(left, ctx, out);
    let rvals = lower_expr(right, ctx, out);
    lower_value_eq_val(ty, equal, &lvals, &rvals, ctx, out)
}

fn lower_compound_cond(
    ty: ValueType,
    equal: bool,
    left: &ScalarExpr,
    right: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    let lvals = lower_expr(left, ctx, out);
    let rvals = lower_expr(right, ctx, out);
    lower_value_eq_cond(ty, equal, &lvals, &rvals, ctx, out)
}

fn lower_bool_val(cond: &BoolExpr, ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    match cond {
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            if is_compound_eq(*ty, ctx) {
                lower_compound_eq_val(*ty, *rel == Relation::Equal, left, right, ctx, out)
            } else {
                let c = lower_cond(cond, ctx, out);
                emit_cond_as_u8(c, ctx, out)
            }
        }
        BoolExpr::Not(inner) => {
            if let BoolExpr::Compare {
                rel,
                ty,
                left,
                right,
            } = inner.as_ref()
            {
                if is_compound_eq(*ty, ctx) {
                    return lower_compound_eq_val(
                        *ty,
                        *rel == Relation::NotEqual,
                        left,
                        right,
                        ctx,
                        out,
                    );
                }
            }
            let c = lower_cond(inner, ctx, out);
            let zero = ctx.values.push(u8_ty);
            let one = ctx.values.push(u8_ty);
            let dst = ctx.values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                then_result: zero,
                else_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                else_result: one,
                dst,
            });
            dst
        }
        BoolExpr::And(lhs, rhs) => {
            let c = lower_cond(lhs, ctx, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_bool_val(rhs, ctx, &mut then_stmts);
            let zero = ctx.values.push(u8_ty);
            let dst = ctx.values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts,
                then_result,
                else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                else_result: zero,
                dst,
            });
            dst
        }
        BoolExpr::Or(lhs, rhs) => {
            let c = lower_cond(lhs, ctx, out);
            let one = ctx.values.push(u8_ty);
            let mut else_stmts = Vec::new();
            let else_result = lower_bool_val(rhs, ctx, &mut else_stmts);
            let dst = ctx.values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                then_result: one,
                else_stmts,
                else_result,
                dst,
            });
            dst
        }
    }
}

pub(crate) fn lower_cond(
    cond: &BoolExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    match cond {
        BoolExpr::Compare {
            rel,
            ty: ValueType::Record(record_id),
            left,
            right,
        } => lower_compound_cond(
            ValueType::Record(*record_id),
            *rel == Relation::Equal,
            left,
            right,
            ctx,
            out,
        ),
        BoolExpr::Compare {
            rel,
            ty: ValueType::String,
            left,
            right,
        } => Cond::StringEq {
            equal: *rel == Relation::Equal,
            left: lower_val(left, ctx, out),
            right: lower_val(right, ctx, out),
        },
        BoolExpr::Compare {
            rel,
            ty: ValueType::Scalar(ty),
            left,
            right,
        } => Cond::Compare {
            rel: *rel,
            ty: *ty,
            left: lower_val(left, ctx, out),
            right: lower_val(right, ctx, out),
        },
        BoolExpr::Compare {
            rel,
            ty: ValueType::Enum(id),
            left,
            right,
        } => {
            if ctx.tables.enums[id.index()].has_payload() {
                lower_compound_cond(
                    ValueType::Enum(*id),
                    *rel == Relation::Equal,
                    left,
                    right,
                    ctx,
                    out,
                )
            } else {
                Cond::Compare {
                    rel: *rel,
                    ty: ScalarType::Int(IntegerType::U8),
                    left: lower_val(left, ctx, out),
                    right: lower_val(right, ctx, out),
                }
            }
        }
        BoolExpr::Not(inner) => match inner.as_ref() {
            BoolExpr::Compare {
                rel,
                ty: ValueType::Record(record_id),
                left,
                right,
            } => lower_compound_cond(
                ValueType::Record(*record_id),
                *rel == Relation::NotEqual,
                left,
                right,
                ctx,
                out,
            ),
            BoolExpr::Compare {
                rel,
                ty: ValueType::String,
                left,
                right,
            } => Cond::StringEq {
                equal: *rel == Relation::NotEqual,
                left: lower_val(left, ctx, out),
                right: lower_val(right, ctx, out),
            },
            BoolExpr::Compare {
                rel,
                ty: ValueType::Scalar(ScalarType::Int(it)),
                left,
                right,
            } => Cond::Compare {
                rel: rel.invert(),
                ty: ScalarType::Int(*it),
                left: lower_val(left, ctx, out),
                right: lower_val(right, ctx, out),
            },
            BoolExpr::Compare {
                rel,
                ty: ValueType::Enum(id),
                left,
                right,
            } => {
                if ctx.tables.enums[id.index()].has_payload() {
                    lower_compound_cond(
                        ValueType::Enum(*id),
                        *rel == Relation::NotEqual,
                        left,
                        right,
                        ctx,
                        out,
                    )
                } else {
                    Cond::Compare {
                        rel: rel.invert(),
                        ty: ScalarType::Int(IntegerType::U8),
                        left: lower_val(left, ctx, out),
                        right: lower_val(right, ctx, out),
                    }
                }
            }
            BoolExpr::Compare {
                ty: ValueType::Scalar(ScalarType::F64),
                ..
            }
            | BoolExpr::Not(_)
            | BoolExpr::And(_, _)
            | BoolExpr::Or(_, _) => {
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let val = lower_bool_val(inner, ctx, out);
                let zero = ctx.values.push(u8_ty);
                out.push(Stmt::Def(zero, Op::ConstBits(0)));
                Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: val,
                    right: zero,
                }
            }
        },
        BoolExpr::And(_, _) | BoolExpr::Or(_, _) => {
            let val = lower_bool_val(cond, ctx, out);
            emit_u8_nonzero_cond(val, ctx, out)
        }
    }
}
