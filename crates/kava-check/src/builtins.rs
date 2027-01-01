use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{IntegerType, Rounding, ScalarType};

use crate::env::{can_widen, expr_pos, ExprBuiltin, ExprEnv};
use crate::expr::{check_val, infer_value_type};
use crate::ir::{ScalarExpr, ToStringType, ValueType};
use crate::refusal::Refusal;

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

pub(crate) fn check_builtin_call(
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
                ValueType::Scalar(ScalarType::Int(_) | ScalarType::F64)
                | ValueType::Enum(_)
                | ValueType::Record(_)
                | ValueType::String => {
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
