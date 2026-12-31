use kava_check::{BoolExpr, RecordId, ScalarExpr, ValueType};
use kava_vocab::{Id, IntegerType, Relation, ScalarType};

use crate::{lower_expr, lower_val, Cond, LowerCtx, Op, Stmt, ValueFmt, ValueId};

fn leaf_eq_cond(fmt: ValueFmt, equal: bool, left: ValueId, right: ValueId) -> Cond {
    match fmt {
        ValueFmt::String => Cond::StringEq { equal, left, right },
        ValueFmt::Scalar(_) | ValueFmt::Enum(_) => Cond::Compare {
            rel: if equal {
                Relation::Equal
            } else {
                Relation::NotEqual
            },
            ty: fmt.scalar_type(),
            left,
            right,
        },
    }
}

fn lower_record_eq_val(
    equal: bool,
    record_id: RecordId,
    left: &ScalarExpr,
    right: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let lvals = lower_expr(left, ctx, out);
    let rvals = lower_expr(right, ctx, out);
    let leaves = &ctx.tables.layouts[record_id.index()].leaves;
    debug_assert_eq!(lvals.len(), leaves.len());
    debug_assert_eq!(rvals.len(), leaves.len());
    let u8_ty = ScalarType::Int(IntegerType::U8);

    let mut cur_stmts = Vec::new();
    let mut cur_val = ValueId::from_index(0);
    for idx in (0..leaves.len()).rev() {
        let cond = leaf_eq_cond(leaves[idx], equal, lvals[idx], rvals[idx]);
        let dst = ctx.values.push(u8_ty);
        if idx == leaves.len() - 1 {
            let one = ctx.values.push(u8_ty);
            let zero = ctx.values.push(u8_ty);
            cur_stmts = vec![Stmt::IfElse {
                cond,
                then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                then_result: one,
                else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                else_result: zero,
                dst,
            }];
            cur_val = dst;
        } else if equal {
            let zero = ctx.values.push(u8_ty);
            let rest_stmts = std::mem::take(&mut cur_stmts);
            cur_stmts = vec![Stmt::IfElse {
                cond,
                then_stmts: rest_stmts,
                then_result: cur_val,
                else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                else_result: zero,
                dst,
            }];
            cur_val = dst;
        } else {
            let one = ctx.values.push(u8_ty);
            let rest_stmts = std::mem::take(&mut cur_stmts);
            cur_stmts = vec![Stmt::IfElse {
                cond,
                then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                then_result: one,
                else_stmts: rest_stmts,
                else_result: cur_val,
                dst,
            }];
            cur_val = dst;
        }
    }
    out.extend(cur_stmts);
    cur_val
}

fn lower_bool_val(cond: &BoolExpr, ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    match cond {
        BoolExpr::Compare {
            rel,
            ty: ValueType::Record(record_id),
            left,
            right,
        } => lower_record_eq_val(*rel == Relation::Equal, *record_id, left, right, ctx, out),
        BoolExpr::Compare { .. } => {
            let c = lower_cond(cond, ctx, out);
            let one = ctx.values.push(u8_ty);
            let zero = ctx.values.push(u8_ty);
            let dst = ctx.values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                then_result: one,
                else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                else_result: zero,
                dst,
            });
            dst
        }
        BoolExpr::Not(inner) => {
            if let BoolExpr::Compare {
                rel,
                ty: ValueType::Record(record_id),
                left,
                right,
            } = inner.as_ref()
            {
                return lower_record_eq_val(
                    *rel == Relation::NotEqual,
                    *record_id,
                    left,
                    right,
                    ctx,
                    out,
                );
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

fn lower_record_cond(
    equal: bool,
    record_id: RecordId,
    left: &ScalarExpr,
    right: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    let leaves = &ctx.tables.layouts[record_id.index()].leaves;
    if leaves.len() == 1 {
        let l = lower_expr(left, ctx, out)[0];
        let r = lower_expr(right, ctx, out)[0];
        leaf_eq_cond(leaves[0], equal, l, r)
    } else {
        let u8_ty = ScalarType::Int(IntegerType::U8);
        let val = lower_record_eq_val(equal, record_id, left, right, ctx, out);
        let zero = ctx.values.push(u8_ty);
        out.push(Stmt::Def(zero, Op::ConstBits(0)));
        Cond::Compare {
            rel: Relation::NotEqual,
            ty: u8_ty,
            left: val,
            right: zero,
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
        } => lower_record_cond(*rel == Relation::Equal, *record_id, left, right, ctx, out),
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
            ty: ValueType::Enum(_),
            left,
            right,
        } => Cond::Compare {
            rel: *rel,
            ty: ScalarType::Int(IntegerType::U8),
            left: lower_val(left, ctx, out),
            right: lower_val(right, ctx, out),
        },
        BoolExpr::Not(inner) => match inner.as_ref() {
            BoolExpr::Compare {
                rel,
                ty: ValueType::Record(record_id),
                left,
                right,
            } => lower_record_cond(*rel == Relation::NotEqual, *record_id, left, right, ctx, out),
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
                ty: ValueType::Enum(_),
                left,
                right,
            } => Cond::Compare {
                rel: rel.invert(),
                ty: ScalarType::Int(IntegerType::U8),
                left: lower_val(left, ctx, out),
                right: lower_val(right, ctx, out),
            },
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
            let u8_ty = ScalarType::Int(IntegerType::U8);
            let val = lower_bool_val(cond, ctx, out);
            let zero = ctx.values.push(u8_ty);
            out.push(Stmt::Def(zero, Op::ConstBits(0)));
            Cond::Compare {
                rel: Relation::NotEqual,
                ty: u8_ty,
                left: val,
                right: zero,
            }
        }
    }
}
