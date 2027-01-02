use std::collections::BTreeSet;

use kava_lex::Position;
use kava_parse as parse;

use crate::env::{Mutability, VarInfo};
use crate::expr::{check_val, infer_value_type};
use crate::ir::{EnumId, MatchArm, Stmt, ValueType};
use crate::refusal::Refusal;
use crate::scope::{ResolvedBinding, Symbol};
use crate::stmt::CheckCtx;

impl CheckCtx<'_> {
    fn resolve_stmt_match_enum(
        &mut self,
        pat: &parse::VariantPattern,
        enum_id: EnumId,
        enum_name: &str,
    ) -> Result<u8, Refusal> {
        let arm_enum_id = match &pat.module {
            Some((mod_name, mod_at)) => {
                let exports = self.env().lookup_module(mod_name, *mod_at)?;
                exports.check_access(&pat.enum_name, pat.enum_at)?;
                match exports.symbols.get(&pat.enum_name).copied() {
                    Some(Symbol::Enum(id)) => id,
                    Some(
                        Symbol::Record(_)
                        | Symbol::GenericRecord(_)
                        | Symbol::Space(_)
                        | Symbol::Func(_)
                        | Symbol::GenericFunc(_)
                        | Symbol::Var(_)
                        | Symbol::Array(_)
                        | Symbol::Module(_),
                    ) => {
                        return Err(Refusal::NotAnEnum {
                            name: format!("{mod_name}.{}", pat.enum_name),
                            at: pat.enum_at,
                        });
                    }
                    None => {
                        return Err(exports.unknown_member(&pat.enum_name, pat.enum_at));
                    }
                }
            }
            None => match self.env().resolve(&pat.enum_name) {
                Some(ResolvedBinding::Enum(id)) => id,
                Some(
                    ResolvedBinding::Func(_)
                    | ResolvedBinding::GenericFunc(_)
                    | ResolvedBinding::Record(_)
                    | ResolvedBinding::GenericRecord(_)
                    | ResolvedBinding::Space(_)
                    | ResolvedBinding::Var(_)
                    | ResolvedBinding::MatchBind { .. }
                    | ResolvedBinding::Array(_)
                    | ResolvedBinding::Module(_),
                )
                | None => {
                    return Err(Refusal::MatchWrongEnum {
                        expected: enum_name.to_owned(),
                        found: pat.enum_name.clone(),
                        at: pat.enum_at,
                    });
                }
            },
        };
        if arm_enum_id != enum_id {
            let found = match &pat.module {
                Some((m, _)) => format!("{m}.{}", pat.enum_name),
                None => pat.enum_name.clone(),
            };
            return Err(Refusal::MatchWrongEnum {
                expected: enum_name.to_owned(),
                found,
                at: pat.enum_at,
            });
        }
        self.env()
            .lookup_variant(enum_id, &pat.variant, pat.variant_at)
    }

    pub(crate) fn check_match_stmt(
        &mut self,
        scrutinee: &parse::Expr,
        scrutinee_at: Position,
        arms: &[parse::MatchArm],
        at: Position,
    ) -> Result<Stmt, Refusal> {
        let (enum_id, checked_scrutinee, enum_name) = {
            let mut env = self.env();
            let scrut_ty = infer_value_type(scrutinee, &mut env)?;
            let Some(ValueType::Enum(enum_id)) = scrut_ty else {
                return Err(Refusal::MatchNonEnum { at: scrutinee_at });
            };
            let checked_scrutinee = check_val(scrutinee, ValueType::Enum(enum_id), &mut env)?;
            let enum_name = env.enum_display_name(enum_id);
            (enum_id, checked_scrutinee, enum_name)
        };
        let variant_count = self.tables.enum_defs.get(enum_id).variants.len();
        let mut checked_arms: Vec<Option<MatchArm>> = vec![None; variant_count];
        let mut wildcard_body: Option<(Position, Vec<Stmt>)> = None;
        for (idx, arm) in arms.iter().enumerate() {
            match &arm.pattern {
                parse::MatchPattern::Wildcard { at: wat } => {
                    if idx + 1 != arms.len() {
                        return Err(Refusal::MatchWildcardNotLast { at: *wat });
                    }
                    let checked_body = self.check_child_block(&arm.body, false, &[])?;
                    wildcard_body = Some((*wat, checked_body));
                }
                parse::MatchPattern::Variants(pats) => {
                    if pats.len() == 1 {
                        let pat = &pats[0];
                        let tag = self.resolve_stmt_match_enum(pat, enum_id, &enum_name)?;
                        if checked_arms[usize::from(tag)].is_some() {
                            return Err(Refusal::MatchDuplicateArm {
                                enum_name,
                                variant: pat.variant.clone(),
                                at: pat.variant_at,
                            });
                        }
                        let variant_fields = self.tables.enum_defs.get(enum_id).variants
                            [usize::from(tag)]
                        .fields
                        .clone();
                        if pat.bindings.len() != variant_fields.len() {
                            return Err(Refusal::WrongBindingCount {
                                enum_name,
                                variant: pat.variant.clone(),
                                expected: variant_fields.len(),
                                found: pat.bindings.len(),
                                at: pat.variant_at,
                            });
                        }
                        let mut seen_bindings = BTreeSet::new();
                        let mut binding_vars = Vec::with_capacity(pat.bindings.len());
                        let mut extra_vars = Vec::with_capacity(pat.bindings.len());
                        for ((bname, bat), fty) in pat.bindings.iter().zip(variant_fields) {
                            if bname == "_" {
                                binding_vars.push(None);
                                continue;
                            }
                            if !seen_bindings.insert(bname.as_str()) {
                                return Err(Refusal::DuplicateBinding {
                                    name: bname.clone(),
                                    at: *bat,
                                });
                            }
                            self.ensure_fresh(bname, *bat)?;
                            let var = self.mint_var(fty);
                            binding_vars.push(Some(var));
                            extra_vars.push((
                                bname.clone(),
                                VarInfo {
                                    var,
                                    ty: fty,
                                    mutability: Mutability::Const,
                                },
                            ));
                        }
                        let checked_body = self.check_child_block(&arm.body, false, &extra_vars)?;
                        checked_arms[usize::from(tag)] = Some(MatchArm {
                            bindings: binding_vars,
                            body: checked_body,
                        });
                    } else {
                        let mut tags = Vec::with_capacity(pats.len());
                        let mut arm_seen = BTreeSet::new();
                        for pat in pats {
                            let tag = self.resolve_stmt_match_enum(pat, enum_id, &enum_name)?;
                            if checked_arms[usize::from(tag)].is_some() || !arm_seen.insert(tag) {
                                return Err(Refusal::MatchDuplicateArm {
                                    enum_name,
                                    variant: pat.variant.clone(),
                                    at: pat.variant_at,
                                });
                            }
                            let field_count = self.tables.enum_defs.get(enum_id).variants
                                [usize::from(tag)]
                            .fields
                            .len();
                            if pat.bindings.len() != field_count {
                                return Err(Refusal::WrongBindingCount {
                                    enum_name,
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
                        let checked_body = self.check_child_block(&arm.body, false, &[])?;
                        for (tag, field_count) in tags {
                            checked_arms[usize::from(tag)] = Some(MatchArm {
                                bindings: vec![None; field_count],
                                body: checked_body.clone(),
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
                None => match &wildcard_body {
                    Some((_, body)) => {
                        used_wildcard = true;
                        let field_count =
                            self.tables.enum_defs.get(enum_id).variants[tag].fields.len();
                        ordered.push(MatchArm {
                            bindings: vec![None; field_count],
                            body: body.clone(),
                        });
                    }
                    None => {
                        return Err(Refusal::MatchMissingVariant {
                            enum_name,
                            variant: self.tables.enum_defs.get(enum_id).variants[tag]
                                .name
                                .clone(),
                            at,
                        });
                    }
                },
            }
        }
        if let Some((wat, _)) = wildcard_body {
            if !used_wildcard {
                return Err(Refusal::MatchRedundantWildcard { enum_name, at: wat });
            }
        }
        Ok(Stmt::Match {
            enum_id,
            scrutinee: checked_scrutinee,
            arms: ordered,
        })
    }
}
