use std::collections::BTreeSet;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::Id;

use crate::env::{ensure_fresh_name, ExprEnv};
use crate::expr::{check_val, check_val_ctx, infer_value_type};
use crate::ir::{EnumId, MatchBindId, MatchExprArm, ScalarExpr, ValueType};
use crate::refusal::Refusal;

pub(crate) fn resolve_match_arm_enum(
    module: Option<&(String, Position)>,
    enum_name: &str,
    enum_at: Position,
    env: &ExprEnv<'_>,
) -> Result<EnumId, Refusal> {
    match module {
        Some((mod_name, mod_at)) => {
            let exports = env.lookup_module(mod_name, *mod_at)?;
            exports.check_access(enum_name, enum_at)?;
            match exports.enums.get(enum_name).copied() {
                Some(id) => Ok(id),
                None if exports.records.contains_key(enum_name)
                    || exports.generic_records.contains_key(enum_name)
                    || exports.spaces.contains_key(enum_name)
                    || exports.funcs.contains_key(enum_name)
                    || exports.generic_funcs.contains_key(enum_name)
                    || exports.vars.contains_key(enum_name)
                    || exports.arrays.contains_key(enum_name) =>
                {
                    Err(Refusal::NotAnEnum {
                        name: format!("{mod_name}.{enum_name}"),
                        at: enum_at,
                    })
                }
                None => Err(exports.unknown_member(enum_name, enum_at)),
            }
        }
        None => match env.enums.get(enum_name).copied() {
            Some(id) => Ok(id),
            None if env.records.contains_key(enum_name)
                || env.generic_records.contains_key(enum_name)
                || env.spaces.contains_key(enum_name)
                || env.funcs.contains_key(enum_name)
                || env.generic_funcs.contains_key(enum_name)
                || env.lookup_var_ty(enum_name).is_some()
                || env.arrays.contains_key(enum_name)
                || env.modules.contains_key(enum_name) =>
            {
                Err(Refusal::NotAnEnum {
                    name: enum_name.to_owned(),
                    at: enum_at,
                })
            }
            None => Err(Refusal::UnknownName {
                name: enum_name.to_owned(),
                at: enum_at,
            }),
        },
    }
}

pub(crate) fn infer_match_expr_type(
    scrutinee: &parse::Expr,
    scrutinee_at: Position,
    arms: &[parse::MatchExprArm],
    env: &mut ExprEnv<'_>,
) -> Result<Option<ValueType>, Refusal> {
    let scrut_ty = infer_value_type(scrutinee, env)?;
    let Some(ValueType::Enum(enum_id)) = scrut_ty else {
        return Err(Refusal::MatchNonEnum { at: scrutinee_at });
    };
    for arm in arms {
        let arm_enum_id =
            resolve_match_arm_enum(arm.module.as_ref(), &arm.enum_name, arm.enum_at, env)?;
        if arm_enum_id != enum_id {
            return Err(Refusal::MatchWrongEnum {
                expected: env.enum_display_name(enum_id),
                found: env.enum_display_name(arm_enum_id),
                at: arm.enum_at,
            });
        }
        let tag = env.lookup_variant(enum_id, &arm.variant, arm.variant_at)?;
        let field_tys = env.tables.enum_defs.get(enum_id).variants[usize::from(tag)]
            .fields
            .clone();
        if arm.bindings.len() != field_tys.len() {
            return Err(Refusal::WrongBindingCount {
                enum_name: env.enum_display_name(enum_id),
                variant: arm.variant.clone(),
                expected: field_tys.len(),
                found: arm.bindings.len(),
                at: arm.variant_at,
            });
        }
        let mut child_binds = env.match_binds.cloned().unwrap_or_default();
        let mut next_id = env.next_match_bind;
        let mut seen_b = BTreeSet::new();
        for ((bname, bat), fty) in arm.bindings.iter().zip(field_tys) {
            if !seen_b.insert(bname.as_str()) {
                return Err(Refusal::DuplicateBinding {
                    name: bname.clone(),
                    at: *bat,
                });
            }
            ensure_fresh_name(bname, *bat, env, env.allow_lib_public)?;
            child_binds.insert(bname.clone(), (MatchBindId::from_index(next_id), fty));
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
        if let Some(ty) = infer_value_type(&arm.value, &mut child_env)? {
            return Ok(Some(ty));
        }
    }
    Ok(None)
}

pub(crate) struct MatchExprSpec<'a> {
    pub(crate) scrutinee: &'a parse::Expr,
    pub(crate) scrutinee_at: Position,
    pub(crate) arms: &'a [parse::MatchExprArm],
    pub(crate) at: Position,
}

pub(crate) fn check_match_expr(
    spec: MatchExprSpec<'_>,
    expected: ValueType,
    env: &mut ExprEnv<'_>,
    in_op: bool,
) -> Result<ScalarExpr, Refusal> {
    let MatchExprSpec {
        scrutinee,
        scrutinee_at,
        arms,
        at,
    } = spec;
    let scrut_ty = infer_value_type(scrutinee, env)?;
    let Some(ValueType::Enum(enum_id)) = scrut_ty else {
        return Err(Refusal::MatchNonEnum { at: scrutinee_at });
    };
    let checked_scrutinee = check_val(scrutinee, ValueType::Enum(enum_id), env)?;
    let enum_name = env.enum_display_name(enum_id);
    let variant_count = env.tables.enum_defs.get(enum_id).variants.len();
    let mut checked_arms: Vec<Option<MatchExprArm>> = vec![None; variant_count];
    for arm in arms {
        let arm_enum_id =
            resolve_match_arm_enum(arm.module.as_ref(), &arm.enum_name, arm.enum_at, env)?;
        if arm_enum_id != enum_id {
            return Err(Refusal::MatchWrongEnum {
                expected: enum_name.clone(),
                found: env.enum_display_name(arm_enum_id),
                at: arm.enum_at,
            });
        }
        let tag = env.lookup_variant(enum_id, &arm.variant, arm.variant_at)?;
        if checked_arms[usize::from(tag)].is_some() {
            return Err(Refusal::MatchDuplicateArm {
                enum_name: enum_name.clone(),
                variant: arm.variant.clone(),
                at: arm.variant_at,
            });
        }
        let field_tys = env.tables.enum_defs.get(enum_id).variants[usize::from(tag)]
            .fields
            .clone();
        if arm.bindings.len() != field_tys.len() {
            return Err(Refusal::WrongBindingCount {
                enum_name: enum_name.clone(),
                variant: arm.variant.clone(),
                expected: field_tys.len(),
                found: arm.bindings.len(),
                at: arm.variant_at,
            });
        }
        let mut child_binds = env.match_binds.cloned().unwrap_or_default();
        let mut next_id = env.next_match_bind;
        let mut arm_bindings = Vec::with_capacity(arm.bindings.len());
        let mut seen_b = BTreeSet::new();
        for ((bname, bat), fty) in arm.bindings.iter().zip(field_tys) {
            if !seen_b.insert(bname.as_str()) {
                return Err(Refusal::DuplicateBinding {
                    name: bname.clone(),
                    at: *bat,
                });
            }
            ensure_fresh_name(bname, *bat, env, env.allow_lib_public)?;
            let bind_id = MatchBindId::from_index(next_id);
            child_binds.insert(bname.clone(), (bind_id, fty));
            arm_bindings.push(bind_id);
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
        let value = check_val_ctx(&arm.value, expected, &mut child_env, in_op)?;
        checked_arms[usize::from(tag)] = Some(MatchExprArm {
            bindings: arm_bindings,
            value,
        });
    }
    let mut ordered = Vec::with_capacity(variant_count);
    for (tag, slot) in checked_arms.into_iter().enumerate() {
        match slot {
            Some(arm) => ordered.push(arm),
            None => {
                return Err(Refusal::MatchMissingVariant {
                    enum_name,
                    variant: env.tables.enum_defs.get(enum_id).variants[tag].name.clone(),
                    at,
                });
            }
        }
    }
    Ok(ScalarExpr::Match {
        enum_id,
        ty: expected,
        scrutinee: Box::new(checked_scrutinee),
        arms: ordered,
    })
}
