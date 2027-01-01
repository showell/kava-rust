use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, Id, IntegerType, Relation, ScalarType};

use crate::affine::{check_affine_binary, check_affine_negate};
use crate::builtins::check_builtin_call;
use crate::env::{
    ensure_fresh_name, expr_pos, f64_op_of, is_print_builtin, ExprBuiltin, ExprEnv, FuncSig,
    ParamType, StmtBuiltin,
};
use crate::generics::resolve_generic_call;
pub(crate) use crate::infer::infer_value_type;
use crate::ir::{ArgExpr, ArrayExpr, BoolExpr, MatchBindId, RecordId, ScalarExpr, ValueType};
use crate::match_expr::{check_match_expr, MatchExprSpec};
use crate::methods::check_method_call_expr;
use crate::refusal::Refusal;
use crate::resolve::{
    resolve_field, resolve_name, resolve_record, resolve_variant_call, ResolvedField, ResolvedName,
    ResolvedVariantCall,
};

pub(crate) fn check_array_expr(
    expr: &parse::Expr,
    expected_elem: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ArrayExpr, Refusal> {
    match expr {
        parse::Expr::Name(aname, at) => {
            let info = env.lookup_array(aname, *at)?;
            if info.readonly {
                return Err(Refusal::PassReadonlyArray {
                    name: aname.clone(),
                    at: *at,
                });
            }
            if info.elem_ty != expected_elem {
                return Err(Refusal::ArrayElemMismatch {
                    expected: env.type_name(expected_elem),
                    found: env.type_name(info.elem_ty),
                    at: *at,
                });
            }
            Ok(ArrayExpr::Ref(info.reference))
        }
        parse::Expr::Field {
            base,
            member,
            member_at,
            ..
        } => {
            if let parse::Expr::Name(mod_name, mod_at) = base.as_ref() {
                if env.modules.contains_key(mod_name) {
                    let _ = env.lookup_module_array(mod_name, *mod_at, member, *member_at)?;
                    return Err(Refusal::PassReadonlyArray {
                        name: format!("{mod_name}.{member}"),
                        at: *member_at,
                    });
                }
            }
            Err(Refusal::ExpectedArray {
                name: "<expr>".to_owned(),
                at: expr_pos(expr),
            })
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
        parse::Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } if then_branch.binds.is_empty() && else_branch.binds.is_empty() => Ok(ArrayExpr::If {
            cond: check_bool(cond, env, expr_pos(cond))?,
            then_arr: Box::new(check_array_expr(&then_branch.tail, expected_elem, env)?),
            else_arr: Box::new(check_array_expr(&else_branch.tail, expected_elem, env)?),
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
    env: &mut ExprEnv<'_>,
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
        } => {
            if let Some(builtin) = ExprBuiltin::from_name(name) {
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                return check_builtin_call(builtin, name, *name_at, args, expected, env);
            }
            if StmtBuiltin::from_name(name).is_some() || is_print_builtin(name) {
                return Err(Refusal::VoidAsValue {
                    name: name.clone(),
                    at: *name_at,
                });
            }
            let sig = if let Some(&gen_id) = env.generic_funcs.get(name) {
                resolve_generic_call(gen_id, name, space_args, args, *name_at, env)?
            } else {
                let sig = env
                    .funcs
                    .get(name)
                    .cloned()
                    .ok_or_else(|| Refusal::UnknownFunction {
                        name: name.clone(),
                        at: *name_at,
                    })?;
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                sig
            };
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
            let checked_args = check_args(name, *name_at, &sig, args, env)?;
            Ok(ScalarExpr::Call {
                func: sig.id,
                ty: ret_ty,
                args: checked_args,
            })
        }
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
                let def = env.tables.enum_defs.get(enum_id);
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
            ResolvedField::ModuleConst(info) => {
                if info.ty != expected {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(info.ty),
                        at: *member_at,
                    });
                }
                Ok(ScalarExpr::Var {
                    var: info.var,
                    ty: info.ty,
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
            ResolvedField::VecLen(record_id) => {
                let f64_ty = ValueType::Scalar(ScalarType::F64);
                if expected != f64_ty {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(f64_ty),
                        at: *at,
                    });
                }
                let checked_base = check_val(base, ValueType::Record(record_id), env)?;
                Ok(ScalarExpr::AffineNorm {
                    inner: Box::new(checked_base),
                })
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
            module,
            enum_name,
            enum_at,
            variant,
            variant_at,
            space_args,
            args,
            at: _,
        } => match resolve_variant_call(
            module.as_ref(),
            enum_name,
            *enum_at,
            variant,
            *variant_at,
            env,
        )? {
            ResolvedVariantCall::ModuleFunc {
                module,
                func_name,
                sig,
            } => {
                let qname = format!("{module}.{func_name}");
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: qname,
                        at: *variant_at,
                    });
                }
                let ret_ty = sig.ret_ty.ok_or_else(|| Refusal::VoidAsValue {
                    name: qname.clone(),
                    at: *variant_at,
                })?;
                if ret_ty != expected {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(ret_ty),
                        at: *variant_at,
                    });
                }
                let checked_args = check_args(&qname, *variant_at, &sig, args, env)?;
                Ok(ScalarExpr::Call {
                    func: sig.id,
                    ty: ret_ty,
                    args: checked_args,
                })
            }
            ResolvedVariantCall::ModuleGenericFunc {
                module,
                func_name,
                gen_id,
            } => {
                let qname = format!("{module}.{func_name}");
                let sig =
                    resolve_generic_call(gen_id, &qname, space_args, args, *variant_at, env)?;
                let ret_ty = sig.ret_ty.ok_or_else(|| Refusal::VoidAsValue {
                    name: qname.clone(),
                    at: *variant_at,
                })?;
                if ret_ty != expected {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(ret_ty),
                        at: *variant_at,
                    });
                }
                let checked_args = check_args(&qname, *variant_at, &sig, args, env)?;
                Ok(ScalarExpr::Call {
                    func: sig.id,
                    ty: ret_ty,
                    args: checked_args,
                })
            }
            ResolvedVariantCall::RecordMethod { receiver } => {
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: format!("{enum_name}.{variant}"),
                        at: *variant_at,
                    });
                }
                check_method_call_expr(&receiver, variant, *variant_at, args, expected, env)
            }
            ResolvedVariantCall::EnumVariant(enum_id) => {
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: format!("{enum_name}.{variant}"),
                        at: *variant_at,
                    });
                }
                let tag = env.lookup_variant(enum_id, variant, *variant_at)?;
                let found = ValueType::Enum(enum_id);
                if expected != found {
                    return Err(Refusal::TypeMismatch {
                        expected: env.type_name(expected),
                        found: env.type_name(found),
                        at: *enum_at,
                    });
                }
                let (vname, vfields, ename) = {
                    let def = env.tables.enum_defs.get(enum_id);
                    let vdef = &def.variants[usize::from(tag)];
                    (vdef.name.clone(), vdef.fields.clone(), def.name.clone())
                };
                if vfields.is_empty() {
                    return Err(Refusal::VariantHasNoPayload {
                        enum_name: ename,
                        variant: vname,
                        at: *variant_at,
                    });
                }
                if args.len() != vfields.len() {
                    return Err(Refusal::WrongVariantPayloadCount {
                        enum_name: ename,
                        variant: vname,
                        expected: vfields.len(),
                        found: args.len(),
                        at: *variant_at,
                    });
                }
                let mut payload = Vec::with_capacity(args.len());
                for (arg, fty) in args.iter().zip(vfields) {
                    payload.push(check_val(arg, fty, env)?);
                }
                Ok(ScalarExpr::EnumVariant {
                    enum_id,
                    tag,
                    payload,
                })
            }
        },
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

fn check_expr_block(
    block: &parse::ExprBlock,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
    in_op: bool,
) -> Result<ScalarExpr, Refusal> {
    if block.binds.is_empty() {
        return check_val_ctx(&block.tail, expected, env, in_op);
    }
    let mut child_binds = env.match_binds.cloned().unwrap_or_default();
    let mut next_id = env.next_match_bind;
    let mut checked_binds = Vec::with_capacity(block.binds.len());
    for bind in &block.binds {
        let (bty, bval) = {
            let mut child_env = ExprEnv {
                funcs: env.funcs,
                generic_funcs: env.generic_funcs,
                enums: env.enums,
                records: env.records,
                generic_records: env.generic_records,
                spaces: env.spaces,
                vars: env.vars,
                arrays: env.arrays,
                modules: env.modules,
                current_module: env.current_module,
                match_binds: Some(&child_binds),
                next_match_bind: next_id,
                allow_lib_public: env.allow_lib_public,
                tables: env.tables,
            };
            ensure_fresh_name(&bind.name, bind.name_at, &child_env, env.allow_lib_public)?;
            let bty = child_env.resolve_type(&bind.ty)?;
            let bval = check_val(&bind.value, bty, &mut child_env)?;
            (bty, bval)
        };
        let bind_id = MatchBindId::from_index(next_id);
        child_binds.insert(bind.name.clone(), (bind_id, bty));
        checked_binds.push((bind_id, bty, bval));
        next_id += 1;
    }
    let mut child_env = ExprEnv {
        funcs: env.funcs,
        generic_funcs: env.generic_funcs,
        enums: env.enums,
        records: env.records,
        generic_records: env.generic_records,
        spaces: env.spaces,
        vars: env.vars,
        arrays: env.arrays,
        modules: env.modules,
        current_module: env.current_module,
        match_binds: Some(&child_binds),
        next_match_bind: next_id,
        allow_lib_public: env.allow_lib_public,
        tables: env.tables,
    };
    let tail = check_val_ctx(&block.tail, expected, &mut child_env, in_op)?;
    Ok(ScalarExpr::Block {
        binds: checked_binds,
        tail: Box::new(tail),
    })
}

struct RecordLitBody<'a> {
    record_id: RecordId,
    base: Option<&'a parse::Expr>,
    fields: &'a [(String, Position, parse::Expr)],
    name_at: Position,
    at: Position,
}

fn check_record_lit_body(
    body: RecordLitBody<'_>,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let RecordLitBody {
        record_id,
        base,
        fields,
        name_at,
        at,
    } = body;
    let found = ValueType::Record(record_id);
    if expected != found {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: env.type_name(found),
            at: name_at,
        });
    }
    let field_names: Vec<String> = env
        .tables
        .record_defs
        .get(record_id)
        .fields
        .iter()
        .map(|f| f.name.clone())
        .collect();
    let mut seen = vec![false; field_names.len()];
    let checked_base = match base {
        Some(b) => Some(Box::new(check_val(b, found, env)?)),
        None => None,
    };
    let mut checked_fields = Vec::with_capacity(fields.len());
    for (fname, fat, fexpr) in fields {
        let (idx, fty) = env.lookup_field(record_id, fname, *fat)?;
        if seen[idx] {
            return Err(Refusal::DuplicateField {
                record_name: env.record_display_name(record_id),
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
        for (idx, field_name) in field_names.into_iter().enumerate() {
            if !seen[idx] {
                return Err(Refusal::MissingField {
                    record_name: env.record_display_name(record_id),
                    field: field_name,
                    at,
                });
            }
        }
        Ok(ScalarExpr::RecordLit {
            record_id,
            fields: checked_fields,
        })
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
        other => match infer_value_type(other, env)? {
            Some(ValueType::Bool) => Ok(BoolExpr::Value(Box::new(check_val(
                other,
                ValueType::Bool,
                env,
            )?))),
            _ => Err(Refusal::ExpectedBool { at }),
        },
    }
}
