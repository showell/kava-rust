use kava_lex::Position;
use kava_parse as parse;

use crate::env::{ExprEnv, VarInfo};
use crate::expr::infer_value_type;
use crate::ir::{ArrayRef, EnumId, RecordId, ValueType};
use crate::refusal::Refusal;

pub(crate) enum ResolvedField {
    EnumVariant {
        enum_id: EnumId,
        tag: u8,
    },
    ArrayLen(ArrayRef),
    StringLen,
    RecordField {
        record_id: RecordId,
        field_index: usize,
        field_ty: ValueType,
    },
}

pub(crate) fn resolve_variant_call_enum(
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

pub(crate) fn resolve_name(name: &str, at: Position, env: ExprEnv<'_>) -> Result<VarInfo, Refusal> {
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

pub(crate) fn resolve_field(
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
