use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, IntegerType, Relation, Rounding, ScalarType};

use crate::env::{
    can_widen, expr_pos, f64_op_of, is_print_builtin, ExprBuiltin, ExprEnv, FuncSig, ParamType,
    StmtBuiltin, VarInfo,
};
use crate::ir::{
    ArgExpr, ArrayExpr, BoolExpr, EnumId, RecordId, ScalarExpr, ToStringType, ValueType,
};
use crate::refusal::Refusal;

enum ResolvedField {
    EnumVariant {
        enum_id: EnumId,
        tag: u8,
    },
    ArrayLen(crate::ir::ArrayRef),
    StringLen,
    RecordField {
        record_id: RecordId,
        field_index: usize,
        field_ty: ValueType,
    },
}

fn resolve_variant_call_enum(
    enum_name: &str,
    enum_at: Position,
    variant: &str,
    variant_at: Position,
    env: ExprEnv<'_>,
) -> Result<EnumId, Refusal> {
    if let Some(&enum_id) = env.enums.get(enum_name) {
        return Ok(enum_id);
    }
    if env.arrays.contains_key(enum_name) && matches!(variant, "push" | "pop" | "clear") {
        return Err(Refusal::ArrayMethodAsValue {
            method: variant.to_owned(),
            at: variant_at,
        });
    }
    if env.vars.contains_key(enum_name)
        || env.arrays.contains_key(enum_name)
        || env.records.contains_key(enum_name)
        || env.funcs.contains_key(enum_name)
    {
        return Err(Refusal::NotAnEnum {
            name: enum_name.to_owned(),
            at: enum_at,
        });
    }
    Err(Refusal::UnknownName {
        name: enum_name.to_owned(),
        at: enum_at,
    })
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
    } else if env.records.contains_key(name) {
        Err(Refusal::RecordAsValue {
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

fn resolve_field(
    base: &parse::Expr,
    member: &str,
    member_at: Position,
    env: ExprEnv<'_>,
) -> Result<ResolvedField, Refusal> {
    if let parse::Expr::Name(name, base_at) = base {
        if let Some(&enum_id) = env.enums.get(name) {
            let tag = env.lookup_variant(enum_id, member, member_at)?;
            return Ok(ResolvedField::EnumVariant { enum_id, tag });
        }
        if env.records.contains_key(name) {
            return Err(Refusal::RecordAsValue {
                name: name.clone(),
                at: *base_at,
            });
        }
        if let Some(info) = env.arrays.get(name).copied() {
            if member == "length" {
                return Ok(ResolvedField::ArrayLen(info.reference));
            }
            return Err(Refusal::UnknownMember {
                base: name.clone(),
                member: member.to_owned(),
                at: member_at,
            });
        }
        if let Some(info) = env.vars.get(name).copied() {
            return match info.ty {
                ValueType::Record(record_id) => {
                    let (field_index, field_ty) = env.lookup_field(record_id, member, member_at)?;
                    Ok(ResolvedField::RecordField {
                        record_id,
                        field_index,
                        field_ty,
                    })
                }
                ValueType::String if member == "length" => Ok(ResolvedField::StringLen),
                _ if member == "length" => Err(Refusal::ExpectedArray {
                    name: name.clone(),
                    at: *base_at,
                }),
                _ => Err(Refusal::UnknownMember {
                    base: name.clone(),
                    member: member.to_owned(),
                    at: member_at,
                }),
            };
        }
        if member == "length" {
            return Err(Refusal::ExpectedArray {
                name: name.clone(),
                at: *base_at,
            });
        }
        return Err(Refusal::UnknownName {
            name: name.clone(),
            at: *base_at,
        });
    }

    match infer_value_type(base, env)? {
        Some(ValueType::Record(record_id)) => {
            let (field_index, field_ty) = env.lookup_field(record_id, member, member_at)?;
            Ok(ResolvedField::RecordField {
                record_id,
                field_index,
                field_ty,
            })
        }
        Some(ValueType::String) if member == "length" => Ok(ResolvedField::StringLen),
        Some(other) => Err(Refusal::FieldOnNonRecord {
            ty: env.type_name(other),
            member: member.to_owned(),
            at: member_at,
        }),
        None => Err(Refusal::FieldOnNonRecord {
            ty: "integer".to_owned(),
            member: member.to_owned(),
            at: member_at,
        }),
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
            if let Some(builtin) = ExprBuiltin::from_name(name) {
                return Ok(Some(builtin.ret_ty()));
            }
            if StmtBuiltin::from_name(name).is_some() || is_print_builtin(name) {
                return Err(Refusal::VoidAsValue {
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
        parse::Expr::Field {
            base,
            member,
            member_at,
            ..
        } => match resolve_field(base, member, *member_at, env)? {
            ResolvedField::EnumVariant { enum_id, .. } => Ok(Some(ValueType::Enum(enum_id))),
            ResolvedField::ArrayLen(_) | ResolvedField::StringLen => {
                Ok(Some(ValueType::Scalar(ScalarType::Int(IntegerType::I64))))
            }
            ResolvedField::RecordField { field_ty, .. } => Ok(Some(field_ty)),
        },
        parse::Expr::VariantCall {
            enum_name,
            enum_at,
            variant,
            variant_at,
            ..
        } => {
            let enum_id =
                resolve_variant_call_enum(enum_name, *enum_at, variant, *variant_at, env)?;
            let _ = env.lookup_variant(enum_id, variant, *variant_at)?;
            Ok(Some(ValueType::Enum(enum_id)))
        }
        parse::Expr::RecordLit { name, name_at, .. } => {
            let record_id = *env.records.get(name).ok_or_else(|| Refusal::NotARecord {
                name: name.clone(),
                at: *name_at,
            })?;
            Ok(Some(ValueType::Record(record_id)))
        }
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
    builtin: ExprBuiltin,
    name: &str,
    name_at: Position,
    args: &[parse::Expr],
    expected: ValueType,
    env: ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let ret_val_ty = builtin.ret_ty();
    check_single_arg(name, name_at, args)?;
    if expected != ret_val_ty {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: env.type_name(ret_val_ty),
            at: name_at,
        });
    }
    match builtin {
        ExprBuiltin::Sqrt => Ok(ScalarExpr::Sqrt(Box::new(check_val(
            &args[0],
            ValueType::Scalar(ScalarType::F64),
            env,
        )?))),
        ExprBuiltin::ToF64 => {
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
                ValueType::Enum(_) | ValueType::Record(_) | ValueType::String => {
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
        ExprBuiltin::RoundToI64 | ExprBuiltin::TruncateToI64 => {
            if let Some(arg_ty) = infer_value_type(&args[0], env)? {
                if arg_ty != ValueType::Scalar(ScalarType::F64) {
                    return Err(Refusal::NoConversion {
                        from: env.type_name(arg_ty),
                        to: ScalarType::Int(IntegerType::I64).as_str().to_owned(),
                        at: expr_pos(&args[0]),
                    });
                }
            }
            let rounding = if builtin == ExprBuiltin::RoundToI64 {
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
        ExprBuiltin::Widen(to) => {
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
        ExprBuiltin::ToString => {
            let arg_ty = infer_value_type(&args[0], env)?.ok_or_else(|| {
                Refusal::UntypedLiteral {
                    at: expr_pos(&args[0]),
                }
            })?;
            let to_str_ty = match arg_ty {
                ValueType::String => {
                    return Err(Refusal::NoConversion {
                        from: "string".to_owned(),
                        to: "string".to_owned(),
                        at: expr_pos(&args[0]),
                    });
                }
                ValueType::Record(id) => {
                    return Err(Refusal::ToStringRecord {
                        record_name: env.record_defs.get(id).name.clone(),
                        at: expr_pos(&args[0]),
                    });
                }
                ValueType::Scalar(s) => ToStringType::Scalar(s),
                ValueType::Enum(id) => {
                    let def = env.enum_defs.get(id);
                    if def.has_payload() {
                        return Err(Refusal::ToStringPayloadEnum {
                            enum_name: def.name.clone(),
                            at: expr_pos(&args[0]),
                        });
                    }
                    ToStringType::Enum(id)
                }
            };
            Ok(ScalarExpr::ToString {
                ty: to_str_ty,
                value: Box::new(check_val(&args[0], to_str_ty.as_value_type(), env)?),
            })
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
            ValueType::Enum(_) | ValueType::Record(_) | ValueType::String => {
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
            ValueType::Enum(_) | ValueType::Record(_) | ValueType::String => {
                Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: "f64".to_owned(),
                    at: *at,
                })
            }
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
            ValueType::Record(id) => Err(Refusal::RecordArithmetic {
                record_name: env.record_defs.get(id).name.clone(),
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
            ValueType::Record(id) => Err(Refusal::RecordArithmetic {
                record_name: env.record_defs.get(id).name.clone(),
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
            if let Some(builtin) = ExprBuiltin::from_name(name) {
                return check_builtin_call(builtin, name, *name_at, args, expected, env);
            }
            if StmtBuiltin::from_name(name).is_some() || is_print_builtin(name) {
                return Err(Refusal::VoidAsValue {
                    name: name.clone(),
                    at: *name_at,
                });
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
        parse::Expr::Field {
            base,
            member,
            member_at,
            at,
        } => match resolve_field(base, member, *member_at, env)? {
            ResolvedField::EnumVariant { enum_id, tag } => {
                let found = ValueType::Enum(enum_id);
                if expected != found {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(found),
                        at: expr_pos(base),
                    });
                }
                let def = env.enum_defs.get(enum_id);
                let vdef = &def.variants[usize::from(tag)];
                if !vdef.fields.is_empty() {
                    return Err(Refusal::VariantNeedsPayload {
                        enum_name: def.name.clone(),
                        variant: vdef.name.clone(),
                        expected: vdef.fields.len(),
                        at: *member_at,
                    });
                }
                Ok(ScalarExpr::EnumVariant {
                    enum_id,
                    tag,
                    payload: Vec::new(),
                })
            }
            ResolvedField::ArrayLen(array) => {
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
            ResolvedField::StringLen => {
                let i64_ty = ValueType::Scalar(ScalarType::Int(IntegerType::I64));
                if expected != i64_ty {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(i64_ty),
                        at: *at,
                    });
                }
                let checked_base = check_val(base, ValueType::String, env)?;
                Ok(ScalarExpr::StringLen(Box::new(checked_base)))
            }
            ResolvedField::RecordField {
                record_id,
                field_index,
                field_ty,
            } => {
                if expected != field_ty {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(field_ty),
                        at: *member_at,
                    });
                }
                let checked_base = check_val(base, ValueType::Record(record_id), env)?;
                Ok(ScalarExpr::FieldGet {
                    base: Box::new(checked_base),
                    record_id,
                    field_index,
                    field_ty,
                })
            }
        },
        parse::Expr::VariantCall {
            enum_name,
            enum_at,
            variant,
            variant_at,
            args,
            at: _,
        } => {
            let enum_id =
                resolve_variant_call_enum(enum_name, *enum_at, variant, *variant_at, env)?;
            let tag = env.lookup_variant(enum_id, variant, *variant_at)?;
            let found = ValueType::Enum(enum_id);
            if expected != found {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(found),
                    at: *enum_at,
                });
            }
            let def = env.enum_defs.get(enum_id);
            let vdef = &def.variants[usize::from(tag)];
            if vdef.fields.is_empty() {
                return Err(Refusal::VariantHasNoPayload {
                    enum_name: def.name.clone(),
                    variant: vdef.name.clone(),
                    at: *variant_at,
                });
            }
            if args.len() != vdef.fields.len() {
                return Err(Refusal::WrongVariantPayloadCount {
                    enum_name: def.name.clone(),
                    variant: vdef.name.clone(),
                    expected: vdef.fields.len(),
                    found: args.len(),
                    at: *variant_at,
                });
            }
            let mut payload = Vec::with_capacity(args.len());
            for (arg, &fty) in args.iter().zip(&vdef.fields) {
                payload.push(check_val(arg, fty, env)?);
            }
            Ok(ScalarExpr::EnumVariant {
                enum_id,
                tag,
                payload,
            })
        }
        parse::Expr::RecordLit {
            name,
            name_at,
            base,
            fields,
            at,
        } => {
            let record_id = *env.records.get(name).ok_or_else(|| Refusal::NotARecord {
                name: name.clone(),
                at: *name_at,
            })?;
            let found = ValueType::Record(record_id);
            if expected != found {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(found),
                    at: *name_at,
                });
            }
            let def = env.record_defs.get(record_id);
            let mut seen = vec![false; def.fields.len()];
            let checked_base = match base {
                Some(b) => Some(Box::new(check_val(b, found, env)?)),
                None => None,
            };
            let mut checked_fields = Vec::with_capacity(fields.len());
            for (fname, fat, fexpr) in fields {
                let (idx, fty) = env.lookup_field(record_id, fname, *fat)?;
                if seen[idx] {
                    return Err(Refusal::DuplicateField {
                        record_name: def.name.clone(),
                        field: fname.clone(),
                        at: *fat,
                    });
                }
                seen[idx] = true;
                let val = check_val(fexpr, fty, env)?;
                checked_fields.push((idx, val));
            }
            if let Some(base) = checked_base {
                Ok(ScalarExpr::RecordUpdate {
                    record_id,
                    base,
                    updates: checked_fields,
                })
            } else {
                for (idx, field) in def.fields.iter().enumerate() {
                    if !seen[idx] {
                        return Err(Refusal::MissingField {
                            record_name: def.name.clone(),
                            field: field.name.clone(),
                            at: *at,
                        });
                    }
                }
                Ok(ScalarExpr::RecordLit {
                    record_id,
                    fields: checked_fields,
                })
            }
        }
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
                ValueType::Record(id) if !matches!(rel, Relation::Equal | Relation::NotEqual) => {
                    return Err(Refusal::RecordOrderedCompare {
                        record_name: env.record_defs.get(id).name.clone(),
                        at: *cmp_at,
                    });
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
