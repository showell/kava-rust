use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, IntegerType, Rounding, ScalarType};

use crate::env::{can_widen, expr_pos, f64_op_of, Builtin, ExprEnv, FuncSig, ParamType};
use crate::ir::{ArgExpr, ArrayExpr, BoolExpr, ScalarExpr};
use crate::refusal::Refusal;

pub(crate) fn infer_scalar_type(
    expr: &parse::Expr,
    env: ExprEnv<'_>,
) -> Result<Option<ScalarType>, Refusal> {
    match expr {
        parse::Expr::Integer(_, _) => Ok(None),
        parse::Expr::Compare { at, .. }
        | parse::Expr::Not(_, at)
        | parse::Expr::And { at, .. }
        | parse::Expr::Or { at, .. } => Err(Refusal::ExpectedScalar { at: *at }),
        parse::Expr::F64(_, _) => Ok(Some(ScalarType::F64)),
        parse::Expr::Negate(inner, _) => infer_scalar_type(inner, env),
        parse::Expr::Name(name, at) => {
            if let Some(info) = env.vars.get(name) {
                Ok(Some(info.ty))
            } else if env.arrays.contains_key(name) {
                Err(Refusal::ArrayWhereScalar {
                    name: name.clone(),
                    at: *at,
                })
            } else {
                Err(Refusal::UnknownName {
                    name: name.clone(),
                    at: *at,
                })
            }
        }
        parse::Expr::Binary { left, right, .. } => match infer_scalar_type(left, env)? {
            Some(ty) => Ok(Some(ty)),
            None => infer_scalar_type(right, env),
        },
        parse::Expr::Ternary {
            then_expr,
            else_expr,
            ..
        } => match infer_scalar_type(then_expr, env)? {
            Some(ty) => Ok(Some(ty)),
            None => infer_scalar_type(else_expr, env),
        },
        parse::Expr::Call { name, name_at, .. } => {
            if let Some(builtin) = Builtin::from_name(name) {
                return builtin
                    .ret_ty()
                    .map(Some)
                    .ok_or_else(|| Refusal::VoidAsValue {
                        name: name.clone(),
                        at: *name_at,
                    });
            }
            let sig = env.funcs.get(name).ok_or_else(|| Refusal::UnknownFunction {
                name: name.clone(),
                at: *name_at,
            })?;
            sig.ret_ty.map(Some).ok_or_else(|| Refusal::VoidAsValue {
                name: name.clone(),
                at: *name_at,
            })
        }
        parse::Expr::Index {
            array, array_at, ..
        } => Ok(Some(env.lookup_array(array, *array_at)?.elem_ty)),
        parse::Expr::Length {
            array, array_at, ..
        } => {
            env.lookup_array(array, *array_at)?;
            Ok(Some(ScalarType::Int(IntegerType::I64)))
        }
    }
}

fn check_array_expr(
    expr: &parse::Expr,
    expected_elem: ScalarType,
    env: ExprEnv<'_>,
) -> Result<ArrayExpr, Refusal> {
    match expr {
        parse::Expr::Name(aname, at) => {
            let info = env.lookup_array(aname, *at)?;
            if info.elem_ty != expected_elem {
                return Err(Refusal::ArrayElemMismatch {
                    expected: expected_elem,
                    found: info.elem_ty,
                    at: *at,
                });
            }
            Ok(ArrayExpr::Ref(info.reference))
        }
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            at,
        } => Ok(ArrayExpr::If {
            cond: check_bool(cond, env, *at)?,
            then_arr: Box::new(check_array_expr(then_expr, expected_elem, env)?),
            else_arr: Box::new(check_array_expr(else_expr, expected_elem, env)?),
        }),
        _ => Err(Refusal::ExpectedArray {
            name: "<expr>".to_owned(),
            at: expr_pos(expr),
        }),
    }
}

pub(crate) fn check_args(
    name: &str,
    name_at: Position,
    sig: &FuncSig,
    args: &[parse::Expr],
    env: ExprEnv<'_>,
) -> Result<Vec<ArgExpr>, Refusal> {
    if args.len() != sig.params.len() {
        return Err(Refusal::WrongArgumentCount {
            name: name.to_owned(),
            expected: sig.params.len(),
            found: args.len(),
            at: name_at,
        });
    }
    let mut checked = Vec::with_capacity(args.len());
    for (arg, &param_ty) in args.iter().zip(&sig.params) {
        match param_ty {
            ParamType::Scalar(ty) => {
                checked.push(ArgExpr::Scalar(check_val(arg, ty, env)?));
            }
            ParamType::Array(elem_ty) => {
                checked.push(ArgExpr::Array(check_array_expr(arg, elem_ty, env)?));
            }
        }
    }
    Ok(checked)
}

fn check_single_arg(name: &str, name_at: Position, args: &[parse::Expr]) -> Result<(), Refusal> {
    if args.len() != 1 {
        return Err(Refusal::WrongArgumentCount {
            name: name.to_owned(),
            expected: 1,
            found: args.len(),
            at: name_at,
        });
    }
    Ok(())
}

fn check_builtin_call(
    builtin: Builtin,
    name: &str,
    name_at: Position,
    args: &[parse::Expr],
    expected: ScalarType,
    env: ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let ret_ty = builtin.ret_ty().ok_or_else(|| Refusal::VoidAsValue {
        name: name.to_owned(),
        at: name_at,
    })?;
    check_single_arg(name, name_at, args)?;
    if expected != ret_ty {
        return Err(Refusal::TypeMismatch {
            expected,
            found: ret_ty,
            at: name_at,
        });
    }
    match builtin {
        Builtin::Sqrt => Ok(ScalarExpr::Sqrt(Box::new(check_val(
            &args[0],
            ScalarType::F64,
            env,
        )?))),
        Builtin::ToF64 => {
            let arg_ty = infer_scalar_type(&args[0], env)?.ok_or_else(|| {
                Refusal::UntypedLiteral {
                    at: expr_pos(&args[0]),
                }
            })?;
            let from = match arg_ty {
                ScalarType::Int(ty) => ty,
                ScalarType::F64 => {
                    return Err(Refusal::ToF64OfF64 {
                        at: expr_pos(&args[0]),
                    });
                }
            };
            Ok(ScalarExpr::ToF64 {
                from,
                value: Box::new(check_val(&args[0], ScalarType::Int(from), env)?),
            })
        }
        Builtin::RoundToI64 | Builtin::TruncateToI64 => {
            if let Some(arg_ty) = infer_scalar_type(&args[0], env)? {
                if arg_ty != ScalarType::F64 {
                    return Err(Refusal::NoConversion {
                        from: arg_ty,
                        to: ScalarType::Int(IntegerType::I64),
                        at: expr_pos(&args[0]),
                    });
                }
            }
            let rounding = if builtin == Builtin::RoundToI64 {
                Rounding::TiesToEven
            } else {
                Rounding::TowardZero
            };
            Ok(ScalarExpr::RoundToI64 {
                rounding,
                value: Box::new(check_val(&args[0], ScalarType::F64, env)?),
            })
        }
        Builtin::Widen(to) => {
            let from_s = infer_scalar_type(&args[0], env)?.ok_or_else(|| {
                Refusal::UntypedLiteral {
                    at: expr_pos(&args[0]),
                }
            })?;
            let from = match from_s {
                ScalarType::Int(t) if can_widen(t, to) => t,
                _ => {
                    return Err(Refusal::NoConversion {
                        from: from_s,
                        to: ScalarType::Int(to),
                        at: expr_pos(&args[0]),
                    });
                }
            };
            Ok(ScalarExpr::Widen {
                to,
                value: Box::new(check_val(&args[0], ScalarType::Int(from), env)?),
            })
        }
        Builtin::Line | Builtin::Print { .. } => unreachable!("handled by ret_ty check above"),
    }
}

fn is_zero_int_literal(expr: &parse::Expr) -> bool {
    match expr {
        parse::Expr::Integer(mag, _) => mag.bits() == 0,
        parse::Expr::Negate(inner, _) => is_zero_int_literal(inner),
        _ => false,
    }
}

fn is_small_f64(bits: u64) -> bool {
    let v = f64::from_bits(bits).abs();
    v == 0.0 || v == 1.0 || v == 2.0
}

pub(crate) fn check_val(
    expr: &parse::Expr,
    expected: ScalarType,
    env: ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    check_val_ctx(expr, expected, env, false)
}

fn check_val_ctx(
    expr: &parse::Expr,
    expected: ScalarType,
    env: ExprEnv<'_>,
    in_op: bool,
) -> Result<ScalarExpr, Refusal> {
    match expr {
        parse::Expr::Integer(mag, at) => match expected {
            ScalarType::F64 => Err(Refusal::IntegerLiteralWhereF64 { at: *at }),
            ScalarType::Int(ty) => {
                let bits = mag.bits();
                if in_op && bits > 2 {
                    return Err(Refusal::BareLiteralInOp { at: *at });
                }
                if !ty.fits_literal(bits) {
                    return Err(Refusal::LiteralOutOfRange { ty, at: *at });
                }
                Ok(ScalarExpr::Literal { ty: expected, bits })
            }
        },
        parse::Expr::F64(lit, at) => match expected {
            ScalarType::F64 => {
                if in_op && !is_small_f64(lit.bits()) {
                    return Err(Refusal::BareLiteralInOp { at: *at });
                }
                Ok(ScalarExpr::Literal {
                    ty: ScalarType::F64,
                    bits: lit.bits(),
                })
            }
            ScalarType::Int(_) => Err(Refusal::F64WhereInteger { at: *at }),
        },
        parse::Expr::Negate(inner, at) => match expected {
            ScalarType::F64 => {
                if let parse::Expr::F64(lit, lit_at) = inner.as_ref() {
                    if in_op && !is_small_f64(lit.bits()) {
                        return Err(Refusal::BareLiteralInOp { at: *lit_at });
                    }
                    Ok(ScalarExpr::Literal {
                        ty: ScalarType::F64,
                        bits: lit.bits() ^ (1u64 << 63),
                    })
                } else {
                    Ok(ScalarExpr::F64Negate(Box::new(check_val_ctx(
                        inner,
                        ScalarType::F64,
                        env,
                        in_op,
                    )?)))
                }
            }
            ScalarType::Int(ty) => {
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
                        ty: expected,
                        bits: 0u64.wrapping_sub(mag.bits()),
                    })
                } else {
                    Ok(ScalarExpr::Binary {
                        op: BinOp::Sub,
                        ty,
                        left: Box::new(ScalarExpr::Literal {
                            ty: expected,
                            bits: 0,
                        }),
                        right: Box::new(check_val_ctx(inner, expected, env, in_op)?),
                    })
                }
            }
        },
        parse::Expr::Name(name, at) => {
            if let Some(info) = env.vars.get(name).copied() {
                if info.ty != expected {
                    return Err(Refusal::TypeMismatch {
                        expected,
                        found: info.ty,
                        at: *at,
                    });
                }
                Ok(ScalarExpr::Var {
                    var: info.var,
                    ty: info.ty,
                })
            } else if env.arrays.contains_key(name) {
                Err(Refusal::ArrayWhereScalar {
                    name: name.clone(),
                    at: *at,
                })
            } else {
                Err(Refusal::UnknownName {
                    name: name.clone(),
                    at: *at,
                })
            }
        }
        parse::Expr::Binary {
            op,
            left,
            right,
            at,
        } => match expected {
            ScalarType::F64 => Ok(ScalarExpr::F64Binary {
                op: f64_op_of(*op, *at)?,
                left: Box::new(check_val_ctx(left, expected, env, true)?),
                right: Box::new(check_val_ctx(right, expected, env, true)?),
            }),
            ScalarType::Int(ty) => {
                if matches!(op, BinOp::Div | BinOp::Rem) && is_zero_int_literal(right) {
                    return Err(Refusal::ZeroDivisor {
                        at: expr_pos(right),
                    });
                }
                if infer_scalar_type(left, env)?.is_none()
                    && infer_scalar_type(right, env)?.is_none()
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
        | parse::Expr::Or { at, .. } => Err(Refusal::ExpectedScalar { at: *at }),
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
        parse::Expr::Call {
            name,
            name_at,
            args,
        } => {
            if let Some(builtin) = Builtin::from_name(name) {
                return check_builtin_call(builtin, name, *name_at, args, expected, env);
            }
            let sig = env.funcs.get(name).ok_or_else(|| Refusal::UnknownFunction {
                name: name.clone(),
                at: *name_at,
            })?;
            let ret_ty = sig.ret_ty.ok_or_else(|| Refusal::VoidAsValue {
                name: name.clone(),
                at: *name_at,
            })?;
            if ret_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: ret_ty,
                    at: *name_at,
                });
            }
            let checked_args = check_args(name, *name_at, sig, args, env)?;
            Ok(ScalarExpr::Call {
                func: sig.id,
                ty: ret_ty,
                args: checked_args,
            })
        }
        parse::Expr::Index {
            array,
            array_at,
            index,
            at,
        } => {
            let info = env.lookup_array(array, *array_at)?;
            if info.elem_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: info.elem_ty,
                    at: *at,
                });
            }
            let idx = check_val(index, ScalarType::Int(IntegerType::I64), env)?;
            Ok(ScalarExpr::ArrayGet {
                array: info.reference,
                elem_ty: info.elem_ty,
                index: Box::new(idx),
            })
        }
        parse::Expr::Length {
            array,
            array_at,
            at,
        } => {
            let info = env.lookup_array(array, *array_at)?;
            let i64_ty = ScalarType::Int(IntegerType::I64);
            if expected != i64_ty {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: i64_ty,
                    at: *at,
                });
            }
            Ok(ScalarExpr::ArrayLen {
                array: info.reference,
            })
        }
    }
}

pub(crate) fn check_pair(
    left: &parse::Expr,
    right: &parse::Expr,
    env: ExprEnv<'_>,
) -> Result<(ScalarType, ScalarExpr, ScalarExpr), Refusal> {
    let ty = match infer_scalar_type(left, env)? {
        Some(ty) => ty,
        None => infer_scalar_type(right, env)?.ok_or_else(|| Refusal::UntypedLiteral {
            at: expr_pos(left),
        })?,
    };
    Ok((ty, check_val(left, ty, env)?, check_val(right, ty, env)?))
}

pub(crate) fn check_bool(
    expr: &parse::Expr,
    env: ExprEnv<'_>,
    at: Position,
) -> Result<BoolExpr, Refusal> {
    match expr {
        parse::Expr::Compare {
            rel,
            left,
            right,
            at: _,
        } => {
            let (ty, cl, cr) = check_pair(left, right, env)?;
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
        _ => Err(Refusal::ExpectedBool { at }),
    }
}
