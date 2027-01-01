use std::collections::{BTreeMap, BTreeSet};

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, F64Op, IntegerType, ScalarType};

use crate::check::SharedTables;
use crate::generics::{
    instantiate_generic_record, resolve_space_args, GenericFuncId, GenericRecordId,
};
use crate::ir::{ArrayRef, EnumId, FuncId, MatchBindId, RecordId, SpaceId, ValueType, Var};
use crate::refusal::Refusal;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Mutability {
    Const,
    Let,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum ParamType {
    Scalar(ValueType),
    Array(ValueType),
}

#[derive(Clone)]
pub(crate) struct FuncSig {
    pub(crate) id: FuncId,
    pub(crate) params: Vec<ParamType>,
    pub(crate) ret_ty: Option<ValueType>,
}

#[derive(Copy, Clone)]
pub(crate) struct VarInfo {
    pub(crate) var: Var,
    pub(crate) ty: ValueType,
    pub(crate) mutability: Mutability,
}

#[derive(Copy, Clone)]
pub(crate) struct ArrayInfo {
    pub(crate) reference: ArrayRef,
    pub(crate) elem_ty: ValueType,
    pub(crate) readonly: bool,
}

#[derive(Clone, Default)]
pub(crate) struct ModuleExports {
    pub(crate) module_name: String,
    pub(crate) funcs: BTreeMap<String, FuncSig>,
    pub(crate) generic_funcs: BTreeMap<String, GenericFuncId>,
    pub(crate) enums: BTreeMap<String, EnumId>,
    pub(crate) records: BTreeMap<String, RecordId>,
    pub(crate) generic_records: BTreeMap<String, GenericRecordId>,
    pub(crate) spaces: BTreeMap<String, SpaceId>,
    pub(crate) vars: BTreeMap<String, VarInfo>,
    pub(crate) arrays: BTreeMap<String, ArrayInfo>,
    pub(crate) private_names: BTreeSet<String>,
}

impl ModuleExports {
    pub(crate) fn check_access(&self, member: &str, at: Position) -> Result<(), Refusal> {
        if self.private_names.contains(member) {
            Err(Refusal::PrivateSymbol {
                module: self.module_name.clone(),
                member: member.to_owned(),
                at,
            })
        } else {
            Ok(())
        }
    }

    pub(crate) fn unknown_member(&self, member: &str, at: Position) -> Refusal {
        Refusal::UnknownModuleMember {
            module: self.module_name.clone(),
            member: member.to_owned(),
            at,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub(crate) enum SpaceRecords {
    Both {
        p2: RecordId,
        v2: RecordId,
        p3: RecordId,
        v3: RecordId,
    },
    Dim2 {
        p2: RecordId,
        v2: RecordId,
    },
    Dim3 {
        p3: RecordId,
        v3: RecordId,
    },
}

impl SpaceRecords {
    pub(crate) fn get(self, kind: parse::AffineKind) -> Result<RecordId, usize> {
        match (self, kind) {
            (
                SpaceRecords::Both { p2, .. } | SpaceRecords::Dim2 { p2, .. },
                parse::AffineKind::Point2,
            ) => Ok(p2),
            (
                SpaceRecords::Both { v2, .. } | SpaceRecords::Dim2 { v2, .. },
                parse::AffineKind::Vec2,
            ) => Ok(v2),
            (
                SpaceRecords::Both { p3, .. } | SpaceRecords::Dim3 { p3, .. },
                parse::AffineKind::Point3,
            ) => Ok(p3),
            (
                SpaceRecords::Both { v3, .. } | SpaceRecords::Dim3 { v3, .. },
                parse::AffineKind::Vec3,
            ) => Ok(v3),
            (SpaceRecords::Dim2 { .. }, parse::AffineKind::Point3 | parse::AffineKind::Vec3) => {
                Err(2)
            }
            (SpaceRecords::Dim3 { .. }, parse::AffineKind::Point2 | parse::AffineKind::Vec2) => {
                Err(3)
            }
        }
    }

    pub(crate) fn type_hint(self, name: &str) -> String {
        match self {
            SpaceRecords::Both { .. } => {
                format!("`Point2<{name}>`, `Vec2<{name}>`, `Point3<{name}>`, or `Vec3<{name}>`")
            }
            SpaceRecords::Dim2 { .. } => format!("`Point2<{name}>` or `Vec2<{name}>`"),
            SpaceRecords::Dim3 { .. } => format!("`Point3<{name}>` or `Vec3<{name}>`"),
        }
    }
}

pub(crate) struct ExprEnv<'a> {
    pub(crate) funcs: &'a BTreeMap<String, FuncSig>,
    pub(crate) generic_funcs: &'a BTreeMap<String, GenericFuncId>,
    pub(crate) enums: &'a BTreeMap<String, EnumId>,
    pub(crate) records: &'a BTreeMap<String, RecordId>,
    pub(crate) generic_records: &'a BTreeMap<String, GenericRecordId>,
    pub(crate) spaces: &'a BTreeMap<String, SpaceId>,
    pub(crate) vars: &'a BTreeMap<String, VarInfo>,
    pub(crate) arrays: &'a BTreeMap<String, ArrayInfo>,
    pub(crate) modules: &'a BTreeMap<String, ModuleExports>,
    pub(crate) current_module: Option<&'a str>,
    pub(crate) match_binds: Option<&'a BTreeMap<String, (MatchBindId, ValueType)>>,
    pub(crate) next_match_bind: usize,
    pub(crate) allow_lib_public: bool,
    pub(crate) tables: &'a mut SharedTables,
}

impl<'a> ExprEnv<'a> {
    pub(crate) fn lookup_var_ty(&self, name: &str) -> Option<ValueType> {
        if let Some(info) = self.vars.get(name) {
            return Some(info.ty);
        }
        self.match_binds
            .and_then(|binds| binds.get(name).map(|&(_, ty)| ty))
    }

    pub(crate) fn lookup_module(
        &self,
        name: &str,
        at: Position,
    ) -> Result<&'a ModuleExports, Refusal> {
        self.modules.get(name).ok_or_else(|| Refusal::UnknownModule {
            name: name.to_owned(),
            at,
        })
    }

    pub(crate) fn lookup_array(&self, name: &str, at: Position) -> Result<ArrayInfo, Refusal> {
        self.arrays
            .get(name)
            .copied()
            .ok_or_else(|| Refusal::ExpectedArray {
                name: name.to_owned(),
                at,
            })
    }

    pub(crate) fn lookup_module_array(
        &self,
        module: &str,
        mod_at: Position,
        name: &str,
        at: Position,
    ) -> Result<ArrayInfo, Refusal> {
        let exports = match self.modules.get(module) {
            Some(exports) => exports,
            None => {
                if self.lookup_var_ty(module).is_some()
                    || self.arrays.contains_key(module)
                    || self.enums.contains_key(module)
                    || self.records.contains_key(module)
                    || self.generic_records.contains_key(module)
                    || self.spaces.contains_key(module)
                    || self.funcs.contains_key(module)
                    || self.generic_funcs.contains_key(module)
                {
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
        if let Some(&info) = exports.arrays.get(name) {
            return Ok(info);
        }
        if exports.vars.contains_key(name)
            || exports.funcs.contains_key(name)
            || exports.generic_funcs.contains_key(name)
            || exports.enums.contains_key(name)
            || exports.records.contains_key(name)
            || exports.generic_records.contains_key(name)
            || exports.spaces.contains_key(name)
        {
            return Err(Refusal::ExpectedArray {
                name: format!("{module}.{name}"),
                at,
            });
        }
        Err(exports.unknown_member(name, at))
    }

    pub(crate) fn enum_display_name(&self, id: EnumId) -> String {
        let name = &self.tables.enum_defs.get(id).name;
        match self.tables.enum_modules.get(id).as_deref() {
            Some(m) if self.current_module != Some(m) => format!("{m}.{name}"),
            _ => name.clone(),
        }
    }

    pub(crate) fn space_display_name(&self, id: SpaceId) -> String {
        let name = self.tables.space_names.get(id);
        match self.tables.space_modules.get(id).as_deref() {
            Some(m) if self.current_module != Some(m) => format!("{m}.{name}"),
            _ => name.clone(),
        }
    }

    pub(crate) fn affine_type_name(&self, kind: parse::AffineKind, space: SpaceId) -> String {
        format!("{}<{}>", kind.as_str(), self.space_display_name(space))
    }

    pub(crate) fn resolve_affine_record(
        &self,
        kind: parse::AffineKind,
        space: SpaceId,
        at: Position,
    ) -> Result<RecordId, Refusal> {
        let recs = *self.tables.space_records.get(space);
        recs.get(kind)
            .map_err(|space_dim| Refusal::SpaceDimUnavailable {
                ty: self.affine_type_name(kind, space),
                space: self.space_display_name(space),
                space_dim,
                at,
            })
    }

    pub(crate) fn affine_of_val(&self, ty: ValueType) -> Option<(parse::AffineKind, SpaceId)> {
        match ty {
            ValueType::Record(id) => self.tables.affine_of_record.get(&id).copied(),
            ValueType::Scalar(_) | ValueType::Enum(_) | ValueType::String => None,
        }
    }

    pub(crate) fn resolve_space(
        &self,
        module: Option<&(String, Position)>,
        name: &str,
        at: Position,
    ) -> Result<SpaceId, Refusal> {
        match module {
            None => {
                if let Some(&id) = self.spaces.get(name) {
                    Ok(id)
                } else if self.enums.contains_key(name)
                    || self.records.contains_key(name)
                    || self.generic_records.contains_key(name)
                    || self.funcs.contains_key(name)
                    || self.generic_funcs.contains_key(name)
                    || self.lookup_var_ty(name).is_some()
                    || self.arrays.contains_key(name)
                    || self.modules.contains_key(name)
                {
                    Err(Refusal::NotASpace {
                        name: name.to_owned(),
                        at,
                    })
                } else {
                    Err(Refusal::UnknownSpace {
                        name: name.to_owned(),
                        at,
                    })
                }
            }
            Some((mod_name, mod_at)) => {
                let exports = self.lookup_module(mod_name, *mod_at)?;
                exports.check_access(name, at)?;
                if let Some(&id) = exports.spaces.get(name) {
                    Ok(id)
                } else if exports.enums.contains_key(name)
                    || exports.records.contains_key(name)
                    || exports.generic_records.contains_key(name)
                    || exports.funcs.contains_key(name)
                    || exports.generic_funcs.contains_key(name)
                    || exports.vars.contains_key(name)
                    || exports.arrays.contains_key(name)
                {
                    Err(Refusal::NotASpace {
                        name: format!("{mod_name}.{name}"),
                        at,
                    })
                } else {
                    Err(exports.unknown_member(name, at))
                }
            }
        }
    }

    pub(crate) fn record_display_name(&self, id: RecordId) -> String {
        if let Some(&(kind, space)) = self.tables.affine_of_record.get(&id) {
            return self.affine_type_name(kind, space);
        }
        if let Some((gen_id, sids)) = self.tables.generic_origin_of_record.get(&id) {
            let base = &self.tables.generic_records.get(*gen_id).ast.name;
            let args: Vec<String> = sids
                .iter()
                .map(|&sid| self.space_display_name(sid))
                .collect();
            let qual = format!("{base}<{}>", args.join(", "));
            return match self.tables.record_modules.get(id).as_deref() {
                Some(m) if self.current_module != Some(m) => format!("{m}.{qual}"),
                _ => qual,
            };
        }
        let name = &self.tables.record_defs.get(id).name;
        match self.tables.record_modules.get(id).as_deref() {
            Some(m) if self.current_module != Some(m) => format!("{m}.{name}"),
            _ => name.clone(),
        }
    }

    pub(crate) fn type_name(&self, ty: ValueType) -> String {
        match ty {
            ValueType::Scalar(s) => s.as_str().to_owned(),
            ValueType::Enum(id) => self.enum_display_name(id),
            ValueType::Record(id) => self.record_display_name(id),
            ValueType::String => "string".to_owned(),
        }
    }

    pub(crate) fn resolve_type(&mut self, ty: &parse::TypeName) -> Result<ValueType, Refusal> {
        match ty {
            parse::TypeName::Scalar(s) => Ok(ValueType::Scalar(*s)),
            parse::TypeName::String => Ok(ValueType::String),
            parse::TypeName::Named {
                module: None,
                name,
                space_args,
                at,
            } => {
                if let Some(&gen_id) = self.generic_records.get(name) {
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
                    let caller_mod = self.current_module;
                    let rid =
                        instantiate_generic_record(self.tables, gen_id, &sids, caller_mod, *at)?;
                    return Ok(ValueType::Record(rid));
                }
                if let Some(&id) = self.enums.get(name) {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: name.clone(),
                            at: *at,
                        });
                    }
                    Ok(ValueType::Enum(id))
                } else if let Some(&id) = self.records.get(name) {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: name.clone(),
                            at: *at,
                        });
                    }
                    Ok(ValueType::Record(id))
                } else if let Some(&sid) = self.spaces.get(name) {
                    let hint = self.tables.space_records.get(sid).type_hint(name);
                    Err(Refusal::SpaceAsType {
                        name: name.clone(),
                        hint,
                        at: *at,
                    })
                } else {
                    Err(Refusal::UnknownType {
                        name: name.clone(),
                        at: *at,
                    })
                }
            }
            parse::TypeName::Named {
                module: Some((mod_name, mod_at)),
                name,
                space_args,
                at,
            } => {
                let exports = self.lookup_module(mod_name, *mod_at)?;
                exports.check_access(name, *at)?;
                if let Some(&gen_id) = exports.generic_records.get(name) {
                    let expected = self.tables.generic_records.get(gen_id).ast.space_params.len();
                    if space_args.len() != expected {
                        return Err(Refusal::WrongSpaceArgCount {
                            name: format!("{mod_name}.{name}"),
                            expected,
                            found: space_args.len(),
                            at: *at,
                        });
                    }
                    let sids = resolve_space_args(space_args, self)?;
                    let caller_mod = self.current_module;
                    let rid =
                        instantiate_generic_record(self.tables, gen_id, &sids, caller_mod, *at)?;
                    return Ok(ValueType::Record(rid));
                }
                if let Some(&id) = exports.enums.get(name) {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: format!("{mod_name}.{name}"),
                            at: *at,
                        });
                    }
                    Ok(ValueType::Enum(id))
                } else if let Some(&id) = exports.records.get(name) {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: format!("{mod_name}.{name}"),
                            at: *at,
                        });
                    }
                    Ok(ValueType::Record(id))
                } else if let Some(&sid) = exports.spaces.get(name) {
                    let full = format!("{mod_name}.{name}");
                    let hint = self.tables.space_records.get(sid).type_hint(&full);
                    Err(Refusal::SpaceAsType {
                        name: full,
                        hint,
                        at: *at,
                    })
                } else if exports.funcs.contains_key(name)
                    || exports.generic_funcs.contains_key(name)
                    || exports.vars.contains_key(name)
                    || exports.arrays.contains_key(name)
                {
                    Err(Refusal::UnknownType {
                        name: format!("{mod_name}.{name}"),
                        at: *at,
                    })
                } else {
                    Err(exports.unknown_member(name, *at))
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

    pub(crate) fn lookup_variant(
        &self,
        enum_id: EnumId,
        variant: &str,
        at: Position,
    ) -> Result<u8, Refusal> {
        let def = self.tables.enum_defs.get(enum_id);
        let pos = def
            .variants
            .iter()
            .position(|v| v.name == variant)
            .ok_or_else(|| Refusal::UnknownVariant {
                enum_name: def.name.clone(),
                variant: variant.to_owned(),
                at,
            })?;
        Ok(u8::try_from(pos).expect("variant count <= 256"))
    }

    pub(crate) fn lookup_field(
        &self,
        record_id: RecordId,
        field: &str,
        at: Position,
    ) -> Result<(usize, ValueType), Refusal> {
        let def = self.tables.record_defs.get(record_id);
        def.fields
            .iter()
            .enumerate()
            .find(|(_, f)| f.name == field)
            .map(|(i, f)| (i, f.ty))
            .ok_or_else(|| Refusal::UnknownField {
                record_name: self.record_display_name(record_id),
                field: field.to_owned(),
                at,
            })
    }
}

pub(crate) fn f64_op_of(op: BinOp, at: Position) -> Result<F64Op, Refusal> {
    match op {
        BinOp::Add => Ok(F64Op::Add),
        BinOp::Sub => Ok(F64Op::Sub),
        BinOp::Mul => Ok(F64Op::Mul),
        BinOp::Div => Ok(F64Op::Div),
        BinOp::Rem => Err(Refusal::F64Remainder { at }),
    }
}

pub(crate) fn expr_pos(expr: &parse::Expr) -> Position {
    match expr {
        parse::Expr::Integer(_, at)
        | parse::Expr::F64(_, at)
        | parse::Expr::String(_, at)
        | parse::Expr::Negate(_, at)
        | parse::Expr::Name(_, at)
        | parse::Expr::Binary { at, .. }
        | parse::Expr::Compare { at, .. }
        | parse::Expr::Not(_, at)
        | parse::Expr::And { at, .. }
        | parse::Expr::Or { at, .. }
        | parse::Expr::Ternary { at, .. }
        | parse::Expr::Call { name_at: at, .. }
        | parse::Expr::Index { at, .. }
        | parse::Expr::Field { at, .. }
        | parse::Expr::VariantCall { enum_at: at, .. }
        | parse::Expr::RecordLit { at, .. }
        | parse::Expr::MethodCall { at, .. }
        | parse::Expr::AffineLit { at, .. }
        | parse::Expr::Match { at, .. } => *at,
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum ExprBuiltin {
    Sqrt,
    ToF64,
    RoundToI64,
    TruncateToI64,
    RoundToU8,
    Widen(IntegerType),
    ToString,
    Dot,
    Cross,
}

impl ExprBuiltin {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "sqrt" => Some(ExprBuiltin::Sqrt),
            "to_f64" => Some(ExprBuiltin::ToF64),
            "round_to_i64" => Some(ExprBuiltin::RoundToI64),
            "truncate_to_i64" => Some(ExprBuiltin::TruncateToI64),
            "round_to_u8" => Some(ExprBuiltin::RoundToU8),
            "to_u32" => Some(ExprBuiltin::Widen(IntegerType::U32)),
            "to_u64" => Some(ExprBuiltin::Widen(IntegerType::U64)),
            "to_i32" => Some(ExprBuiltin::Widen(IntegerType::I32)),
            "to_i64" => Some(ExprBuiltin::Widen(IntegerType::I64)),
            "to_string" => Some(ExprBuiltin::ToString),
            "dot" => Some(ExprBuiltin::Dot),
            "cross" => Some(ExprBuiltin::Cross),
            _ => None,
        }
    }

    pub(crate) fn fixed_ret_ty(self) -> Option<ValueType> {
        match self {
            ExprBuiltin::Sqrt | ExprBuiltin::ToF64 | ExprBuiltin::Dot => {
                Some(ValueType::Scalar(ScalarType::F64))
            }
            ExprBuiltin::RoundToI64 | ExprBuiltin::TruncateToI64 => {
                Some(ValueType::Scalar(ScalarType::Int(IntegerType::I64)))
            }
            ExprBuiltin::RoundToU8 => Some(ValueType::Scalar(ScalarType::Int(IntegerType::U8))),
            ExprBuiltin::Widen(to) => Some(ValueType::Scalar(ScalarType::Int(to))),
            ExprBuiltin::ToString => Some(ValueType::String),
            ExprBuiltin::Cross => None,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum StmtBuiltin {
    Line,
    Background,
    Stroke,
    Fill,
    Circle,
    Polygon,
    Frame,
    WriteBin(kava_vocab::BinWriteKind),
    WriteFlush,
    Fail,
}

impl StmtBuiltin {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "line" => Some(StmtBuiltin::Line),
            "background" => Some(StmtBuiltin::Background),
            "stroke" => Some(StmtBuiltin::Stroke),
            "fill" => Some(StmtBuiltin::Fill),
            "circle" => Some(StmtBuiltin::Circle),
            "polygon" => Some(StmtBuiltin::Polygon),
            "show_frame" => Some(StmtBuiltin::Frame),
            "write_u8" => Some(StmtBuiltin::WriteBin(kava_vocab::BinWriteKind::U8)),
            "write_u32" => Some(StmtBuiltin::WriteBin(kava_vocab::BinWriteKind::U32)),
            "write_f32" => Some(StmtBuiltin::WriteBin(kava_vocab::BinWriteKind::F32)),
            "write_flush" => Some(StmtBuiltin::WriteFlush),
            "fail" => Some(StmtBuiltin::Fail),
            _ => None,
        }
    }
}

pub(crate) fn is_print_builtin(name: &str) -> bool {
    matches!(name, "print" | "print_line")
}

pub(crate) fn is_reserved_name(name: &str) -> bool {
    ExprBuiltin::from_name(name).is_some()
        || StmtBuiltin::from_name(name).is_some()
        || is_print_builtin(name)
        || crate::library::is_public_name(name)
}

pub(crate) fn ensure_fresh_name(
    name: &str,
    at: Position,
    env: &ExprEnv<'_>,
    allow_lib_public: bool,
) -> Result<(), Refusal> {
    if env.lookup_var_ty(name).is_some()
        || env.arrays.contains_key(name)
        || env.funcs.contains_key(name)
        || env.generic_funcs.contains_key(name)
        || env.enums.contains_key(name)
        || env.records.contains_key(name)
        || env.generic_records.contains_key(name)
        || env.spaces.contains_key(name)
        || env.modules.contains_key(name)
        || (!allow_lib_public && is_reserved_name(name))
    {
        return Err(Refusal::DuplicateName {
            name: name.to_owned(),
            at,
        });
    }
    Ok(())
}

pub(crate) fn can_widen(from: IntegerType, to: IntegerType) -> bool {
    from.can_widen_to(to)
}
