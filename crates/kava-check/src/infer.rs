use kava_parse as parse;
use kava_vocab::{Id, IntegerType, ScalarType};

use crate::affine::infer_binary_type;
use crate::builtins::infer_builtin_call;
use crate::env::{expr_pos, is_print_builtin, ExprBuiltin, ExprEnv, StmtBuiltin};
use crate::generics::resolve_generic_call;
use crate::ir::{MatchBindId, ValueType};
use crate::match_expr::infer_match_expr_type;
use crate::methods::infer_method_call_type;
use crate::refusal::Refusal;
use crate::resolve::{
    resolve_field, resolve_name, resolve_record, resolve_variant_call, ResolvedField,
    ResolvedVariantCall,
};
use crate::scope::ResolvedBinding;

pub(crate) fn infer_expr_block_type(
    block: &parse::ExprBlock,
    env: &mut ExprEnv<'_>,
) -> Result<Option<ValueType>, Refusal> {
    if block.binds.is_empty() {
        return infer_value_type(&block.tail, env);
    }
    let mut child_locals = env.locals.clone();
    let mut next_id = env.next_match_bind;
    for bind in &block.binds {
        let bty = {
            let mut child_env = env.with_locals(&child_locals, next_id);
            child_env.ensure_fresh(&bind.name, bind.name_at)?;
            match &bind.ty {
                Some(ty) => child_env.resolve_type(ty)?,
                None => infer_value_type(&bind.value, &mut child_env)?.ok_or_else(|| {
                    Refusal::UntypedLiteral {
                        at: expr_pos(&bind.value),
                    }
                })?,
            }
        };
        child_locals
            .match_binds
            .insert(bind.name.clone(), (MatchBindId::from_index(next_id), bty));
        next_id += 1;
    }
    let mut child_env = env.with_locals(&child_locals, next_id);
    infer_value_type(&block.tail, &mut child_env)
}

pub(crate) fn infer_value_type(
    expr: &parse::Expr,
    env: &mut ExprEnv<'_>,
) -> Result<Option<ValueType>, Refusal> {
    match expr {
        parse::Expr::Integer(_, _) => Ok(None),
        parse::Expr::Bool(_, _)
        | parse::Expr::Compare { .. }
        | parse::Expr::Not(_, _)
        | parse::Expr::And { .. }
        | parse::Expr::Or { .. } => Ok(Some(ValueType::Bool)),
        parse::Expr::F64(_, _) => Ok(Some(ValueType::Scalar(ScalarType::F64))),
        parse::Expr::String(_, _) => Ok(Some(ValueType::String)),
        parse::Expr::Negate(inner, at) => {
            let ty = infer_value_type(inner, env)?;
            if let Some(t) = ty {
                if let Some((kind, space)) = env.affine_of_val(t) {
                    if kind.is_point() {
                        return Err(Refusal::PointNegation {
                            ty: env.affine_type_name(kind, space),
                            at: *at,
                        });
                    }
                }
            }
            Ok(ty)
        }
        parse::Expr::Name(name, at) => Ok(Some(resolve_name(name, *at, env)?.ty())),
        parse::Expr::Binary {
            op,
            left,
            right,
            at,
        } => infer_binary_type(*op, left, right, *at, env),
        parse::Expr::Ternary {
            then_expr,
            else_expr,
            ..
        } => match infer_value_type(then_expr, env)? {
            Some(ty) => Ok(Some(ty)),
            None => infer_value_type(else_expr, env),
        },
        parse::Expr::If {
            then_branch,
            else_branch,
            ..
        } => match infer_expr_block_type(then_branch, env)? {
            Some(ty) => Ok(Some(ty)),
            None => infer_expr_block_type(else_branch, env),
        },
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
                return Ok(Some(infer_builtin_call(builtin, name, *name_at, args, env)?));
            }
            if StmtBuiltin::from_name(name).is_some() || is_print_builtin(name) {
                return Err(Refusal::VoidAsValue {
                    name: name.clone(),
                    at: *name_at,
                });
            }
            let func_id = match env.resolve(name) {
                Some(ResolvedBinding::GenericFunc(gen_id)) => {
                    resolve_generic_call(gen_id, name, space_args, args, *name_at, env)?
                }
                Some(ResolvedBinding::Func(func_id)) => {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: name.clone(),
                            at: *name_at,
                        });
                    }
                    func_id
                }
                Some(
                    ResolvedBinding::Enum(_)
                    | ResolvedBinding::Record(_)
                    | ResolvedBinding::GenericRecord(_)
                    | ResolvedBinding::Space(_)
                    | ResolvedBinding::Var(_)
                    | ResolvedBinding::MatchBind { .. }
                    | ResolvedBinding::Array(_)
                    | ResolvedBinding::Module(_),
                )
                | None => {
                    return Err(Refusal::UnknownFunction {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
            };
            env.func_sig(func_id)
                .ret_ty
                .map(Some)
                .ok_or_else(|| Refusal::VoidAsValue {
                    name: name.clone(),
                    at: *name_at,
                })
        }
        parse::Expr::Index {
            module,
            array,
            array_at,
            ..
        } => {
            let info = match module {
                Some((mod_name, mod_at)) => {
                    env.lookup_module_array(mod_name, *mod_at, array, *array_at)?
                }
                None => env.lookup_array(array, *array_at)?,
            };
            Ok(Some(info.elem_ty))
        }
        parse::Expr::Field {
            base,
            member,
            member_at,
            ..
        } => match resolve_field(base, member, *member_at, env)? {
            ResolvedField::EnumVariant { enum_id, .. } => Ok(Some(ValueType::Enum(enum_id))),
            ResolvedField::ModuleConst(info) => Ok(Some(info.ty)),
            ResolvedField::ArrayLen(_) | ResolvedField::StringLen => {
                Ok(Some(ValueType::Scalar(ScalarType::Int(IntegerType::I64))))
            }
            ResolvedField::VecLen(_) => Ok(Some(ValueType::Scalar(ScalarType::F64))),
            ResolvedField::RecordField { field_ty, .. } => Ok(Some(field_ty)),
        },
        parse::Expr::VariantCall {
            module,
            enum_name,
            enum_at,
            variant,
            variant_at,
            space_args,
            args,
            ..
        } => match resolve_variant_call(
            module.as_ref(),
            enum_name,
            *enum_at,
            variant,
            *variant_at,
            env,
        )? {
            ResolvedVariantCall::EnumVariant(enum_id) => {
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: format!("{enum_name}.{variant}"),
                        at: *variant_at,
                    });
                }
                let _ = env.lookup_variant(enum_id, variant, *variant_at)?;
                Ok(Some(ValueType::Enum(enum_id)))
            }
            ResolvedVariantCall::ModuleFunc {
                module,
                func_name,
                func_id,
            } => {
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: format!("{module}.{func_name}"),
                        at: *variant_at,
                    });
                }
                env.func_sig(func_id)
                    .ret_ty
                    .map(Some)
                    .ok_or_else(|| Refusal::VoidAsValue {
                        name: format!("{module}.{func_name}"),
                        at: *variant_at,
                    })
            }
            ResolvedVariantCall::ModuleGenericFunc {
                module,
                func_name,
                gen_id,
            } => {
                let qname = format!("{module}.{func_name}");
                let func_id =
                    resolve_generic_call(gen_id, &qname, space_args, args, *variant_at, env)?;
                env.func_sig(func_id)
                    .ret_ty
                    .map(Some)
                    .ok_or_else(|| Refusal::VoidAsValue {
                        name: qname,
                        at: *variant_at,
                    })
            }
            ResolvedVariantCall::RecordMethod { receiver } => {
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: format!("{enum_name}.{variant}"),
                        at: *variant_at,
                    });
                }
                Ok(Some(infer_method_call_type(
                    &receiver,
                    variant,
                    *variant_at,
                    env,
                )?))
            }
        },
        parse::Expr::MethodCall {
            receiver,
            method,
            method_at,
            ..
        } => Ok(Some(infer_method_call_type(
            receiver, method, *method_at, env,
        )?)),
        parse::Expr::RecordLit {
            module,
            name,
            name_at,
            space_args,
            ..
        } => {
            let record_id = resolve_record(module.as_ref(), name, *name_at, space_args, env)?;
            Ok(Some(ValueType::Record(record_id)))
        }
        parse::Expr::AffineLit {
            kind,
            space_module,
            space_name,
            space_at,
            at,
            ..
        } => {
            let space_id = env.resolve_space(space_module.as_ref(), space_name, *space_at)?;
            let record_id = env.resolve_affine_record(*kind, space_id, *at)?;
            Ok(Some(ValueType::Record(record_id)))
        }
        parse::Expr::Match {
            scrutinee,
            scrutinee_at,
            arms,
            ..
        } => infer_match_expr_type(scrutinee, *scrutinee_at, arms, env),
    }
}
