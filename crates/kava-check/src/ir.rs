use kava_vocab::{BinOp, F64Op, Id, IntegerType, Relation, Rounding, ScalarType};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct GlobalId(u32);

impl Id for GlobalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("global id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct FuncId(u32);

impl Id for FuncId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("func id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct LocalId(u32);

impl Id for LocalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("local id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct ArrayGlobalId(u32);

impl Id for ArrayGlobalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("array global id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct ArrayParamId(u32);

impl Id for ArrayParamId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("array param id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct EnumId(u32);

impl Id for EnumId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("enum id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct EnumVariant {
    pub name: String,
    pub fields: Vec<ValueType>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct EnumDef {
    pub name: String,
    pub variants: Vec<EnumVariant>,
}

impl EnumDef {
    pub fn has_payload(&self) -> bool {
        self.variants.iter().any(|v| !v.fields.is_empty())
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct SpaceId(u32);

impl Id for SpaceId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("space id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct RecordId(u32);

impl Id for RecordId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("record id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct RecordField {
    pub name: String,
    pub ty: ValueType,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct RecordDef {
    pub name: String,
    pub fields: Vec<RecordField>,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ValueType {
    Scalar(ScalarType),
    Bool,
    Enum(EnumId),
    Record(RecordId),
    String,
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum Var {
    Global(GlobalId),
    Local(LocalId),
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum ArrayRef {
    Global(ArrayGlobalId),
    Param(ArrayParamId),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum ArrayExpr {
    Ref(ArrayRef),
    If {
        cond: BoolExpr,
        then_arr: Box<ArrayExpr>,
        else_arr: Box<ArrayExpr>,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum ArgExpr {
    Scalar(ScalarExpr),
    Array(ArrayExpr),
}

/// Value type accepted by `print`, `print_line`, and `expect`: a scalar,
/// non-payload enum, or `string` (never a record).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum PrintableType {
    Scalar(ScalarType),
    Bool,
    Enum(EnumId),
    String,
}

/// Value type accepted by `to_string(...)`: a scalar, `bool`, or an enum (never `string` or record).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ToStringType {
    Scalar(ScalarType),
    Bool,
    Enum(EnumId),
}

impl ToStringType {
    pub fn as_value_type(self) -> ValueType {
        match self {
            ToStringType::Scalar(s) => ValueType::Scalar(s),
            ToStringType::Bool => ValueType::Bool,
            ToStringType::Enum(id) => ValueType::Enum(id),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct MatchBindId(u32);

impl Id for MatchBindId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("match bind id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct MatchExprArm {
    pub bindings: Vec<Option<MatchBindId>>,
    pub value: ScalarExpr,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum ScalarExpr {
    Literal { ty: ScalarType, bits: u64 },
    Bool(Box<BoolExpr>),
    EnumVariant {
        enum_id: EnumId,
        tag: u8,
        payload: Vec<ScalarExpr>,
    },
    StringLiteral(String),
    Var { var: Var, ty: ValueType },
    MatchBind { id: MatchBindId, ty: ValueType },
    Binary {
        op: BinOp,
        ty: IntegerType,
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
    },
    F64Binary {
        op: F64Op,
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
    },
    F64Negate(Box<ScalarExpr>),
    Sqrt(Box<ScalarExpr>),
    ToF64 {
        from: IntegerType,
        value: Box<ScalarExpr>,
    },
    RoundToI64 {
        rounding: Rounding,
        value: Box<ScalarExpr>,
    },
    RoundToU8 {
        value: Box<ScalarExpr>,
    },
    Widen {
        to: IntegerType,
        value: Box<ScalarExpr>,
    },
    If {
        ty: ValueType,
        cond: BoolExpr,
        then_expr: Box<ScalarExpr>,
        else_expr: Box<ScalarExpr>,
    },
    Block {
        binds: Vec<(MatchBindId, ValueType, ScalarExpr)>,
        tail: Box<ScalarExpr>,
    },
    Call {
        func: FuncId,
        ty: ValueType,
        args: Vec<ArgExpr>,
    },
    ArrayGet {
        array: ArrayRef,
        elem_ty: ValueType,
        index: Box<ScalarExpr>,
    },
    ArrayLen {
        array: ArrayRef,
    },
    StringConcat {
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
    },
    StringLen(Box<ScalarExpr>),
    ToString {
        ty: ToStringType,
        value: Box<ScalarExpr>,
    },
    RecordLit {
        record_id: RecordId,
        /// `(field_index, value)` in written source order.
        fields: Vec<(usize, ScalarExpr)>,
    },
    RecordUpdate {
        record_id: RecordId,
        base: Box<ScalarExpr>,
        /// `(field_index, value)` overrides in written source order.
        updates: Vec<(usize, ScalarExpr)>,
    },
    FieldGet {
        base: Box<ScalarExpr>,
        record_id: RecordId,
        field_index: usize,
        field_ty: ValueType,
    },
    Match {
        enum_id: EnumId,
        ty: ValueType,
        scrutinee: Box<ScalarExpr>,
        /// Exhaustive arms indexed by variant tag `0..enums[enum_id].variants.len()`.
        arms: Vec<MatchExprArm>,
    },
    AffineBinary {
        op: F64Op,
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
        result: RecordId,
    },
    AffineScale {
        op: F64Op,
        scalar_first: bool,
        vec: Box<ScalarExpr>,
        scalar: Box<ScalarExpr>,
        result: RecordId,
    },
    AffineNegate {
        inner: Box<ScalarExpr>,
        result: RecordId,
    },
    AffineDot {
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
    },
    AffineCross {
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
        result: RecordId,
    },
    AffineNorm {
        inner: Box<ScalarExpr>,
    },
}

impl ScalarExpr {
    pub fn ty(&self) -> ValueType {
        match self {
            ScalarExpr::Literal { ty, .. } => ValueType::Scalar(*ty),
            ScalarExpr::Bool(_) => ValueType::Bool,
            ScalarExpr::EnumVariant { enum_id, .. } => ValueType::Enum(*enum_id),
            ScalarExpr::StringLiteral(_)
            | ScalarExpr::StringConcat { .. }
            | ScalarExpr::ToString { .. } => ValueType::String,
            ScalarExpr::Var { ty, .. }
            | ScalarExpr::MatchBind { ty, .. }
            | ScalarExpr::If { ty, .. }
            | ScalarExpr::Call { ty, .. }
            | ScalarExpr::Match { ty, .. } => *ty,
            ScalarExpr::Block { tail, .. } => tail.ty(),
            ScalarExpr::Binary { ty, .. } | ScalarExpr::Widen { to: ty, .. } => {
                ValueType::Scalar(ScalarType::Int(*ty))
            }
            ScalarExpr::RoundToI64 { .. } => ValueType::Scalar(ScalarType::Int(IntegerType::I64)),
            ScalarExpr::RoundToU8 { .. } => ValueType::Scalar(ScalarType::Int(IntegerType::U8)),
            ScalarExpr::F64Binary { .. }
            | ScalarExpr::F64Negate(_)
            | ScalarExpr::Sqrt(_)
            | ScalarExpr::ToF64 { .. }
            | ScalarExpr::AffineDot { .. }
            | ScalarExpr::AffineNorm { .. } => ValueType::Scalar(ScalarType::F64),
            ScalarExpr::ArrayGet { elem_ty, .. } => *elem_ty,
            ScalarExpr::ArrayLen { .. } | ScalarExpr::StringLen(_) => {
                ValueType::Scalar(ScalarType::Int(IntegerType::I64))
            }
            ScalarExpr::RecordLit { record_id, .. }
            | ScalarExpr::RecordUpdate { record_id, .. }
            | ScalarExpr::AffineBinary { result: record_id, .. }
            | ScalarExpr::AffineScale { result: record_id, .. }
            | ScalarExpr::AffineNegate { result: record_id, .. }
            | ScalarExpr::AffineCross { result: record_id, .. } => ValueType::Record(*record_id),
            ScalarExpr::FieldGet { field_ty, .. } => *field_ty,
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum BoolExpr {
    Literal(bool),
    Value(Box<ScalarExpr>),
    Compare {
        rel: Relation,
        ty: ValueType,
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
    },
    Not(Box<BoolExpr>),
    And(Box<BoolExpr>, Box<BoolExpr>),
    Or(Box<BoolExpr>, Box<BoolExpr>),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ParamSlot {
    Scalar(LocalId),
    Array(ArrayParamId),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FuncDef {
    pub params: Vec<ParamSlot>,
    pub local_types: Vec<ValueType>,
    pub array_param_types: Vec<ValueType>,
    pub local_arrays: Vec<(ArrayGlobalId, ValueType)>,
    pub ret_ty: Option<ValueType>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct MatchArm {
    pub bindings: Vec<Option<Var>>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Bind(Var, ScalarExpr),
    Assign(Var, ScalarExpr),
    InitArray {
        id: ArrayGlobalId,
        elem_ty: ValueType,
        elements: Vec<ScalarExpr>,
    },
    ArraySet {
        array: ArrayRef,
        elem_ty: ValueType,
        index: ScalarExpr,
        value: ScalarExpr,
    },
    ArrayPush {
        array: ArrayRef,
        elem_ty: ValueType,
        value: ScalarExpr,
    },
    ArrayPop {
        array: ArrayRef,
        elem_ty: ValueType,
    },
    ArrayClear {
        array: ArrayRef,
        elem_ty: ValueType,
    },
    While {
        cond: BoolExpr,
        body: Vec<Stmt>,
    },
    ForRange {
        index: Var,
        ty: IntegerType,
        lo: ScalarExpr,
        hi: ScalarExpr,
        body: Vec<Stmt>,
    },
    If {
        cond: BoolExpr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Match {
        enum_id: EnumId,
        scrutinee: ScalarExpr,
        /// Exhaustive arms indexed by variant tag `0..enums[enum_id].variants.len()`.
        arms: Vec<MatchArm>,
    },
    Expect {
        rel: Relation,
        ty: PrintableType,
        left: ScalarExpr,
        right: ScalarExpr,
        line: usize,
        column: usize,
    },
    Ensure {
        cond: BoolExpr,
        msg: ScalarExpr,
        line: usize,
        column: usize,
    },
    Fail {
        msg: ScalarExpr,
        line: usize,
        column: usize,
    },
    Return(Option<ScalarExpr>),
    Break,
    Continue,
    CallVoid {
        func: FuncId,
        args: Vec<ArgExpr>,
    },
    Print {
        ty: PrintableType,
        value: ScalarExpr,
        newline: bool,
    },
    Line {
        x1: ScalarExpr,
        y1: ScalarExpr,
        x2: ScalarExpr,
        y2: ScalarExpr,
    },
    WriteBin {
        kind: kava_vocab::BinWriteKind,
        value: ScalarExpr,
    },
    WriteFlush,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct ModuleConstOrigin {
    pub module: Option<String>,
    pub name: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct CheckedProgram {
    pub enums: Vec<EnumDef>,
    pub records: Vec<RecordDef>,
    pub global_types: Vec<ValueType>,
    pub array_elem_types: Vec<ValueType>,
    pub funcs: Vec<FuncDef>,
    pub func_names: Vec<String>,
    pub exports: Vec<(String, FuncId)>,
    pub stmts: Vec<Stmt>,
    pub module_consts: Vec<ModuleConstOrigin>,
}
