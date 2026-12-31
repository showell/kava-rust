use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, IntegerType, Relation, Rounding, ScalarType};

use crate::env::{
    can_widen, expr_pos, f64_op_of, Builtin, ExprEnv, FuncSig, ParamType, VarInfo,
};
use crate::ir::{ArgExpr, ArrayExpr, BoolExpr, EnumId, ScalarExpr, ValueType};
use crate::refusal::Refusal;

enum ResolvedMember {
    EnumVariant { enum_id: EnumId, tag: u8 },
    ArrayLen(crate::ir::ArrayRef),
    StringLen(crate::ir::Var),
}

fn resolve_name(name: &str, at: Position, env: ExprEnv<'_>) -> Result<VarInfo, Refusal> {
    if let Some(info) = env.vars.get(name).copied() {
        Ok(info)
    } else if env.arrays.contains_key(name) {
        Err(Refusal::ArrayWhereScalar {
            name: name.to_owned(),
            at,
        })
    } else if env.enums.contains_key(name) {
        Err(Refusal::EnumAsValue {
            name: name.to_owned(),
            at,
        })
    } else {
        Err(Refusal::UnknownName {
            name: name.to_owned(),
            at,
        })
    }
}

fn resolve_member(
    base: &str,
    base_at: Position,
    member: &str,
    member_at: Position,
    env: ExprEnv<'_>,
) -> Result<ResolvedMember, Refusal> {
    if let Some(&enum_id) = env.enums.get(base) {
        let tag = env.lookup_variant(enum_id, member, member_at)?;
        Ok(ResolvedMember::EnumVariant { enum_id, tag })
    } else if member == "length" {
        if let Some(info) = env.arrays.get(base).copied() {
            Ok(ResolvedMember::ArrayLen(info.reference))
        } else if let Some(info) = env.vars.get(base).copied() {
            if info.ty == ValueType::String {
                Ok(ResolvedMember::StringLen(info.var))
            } else {
                Err(Refusal::ExpectedArray {
                    name: base.to_owned(),
                    at: base_at,
                })
            }
        } else {
            Err(Refusal::ExpectedArray {
                name: base.to_owned(),
                at: base_at,
            })
        }
    } else if env.arrays.contains_key(base) || env.vars.contains_key(base) {
        Err(Refusal::UnknownMember {
            base: base.to_owned(),
            member: member.to_owned(),
            at: member_at,
        })
    } else {
        Err(Refusal::UnknownName {
            name: base.to_owned(),
            at: base_at,
        })
    }
}

pub(crate) fn infer_value_type(
    expr: &parse::Expr,
    env: ExprEnv<'_>,
) -> Result<Option<ValueType>, Refusal> {
    match expr {
        parse::Expr::Integer(_, _) => Ok(None),
        parse::Expr::Compare { at, .. }
        | parse::Expr::Not(_, at)
        | parse::Expr::And { at, .. }
        | parse::Expr::Or { at, .. } => Err(Refusal::ExpectedScalar { at: *at }),
        parse::Expr::F64(_, _) => Ok(Some(ValueType::Scalar(ScalarType::F64))),
        parse::Expr::String(_, _) => Ok(Some(ValueType::String)),
        parse::Expr::Negate(inner, _) => infer_value_type(inner, env),
        parse::Expr::Name(name, at) => Ok(Some(resolve_name(name, *at, env)?.ty)),
        parse::Expr::Binary { left, right, .. } => match infer_value_type(left, env)? {
            Some(ty) => Ok(Some(ty)),
            None => infer_value_type(right, env),
        },
        parse::Expr::Ternary {
            then_expr,
            else_expr,
            ..
        } => match infer_value_type(then_expr, env)? {
            Some(ty) => Ok(Some(ty)),
            None => infer_value_type(else_expr, env),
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
        parse::Expr::Member {
            base,
            base_at,
            member,
            member_at,
            ..
        } => match resolve_member(base, *base_at, member, *member_at, env)? {
            ResolvedMember::EnumVariant { enum_id, .. } => Ok(Some(ValueType::Enum(enum_id))),
            ResolvedMember::ArrayLen(_) | ResolvedMember::StringLen(_) => {
                Ok(Some(ValueType::Scalar(ScalarType::Int(IntegerType::I64))))
            }
        },
    }
}

fn check_array_expr(
    expr: &parse::Expr,
    expected_elem: ValueType,
    env: ExprEnv<'_>,
) -> Result<ArrayExpr, Refusal> {
    match expr {
        parse::Expr::Name(aname, at) => {
            let info = env.lookup_array(aname, *at)?;
            if info.elem_ty != expected_elem {
                return Err(Refusal::ArrayElemMismatch {
                    expected: env.type_name(expected_elem),
                    found: env.type_name(info.elem_ty),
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
    expected: ValueType,
    env: ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let ret_val_ty = builtin.ret_ty().ok_or_else(|| Refusal::VoidAsValue {
        name: name.to_owned(),
        at: name_at,
    })?;
    check_single_arg(name, name_at, args)?;
    if expected != ret_val_ty {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: env.type_name(ret_val_ty),
            at: name_at,
        });
    }
    match builtin {
        Builtin::Sqrt => Ok(ScalarExpr::Sqrt(Box::new(check_val(
            &args[0],
            ValueType::Scalar(ScalarType::F64),
            env,
        )?))),
        Builtin::ToF64 => {
            let arg_ty = infer_value_type(&args[0], env)?.ok_or_else(|| {
                Refusal::UntypedLiteral {
                    at: expr_pos(&args[0]),
                }
            })?;
            let from = match arg_ty {
                ValueType::Scalar(ScalarType::Int(ty)) => ty,
                ValueType::Scalar(ScalarType::F64) => {
                    return Err(Refusal::ToF64OfF64 {
                        at: expr_pos(&args[0]),
                    });
                }
                ValueType::Enum(_) | ValueType::String => {
                    return Err(Refusal::NoConversion {
                        from: env.type_name(arg_ty),
                        to: ScalarType::F64.as_str().to_owned(),
                        at: expr_pos(&args[0]),
                    });
                }
            };
            Ok(ScalarExpr::ToF64 {
                from,
                value: Box::new(check_val(
                    &args[0],
                    ValueType::Scalar(ScalarType::Int(from)),
                    env,
                )?),
            })
        }
        Builtin::RoundToI64 | Builtin::TruncateToI64 => {
            if let Some(arg_ty) = infer_value_type(&args[0], env)? {
                if arg_ty != ValueType::Scalar(ScalarType::F64) {
                    return Err(Refusal::NoConversion {
                        from: env.type_name(arg_ty),
                        to: ScalarType::Int(IntegerType::I64).as_str().to_owned(),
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
                value: Box::new(check_val(
                    &args[0],
                    ValueType::Scalar(ScalarType::F64),
                    env,
                )?),
            })
        }
        Builtin::Widen(to) => {
            let from_s = infer_value_type(&args[0], env)?.ok_or_else(|| {
                Refusal::UntypedLiteral {
                    at: expr_pos(&args[0]),
                }
            })?;
            let from = match from_s {
                ValueType::Scalar(ScalarType::Int(t)) if can_widen(t, to) => t,
                _ => {
                    return Err(Refusal::NoConversion {
                        from: env.type_name(from_s),
                        to: ScalarType::Int(to).as_str().to_owned(),
                        at: expr_pos(&args[0]),
                    });
                }
            };
            Ok(ScalarExpr::Widen {
                to,
                value: Box::new(check_val(
                    &args[0],
                    ValueType::Scalar(ScalarType::Int(from)),
                    env,
                )?),
            })
        }
        Builtin::ToString => {
            let arg_ty = infer_value_type(&args[0], env)?.ok_or_else(|| {
                Refusal::UntypedLiteral {
                    at: expr_pos(&args[0]),
                }
            })?;
            if arg_ty == ValueType::String {
                return Err(Refusal::NoConversion {
                    from: "string".to_owned(),
                    to: "string".to_owned(),
                    at: expr_pos(&args[0]),
                });
            }
            Ok(ScalarExpr::ToString {
                ty: arg_ty,
                value: Box::new(check_val(&args[0], arg_ty, env)?),
            })
        }
        Builtin::Line | Builtin::Background | Builtin::Stroke | Builtin::Print { .. } => {
            unreachable!("handled by ret_ty check above")
        }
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
    expected: ValueType,
    env: ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    check_val_ctx(expr, expected, env, false)
}

fn check_val_ctx(
    expr: &parse::Expr,
    expected: ValueType,
    env: ExprEnv<'_>,
    in_op: bool,
) -> Result<ScalarExpr, Refusal> {
    match expr {
        parse::Expr::Integer(mag, at) => match expected {
            ValueType::Scalar(ScalarType::F64) => Err(Refusal::IntegerLiteralWhereF64 { at: *at }),
            ValueType::Enum(_) | ValueType::String => Err(Refusal::TypeMismatch {
                expected: env.type_name(expected),
                found: "integer".to_owned(),
                at: *at,
            }),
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
            ValueType::Scalar(ScalarType::F64) => {
                if in_op && !is_small_f64(lit.bits()) {
                    return Err(Refusal::BareLiteralInOp { at: *at });
                }
                Ok(ScalarExpr::Literal {
                    ty: ScalarType::F64,
                    bits: lit.bits(),
                })
            }
            ValueType::Scalar(ScalarType::Int(_)) => Err(Refusal::F64WhereInteger { at: *at }),
            ValueType::Enum(_) | ValueType::String => Err(Refusal::TypeMismatch {
                expected: env.type_name(expected),
                found: "f64".to_owned(),
                at: *at,
            }),
        },
        parse::Expr::String(s, at) => match expected {
            ValueType::String => Ok(ScalarExpr::StringLiteral(s.clone())),
            _ => Err(Refusal::TypeMismatch {
                expected: env.type_name(expected),
                found: "string".to_owned(),
                at: *at,
            }),
        },
        parse::Expr::Negate(inner, at) => match expected {
            ValueType::Enum(id) => Err(Refusal::EnumArithmetic {
                enum_name: env.enum_defs.get(id).name.clone(),
                at: *at,
            }),
            ValueType::String => Err(Refusal::StringArithmetic { at: *at }),
            ValueType::Scalar(ScalarType::F64) => {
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
            let info = resolve_name(name, *at, env)?;
            if info.ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(info.ty),
                    at: *at,
                });
            }
            Ok(ScalarExpr::Var {
                var: info.var,
                ty: info.ty,
            })
        }
        parse::Expr::Binary {
            op,
            left,
            right,
            at,
        } => match expected {
            ValueType::Enum(id) => Err(Refusal::EnumArithmetic {
                enum_name: env.enum_defs.get(id).name.clone(),
                at: *at,
            }),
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
                    expected: env.type_name(expected),
                    found: env.type_name(ret_ty),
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
        parse::Expr::Member {
            base,
            base_at,
            member,
            member_at,
            at,
        } => match resolve_member(base, *base_at, member, *member_at, env)? {
            ResolvedMember::EnumVariant { enum_id, tag } => {
                let found = ValueType::Enum(enum_id);
                if expected != found {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(found),
                        at: *base_at,
                    });
                }
                Ok(ScalarExpr::EnumVariant { enum_id, tag })
            }
            ResolvedMember::ArrayLen(array) => {
                let i64_ty = ValueType::Scalar(ScalarType::Int(IntegerType::I64));
                if expected != i64_ty {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(i64_ty),
                        at: *at,
                    });
                }
                Ok(ScalarExpr::ArrayLen { array })
            }
            ResolvedMember::StringLen(var) => {
                let i64_ty = ValueType::Scalar(ScalarType::Int(IntegerType::I64));
                if expected != i64_ty {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(i64_ty),
                        at: *at,
                    });
                }
                Ok(ScalarExpr::StringLen(Box::new(ScalarExpr::Var {
                    var,
                    ty: ValueType::String,
                })))
            }
        },
    }
}

pub(crate) fn check_pair(
    left: &parse::Expr,
    right: &parse::Expr,
    env: ExprEnv<'_>,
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
    env: ExprEnv<'_>,
    at: Position,
) -> Result<BoolExpr, Refusal> {
    match expr {
        parse::Expr::Compare {
            rel,
            left,
            right,
            at: cmp_at,
        } => {
            let (ty, cl, cr) = check_pair(left, right, env)?;
            match ty {
                ValueType::Enum(id) if !matches!(rel, Relation::Equal | Relation::NotEqual) => {
                    return Err(Refusal::EnumOrderedCompare {
                        enum_name: env.enum_defs.get(id).name.clone(),
                        at: *cmp_at,
                    });
                }
                ValueType::String if !matches!(rel, Relation::Equal | Relation::NotEqual) => {
                    return Err(Refusal::StringOrderedCompare { at: *cmp_at });
                }
                _ => {}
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
        _ => Err(Refusal::ExpectedBool { at }),
    }
}
