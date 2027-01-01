use kava_lex::Position;
use kava_parse::{self as parse, AffineKind};
use kava_vocab::{BinOp, F64Op, ScalarType};

use crate::env::{expr_pos, ExprEnv};
use crate::expr::{check_val, check_val_ctx, infer_value_type};
use crate::ir::{RecordId, ScalarExpr, SpaceId, ValueType};
use crate::refusal::Refusal;

fn bin_op_str(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Rem => "%",
    }
}

enum AffineBinPlan {
    AddSub {
        op: F64Op,
        left_ty: ValueType,
        right_ty: ValueType,
        result: RecordId,
    },
    Scale {
        op: F64Op,
        scalar_first: bool,
        vec_rec: RecordId,
    },
}

impl AffineBinPlan {
    fn result_ty(&self) -> ValueType {
        match self {
            AffineBinPlan::AddSub { result, .. } => ValueType::Record(*result),
            AffineBinPlan::Scale { vec_rec, .. } => ValueType::Record(*vec_rec),
        }
    }
}

struct BinSides {
    op: BinOp,
    left_ty: Option<ValueType>,
    left_at: Position,
    right_ty: Option<ValueType>,
    right_at: Position,
    at: Position,
}

fn type_label(ty: Option<ValueType>, env: &ExprEnv<'_>) -> String {
    match ty {
        Some(t) => env.type_name(t),
        None => "integer".to_owned(),
    }
}

fn plan_affine_binary(
    sides: BinSides,
    env: &ExprEnv<'_>,
) -> Result<Option<AffineBinPlan>, Refusal> {
    let la = sides.left_ty.and_then(|t| env.affine_of_val(t));
    let ra = sides.right_ty.and_then(|t| env.affine_of_val(t));
    match (la, ra) {
        (None, None) => Ok(None),
        (_, _) if sides.op == BinOp::Rem => Err(Refusal::AffineInvalidOp {
            msg: "`%` is not defined for affine values".to_owned(),
            at: sides.at,
        }),
        (Some((lk, ls)), Some((rk, rs))) => {
            if ls != rs {
                return Err(Refusal::SpaceMismatch {
                    left: env.affine_type_name(lk, ls),
                    right: env.affine_type_name(rk, rs),
                    at: sides.at,
                });
            }
            if lk.dim() != rk.dim() {
                return Err(Refusal::AffineDimMismatch {
                    left: env.affine_type_name(lk, ls),
                    right: env.affine_type_name(rk, rs),
                    at: sides.at,
                });
            }
            let l_rec = env.resolve_affine_record(lk, ls, sides.at)?;
            let r_rec = env.resolve_affine_record(rk, rs, sides.at)?;
            let v_rec = env.resolve_affine_record(lk.as_vec(), ls, sides.at)?;
            match (lk.is_point(), rk.is_point(), sides.op) {
                (true, true, BinOp::Sub) => Ok(Some(AffineBinPlan::AddSub {
                    op: F64Op::Sub,
                    left_ty: ValueType::Record(l_rec),
                    right_ty: ValueType::Record(r_rec),
                    result: v_rec,
                })),
                (true, true, BinOp::Add) => Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "cannot add two points `{}`; subtract them for a `{}` or add a `{}` to a point",
                        env.affine_type_name(lk, ls),
                        env.affine_type_name(lk.as_vec(), ls),
                        env.affine_type_name(lk.as_vec(), ls),
                    ),
                    at: sides.at,
                }),
                (true, false, BinOp::Add) => Ok(Some(AffineBinPlan::AddSub {
                    op: F64Op::Add,
                    left_ty: ValueType::Record(l_rec),
                    right_ty: ValueType::Record(r_rec),
                    result: l_rec,
                })),
                (true, false, BinOp::Sub) => Ok(Some(AffineBinPlan::AddSub {
                    op: F64Op::Sub,
                    left_ty: ValueType::Record(l_rec),
                    right_ty: ValueType::Record(r_rec),
                    result: l_rec,
                })),
                (false, true, BinOp::Add) => Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "cannot add `{}` to `{}`; write `point + vec`",
                        env.affine_type_name(rk, rs),
                        env.affine_type_name(lk, ls),
                    ),
                    at: sides.at,
                }),
                (false, true, BinOp::Sub) => Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "cannot subtract `{}` from `{}`",
                        env.affine_type_name(rk, rs),
                        env.affine_type_name(lk, ls),
                    ),
                    at: sides.at,
                }),
                (false, false, BinOp::Add) => Ok(Some(AffineBinPlan::AddSub {
                    op: F64Op::Add,
                    left_ty: ValueType::Record(l_rec),
                    right_ty: ValueType::Record(r_rec),
                    result: v_rec,
                })),
                (false, false, BinOp::Sub) => Ok(Some(AffineBinPlan::AddSub {
                    op: F64Op::Sub,
                    left_ty: ValueType::Record(l_rec),
                    right_ty: ValueType::Record(r_rec),
                    result: v_rec,
                })),
                (false, false, BinOp::Mul) => {
                    let hint = if lk.dim() == 3 {
                        "; use `dot(a, b)` or `cross(a, b)`"
                    } else {
                        "; use `dot(a, b)`"
                    };
                    Err(Refusal::AffineInvalidOp {
                        msg: format!(
                            "cannot multiply `{}` and `{}` with `*`{hint}",
                            env.affine_type_name(lk, ls),
                            env.affine_type_name(rk, rs),
                        ),
                        at: sides.at,
                    })
                }
                (_, _, BinOp::Mul) => Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "cannot multiply `{}` and `{}` with `*`",
                        env.affine_type_name(lk, ls),
                        env.affine_type_name(rk, rs),
                    ),
                    at: sides.at,
                }),
                (_, _, BinOp::Div | BinOp::Rem) => Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "cannot divide `{}` by `{}`",
                        env.affine_type_name(lk, ls),
                        env.affine_type_name(rk, rs),
                    ),
                    at: sides.at,
                }),
            }
        }
        (Some((lk, ls)), None) => {
            if lk.is_point() {
                if matches!(sides.op, BinOp::Mul | BinOp::Div) {
                    return Err(Refusal::AffineInvalidOp {
                        msg: format!(
                            "cannot scale point `{}`; scale a `{}` instead",
                            env.affine_type_name(lk, ls),
                            env.affine_type_name(lk.as_vec(), ls),
                        ),
                        at: sides.at,
                    });
                }
                return Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "cannot apply `{}` to `{}` and `{}`",
                        bin_op_str(sides.op),
                        env.affine_type_name(lk, ls),
                        type_label(sides.right_ty, env),
                    ),
                    at: sides.at,
                });
            }
            if matches!(sides.op, BinOp::Mul | BinOp::Div) {
                match sides.right_ty {
                    Some(ValueType::Scalar(ScalarType::F64)) => Ok(Some(AffineBinPlan::Scale {
                        op: if sides.op == BinOp::Mul {
                            F64Op::Mul
                        } else {
                            F64Op::Div
                        },
                        scalar_first: false,
                        vec_rec: env.resolve_affine_record(lk, ls, sides.at)?,
                    })),
                    None => Err(Refusal::IntegerLiteralWhereF64 { at: sides.right_at }),
                    Some(other) => Err(Refusal::TypeMismatch {
                        expected: "f64".to_owned(),
                        found: env.type_name(other),
                        at: sides.right_at,
                    }),
                }
            } else {
                Err(Refusal::TypeMismatch {
                    expected: env.affine_type_name(lk, ls),
                    found: type_label(sides.right_ty, env),
                    at: sides.right_at,
                })
            }
        }
        (None, Some((rk, rs))) => {
            if rk.is_point() {
                if sides.op == BinOp::Mul {
                    return Err(Refusal::AffineInvalidOp {
                        msg: format!(
                            "cannot scale point `{}`; scale a `{}` instead",
                            env.affine_type_name(rk, rs),
                            env.affine_type_name(rk.as_vec(), rs),
                        ),
                        at: sides.at,
                    });
                }
                return Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "cannot apply `{}` to `{}` and `{}`",
                        bin_op_str(sides.op),
                        type_label(sides.left_ty, env),
                        env.affine_type_name(rk, rs),
                    ),
                    at: sides.at,
                });
            }
            if sides.op == BinOp::Mul {
                match sides.left_ty {
                    Some(ValueType::Scalar(ScalarType::F64)) => Ok(Some(AffineBinPlan::Scale {
                        op: F64Op::Mul,
                        scalar_first: true,
                        vec_rec: env.resolve_affine_record(rk, rs, sides.at)?,
                    })),
                    None => Err(Refusal::IntegerLiteralWhereF64 { at: sides.left_at }),
                    Some(other) => Err(Refusal::TypeMismatch {
                        expected: "f64".to_owned(),
                        found: env.type_name(other),
                        at: sides.left_at,
                    }),
                }
            } else {
                Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "cannot apply `{}` to `{}` and `{}`",
                        bin_op_str(sides.op),
                        type_label(sides.left_ty, env),
                        env.affine_type_name(rk, rs),
                    ),
                    at: sides.at,
                })
            }
        }
    }
}

pub(crate) fn infer_binary_type(
    op: BinOp,
    left: &parse::Expr,
    right: &parse::Expr,
    at: Position,
    env: &mut ExprEnv<'_>,
) -> Result<Option<ValueType>, Refusal> {
    let left_ty = infer_value_type(left, env)?;
    let needs_right = match left_ty {
        None => true,
        Some(ValueType::Record(id)) => env.tables.affine_of_record.contains_key(&id),
        Some(ValueType::Scalar(ScalarType::F64)) => op == BinOp::Mul,
        Some(_) => false,
    };
    if !needs_right {
        return Ok(left_ty);
    }
    let right_ty = infer_value_type(right, env)?;
    if let Some(plan) = plan_affine_binary(
        BinSides {
            op,
            left_ty,
            left_at: expr_pos(left),
            right_ty,
            right_at: expr_pos(right),
            at,
        },
        env,
    )? {
        return Ok(Some(plan.result_ty()));
    }
    Ok(left_ty.or(right_ty))
}

pub(crate) fn check_affine_binary(
    op: BinOp,
    left: &parse::Expr,
    right: &parse::Expr,
    at: Position,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let left_ty = infer_value_type(left, env)?;
    let right_ty = infer_value_type(right, env)?;
    let Some(plan) = plan_affine_binary(
        BinSides {
            op,
            left_ty,
            left_at: expr_pos(left),
            right_ty,
            right_at: expr_pos(right),
            at,
        },
        env,
    )?
    else {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: type_label(left_ty.or(right_ty), env),
            at,
        });
    };
    let result_ty = plan.result_ty();
    if result_ty != expected {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: env.type_name(result_ty),
            at,
        });
    }
    match plan {
        AffineBinPlan::AddSub {
            op,
            left_ty,
            right_ty,
            result,
        } => Ok(ScalarExpr::AffineBinary {
            op,
            left: Box::new(check_val_ctx(left, left_ty, env, true)?),
            right: Box::new(check_val_ctx(right, right_ty, env, true)?),
            result,
        }),
        AffineBinPlan::Scale {
            op,
            scalar_first,
            vec_rec,
        } => {
            let f64_ty = ValueType::Scalar(ScalarType::F64);
            let vec_ty = ValueType::Record(vec_rec);
            let (vec, scalar) = if scalar_first {
                let s = check_val_ctx(left, f64_ty, env, true)?;
                let v = check_val_ctx(right, vec_ty, env, true)?;
                (v, s)
            } else {
                let v = check_val_ctx(left, vec_ty, env, true)?;
                let s = check_val_ctx(right, f64_ty, env, true)?;
                (v, s)
            };
            Ok(ScalarExpr::AffineScale {
                op,
                scalar_first,
                vec: Box::new(vec),
                scalar: Box::new(scalar),
                result: vec_rec,
            })
        }
    }
}

pub(crate) fn check_affine_negate(
    inner: &parse::Expr,
    at: Position,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let inner_ty = infer_value_type(inner, env)?;
    if let Some(t) = inner_ty {
        if let Some((kind, space)) = env.affine_of_val(t) {
            if kind.is_point() {
                return Err(Refusal::PointNegation {
                    ty: env.affine_type_name(kind, space),
                    at,
                });
            }
            if t != expected {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(t),
                    at,
                });
            }
            let ValueType::Record(result) = expected else {
                unreachable!();
            };
            return Ok(ScalarExpr::AffineNegate {
                inner: Box::new(check_val(inner, expected, env)?),
                result,
            });
        }
    }
    Err(Refusal::TypeMismatch {
        expected: env.type_name(expected),
        found: type_label(inner_ty, env),
        at,
    })
}

fn check_arity(
    name: &str,
    name_at: Position,
    expected: usize,
    args: &[parse::Expr],
) -> Result<(), Refusal> {
    if args.len() != expected {
        return Err(Refusal::WrongArgumentCount {
            name: name.to_owned(),
            expected,
            found: args.len(),
            at: name_at,
        });
    }
    Ok(())
}

fn expect_affine_vec(
    name: &str,
    arg: &parse::Expr,
    env: &mut ExprEnv<'_>,
) -> Result<(AffineKind, SpaceId, RecordId), Refusal> {
    let at = expr_pos(arg);
    let ty = infer_value_type(arg, env)?;
    let Some(t) = ty else {
        return Err(Refusal::AffineInvalidOp {
            msg: format!("`{name}` expects a vector, got integer"),
            at,
        });
    };
    let Some((kind, space)) = env.affine_of_val(t) else {
        return Err(Refusal::AffineInvalidOp {
            msg: format!("`{name}` expects a vector, got `{}`", env.type_name(t)),
            at,
        });
    };
    if kind.is_point() {
        return Err(Refusal::AffineInvalidOp {
            msg: format!(
                "`{name}` expects a vector, got `{}`",
                env.affine_type_name(kind, space)
            ),
            at,
        });
    }
    Ok((kind, space, env.resolve_affine_record(kind, space, at)?))
}

fn check_matching_affine(
    lk: AffineKind,
    ls: SpaceId,
    rk: AffineKind,
    rs: SpaceId,
    at: Position,
    env: &ExprEnv<'_>,
) -> Result<(), Refusal> {
    if ls != rs {
        return Err(Refusal::SpaceMismatch {
            left: env.affine_type_name(lk, ls),
            right: env.affine_type_name(rk, rs),
            at,
        });
    }
    if lk.dim() != rk.dim() {
        return Err(Refusal::AffineDimMismatch {
            left: env.affine_type_name(lk, ls),
            right: env.affine_type_name(rk, rs),
            at,
        });
    }
    Ok(())
}

pub(crate) fn infer_cross_type(
    name: &str,
    name_at: Position,
    args: &[parse::Expr],
    env: &mut ExprEnv<'_>,
) -> Result<ValueType, Refusal> {
    check_arity(name, name_at, 2, args)?;
    let (lk, ls, l_rec) = expect_affine_vec(name, &args[0], env)?;
    let (rk, rs, _) = expect_affine_vec(name, &args[1], env)?;
    check_matching_affine(lk, ls, rk, rs, name_at, env)?;
    if lk != AffineKind::Vec3 {
        return Err(Refusal::AffineInvalidOp {
            msg: format!(
                "`cross` requires 3D vectors `Vec3<S>`, got `{}`",
                env.affine_type_name(lk, ls)
            ),
            at: name_at,
        });
    }
    Ok(ValueType::Record(l_rec))
}

pub(crate) fn check_dot_builtin(
    name: &str,
    name_at: Position,
    args: &[parse::Expr],
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let f64_ty = ValueType::Scalar(ScalarType::F64);
    check_arity(name, name_at, 2, args)?;
    if expected != f64_ty {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: "f64".to_owned(),
            at: name_at,
        });
    }
    let (lk, ls, l_rec) = expect_affine_vec(name, &args[0], env)?;
    let (rk, rs, r_rec) = expect_affine_vec(name, &args[1], env)?;
    check_matching_affine(lk, ls, rk, rs, name_at, env)?;
    Ok(ScalarExpr::AffineDot {
        left: Box::new(check_val(&args[0], ValueType::Record(l_rec), env)?),
        right: Box::new(check_val(&args[1], ValueType::Record(r_rec), env)?),
    })
}

pub(crate) fn check_cross_builtin(
    name: &str,
    name_at: Position,
    args: &[parse::Expr],
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let ret_ty = infer_cross_type(name, name_at, args, env)?;
    if expected != ret_ty {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: env.type_name(ret_ty),
            at: name_at,
        });
    }
    let ValueType::Record(result) = ret_ty else {
        unreachable!();
    };
    Ok(ScalarExpr::AffineCross {
        left: Box::new(check_val(&args[0], ret_ty, env)?),
        right: Box::new(check_val(&args[1], ret_ty, env)?),
        result,
    })
}
