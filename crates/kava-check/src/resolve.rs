use kava_lex::Position;
use kava_parse as parse;

use crate::env::{ArrayInfo, ExprEnv, VarInfo};
use crate::expr::infer_value_type;
use crate::generics::{instantiate_generic_record, resolve_space_args, GenericFuncId};
use crate::ir::{ArrayRef, EnumId, FuncId, MatchBindId, RecordId, SpaceId, ValueType};
use crate::refusal::Refusal;
use crate::scope::{ResolvedBinding, Symbol};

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

pub(crate) enum ResolvedVariantCall {
    EnumVariant(EnumId),
    ModuleFunc {
        module: String,
        func_name: String,
        func_id: FuncId,
    },
    ModuleGenericFunc {
        module: String,
        func_name: String,
        gen_id: GenericFuncId,
    },
    RecordMethod {
        receiver: parse::Expr,
    },
}

impl ExprEnv<'_> {
    pub(crate) fn lookup_array(&self, name: &str, at: Position) -> Result<ArrayInfo, Refusal> {
        match self.resolve(name) {
            Some(ResolvedBinding::Array(info)) => Ok(info),
            Some(
                ResolvedBinding::Func(_)
                | ResolvedBinding::GenericFunc(_)
                | ResolvedBinding::Enum(_)
                | ResolvedBinding::Record(_)
                | ResolvedBinding::GenericRecord(_)
                | ResolvedBinding::Space(_)
                | ResolvedBinding::Var(_)
                | ResolvedBinding::MatchBind { .. }
                | ResolvedBinding::Module(_),
            )
            | None => Err(Refusal::ExpectedArray {
                name: name.to_owned(),
                at,
            }),
        }
    }

    pub(crate) fn lookup_module_array(
        &self,
        module: &str,
        mod_at: Position,
        name: &str,
        at: Position,
    ) -> Result<ArrayInfo, Refusal> {
        let exports = match self.module_exports(module) {
            Some(exports) => exports,
            None => {
                if self.resolve(module).is_some() {
                    return Err(Refusal::ExpectedArray {
                        name: format!("{module}.{name}"),
                        at,
                    });
                }
                return Err(Refusal::UnknownModule {
                    name: module.to_owned(),
                    at: mod_at,
                });
            }
        };
        exports.check_access(name, at)?;
        match exports.symbols.get(name).copied() {
            Some(Symbol::Array(info)) => Ok(info),
            Some(
                Symbol::Var(_)
                | Symbol::Func(_)
                | Symbol::GenericFunc(_)
                | Symbol::Enum(_)
                | Symbol::Record(_)
                | Symbol::GenericRecord(_)
                | Symbol::Space(_)
                | Symbol::Module(_),
            ) => Err(Refusal::ExpectedArray {
                name: format!("{module}.{name}"),
                at,
            }),
            None => Err(exports.unknown_member(name, at)),
        }
    }

    pub(crate) fn resolve_space(
        &self,
        module: Option<&(String, Position)>,
        name: &str,
        at: Position,
    ) -> Result<SpaceId, Refusal> {
        match module {
            None => match self.resolve(name) {
                Some(ResolvedBinding::Space(id)) => Ok(id),
                Some(
                    ResolvedBinding::Func(_)
                    | ResolvedBinding::GenericFunc(_)
                    | ResolvedBinding::Enum(_)
                    | ResolvedBinding::Record(_)
                    | ResolvedBinding::GenericRecord(_)
                    | ResolvedBinding::Var(_)
                    | ResolvedBinding::MatchBind { .. }
                    | ResolvedBinding::Array(_)
                    | ResolvedBinding::Module(_),
                ) => Err(Refusal::NotASpace {
                    name: name.to_owned(),
                    at,
                }),
                None => Err(Refusal::UnknownSpace {
                    name: name.to_owned(),
                    at,
                }),
            },
            Some((mod_name, mod_at)) => {
                let exports = self.lookup_module(mod_name, *mod_at)?;
                exports.check_access(name, at)?;
                match exports.symbols.get(name).copied() {
                    Some(Symbol::Space(id)) => Ok(id),
                    Some(
                        Symbol::Enum(_)
                        | Symbol::Record(_)
                        | Symbol::GenericRecord(_)
                        | Symbol::Func(_)
                        | Symbol::GenericFunc(_)
                        | Symbol::Var(_)
                        | Symbol::Array(_)
                        | Symbol::Module(_),
                    ) => Err(Refusal::NotASpace {
                        name: format!("{mod_name}.{name}"),
                        at,
                    }),
                    None => Err(exports.unknown_member(name, at)),
                }
            }
        }
    }

    pub(crate) fn resolve_type(&mut self, ty: &parse::TypeName) -> Result<ValueType, Refusal> {
        match ty {
            parse::TypeName::Scalar(s) => Ok(ValueType::Scalar(*s)),
            parse::TypeName::Bool => Ok(ValueType::Bool),
            parse::TypeName::String => Ok(ValueType::String),
            parse::TypeName::Named {
                module: None,
                name,
                space_args,
                at,
            } => match self.resolve(name) {
                Some(ResolvedBinding::GenericRecord(gen_id)) => {
                    let expected = self.tables.generic_records.get(gen_id).ast.space_params.len();
                    if space_args.len() != expected {
                        return Err(Refusal::WrongSpaceArgCount {
                            name: name.clone(),
                            expected,
                            found: space_args.len(),
                            at: *at,
                        });
                    }
                    let sids = resolve_space_args(space_args, self)?;
                    let caller_mod = self.unit.current_module();
                    let rid =
                        instantiate_generic_record(self.tables, gen_id, &sids, caller_mod, *at)?;
                    Ok(ValueType::Record(rid))
                }
                Some(ResolvedBinding::Enum(id)) => {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: name.clone(),
                            at: *at,
                        });
                    }
                    Ok(ValueType::Enum(id))
                }
                Some(ResolvedBinding::Record(id)) => {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: name.clone(),
                            at: *at,
                        });
                    }
                    Ok(ValueType::Record(id))
                }
                Some(ResolvedBinding::Space(sid)) => {
                    let hint = self.tables.space_records.get(sid).type_hint(name);
                    Err(Refusal::SpaceAsType {
                        name: name.clone(),
                        hint,
                        at: *at,
                    })
                }
                Some(
                    ResolvedBinding::Func(_)
                    | ResolvedBinding::GenericFunc(_)
                    | ResolvedBinding::Var(_)
                    | ResolvedBinding::MatchBind { .. }
                    | ResolvedBinding::Array(_)
                    | ResolvedBinding::Module(_),
                )
                | None => Err(Refusal::UnknownType {
                    name: name.clone(),
                    at: *at,
                }),
            },
            parse::TypeName::Named {
                module: Some((mod_name, mod_at)),
                name,
                space_args,
                at,
            } => {
                let exports = self.lookup_module(mod_name, *mod_at)?;
                exports.check_access(name, *at)?;
                match exports.symbols.get(name).copied() {
                    Some(Symbol::GenericRecord(gen_id)) => {
                        let expected =
                            self.tables.generic_records.get(gen_id).ast.space_params.len();
                        if space_args.len() != expected {
                            return Err(Refusal::WrongSpaceArgCount {
                                name: format!("{mod_name}.{name}"),
                                expected,
                                found: space_args.len(),
                                at: *at,
                            });
                        }
                        let sids = resolve_space_args(space_args, self)?;
                        let caller_mod = self.unit.current_module();
                        let rid = instantiate_generic_record(
                            self.tables,
                            gen_id,
                            &sids,
                            caller_mod,
                            *at,
                        )?;
                        Ok(ValueType::Record(rid))
                    }
                    Some(Symbol::Enum(id)) => {
                        if !space_args.is_empty() {
                            return Err(Refusal::NotGeneric {
                                name: format!("{mod_name}.{name}"),
                                at: *at,
                            });
                        }
                        Ok(ValueType::Enum(id))
                    }
                    Some(Symbol::Record(id)) => {
                        if !space_args.is_empty() {
                            return Err(Refusal::NotGeneric {
                                name: format!("{mod_name}.{name}"),
                                at: *at,
                            });
                        }
                        Ok(ValueType::Record(id))
                    }
                    Some(Symbol::Space(sid)) => {
                        let full = format!("{mod_name}.{name}");
                        let hint = self.tables.space_records.get(sid).type_hint(&full);
                        Err(Refusal::SpaceAsType {
                            name: full,
                            hint,
                            at: *at,
                        })
                    }
                    Some(
                        Symbol::Func(_)
                        | Symbol::GenericFunc(_)
                        | Symbol::Var(_)
                        | Symbol::Array(_)
                        | Symbol::Module(_),
                    ) => Err(Refusal::UnknownType {
                        name: format!("{mod_name}.{name}"),
                        at: *at,
                    }),
                    None => Err(exports.unknown_member(name, *at)),
                }
            }
            parse::TypeName::Affine {
                kind,
                space_module,
                space_name,
                space_at,
                at,
            } => {
                let space_id = self.resolve_space(space_module.as_ref(), space_name, *space_at)?;
                Ok(ValueType::Record(
                    self.resolve_affine_record(*kind, space_id, *at)?,
                ))
            }
        }
    }
}

pub(crate) fn resolve_record(
    module: Option<&(String, Position)>,
    name: &str,
    name_at: Position,
    space_args: &[parse::SpaceRef],
    env: &mut ExprEnv<'_>,
) -> Result<RecordId, Refusal> {
    match module {
        None => match env.resolve(name) {
            Some(ResolvedBinding::GenericRecord(gen_id)) => {
                let expected = env.tables.generic_records.get(gen_id).ast.space_params.len();
                if space_args.len() != expected {
                    return Err(Refusal::WrongSpaceArgCount {
                        name: name.to_owned(),
                        expected,
                        found: space_args.len(),
                        at: name_at,
                    });
                }
                let sids = resolve_space_args(space_args, env)?;
                let caller_mod = env.unit.current_module();
                instantiate_generic_record(env.tables, gen_id, &sids, caller_mod, name_at)
            }
            Some(ResolvedBinding::Record(id)) => {
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: name.to_owned(),
                        at: name_at,
                    });
                }
                Ok(id)
            }
            Some(
                ResolvedBinding::Func(_)
                | ResolvedBinding::GenericFunc(_)
                | ResolvedBinding::Enum(_)
                | ResolvedBinding::Space(_)
                | ResolvedBinding::Var(_)
                | ResolvedBinding::MatchBind { .. }
                | ResolvedBinding::Array(_)
                | ResolvedBinding::Module(_),
            )
            | None => Err(Refusal::NotARecord {
                name: name.to_owned(),
                at: name_at,
            }),
        },
        Some((mod_name, mod_at)) => {
            let exports = env.lookup_module(mod_name, *mod_at)?;
            exports.check_access(name, name_at)?;
            match exports.symbols.get(name).copied() {
                Some(Symbol::GenericRecord(gen_id)) => {
                    let expected = env.tables.generic_records.get(gen_id).ast.space_params.len();
                    if space_args.len() != expected {
                        return Err(Refusal::WrongSpaceArgCount {
                            name: format!("{mod_name}.{name}"),
                            expected,
                            found: space_args.len(),
                            at: name_at,
                        });
                    }
                    let sids = resolve_space_args(space_args, env)?;
                    let caller_mod = env.unit.current_module();
                    instantiate_generic_record(env.tables, gen_id, &sids, caller_mod, name_at)
                }
                Some(Symbol::Record(id)) => {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: format!("{mod_name}.{name}"),
                            at: name_at,
                        });
                    }
                    Ok(id)
                }
                Some(
                    Symbol::Enum(_)
                    | Symbol::Space(_)
                    | Symbol::Func(_)
                    | Symbol::GenericFunc(_)
                    | Symbol::Var(_)
                    | Symbol::Array(_)
                    | Symbol::Module(_),
                ) => Err(Refusal::NotARecord {
                    name: format!("{mod_name}.{name}"),
                    at: name_at,
                }),
                None => Err(exports.unknown_member(name, name_at)),
            }
        }
    }
}

pub(crate) fn resolve_variant_call(
    module: Option<&(String, Position)>,
    enum_name: &str,
    enum_at: Position,
    variant: &str,
    variant_at: Position,
    env: &ExprEnv<'_>,
) -> Result<ResolvedVariantCall, Refusal> {
    if let Some((mod_name, mod_at)) = module {
        if let Some(exports) = env.module_exports(mod_name) {
            exports.check_access(enum_name, enum_at)?;
            return match exports.symbols.get(enum_name).copied() {
                Some(Symbol::Enum(enum_id)) => Ok(ResolvedVariantCall::EnumVariant(enum_id)),
                Some(Symbol::Var(info)) => {
                    if matches!(info.ty, ValueType::Record(_)) {
                        Ok(ResolvedVariantCall::RecordMethod {
                            receiver: parse::Expr::Field {
                                base: Box::new(parse::Expr::Name(mod_name.clone(), *mod_at)),
                                member: enum_name.to_owned(),
                                member_at: enum_at,
                                at: enum_at,
                            },
                        })
                    } else {
                        Err(Refusal::MethodOnNonRecord {
                            ty: env.type_name(info.ty),
                            method: variant.to_owned(),
                            at: variant_at,
                        })
                    }
                }
                Some(
                    Symbol::Record(_)
                    | Symbol::GenericRecord(_)
                    | Symbol::Space(_)
                    | Symbol::Func(_)
                    | Symbol::GenericFunc(_)
                    | Symbol::Array(_)
                    | Symbol::Module(_),
                ) => Err(Refusal::NotAnEnum {
                    name: format!("{mod_name}.{enum_name}"),
                    at: enum_at,
                }),
                None => Err(exports.unknown_member(enum_name, enum_at)),
            };
        }
        if matches!(
            env.resolve(mod_name),
            Some(
                ResolvedBinding::Var(_)
                    | ResolvedBinding::MatchBind { .. }
                    | ResolvedBinding::Array(_)
            )
        ) {
            return Ok(ResolvedVariantCall::RecordMethod {
                receiver: parse::Expr::Field {
                    base: Box::new(parse::Expr::Name(mod_name.clone(), *mod_at)),
                    member: enum_name.to_owned(),
                    member_at: enum_at,
                    at: enum_at,
                },
            });
        }
        return Err(Refusal::UnknownModule {
            name: mod_name.clone(),
            at: *mod_at,
        });
    }
    match env.resolve(enum_name) {
        Some(ResolvedBinding::Module(mod_id)) => {
            let exports = env.tables.modules.get(mod_id);
            exports.check_access(variant, variant_at)?;
            match exports.symbols.get(variant).copied() {
                Some(Symbol::GenericFunc(gen_id)) => Ok(ResolvedVariantCall::ModuleGenericFunc {
                    module: enum_name.to_owned(),
                    func_name: variant.to_owned(),
                    gen_id,
                }),
                Some(Symbol::Func(func_id)) => Ok(ResolvedVariantCall::ModuleFunc {
                    module: enum_name.to_owned(),
                    func_name: variant.to_owned(),
                    func_id,
                }),
                Some(
                    Symbol::Var(_)
                    | Symbol::Record(_)
                    | Symbol::GenericRecord(_)
                    | Symbol::Enum(_)
                    | Symbol::Space(_)
                    | Symbol::Array(_)
                    | Symbol::Module(_),
                ) => Err(Refusal::NotAFunction {
                    name: format!("{enum_name}.{variant}"),
                    at: variant_at,
                }),
                None => Err(exports.unknown_member(variant, variant_at)),
            }
        }
        Some(ResolvedBinding::Enum(enum_id)) => Ok(ResolvedVariantCall::EnumVariant(enum_id)),
        Some(ResolvedBinding::Var(VarInfo {
            ty: ValueType::Record(_),
            ..
        }))
        | Some(ResolvedBinding::MatchBind {
            ty: ValueType::Record(_),
            ..
        }) => Ok(ResolvedVariantCall::RecordMethod {
            receiver: parse::Expr::Name(enum_name.to_owned(), enum_at),
        }),
        Some(ResolvedBinding::Array(_)) if matches!(variant, "push" | "pop" | "clear") => {
            Err(Refusal::ArrayMethodAsValue {
                method: variant.to_owned(),
                at: variant_at,
            })
        }
        Some(
            ResolvedBinding::Var(_)
            | ResolvedBinding::MatchBind { .. }
            | ResolvedBinding::Array(_)
            | ResolvedBinding::Record(_)
            | ResolvedBinding::GenericRecord(_)
            | ResolvedBinding::Space(_)
            | ResolvedBinding::Func(_)
            | ResolvedBinding::GenericFunc(_),
        ) => Err(Refusal::NotAnEnum {
            name: enum_name.to_owned(),
            at: enum_at,
        }),
        None => Err(Refusal::UnknownName {
            name: enum_name.to_owned(),
            at: enum_at,
        }),
    }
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
    env: &ExprEnv<'_>,
) -> Result<ResolvedName, Refusal> {
    match env.resolve(name) {
        Some(ResolvedBinding::Var(info)) => Ok(ResolvedName::Var(info)),
        Some(ResolvedBinding::MatchBind { id, ty }) => Ok(ResolvedName::MatchBind { id, ty }),
        Some(ResolvedBinding::Array(_)) => Err(Refusal::ArrayWhereScalar {
            name: name.to_owned(),
            at,
        }),
        Some(ResolvedBinding::Enum(_)) => Err(Refusal::EnumAsValue {
            name: name.to_owned(),
            at,
        }),
        Some(ResolvedBinding::Record(_) | ResolvedBinding::GenericRecord(_)) => {
            Err(Refusal::RecordAsValue {
                name: name.to_owned(),
                at,
            })
        }
        Some(ResolvedBinding::Space(_)) => Err(Refusal::SpaceAsValue {
            name: name.to_owned(),
            at,
        }),
        Some(ResolvedBinding::Module(_)) => Err(Refusal::ModuleAsValue {
            name: name.to_owned(),
            at,
        }),
        Some(ResolvedBinding::Func(_) | ResolvedBinding::GenericFunc(_)) | None => {
            Err(Refusal::UnknownName {
                name: name.to_owned(),
                at,
            })
        }
    }
}

fn resolve_record_member(
    record_id: RecordId,
    member: &str,
    member_at: Position,
    env: &ExprEnv<'_>,
) -> Result<ResolvedField, Refusal> {
    if member == "length" {
        if let Some(&(kind, space)) = env.tables.affine_of_record.get(&record_id) {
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
    env: &mut ExprEnv<'_>,
) -> Result<ResolvedField, Refusal> {
    if let parse::Expr::Name(name, base_at) = base {
        return match env.resolve(name) {
            Some(ResolvedBinding::Module(mod_id)) => {
                let exports = env.tables.modules.get(mod_id);
                exports.check_access(member, member_at)?;
                match exports.symbols.get(member).copied() {
                    Some(Symbol::Var(info)) => Ok(ResolvedField::ModuleConst(info)),
                    Some(Symbol::Enum(_)) => Err(Refusal::EnumAsValue {
                        name: format!("{name}.{member}"),
                        at: member_at,
                    }),
                    Some(Symbol::Record(_) | Symbol::GenericRecord(_)) => {
                        Err(Refusal::RecordAsValue {
                            name: format!("{name}.{member}"),
                            at: member_at,
                        })
                    }
                    Some(Symbol::Space(_)) => Err(Refusal::SpaceAsValue {
                        name: format!("{name}.{member}"),
                        at: member_at,
                    }),
                    Some(Symbol::Func(_) | Symbol::GenericFunc(_)) => {
                        Err(Refusal::FunctionAsValue {
                            name: format!("{name}.{member}"),
                            at: member_at,
                        })
                    }
                    Some(Symbol::Array(_)) => Err(Refusal::ArrayWhereScalar {
                        name: format!("{name}.{member}"),
                        at: member_at,
                    }),
                    Some(Symbol::Module(_)) | None => Err(exports.unknown_member(member, member_at)),
                }
            }
            Some(ResolvedBinding::Enum(enum_id)) => {
                let tag = env.lookup_variant(enum_id, member, member_at)?;
                Ok(ResolvedField::EnumVariant { enum_id, tag })
            }
            Some(ResolvedBinding::Record(_) | ResolvedBinding::GenericRecord(_)) => {
                Err(Refusal::RecordAsValue {
                    name: name.clone(),
                    at: *base_at,
                })
            }
            Some(ResolvedBinding::Space(_)) => Err(Refusal::SpaceAsValue {
                name: name.clone(),
                at: *base_at,
            }),
            Some(ResolvedBinding::Array(info)) => {
                if member == "length" {
                    Ok(ResolvedField::ArrayLen(info.reference))
                } else {
                    Err(Refusal::UnknownMember {
                        base: name.clone(),
                        member: member.to_owned(),
                        at: member_at,
                    })
                }
            }
            Some(ResolvedBinding::Var(VarInfo { ty, .. }))
            | Some(ResolvedBinding::MatchBind { ty, .. }) => match ty {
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
                ValueType::Scalar(_) | ValueType::Bool | ValueType::Enum(_) => {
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
            },
            Some(ResolvedBinding::Func(_) | ResolvedBinding::GenericFunc(_)) | None => {
                if member == "length" {
                    Err(Refusal::ExpectedArray {
                        name: name.clone(),
                        at: *base_at,
                    })
                } else {
                    Err(Refusal::UnknownName {
                        name: name.clone(),
                        at: *base_at,
                    })
                }
            }
        };
    }

    if let parse::Expr::Field {
        base: inner_base,
        member: enum_name,
        member_at: enum_at,
        ..
    } = base
    {
        if let parse::Expr::Name(mod_name, _) = inner_base.as_ref() {
            if let Some(exports) = env.module_exports(mod_name) {
                exports.check_access(enum_name, *enum_at)?;
                match exports.symbols.get(enum_name).copied() {
                    Some(Symbol::Enum(enum_id)) => {
                        let tag = env.lookup_variant(enum_id, member, member_at)?;
                        return Ok(ResolvedField::EnumVariant { enum_id, tag });
                    }
                    Some(Symbol::Array(info)) => {
                        if member == "length" {
                            return Ok(ResolvedField::ArrayLen(info.reference));
                        }
                        return Err(Refusal::UnknownMember {
                            base: format!("{mod_name}.{enum_name}"),
                            member: member.to_owned(),
                            at: member_at,
                        });
                    }
                    Some(Symbol::Record(_) | Symbol::GenericRecord(_)) => {
                        return Err(Refusal::RecordAsValue {
                            name: format!("{mod_name}.{enum_name}"),
                            at: *enum_at,
                        });
                    }
                    Some(
                        Symbol::Var(_)
                        | Symbol::Func(_)
                        | Symbol::GenericFunc(_)
                        | Symbol::Space(_)
                        | Symbol::Module(_),
                    )
                    | None => {}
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
