use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, IntegerType, Relation, ScalarType};

use crate::affine::{check_affine_binary, check_affine_negate};
use crate::env::{expr_pos, f64_op_of, ExprEnv};
pub(crate) use crate::expr_compound::{check_args, check_array_expr};
use crate::expr_compound::{
    check_call_expr, check_field_expr, check_record_lit_body, check_variant_call_expr,
    CallExprSpec, FieldExprSpec, RecordLitBody, VariantCallSpec,
};
pub(crate) use crate::infer::infer_value_type;
use crate::ir::{BoolExpr, ScalarExpr, ValueType};
use crate::match_expr::{check_expr_block, check_match_expr, MatchExprSpec};
use crate::methods::check_method_call_expr;
use crate::refusal::Refusal;
use crate::resolve::{resolve_name, resolve_record, ResolvedName};

fn is_zero_int_literal(expr: &parse::Expr) -> bool {
    match expr {
        parse::Expr::Integer(mag, _) => mag.bits() == 0,
        parse::Expr::Negate(inner, _) => is_zero_int_literal(inner),
        _ => false,
    }
}

pub(crate) fn check_val(
    expr: &parse::Expr,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    check_val_ctx(expr, expected, env, false)
}

pub(crate) fn check_val_ctx(
    expr: &parse::Expr,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
    in_op: bool,
) -> Result<ScalarExpr, Refusal> {
    match expr {
        parse::Expr::Bool(b, at) => match expected {
            ValueType::Bool => Ok(ScalarExpr::Bool(Box::new(BoolExpr::Literal(*b)))),
            ValueType::Scalar(_)
            | ValueType::Enum(_)
            | ValueType::Record(_)
            | ValueType::String => Err(Refusal::TypeMismatch {
                expected: env.type_name(expected),
                found: "bool".to_owned(),
                at: *at,
            }),
        },
        parse::Expr::Integer(mag, at) => match expected {
            ValueType::Scalar(ScalarType::F64) => Err(Refusal::IntegerLiteralWhereF64 { at: *at }),
            ValueType::Bool | ValueType::Enum(_) | ValueType::Record(_) | ValueType::String => {
                Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: "integer".to_owned(),
                    at: *at,
                })
            }
            ValueType::Scalar(ScalarType::Int(ty)) => {
                let bits = mag.bits();
                if in_op && bits > 2 {
                    return Err(Refusal::BareLiteralInOp { at: *at });
                }
                if !ty.fits_literal(bits) {
                    return Err(Refusal::LiteralOutOfRange { ty, at: *at });
                }
                Ok(ScalarExpr::Literal {
                    ty: ScalarType::Int(ty),
                    bits,
                })
            }
        },
        parse::Expr::F64(lit, at) => match expected {
            ValueType::Scalar(ScalarType::F64) => Ok(ScalarExpr::Literal {
                ty: ScalarType::F64,
                bits: lit.bits(),
            }),
            ValueType::Scalar(ScalarType::Int(_)) => Err(Refusal::F64WhereInteger { at: *at }),
            ValueType::Bool | ValueType::Enum(_) | ValueType::Record(_) | ValueType::String => {
                Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: "f64".to_owned(),
                    at: *at,
                })
            }
        },
        parse::Expr::String(s, at) => match expected {
            ValueType::String => Ok(ScalarExpr::StringLiteral(s.clone())),
            ValueType::Scalar(_) | ValueType::Bool | ValueType::Enum(_) | ValueType::Record(_) => {
                Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: "string".to_owned(),
                    at: *at,
                })
            }
        },
        parse::Expr::Negate(inner, at) => match expected {
            ValueType::Bool => Err(Refusal::BoolArithmetic { at: *at }),
            ValueType::Enum(id) => Err(Refusal::EnumArithmetic {
                enum_name: env.tables.enum_defs.get(id).name.clone(),
                at: *at,
            }),
            ValueType::Record(id) => {
                if env.tables.affine_of_record.contains_key(&id) {
                    check_affine_negate(inner, *at, expected, env)
                } else {
                    Err(Refusal::RecordArithmetic {
                        record_name: env.record_display_name(id),
                        at: *at,
                    })
                }
            }
            ValueType::String => Err(Refusal::StringArithmetic { at: *at }),
            ValueType::Scalar(ScalarType::F64) => {
                if let parse::Expr::F64(lit, _) = inner.as_ref() {
                    Ok(ScalarExpr::Literal {
                        ty: ScalarType::F64,
                        bits: lit.bits() ^ (1u64 << 63),
                    })
                } else {
                    Ok(ScalarExpr::F64Negate(Box::new(check_val_ctx(
                        inner,
                        ValueType::Scalar(ScalarType::F64),
                        env,
                        in_op,
                    )?)))
                }
            }
            ValueType::Scalar(ScalarType::Int(ty)) => {
                if !ty.is_signed() {
                    return Err(Refusal::UnsignedNegation { ty, at: *at });
                }
                if let parse::Expr::Integer(mag, lit_at) = inner.as_ref() {
                    if in_op && mag.bits() > 2 {
                        return Err(Refusal::BareLiteralInOp { at: *lit_at });
                    }
                    let limit = (ty.min_bits() as i64).unsigned_abs();
                    if mag.bits() > limit {
                        return Err(Refusal::LiteralOutOfRange { ty, at: *lit_at });
                    }
                    Ok(ScalarExpr::Literal {
                        ty: ScalarType::Int(ty),
                        bits: 0u64.wrapping_sub(mag.bits()),
                    })
                } else {
                    Ok(ScalarExpr::Binary {
                        op: BinOp::Sub,
                        ty,
                        left: Box::new(ScalarExpr::Literal {
                            ty: ScalarType::Int(ty),
                            bits: 0,
                        }),
                        right: Box::new(check_val_ctx(inner, expected, env, in_op)?),
                    })
                }
            }
        },
        parse::Expr::Name(name, at) => {
            let resolved = resolve_name(name, *at, env)?;
            let ty = resolved.ty();
            if ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(ty),
                    at: *at,
                });
            }
            match resolved {
                ResolvedName::Var(info) => Ok(ScalarExpr::Var {
                    var: info.var,
                    ty: info.ty,
                }),
                ResolvedName::MatchBind { id, ty } => Ok(ScalarExpr::MatchBind { id, ty }),
            }
        }
        parse::Expr::Binary {
            op,
            left,
            right,
            at,
        } => match expected {
            ValueType::Bool => Err(Refusal::BoolArithmetic { at: *at }),
            ValueType::Enum(id) => Err(Refusal::EnumArithmetic {
                enum_name: env.tables.enum_defs.get(id).name.clone(),
                at: *at,
            }),
            ValueType::Record(id) => {
                if env.tables.affine_of_record.contains_key(&id) {
                    check_affine_binary(*op, left, right, *at, expected, env)
                } else {
                    Err(Refusal::RecordArithmetic {
                        record_name: env.record_display_name(id),
                        at: *at,
                    })
                }
            }
            ValueType::String if *op == BinOp::Add => Ok(ScalarExpr::StringConcat {
                left: Box::new(check_val_ctx(left, ValueType::String, env, true)?),
                right: Box::new(check_val_ctx(right, ValueType::String, env, true)?),
            }),
            ValueType::String => Err(Refusal::StringArithmetic { at: *at }),
            ValueType::Scalar(ScalarType::F64) => Ok(ScalarExpr::F64Binary {
                op: f64_op_of(*op, *at)?,
                left: Box::new(check_val_ctx(left, expected, env, true)?),
                right: Box::new(check_val_ctx(right, expected, env, true)?),
            }),
            ValueType::Scalar(ScalarType::Int(ty)) => {
                if matches!(op, BinOp::Div | BinOp::Rem) && is_zero_int_literal(right) {
                    return Err(Refusal::ZeroDivisor {
                        at: expr_pos(right),
                    });
                }
                if infer_value_type(left, env)?.is_none()
                    && infer_value_type(right, env)?.is_none()
                {
                    return Err(Refusal::UntypedLiteral { at: expr_pos(left) });
                }
                Ok(ScalarExpr::Binary {
                    op: *op,
                    ty,
                    left: Box::new(check_val_ctx(left, expected, env, true)?),
                    right: Box::new(check_val_ctx(right, expected, env, true)?),
                })
            }
        },
        parse::Expr::Compare { at, .. }
        | parse::Expr::Not(_, at)
        | parse::Expr::And { at, .. }
        | parse::Expr::Or { at, .. } => {
            if expected != ValueType::Bool {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: "bool".to_owned(),
                    at: *at,
                });
            }
            Ok(ScalarExpr::Bool(Box::new(check_bool(expr, env, *at)?)))
        }
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            at,
        } => Ok(ScalarExpr::If {
            ty: expected,
            cond: check_bool(cond, env, *at)?,
            then_expr: Box::new(check_val_ctx(then_expr, expected, env, in_op)?),
            else_expr: Box::new(check_val_ctx(else_expr, expected, env, in_op)?),
        }),
        parse::Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => Ok(ScalarExpr::If {
            ty: expected,
            cond: check_bool(cond, env, expr_pos(cond))?,
            then_expr: Box::new(check_expr_block(then_branch, expected, env, in_op)?),
            else_expr: Box::new(check_expr_block(else_branch, expected, env, in_op)?),
        }),
        parse::Expr::Call {
            name,
            name_at,
            space_args,
            args,
        } => check_call_expr(
            CallExprSpec {
                name,
                name_at: *name_at,
                space_args,
                args,
            },
            expected,
            env,
        ),
        parse::Expr::Index {
            module,
            array,
            array_at,
            index,
            at,
        } => {
            let info = match module {
                Some((mod_name, mod_at)) => {
                    env.lookup_module_array(mod_name, *mod_at, array, *array_at)?
                }
                None => env.lookup_array(array, *array_at)?,
            };
            if info.elem_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(info.elem_ty),
                    at: *at,
                });
            }
            let idx = check_val(
                index,
                ValueType::Scalar(ScalarType::Int(IntegerType::I64)),
                env,
            )?;
            Ok(ScalarExpr::ArrayGet {
                array: info.reference,
                elem_ty: info.elem_ty,
                index: Box::new(idx),
            })
        }
        parse::Expr::Field {
            base,
            member,
            member_at,
            at,
        } => check_field_expr(
            FieldExprSpec {
                base,
                member,
                member_at: *member_at,
                at: *at,
            },
            expected,
            env,
        ),
        parse::Expr::VariantCall {
            module,
            enum_name,
            enum_at,
            variant,
            variant_at,
            space_args,
            args,
            at: _,
        } => check_variant_call_expr(
            VariantCallSpec {
                module: module.as_ref(),
                enum_name,
                enum_at: *enum_at,
                variant,
                variant_at: *variant_at,
                space_args,
                args,
            },
            expected,
            env,
        ),
        parse::Expr::MethodCall {
            receiver,
            method,
            method_at,
            args,
            ..
        } => check_method_call_expr(receiver, method, *method_at, args, expected, env),
        parse::Expr::RecordLit {
            module,
            name,
            name_at,
            space_args,
            base,
            fields,
            at,
        } => {
            let record_id = resolve_record(module.as_ref(), name, *name_at, space_args, env)?;
            check_record_lit_body(
                RecordLitBody {
                    record_id,
                    base: base.as_deref(),
                    fields,
                    name_at: *name_at,
                    at: *at,
                },
                expected,
                env,
            )
        }
        parse::Expr::AffineLit {
            kind,
            space_module,
            space_name,
            space_at,
            base,
            fields,
            at,
        } => {
            let space_id = env.resolve_space(space_module.as_ref(), space_name, *space_at)?;
            let record_id = env.resolve_affine_record(*kind, space_id, *at)?;
            check_record_lit_body(
                RecordLitBody {
                    record_id,
                    base: base.as_deref(),
                    fields,
                    name_at: *at,
                    at: *at,
                },
                expected,
                env,
            )
        }
        parse::Expr::Match {
            scrutinee,
            scrutinee_at,
            arms,
            at,
        } => check_match_expr(
            MatchExprSpec {
                scrutinee,
                scrutinee_at: *scrutinee_at,
                arms,
                at: *at,
            },
            expected,
            env,
            in_op,
        ),
    }
}

pub(crate) fn check_pair(
    left: &parse::Expr,
    right: &parse::Expr,
    env: &mut ExprEnv<'_>,
) -> Result<(ValueType, ScalarExpr, ScalarExpr), Refusal> {
    let ty = match infer_value_type(left, env)? {
        Some(ty) => ty,
        None => infer_value_type(right, env)?.ok_or_else(|| Refusal::UntypedLiteral {
            at: expr_pos(left),
        })?,
    };
    Ok((ty, check_val(left, ty, env)?, check_val(right, ty, env)?))
}

pub(crate) fn check_bool(
    expr: &parse::Expr,
    env: &mut ExprEnv<'_>,
    at: Position,
) -> Result<BoolExpr, Refusal> {
    match expr {
        parse::Expr::Bool(b, _) => Ok(BoolExpr::Literal(*b)),
        parse::Expr::Compare {
            rel,
            left,
            right,
            at: cmp_at,
        } => {
            let (ty, cl, cr) = check_pair(left, right, env)?;
            match ty {
                ValueType::Bool => {
                    if !matches!(rel, Relation::Equal | Relation::NotEqual) {
                        return Err(Refusal::BoolOrderedCompare { at: *cmp_at });
                    }
                }
                ValueType::Enum(id) => {
                    if !matches!(rel, Relation::Equal | Relation::NotEqual) {
                        return Err(Refusal::EnumOrderedCompare {
                            enum_name: env.tables.enum_defs.get(id).name.clone(),
                            at: *cmp_at,
                        });
                    }
                }
                ValueType::String => {
                    if !matches!(rel, Relation::Equal | Relation::NotEqual) {
                        return Err(Refusal::StringOrderedCompare { at: *cmp_at });
                    }
                }
                ValueType::Record(id) => {
                    if !matches!(rel, Relation::Equal | Relation::NotEqual) {
                        return Err(Refusal::RecordOrderedCompare {
                            record_name: env.record_display_name(id),
                            at: *cmp_at,
                        });
                    }
                }
                ValueType::Scalar(_) => {}
            }
            Ok(BoolExpr::Compare {
                rel: *rel,
                ty,
                left: Box::new(cl),
                right: Box::new(cr),
            })
        }
        parse::Expr::Not(inner, _) => Ok(BoolExpr::Not(Box::new(check_bool(
            inner,
            env,
            expr_pos(inner),
        )?))),
        parse::Expr::And { left, right, .. } => Ok(BoolExpr::And(
            Box::new(check_bool(left, env, expr_pos(left))?),
            Box::new(check_bool(right, env, expr_pos(right))?),
        )),
        parse::Expr::Or { left, right, .. } => Ok(BoolExpr::Or(
            Box::new(check_bool(left, env, expr_pos(left))?),
            Box::new(check_bool(right, env, expr_pos(right))?),
        )),
        other => {
            if infer_value_type(other, env)? == Some(ValueType::Bool) {
                Ok(BoolExpr::Value(Box::new(check_val(
                    other,
                    ValueType::Bool,
                    env,
                )?)))
            } else {
                Err(Refusal::ExpectedBool { at })
            }
        }
    }
}
