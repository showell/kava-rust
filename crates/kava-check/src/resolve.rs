use kava_lex::Position;
use kava_parse as parse;

use crate::env::{ExprEnv, FuncSig, VarInfo};
use crate::expr::infer_value_type;
use crate::ir::{ArrayRef, EnumId, MatchBindId, RecordId, ValueType};
use crate::refusal::Refusal;

pub(crate) enum ResolvedField {
    EnumVariant {
        enum_id: EnumId,
        tag: u8,
    },
    ModuleConst(VarInfo),
    ArrayLen(ArrayRef),
    StringLen,
    VecLen(RecordId),
    RecordField {
        record_id: RecordId,
        field_index: usize,
        field_ty: ValueType,
    },
}

pub(crate) enum ResolvedVariantCall<'a> {
    EnumVariant(EnumId),
    ModuleFunc {
        module: String,
        func_name: String,
        sig: &'a FuncSig,
    },
}

pub(crate) fn resolve_record(
    module: Option<&(String, Position)>,
    name: &str,
    name_at: Position,
    env: ExprEnv<'_>,
) -> Result<RecordId, Refusal> {
    match module {
        None => env
            .records
            .get(name)
            .copied()
            .ok_or_else(|| Refusal::NotARecord {
                name: name.to_owned(),
                at: name_at,
            }),
        Some((mod_name, mod_at)) => {
            let exports = env.lookup_module(mod_name, *mod_at)?;
            exports.check_access(mod_name, name, name_at)?;
            if let Some(&id) = exports.records.get(name) {
                Ok(id)
            } else if exports.enums.contains_key(name)
                || exports.spaces.contains_key(name)
                || exports.funcs.contains_key(name)
                || exports.vars.contains_key(name)
                || exports.arrays.contains_key(name)
            {
                Err(Refusal::NotARecord {
                    name: format!("{mod_name}.{name}"),
                    at: name_at,
                })
            } else {
                Err(Refusal::UnknownModuleMember {
                    module: mod_name.clone(),
                    member: name.to_owned(),
                    at: name_at,
                })
            }
        }
    }
}

pub(crate) fn resolve_variant_call<'a>(
    module: Option<&(String, Position)>,
    enum_name: &str,
    enum_at: Position,
    variant: &str,
    variant_at: Position,
    env: ExprEnv<'a>,
) -> Result<ResolvedVariantCall<'a>, Refusal> {
    if let Some((mod_name, mod_at)) = module {
        let exports = env.lookup_module(mod_name, *mod_at)?;
        exports.check_access(mod_name, enum_name, enum_at)?;
        if let Some(&enum_id) = exports.enums.get(enum_name) {
            return Ok(ResolvedVariantCall::EnumVariant(enum_id));
        }
        if exports.records.contains_key(enum_name)
            || exports.spaces.contains_key(enum_name)
            || exports.funcs.contains_key(enum_name)
            || exports.vars.contains_key(enum_name)
            || exports.arrays.contains_key(enum_name)
        {
            return Err(Refusal::NotAnEnum {
                name: format!("{mod_name}.{enum_name}"),
                at: enum_at,
            });
        }
        return Err(Refusal::UnknownModuleMember {
            module: mod_name.clone(),
            member: enum_name.to_owned(),
            at: enum_at,
        });
    }
    if let Some(exports) = env.modules.get(enum_name) {
        exports.check_access(enum_name, variant, variant_at)?;
        if let Some(sig) = exports.funcs.get(variant) {
            return Ok(ResolvedVariantCall::ModuleFunc {
                module: enum_name.to_owned(),
                func_name: variant.to_owned(),
                sig,
            });
        }
        if exports.vars.contains_key(variant)
            || exports.records.contains_key(variant)
            || exports.enums.contains_key(variant)
            || exports.spaces.contains_key(variant)
            || exports.arrays.contains_key(variant)
        {
            return Err(Refusal::NotAFunction {
                name: format!("{enum_name}.{variant}"),
                at: variant_at,
            });
        }
        return Err(Refusal::UnknownModuleMember {
            module: enum_name.to_owned(),
            member: variant.to_owned(),
            at: variant_at,
        });
    }
    if let Some(&enum_id) = env.enums.get(enum_name) {
        return Ok(ResolvedVariantCall::EnumVariant(enum_id));
    }
    if env.arrays.contains_key(enum_name) && matches!(variant, "push" | "pop" | "clear") {
        return Err(Refusal::ArrayMethodAsValue {
            method: variant.to_owned(),
            at: variant_at,
        });
    }
    if env.lookup_var_ty(enum_name).is_some()
        || env.arrays.contains_key(enum_name)
        || env.records.contains_key(enum_name)
        || env.spaces.contains_key(enum_name)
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

#[derive(Copy, Clone)]
pub(crate) enum ResolvedName {
    Var(VarInfo),
    MatchBind { id: MatchBindId, ty: ValueType },
}

impl ResolvedName {
    pub(crate) fn ty(self) -> ValueType {
        match self {
            ResolvedName::Var(info) => info.ty,
            ResolvedName::MatchBind { ty, .. } => ty,
        }
    }
}

pub(crate) fn resolve_name(
    name: &str,
    at: Position,
    env: ExprEnv<'_>,
) -> Result<ResolvedName, Refusal> {
    if let Some(info) = env.vars.get(name).copied() {
        Ok(ResolvedName::Var(info))
    } else if let Some(&(id, ty)) = env.match_binds.and_then(|b| b.get(name)) {
        Ok(ResolvedName::MatchBind { id, ty })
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
    } else if env.spaces.contains_key(name) {
        Err(Refusal::SpaceAsValue {
            name: name.to_owned(),
            at,
        })
    } else if env.modules.contains_key(name) {
        Err(Refusal::ModuleAsValue {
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

fn resolve_record_member(
    record_id: RecordId,
    member: &str,
    member_at: Position,
    env: ExprEnv<'_>,
) -> Result<ResolvedField, Refusal> {
    if member == "length" {
        if let Some(&(kind, space)) = env.affine_of_record.get(&record_id) {
            if kind.is_point() {
                return Err(Refusal::AffineInvalidOp {
                    msg: format!(
                        "`{}` has no `.length`; use `(a - b).length` for the distance between two points",
                        env.affine_type_name(kind, space)
                    ),
                    at: member_at,
                });
            }
            return Ok(ResolvedField::VecLen(record_id));
        }
    }
    let (field_index, field_ty) = env.lookup_field(record_id, member, member_at)?;
    Ok(ResolvedField::RecordField {
        record_id,
        field_index,
        field_ty,
    })
}

pub(crate) fn resolve_field(
    base: &parse::Expr,
    member: &str,
    member_at: Position,
    env: ExprEnv<'_>,
) -> Result<ResolvedField, Refusal> {
    if let parse::Expr::Name(name, base_at) = base {
        if let Some(exports) = env.modules.get(name) {
            exports.check_access(name, member, member_at)?;
            if let Some(&info) = exports.vars.get(member) {
                return Ok(ResolvedField::ModuleConst(info));
            }
            if exports.enums.contains_key(member) {
                return Err(Refusal::EnumAsValue {
                    name: format!("{name}.{member}"),
                    at: member_at,
                });
            }
            if exports.records.contains_key(member) {
                return Err(Refusal::RecordAsValue {
                    name: format!("{name}.{member}"),
                    at: member_at,
                });
            }
            if exports.spaces.contains_key(member) {
                return Err(Refusal::SpaceAsValue {
                    name: format!("{name}.{member}"),
                    at: member_at,
                });
            }
            if exports.funcs.contains_key(member) {
                return Err(Refusal::FunctionAsValue {
                    name: format!("{name}.{member}"),
                    at: member_at,
                });
            }
            if exports.arrays.contains_key(member) {
                return Err(Refusal::ArrayWhereScalar {
                    name: format!("{name}.{member}"),
                    at: member_at,
                });
            }
            return Err(Refusal::UnknownModuleMember {
                module: name.clone(),
                member: member.to_owned(),
                at: member_at,
            });
        }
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
        if env.spaces.contains_key(name) {
            return Err(Refusal::SpaceAsValue {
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
        if let Some(ty) = env.lookup_var_ty(name) {
            return match ty {
                ValueType::Record(record_id) => {
                    resolve_record_member(record_id, member, member_at, env)
                }
                ValueType::String => {
                    if member == "length" {
                        Ok(ResolvedField::StringLen)
                    } else {
                        Err(Refusal::UnknownMember {
                            base: name.clone(),
                            member: member.to_owned(),
                            at: member_at,
                        })
                    }
                }
                ValueType::Scalar(_) | ValueType::Enum(_) => {
                    if member == "length" {
                        Err(Refusal::ExpectedArray {
                            name: name.clone(),
                            at: *base_at,
                        })
                    } else {
                        Err(Refusal::UnknownMember {
                            base: name.clone(),
                            member: member.to_owned(),
                            at: member_at,
                        })
                    }
                }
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

    if let parse::Expr::Field {
        base: inner_base,
        member: enum_name,
        member_at: enum_at,
        ..
    } = base
    {
        if let parse::Expr::Name(mod_name, _) = inner_base.as_ref() {
            if let Some(exports) = env.modules.get(mod_name) {
                exports.check_access(mod_name, enum_name, *enum_at)?;
                if let Some(&enum_id) = exports.enums.get(enum_name) {
                    let tag = env.lookup_variant(enum_id, member, member_at)?;
                    return Ok(ResolvedField::EnumVariant { enum_id, tag });
                }
                if let Some(&info) = exports.arrays.get(enum_name) {
                    if member == "length" {
                        return Ok(ResolvedField::ArrayLen(info.reference));
                    }
                    return Err(Refusal::UnknownMember {
                        base: format!("{mod_name}.{enum_name}"),
                        member: member.to_owned(),
                        at: member_at,
                    });
                }
                if exports.records.contains_key(enum_name) {
                    return Err(Refusal::RecordAsValue {
                        name: format!("{mod_name}.{enum_name}"),
                        at: *enum_at,
                    });
                }
            }
        }
    }

    match infer_value_type(base, env)? {
        Some(ValueType::Record(record_id)) => {
            resolve_record_member(record_id, member, member_at, env)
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
