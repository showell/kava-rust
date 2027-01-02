use kava_check::{BoolExpr, ValueType};
use kava_vocab::{Id, IntegerType, Relation, ScalarType};

use crate::cond_eq::{
    emit_cond_as_u8, emit_u8_nonzero_cond, is_compound_eq, lower_compound_cond,
    lower_compound_eq_val,
};
use crate::{lower_val, Cond, LowerCtx, Op, Stmt, ValueId};

pub(crate) fn lower_bool_val(
    cond: &BoolExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    match cond {
        BoolExpr::Literal(b) => {
            let val = ctx.values.push(u8_ty);
            out.push(Stmt::Def(val, Op::ConstBits(u64::from(*b))));
            val
        }
        BoolExpr::Value(expr) => lower_val(expr, ctx, out),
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
        BoolExpr::And(_, _) => {
            let mut terms = Vec::new();
            collect_and_terms(cond, &mut terms);
            if terms.len() == 2 {
                let c = lower_cond(terms[0], ctx, out);
                let mut then_stmts = Vec::new();
                let then_result = lower_bool_val(terms[1], ctx, &mut then_stmts);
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
            } else {
                lower_bool_chain_flat(&terms, true, ctx, out)
            }
        }
        BoolExpr::Or(_, _) => {
            let mut terms = Vec::new();
            collect_or_terms(cond, &mut terms);
            if terms.len() == 2 {
                let c = lower_cond(terms[0], ctx, out);
                let one = ctx.values.push(u8_ty);
                let mut else_stmts = Vec::new();
                let else_result = lower_bool_val(terms[1], ctx, &mut else_stmts);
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
            } else {
                lower_bool_chain_flat(&terms, false, ctx, out)
            }
        }
    }
}

fn collect_and_terms<'a>(expr: &'a BoolExpr, out: &mut Vec<&'a BoolExpr>) {
    if let BoolExpr::And(l, r) = expr {
        collect_and_terms(l, out);
        collect_and_terms(r, out);
    } else {
        out.push(expr);
    }
}

fn collect_or_terms<'a>(expr: &'a BoolExpr, out: &mut Vec<&'a BoolExpr>) {
    if let BoolExpr::Or(l, r) = expr {
        collect_or_terms(l, out);
        collect_or_terms(r, out);
    } else {
        out.push(expr);
    }
}

/// Lowers a 3+-term `and`/`or` chain into flat sequential short-circuit
/// `IfStmt`s via a single temp `u8` var (O(1) nesting depth regardless of
/// chain length, preserving strict left-to-right short-circuit semantics).
fn lower_bool_chain_flat(
    terms: &[&BoolExpr],
    is_and: bool,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let res_var = ctx.frame.mint(u8_ty);
    // For `and`, short-circuit once `res_var == 0`; for `or`, once `res_var == 1`.
    let stop_val = u64::from(!is_and);
    for (i, term) in terms.iter().enumerate() {
        if i == 0 {
            let v = lower_bool_val(term, ctx, out);
            out.push(Stmt::StoreVar(res_var, v));
        } else {
            let cur = ctx.values.push(u8_ty);
            let stop_c = ctx.values.push(u8_ty);
            out.push(Stmt::Def(cur, Op::LoadVar(res_var)));
            out.push(Stmt::Def(stop_c, Op::ConstBits(stop_val)));
            let mut step = Vec::new();
            let v = lower_bool_val(term, ctx, &mut step);
            step.push(Stmt::StoreVar(res_var, v));
            out.push(Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: Relation::NotEqual,
                    ty: u8_ty,
                    left: cur,
                    right: stop_c,
                },
                then_stmts: step,
                else_stmts: Vec::new(),
            });
        }
    }
    let out_val = ctx.values.push(u8_ty);
    out.push(Stmt::Def(out_val, Op::LoadVar(res_var)));
    out_val
}

pub(crate) fn lower_cond(
    cond: &BoolExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    match cond {
        BoolExpr::Literal(b) => {
            let u8_ty = ScalarType::Int(IntegerType::U8);
            let lhs = ctx.values.push(u8_ty);
            let rhs = ctx.values.push(u8_ty);
            out.push(Stmt::Def(lhs, Op::ConstBits(u64::from(*b))));
            out.push(Stmt::Def(rhs, Op::ConstBits(1)));
            Cond::Compare {
                rel: Relation::Equal,
                ty: u8_ty,
                left: lhs,
                right: rhs,
            }
        }
        BoolExpr::Value(expr) => {
            let val = lower_val(expr, ctx, out);
            emit_u8_nonzero_cond(val, ctx, out)
        }
        BoolExpr::Compare {
            rel,
            ty: ValueType::Bool,
            left,
            right,
        } => Cond::Compare {
            rel: *rel,
            ty: ScalarType::Int(IntegerType::U8),
            left: lower_val(left, ctx, out),
            right: lower_val(right, ctx, out),
        },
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
            BoolExpr::Literal(b) => {
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let lhs = ctx.values.push(u8_ty);
                let rhs = ctx.values.push(u8_ty);
                out.push(Stmt::Def(lhs, Op::ConstBits(u64::from(!*b))));
                out.push(Stmt::Def(rhs, Op::ConstBits(1)));
                Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: lhs,
                    right: rhs,
                }
            }
            BoolExpr::Value(expr) => {
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let val = lower_val(expr, ctx, out);
                let zero = ctx.values.push(u8_ty);
                out.push(Stmt::Def(zero, Op::ConstBits(0)));
                Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: val,
                    right: zero,
                }
            }
            BoolExpr::Compare {
                rel,
                ty: ValueType::Bool,
                left,
                right,
            } => Cond::Compare {
                rel: rel.invert(),
                ty: ScalarType::Int(IntegerType::U8),
                left: lower_val(left, ctx, out),
                right: lower_val(right, ctx, out),
            },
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
