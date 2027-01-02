use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{IntegerType, ScalarType};

use crate::builtins::check_builtin_call;
use crate::env::{expr_pos, is_print_builtin, ExprBuiltin, ExprEnv, ParamType, StmtBuiltin};
use crate::expr::{check_bool, check_val};
use crate::generics::resolve_generic_call;
use crate::ir::{ArgExpr, ArrayExpr, FuncId, RecordId, ScalarExpr, ValueType};
use crate::methods::check_method_call_expr;
use crate::refusal::{ReadonlyOrigin, Refusal};
use crate::resolve::{
    resolve_field, resolve_variant_call, ResolvedField, ResolvedVariantCall,
};
use crate::scope::ResolvedBinding;

pub(crate) fn check_array_expr(
    expr: &parse::Expr,
    expected_elem: ValueType,
    allow_readonly: bool,
    env: &mut ExprEnv<'_>,
) -> Result<ArrayExpr, Refusal> {
    match expr {
        parse::Expr::Name(aname, at) => {
            let info = env.lookup_array(aname, *at)?;
            if let Some(origin) = info.readonly {
                if !allow_readonly {
                    return Err(Refusal::PassReadonlyArray {
                        origin,
                        name: aname.clone(),
                        at: *at,
                    });
                }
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
                if env.module_exports(mod_name).is_some() {
                    let info = env.lookup_module_array(mod_name, *mod_at, member, *member_at)?;
                    if !allow_readonly {
                        return Err(Refusal::PassReadonlyArray {
                            origin: ReadonlyOrigin::Module,
                            name: format!("{mod_name}.{member}"),
                            at: *member_at,
                        });
                    }
                    if info.elem_ty != expected_elem {
                        return Err(Refusal::ArrayElemMismatch {
                            expected: env.type_name(expected_elem),
                            found: env.type_name(info.elem_ty),
                            at: *member_at,
                        });
                    }
                    return Ok(ArrayExpr::Ref(info.reference));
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
            then_arr: Box::new(check_array_expr(
                then_expr,
                expected_elem,
                allow_readonly,
                env,
            )?),
            else_arr: Box::new(check_array_expr(
                else_expr,
                expected_elem,
                allow_readonly,
                env,
            )?),
        }),
        parse::Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } if then_branch.binds.is_empty() && else_branch.binds.is_empty() => Ok(ArrayExpr::If {
            cond: check_bool(cond, env, expr_pos(cond))?,
            then_arr: Box::new(check_array_expr(
                &then_branch.tail,
                expected_elem,
                allow_readonly,
                env,
            )?),
            else_arr: Box::new(check_array_expr(
                &else_branch.tail,
                expected_elem,
                allow_readonly,
                env,
            )?),
        }),
        parse::Expr::Bool(_, _)
        | parse::Expr::Integer(_, _)
        | parse::Expr::F64(_, _)
        | parse::Expr::String(_, _)
        | parse::Expr::Negate(_, _)
        | parse::Expr::Binary { .. }
        | parse::Expr::Compare { .. }
        | parse::Expr::Not(_, _)
        | parse::Expr::And { .. }
        | parse::Expr::Or { .. }
        | parse::Expr::If { .. }
        | parse::Expr::Call { .. }
        | parse::Expr::Index { .. }
        | parse::Expr::VariantCall { .. }
        | parse::Expr::MethodCall { .. }
        | parse::Expr::RecordLit { .. }
        | parse::Expr::AffineLit { .. }
        | parse::Expr::Match { .. } => Err(Refusal::ExpectedArray {
            name: "<expr>".to_owned(),
            at: expr_pos(expr),
        }),
    }
}

pub(crate) fn check_args(
    name: &str,
    name_at: Position,
    func_id: FuncId,
    args: &[parse::Expr],
    env: &mut ExprEnv<'_>,
) -> Result<Vec<ArgExpr>, Refusal> {
    let params = env.func_sig(func_id).params.clone();
    if args.len() != params.len() {
        return Err(Refusal::WrongArgumentCount {
            name: name.to_owned(),
            expected: params.len(),
            found: args.len(),
            at: name_at,
        });
    }
    let mut checked = Vec::with_capacity(args.len());
    for (arg, param_ty) in args.iter().zip(params) {
        match param_ty {
            ParamType::Scalar(ty) => {
                checked.push(ArgExpr::Scalar(check_val(arg, ty, env)?));
            }
            ParamType::Array { elem_ty, readonly } => {
                checked.push(ArgExpr::Array(check_array_expr(
                    arg, elem_ty, readonly, env,
                )?));
            }
        }
    }
    Ok(checked)
}

pub(crate) struct CallExprSpec<'a> {
    pub(crate) name: &'a str,
    pub(crate) name_at: Position,
    pub(crate) space_args: &'a [parse::SpaceRef],
    pub(crate) args: &'a [parse::Expr],
}

pub(crate) fn check_call_expr(
    spec: CallExprSpec<'_>,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let CallExprSpec {
        name,
        name_at,
        space_args,
        args,
    } = spec;
    if let Some(builtin) = ExprBuiltin::from_name(name) {
        if !space_args.is_empty() {
            return Err(Refusal::NotGeneric {
                name: name.to_owned(),
                at: name_at,
            });
        }
        return check_builtin_call(builtin, name, name_at, args, expected, env);
    }
    if StmtBuiltin::from_name(name).is_some() || is_print_builtin(name) {
        return Err(Refusal::VoidAsValue {
            name: name.to_owned(),
            at: name_at,
        });
    }
    let func_id = match env.resolve(name) {
        Some(ResolvedBinding::GenericFunc(gen_id)) => {
            resolve_generic_call(gen_id, name, space_args, args, name_at, env)?
        }
        Some(ResolvedBinding::Func(func_id)) => {
            if !space_args.is_empty() {
                return Err(Refusal::NotGeneric {
                    name: name.to_owned(),
                    at: name_at,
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
                name: name.to_owned(),
                at: name_at,
            });
        }
    };
    let ret_ty = env.func_sig(func_id).ret_ty.ok_or_else(|| Refusal::VoidAsValue {
        name: name.to_owned(),
        at: name_at,
    })?;
    if ret_ty != expected {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: env.type_name(ret_ty),
            at: name_at,
        });
    }
    let checked_args = check_args(name, name_at, func_id, args, env)?;
    Ok(ScalarExpr::Call {
        func: func_id,
        ty: ret_ty,
        args: checked_args,
    })
}

pub(crate) struct FieldExprSpec<'a> {
    pub(crate) base: &'a parse::Expr,
    pub(crate) member: &'a str,
    pub(crate) member_at: Position,
    pub(crate) at: Position,
}

pub(crate) fn check_field_expr(
    spec: FieldExprSpec<'_>,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let FieldExprSpec {
        base,
        member,
        member_at,
        at,
    } = spec;
    match resolve_field(base, member, member_at, env)? {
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
                    at: member_at,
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
                    at: member_at,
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
                    at,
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
                    at,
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
                    at,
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
                    at: member_at,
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
    }
}

pub(crate) struct VariantCallSpec<'a> {
    pub(crate) module: Option<&'a (String, Position)>,
    pub(crate) enum_name: &'a str,
    pub(crate) enum_at: Position,
    pub(crate) variant: &'a str,
    pub(crate) variant_at: Position,
    pub(crate) space_args: &'a [parse::SpaceRef],
    pub(crate) args: &'a [parse::Expr],
}

pub(crate) fn check_variant_call_expr(
    spec: VariantCallSpec<'_>,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let VariantCallSpec {
        module,
        enum_name,
        enum_at,
        variant,
        variant_at,
        space_args,
        args,
    } = spec;
    match resolve_variant_call(module, enum_name, enum_at, variant, variant_at, env)? {
        ResolvedVariantCall::ModuleFunc {
            module,
            func_name,
            func_id,
        } => {
            let qname = format!("{module}.{func_name}");
            if !space_args.is_empty() {
                return Err(Refusal::NotGeneric {
                    name: qname,
                    at: variant_at,
                });
            }
            let ret_ty = env
                .func_sig(func_id)
                .ret_ty
                .ok_or_else(|| Refusal::VoidAsValue {
                    name: qname.clone(),
                    at: variant_at,
                })?;
            if ret_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(ret_ty),
                    at: variant_at,
                });
            }
            let checked_args = check_args(&qname, variant_at, func_id, args, env)?;
            Ok(ScalarExpr::Call {
                func: func_id,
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
            let func_id = resolve_generic_call(gen_id, &qname, space_args, args, variant_at, env)?;
            let ret_ty = env
                .func_sig(func_id)
                .ret_ty
                .ok_or_else(|| Refusal::VoidAsValue {
                    name: qname.clone(),
                    at: variant_at,
                })?;
            if ret_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(ret_ty),
                    at: variant_at,
                });
            }
            let checked_args = check_args(&qname, variant_at, func_id, args, env)?;
            Ok(ScalarExpr::Call {
                func: func_id,
                ty: ret_ty,
                args: checked_args,
            })
        }
        ResolvedVariantCall::RecordMethod { receiver } => {
            if !space_args.is_empty() {
                return Err(Refusal::NotGeneric {
                    name: format!("{enum_name}.{variant}"),
                    at: variant_at,
                });
            }
            check_method_call_expr(&receiver, variant, variant_at, args, expected, env)
        }
        ResolvedVariantCall::EnumVariant(enum_id) => {
            if !space_args.is_empty() {
                return Err(Refusal::NotGeneric {
                    name: format!("{enum_name}.{variant}"),
                    at: variant_at,
                });
            }
            let tag = env.lookup_variant(enum_id, variant, variant_at)?;
            let found = ValueType::Enum(enum_id);
            if expected != found {
                return Err(Refusal::TypeMismatch {
                    expected: env.type_name(expected),
                    found: env.type_name(found),
                    at: enum_at,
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
                    at: variant_at,
                });
            }
            if args.len() != vfields.len() {
                return Err(Refusal::WrongVariantPayloadCount {
                    enum_name: ename,
                    variant: vname,
                    expected: vfields.len(),
                    found: args.len(),
                    at: variant_at,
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
    }
}

pub(crate) struct RecordLitBody<'a> {
    pub(crate) record_id: RecordId,
    pub(crate) base: Option<&'a parse::Expr>,
    pub(crate) fields: &'a [(String, Position, parse::Expr)],
    pub(crate) name_at: Position,
    pub(crate) at: Position,
}

pub(crate) fn check_record_lit_body(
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
