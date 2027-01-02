use std::rc::Rc;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, F64Op, IntegerType, ScalarType};

use crate::check::SharedTables;
use crate::ir::{ArrayRef, EnumId, FuncId, RecordId, SpaceId, ValueType, Var};
use crate::refusal::{ReadonlyOrigin, Refusal};
use crate::scope::{resolve_binding, LocalScope, ModuleExports, ResolvedBinding, UnitScope};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Mutability {
    Const,
    Let,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum ParamType {
    Scalar(ValueType),
    Array { elem_ty: ValueType, readonly: bool },
}

#[derive(Clone)]
pub(crate) struct FuncSig {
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
    pub(crate) readonly: Option<ReadonlyOrigin>,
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
    pub(crate) unit: &'a UnitScope,
    pub(crate) locals: &'a LocalScope,
    pub(crate) allow_global_let: bool,
    pub(crate) next_match_bind: usize,
    pub(crate) tables: &'a mut SharedTables,
}

impl<'a> ExprEnv<'a> {
    pub(crate) fn new(
        unit: &'a UnitScope,
        locals: &'a LocalScope,
        allow_global_let: bool,
        tables: &'a mut SharedTables,
    ) -> Self {
        Self {
            unit,
            locals,
            allow_global_let,
            next_match_bind: 0,
            tables,
        }
    }

    pub(crate) fn with_locals<'b>(
        &'b mut self,
        locals: &'b LocalScope,
        next_match_bind: usize,
    ) -> ExprEnv<'b> {
        ExprEnv {
            unit: self.unit,
            locals,
            allow_global_let: self.allow_global_let,
            next_match_bind,
            tables: self.tables,
        }
    }

    pub(crate) fn current_module(&self) -> Option<&str> {
        self.unit.current_module()
    }

    pub(crate) fn allow_lib_public(&self) -> bool {
        self.unit.allow_lib_public
    }

    pub(crate) fn resolve(&self, name: &str) -> Option<ResolvedBinding> {
        resolve_binding(self.unit, self.locals, self.allow_global_let, name)
    }

    pub(crate) fn lookup_var_ty(&self, name: &str) -> Option<ValueType> {
        match self.resolve(name) {
            Some(ResolvedBinding::Var(info)) => Some(info.ty),
            Some(ResolvedBinding::MatchBind { ty, .. }) => Some(ty),
            Some(
                ResolvedBinding::Func(_)
                | ResolvedBinding::GenericFunc(_)
                | ResolvedBinding::Enum(_)
                | ResolvedBinding::Record(_)
                | ResolvedBinding::GenericRecord(_)
                | ResolvedBinding::Space(_)
                | ResolvedBinding::Array(_)
                | ResolvedBinding::Module(_),
            )
            | None => None,
        }
    }

    pub(crate) fn module_exports(&self, name: &str) -> Option<Rc<ModuleExports>> {
        match self.resolve(name) {
            Some(ResolvedBinding::Module(id)) => Some(Rc::clone(self.tables.modules.get(id))),
            Some(
                ResolvedBinding::Func(_)
                | ResolvedBinding::GenericFunc(_)
                | ResolvedBinding::Enum(_)
                | ResolvedBinding::Record(_)
                | ResolvedBinding::GenericRecord(_)
                | ResolvedBinding::Space(_)
                | ResolvedBinding::Var(_)
                | ResolvedBinding::MatchBind { .. }
                | ResolvedBinding::Array(_),
            )
            | None => None,
        }
    }

    pub(crate) fn lookup_module(
        &self,
        name: &str,
        at: Position,
    ) -> Result<Rc<ModuleExports>, Refusal> {
        self.module_exports(name)
            .ok_or_else(|| Refusal::UnknownModule {
                name: name.to_owned(),
                at,
            })
    }

    pub(crate) fn func_sig(&self, id: FuncId) -> &FuncSig {
        self.tables.func_sigs.get(id)
    }

    pub(crate) fn ensure_fresh(&self, name: &str, at: Position) -> Result<(), Refusal> {
        if self.resolve(name).is_some() || (!self.allow_lib_public() && is_reserved_name(name)) {
            return Err(Refusal::DuplicateName {
                name: name.to_owned(),
                at,
            });
        }
        Ok(())
    }

    pub(crate) fn enum_display_name(&self, id: EnumId) -> String {
        let name = &self.tables.enum_defs.get(id).name;
        match self.tables.enum_modules.get(id).as_deref() {
            Some(m) if self.current_module() != Some(m) => format!("{m}.{name}"),
            _ => name.clone(),
        }
    }

    pub(crate) fn space_display_name(&self, id: SpaceId) -> String {
        let name = self.tables.space_names.get(id);
        match self.tables.space_modules.get(id).as_deref() {
            Some(m) if self.current_module() != Some(m) => format!("{m}.{name}"),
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
            ValueType::Scalar(_) | ValueType::Bool | ValueType::Enum(_) | ValueType::String => None,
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
                Some(m) if self.current_module() != Some(m) => format!("{m}.{qual}"),
                _ => qual,
            };
        }
        let name = &self.tables.record_defs.get(id).name;
        match self.tables.record_modules.get(id).as_deref() {
            Some(m) if self.current_module() != Some(m) => format!("{m}.{name}"),
            _ => name.clone(),
        }
    }

    pub(crate) fn type_name(&self, ty: ValueType) -> String {
        match ty {
            ValueType::Scalar(s) => s.as_str().to_owned(),
            ValueType::Bool => "bool".to_owned(),
            ValueType::Enum(id) => self.enum_display_name(id),
            ValueType::Record(id) => self.record_display_name(id),
            ValueType::String => "string".to_owned(),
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
        parse::Expr::Bool(_, at)
        | parse::Expr::Integer(_, at)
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
        | parse::Expr::If { at, .. }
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
    WriteBin(kava_vocab::BinWriteKind),
    WriteFlush,
    Fail,
}

impl StmtBuiltin {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "line" => Some(StmtBuiltin::Line),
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

pub(crate) fn can_widen(from: IntegerType, to: IntegerType) -> bool {
    from.can_widen_to(to)
}
