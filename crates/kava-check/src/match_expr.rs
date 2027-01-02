use std::collections::BTreeSet;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::Id;

use crate::env::{ensure_fresh_name, expr_pos, ExprEnv};
use crate::expr::{check_val, check_val_ctx, infer_value_type};
use crate::infer::infer_expr_block_type;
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

pub(crate) fn check_expr_block(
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
            let bty = match &bind.ty {
                Some(ty) => child_env.resolve_type(ty)?,
                None => infer_value_type(&bind.value, &mut child_env)?.ok_or_else(|| {
                    Refusal::UntypedLiteral {
                        at: expr_pos(&bind.value),
                    }
                })?,
            };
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
    for (idx, arm) in arms.iter().enumerate() {
        match &arm.pattern {
            parse::MatchPattern::Wildcard { at: wat } => {
                if idx + 1 != arms.len() {
                    return Err(Refusal::MatchWildcardNotLast { at: *wat });
                }
                if let Some(ty) = infer_expr_block_type(&arm.value, env)? {
                    return Ok(Some(ty));
                }
            }
            parse::MatchPattern::Variants(pats) => {
                if pats.len() == 1 {
                    let pat = &pats[0];
                    let arm_enum_id = resolve_match_arm_enum(
                        pat.module.as_ref(),
                        &pat.enum_name,
                        pat.enum_at,
                        env,
                    )?;
                    if arm_enum_id != enum_id {
                        return Err(Refusal::MatchWrongEnum {
                            expected: env.enum_display_name(enum_id),
                            found: env.enum_display_name(arm_enum_id),
                            at: pat.enum_at,
                        });
                    }
                    let tag = env.lookup_variant(enum_id, &pat.variant, pat.variant_at)?;
                    let field_tys = env.tables.enum_defs.get(enum_id).variants[usize::from(tag)]
                        .fields
                        .clone();
                    if pat.bindings.len() != field_tys.len() {
                        return Err(Refusal::WrongBindingCount {
                            enum_name: env.enum_display_name(enum_id),
                            variant: pat.variant.clone(),
                            expected: field_tys.len(),
                            found: pat.bindings.len(),
                            at: pat.variant_at,
                        });
                    }
                    let mut child_binds = env.match_binds.cloned().unwrap_or_default();
                    let mut next_id = env.next_match_bind;
                    let mut seen_b = BTreeSet::new();
                    for ((bname, bat), fty) in pat.bindings.iter().zip(field_tys) {
                        if bname == "_" {
                            continue;
                        }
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
                    if let Some(ty) = infer_expr_block_type(&arm.value, &mut child_env)? {
                        return Ok(Some(ty));
                    }
                } else {
                    for pat in pats {
                        let arm_enum_id = resolve_match_arm_enum(
                            pat.module.as_ref(),
                            &pat.enum_name,
                            pat.enum_at,
                            env,
                        )?;
                        if arm_enum_id != enum_id {
                            return Err(Refusal::MatchWrongEnum {
                                expected: env.enum_display_name(enum_id),
                                found: env.enum_display_name(arm_enum_id),
                                at: pat.enum_at,
                            });
                        }
                        let tag = env.lookup_variant(enum_id, &pat.variant, pat.variant_at)?;
                        let field_count =
                            env.tables.enum_defs.get(enum_id).variants[usize::from(tag)]
                                .fields
                                .len();
                        if pat.bindings.len() != field_count {
                            return Err(Refusal::WrongBindingCount {
                                enum_name: env.enum_display_name(enum_id),
                                variant: pat.variant.clone(),
                                expected: field_count,
                                found: pat.bindings.len(),
                                at: pat.variant_at,
                            });
                        }
                        for (bname, bat) in &pat.bindings {
                            if bname != "_" {
                                return Err(Refusal::OrPatternBinding {
                                    name: bname.clone(),
                                    at: *bat,
                                });
                            }
                        }
                    }
                    if let Some(ty) = infer_expr_block_type(&arm.value, env)? {
                        return Ok(Some(ty));
                    }
                }
            }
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
    let mut wildcard_val: Option<(Position, ScalarExpr)> = None;
    for (idx, arm) in arms.iter().enumerate() {
        match &arm.pattern {
            parse::MatchPattern::Wildcard { at: wat } => {
                if idx + 1 != arms.len() {
                    return Err(Refusal::MatchWildcardNotLast { at: *wat });
                }
                let value = check_expr_block(&arm.value, expected, env, in_op)?;
                wildcard_val = Some((*wat, value));
            }
            parse::MatchPattern::Variants(pats) => {
                if pats.len() == 1 {
                    let pat = &pats[0];
                    let arm_enum_id = resolve_match_arm_enum(
                        pat.module.as_ref(),
                        &pat.enum_name,
                        pat.enum_at,
                        env,
                    )?;
                    if arm_enum_id != enum_id {
                        return Err(Refusal::MatchWrongEnum {
                            expected: enum_name.clone(),
                            found: env.enum_display_name(arm_enum_id),
                            at: pat.enum_at,
                        });
                    }
                    let tag = env.lookup_variant(enum_id, &pat.variant, pat.variant_at)?;
                    if checked_arms[usize::from(tag)].is_some() {
                        return Err(Refusal::MatchDuplicateArm {
                            enum_name: enum_name.clone(),
                            variant: pat.variant.clone(),
                            at: pat.variant_at,
                        });
                    }
                    let field_tys = env.tables.enum_defs.get(enum_id).variants[usize::from(tag)]
                        .fields
                        .clone();
                    if pat.bindings.len() != field_tys.len() {
                        return Err(Refusal::WrongBindingCount {
                            enum_name: enum_name.clone(),
                            variant: pat.variant.clone(),
                            expected: field_tys.len(),
                            found: pat.bindings.len(),
                            at: pat.variant_at,
                        });
                    }
                    let mut child_binds = env.match_binds.cloned().unwrap_or_default();
                    let mut next_id = env.next_match_bind;
                    let mut arm_bindings = Vec::with_capacity(pat.bindings.len());
                    let mut seen_b = BTreeSet::new();
                    for ((bname, bat), fty) in pat.bindings.iter().zip(field_tys) {
                        if bname == "_" {
                            arm_bindings.push(None);
                            continue;
                        }
                        if !seen_b.insert(bname.as_str()) {
                            return Err(Refusal::DuplicateBinding {
                                name: bname.clone(),
                                at: *bat,
                            });
                        }
                        ensure_fresh_name(bname, *bat, env, env.allow_lib_public)?;
                        let bind_id = MatchBindId::from_index(next_id);
                        child_binds.insert(bname.clone(), (bind_id, fty));
                        arm_bindings.push(Some(bind_id));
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
                    let value = check_expr_block(&arm.value, expected, &mut child_env, in_op)?;
                    checked_arms[usize::from(tag)] = Some(MatchExprArm {
                        bindings: arm_bindings,
                        value,
                    });
                } else {
                    let mut tags = Vec::with_capacity(pats.len());
                    let mut arm_seen = BTreeSet::new();
                    for pat in pats {
                        let arm_enum_id = resolve_match_arm_enum(
                            pat.module.as_ref(),
                            &pat.enum_name,
                            pat.enum_at,
                            env,
                        )?;
                        if arm_enum_id != enum_id {
                            return Err(Refusal::MatchWrongEnum {
                                expected: enum_name.clone(),
                                found: env.enum_display_name(arm_enum_id),
                                at: pat.enum_at,
                            });
                        }
                        let tag = env.lookup_variant(enum_id, &pat.variant, pat.variant_at)?;
                        if checked_arms[usize::from(tag)].is_some() || !arm_seen.insert(tag) {
                            return Err(Refusal::MatchDuplicateArm {
                                enum_name: enum_name.clone(),
                                variant: pat.variant.clone(),
                                at: pat.variant_at,
                            });
                        }
                        let field_count =
                            env.tables.enum_defs.get(enum_id).variants[usize::from(tag)]
                                .fields
                                .len();
                        if pat.bindings.len() != field_count {
                            return Err(Refusal::WrongBindingCount {
                                enum_name: enum_name.clone(),
                                variant: pat.variant.clone(),
                                expected: field_count,
                                found: pat.bindings.len(),
                                at: pat.variant_at,
                            });
                        }
                        for (bname, bat) in &pat.bindings {
                            if bname != "_" {
                                return Err(Refusal::OrPatternBinding {
                                    name: bname.clone(),
                                    at: *bat,
                                });
                            }
                        }
                        tags.push((tag, field_count));
                    }
                    let value = check_expr_block(&arm.value, expected, env, in_op)?;
                    for (tag, field_count) in tags {
                        checked_arms[usize::from(tag)] = Some(MatchExprArm {
                            bindings: vec![None; field_count],
                            value: value.clone(),
                        });
                    }
                }
            }
        }
    }
    let mut used_wildcard = false;
    let mut ordered = Vec::with_capacity(variant_count);
    for (tag, slot) in checked_arms.into_iter().enumerate() {
        match slot {
            Some(arm) => ordered.push(arm),
            None => match &wildcard_val {
                Some((_, value)) => {
                    used_wildcard = true;
                    let field_count = env.tables.enum_defs.get(enum_id).variants[tag].fields.len();
                    ordered.push(MatchExprArm {
                        bindings: vec![None; field_count],
                        value: value.clone(),
                    });
                }
                None => {
                    return Err(Refusal::MatchMissingVariant {
                        enum_name,
                        variant: env.tables.enum_defs.get(enum_id).variants[tag].name.clone(),
                        at,
                    });
                }
            },
        }
    }
    if let Some((wat, _)) = wildcard_val {
        if !used_wildcard {
            return Err(Refusal::MatchRedundantWildcard { enum_name, at: wat });
        }
    }
    Ok(ScalarExpr::Match {
        enum_id,
        ty: expected,
        scrutinee: Box::new(checked_scrutinee),
        arms: ordered,
    })
}
