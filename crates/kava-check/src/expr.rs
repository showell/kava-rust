use std::collections::BTreeMap;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, IntegerType, Rounding, ScalarType};

use crate::env::{
    binop_of, can_widen, expr_pos, f64_op_of, lookup_array, relation_of, widen_target, ArrayInfo,
    FuncSig, ParamType, VarInfo,
};
use crate::ir::{ArgExpr, ArrayExpr, ArrayRef, BoolExpr, BoundsCheck, ScalarExpr, OverflowCheck, Var};
use crate::refusal::Refusal;

pub(crate) fn bounds_for(
    array: ArrayRef,
    idx: &ScalarExpr,
    proven: &BTreeMap<Var, ArrayRef>,
) -> BoundsCheck {
    match idx {
        ScalarExpr::Var { var, .. } if proven.get(var) == Some(&array) => BoundsCheck::Proven,
        _ => BoundsCheck::Checked,
    }
}

pub(crate) fn infer_scalar_type(
    expr: &parse::Expr,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
) -> Option<ScalarType> {
    match expr {
        parse::Expr::Integer(_, _) | parse::Expr::Compare { .. } => None,
        parse::Expr::F64(_, _) => Some(ScalarType::F64),
        parse::Expr::Negate(inner, _) => infer_scalar_type(inner, funcs, vars, arrays),
        parse::Expr::Name(name, _) => vars.get(name).map(|v| v.ty),
        parse::Expr::Binary { left, right, .. } => infer_scalar_type(left, funcs, vars, arrays)
            .or_else(|| infer_scalar_type(right, funcs, vars, arrays)),
        parse::Expr::Ternary {
            then_expr,
            else_expr,
            ..
        } => infer_scalar_type(then_expr, funcs, vars, arrays)
            .or_else(|| infer_scalar_type(else_expr, funcs, vars, arrays)),
        parse::Expr::Call { name, .. } if name == "sqrt" || name == "to_f64" => {
            Some(ScalarType::F64)
        }
        parse::Expr::Call { name, .. } if name == "round_to_i64" || name == "truncate_to_i64" => {
            Some(ScalarType::Int(IntegerType::I64))
        }
        parse::Expr::Call { name, .. } if widen_target(name).is_some() => {
            widen_target(name).map(ScalarType::Int)
        }
        parse::Expr::Call { name, .. } => funcs.get(name).and_then(|f| f.ret_ty),
        parse::Expr::Index { array, .. } => arrays.get(array).map(|a| a.elem_ty),
        parse::Expr::Length { .. } => Some(ScalarType::Int(IntegerType::I64)),
    }
}

fn check_array_expr(
    expr: &parse::Expr,
    expected_elem: ScalarType,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    proven: &BTreeMap<Var, ArrayRef>,
) -> Result<ArrayExpr, Refusal> {
    match expr {
        parse::Expr::Name(aname, at) => {
            let info = lookup_array(aname, *at, arrays)?;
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
            cond: check_bool(cond, funcs, vars, arrays, proven, *at)?,
            then_arr: Box::new(check_array_expr(
                then_expr,
                expected_elem,
                funcs,
                vars,
                arrays,
                proven,
            )?),
            else_arr: Box::new(check_array_expr(
                else_expr,
                expected_elem,
                funcs,
                vars,
                arrays,
                proven,
            )?),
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
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    proven: &BTreeMap<Var, ArrayRef>,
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
                checked.push(ArgExpr::Scalar(check_val(
                    arg, ty, funcs, vars, arrays, proven,
                )?));
            }
            ParamType::Array(elem_ty) => {
                checked.push(ArgExpr::Array(check_array_expr(
                    arg, elem_ty, funcs, vars, arrays, proven,
                )?));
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
    name: &str,
    name_at: Position,
    args: &[parse::Expr],
    expected: ScalarType,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    proven: &BTreeMap<Var, ArrayRef>,
) -> Option<Result<ScalarExpr, Refusal>> {
    if name == "sqrt" {
        return Some((|| {
            check_single_arg(name, name_at, args)?;
            if expected != ScalarType::F64 {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: ScalarType::F64,
                    at: name_at,
                });
            }
            Ok(ScalarExpr::Sqrt(Box::new(check_val(
                &args[0],
                ScalarType::F64,
                funcs,
                vars,
                arrays,
                proven,
            )?)))
        })());
    }
    if name == "to_f64" {
        return Some((|| {
            check_single_arg(name, name_at, args)?;
            if expected != ScalarType::F64 {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: ScalarType::F64,
                    at: name_at,
                });
            }
            let arg_ty = infer_scalar_type(&args[0], funcs, vars, arrays)
                .unwrap_or(ScalarType::Int(IntegerType::I64));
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
                value: Box::new(check_val(
                    &args[0],
                    ScalarType::Int(from),
                    funcs,
                    vars,
                    arrays,
                    proven,
                )?),
            })
        })());
    }
    if name == "round_to_i64" || name == "truncate_to_i64" {
        return Some((|| {
            check_single_arg(name, name_at, args)?;
            let i64_ty = ScalarType::Int(IntegerType::I64);
            if expected != i64_ty {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: i64_ty,
                    at: name_at,
                });
            }
            let arg_ty = infer_scalar_type(&args[0], funcs, vars, arrays).unwrap_or(ScalarType::F64);
            if arg_ty != ScalarType::F64 {
                return Err(Refusal::NoConversion {
                    from: arg_ty,
                    to: i64_ty,
                    at: expr_pos(&args[0]),
                });
            }
            let rounding = if name == "round_to_i64" {
                Rounding::TiesToEven
            } else {
                Rounding::TowardZero
            };
            Ok(ScalarExpr::RoundToI64 {
                rounding,
                value: Box::new(check_val(&args[0], ScalarType::F64, funcs, vars, arrays, proven)?),
            })
        })());
    }
    if let Some(to) = widen_target(name) {
        return Some((|| {
            check_single_arg(name, name_at, args)?;
            let to_s = ScalarType::Int(to);
            if expected != to_s {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: to_s,
                    at: name_at,
                });
            }
            let from_s = infer_scalar_type(&args[0], funcs, vars, arrays)
                .ok_or_else(|| Refusal::ExpectedInt {
                    at: expr_pos(&args[0]),
                })?;
            let from = match from_s {
                ScalarType::Int(t) if can_widen(t, to) => t,
                _ => {
                    return Err(Refusal::NoConversion {
                        from: from_s,
                        to: to_s,
                        at: expr_pos(&args[0]),
                    });
                }
            };
            Ok(ScalarExpr::Widen {
                to,
                value: Box::new(check_val(
                    &args[0],
                    ScalarType::Int(from),
                    funcs,
                    vars,
                    arrays,
                    proven,
                )?),
            })
        })());
    }
    None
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
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    proven: &BTreeMap<Var, ArrayRef>,
) -> Result<ScalarExpr, Refusal> {
    check_val_ctx(expr, expected, funcs, vars, arrays, proven, false)
}

fn check_val_ctx(
    expr: &parse::Expr,
    expected: ScalarType,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    proven: &BTreeMap<Var, ArrayRef>,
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
                        funcs,
                        vars,
                        arrays,
                        proven,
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
                        right: Box::new(check_val_ctx(
                            inner, expected, funcs, vars, arrays, proven, in_op,
                        )?),
                        overflow: OverflowCheck::Checked,
                    })
                }
            }
        },
        parse::Expr::Name(name, at) => {
            if let Some(info) = vars.get(name).copied() {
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
            } else if arrays.contains_key(name) {
                Err(Refusal::ArrayWhereInt {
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
                left: Box::new(check_val_ctx(
                    left, expected, funcs, vars, arrays, proven, true,
                )?),
                right: Box::new(check_val_ctx(
                    right, expected, funcs, vars, arrays, proven, true,
                )?),
            }),
            ScalarType::Int(ty) => {
                if matches!(op, parse::BinOp::Div | parse::BinOp::Rem)
                    && is_zero_int_literal(right)
                {
                    return Err(Refusal::ZeroDivisor {
                        at: expr_pos(right),
                    });
                }
                if infer_scalar_type(left, funcs, vars, arrays).is_none()
                    && infer_scalar_type(right, funcs, vars, arrays).is_none()
                {
                    return Err(Refusal::UntypedLiteral { at: expr_pos(left) });
                }
                Ok(ScalarExpr::Binary {
                    op: binop_of(*op),
                    ty,
                    left: Box::new(check_val_ctx(
                        left, expected, funcs, vars, arrays, proven, true,
                    )?),
                    right: Box::new(check_val_ctx(
                        right, expected, funcs, vars, arrays, proven, true,
                    )?),
                    overflow: OverflowCheck::Checked,
                })
            }
        },
        parse::Expr::Compare { at, .. } => Err(Refusal::ExpectedScalar { at: *at }),
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            at,
        } => Ok(ScalarExpr::If {
            ty: expected,
            cond: check_bool(cond, funcs, vars, arrays, proven, *at)?,
            then_expr: Box::new(check_val_ctx(
                then_expr, expected, funcs, vars, arrays, proven, in_op,
            )?),
            else_expr: Box::new(check_val_ctx(
                else_expr, expected, funcs, vars, arrays, proven, in_op,
            )?),
        }),
        parse::Expr::Call {
            name,
            name_at,
            args,
        } => {
            if let Some(res) =
                check_builtin_call(name, *name_at, args, expected, funcs, vars, arrays, proven)
            {
                return res;
            }
            let sig = funcs
                .get(name)
                .ok_or_else(|| Refusal::UnknownFunction {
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
            let checked_args = check_args(name, *name_at, sig, args, funcs, vars, arrays, proven)?;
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
            let info = lookup_array(array, *array_at, arrays)?;
            if info.elem_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: info.elem_ty,
                    at: *at,
                });
            }
            let idx = check_val(
                index,
                ScalarType::Int(IntegerType::I64),
                funcs,
                vars,
                arrays,
                proven,
            )?;
            let bounds = bounds_for(info.reference, &idx, proven);
            Ok(ScalarExpr::ArrayGet {
                array: info.reference,
                elem_ty: info.elem_ty,
                index: Box::new(idx),
                bounds,
            })
        }
        parse::Expr::Length {
            array,
            array_at,
            at,
        } => {
            let info = lookup_array(array, *array_at, arrays)?;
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
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    proven: &BTreeMap<Var, ArrayRef>,
) -> Result<(ScalarType, ScalarExpr, ScalarExpr), Refusal> {
    let ty = infer_scalar_type(left, funcs, vars, arrays)
        .or_else(|| infer_scalar_type(right, funcs, vars, arrays))
        .ok_or_else(|| Refusal::UntypedLiteral { at: expr_pos(left) })?;
    Ok((
        ty,
        check_val(left, ty, funcs, vars, arrays, proven)?,
        check_val(right, ty, funcs, vars, arrays, proven)?,
    ))
}

pub(crate) fn check_bool(
    expr: &parse::Expr,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    proven: &BTreeMap<Var, ArrayRef>,
    at: Position,
) -> Result<BoolExpr, Refusal> {
    match expr {
        parse::Expr::Compare {
            rel,
            left,
            right,
            at: _,
        } => {
            let (ty, cl, cr) = check_pair(left, right, funcs, vars, arrays, proven)?;
            Ok(BoolExpr::Compare {
                rel: relation_of(*rel),
                ty,
                left: Box::new(cl),
                right: Box::new(cr),
            })
        }
        _ => Err(Refusal::ExpectedBool { at }),
    }
}
