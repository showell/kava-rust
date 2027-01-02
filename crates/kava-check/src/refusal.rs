use kava_lex::Position;
use kava_vocab::IntegerType;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ExitKind {
    Return,
    Fail,
    Break,
    Continue,
    Branch,
}

impl ExitKind {
    fn phrase(self) -> &'static str {
        match self {
            ExitKind::Return => "after return",
            ExitKind::Fail => "after fail",
            ExitKind::Break => "after break",
            ExitKind::Continue => "after continue",
            ExitKind::Branch => "after terminating branch",
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ReadonlyOrigin {
    Module,
    Param,
    LocalConst,
}

impl ReadonlyOrigin {
    fn subject(self, name: &str) -> String {
        match self {
            ReadonlyOrigin::Module => format!("module array `{name}` is read-only and"),
            ReadonlyOrigin::Param => format!("read-only array parameter `{name}`"),
            ReadonlyOrigin::LocalConst => format!("read-only array `{name}`"),
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    EmptyProgram,
    NothingRuns,
    DuplicateName { name: String, at: Position },
    DuplicateFunction { name: String, at: Position },
    DuplicateEnum { name: String, at: Position },
    DuplicateRecord { name: String, at: Position },
    DuplicateSpace { name: String, at: Position },
    DuplicateAxis { space: String, axis: String, at: Position },
    ReservedAxisName { space: String, axis: String, at: Position },
    SpaceDimUnavailable { ty: String, space: String, space_dim: usize, at: Position },
    UnknownSpace { name: String, at: Position },
    NotASpace { name: String, at: Position },
    SpaceAsType { name: String, hint: String, at: Position },
    SpaceAsValue { name: String, at: Position },
    SpaceMismatch { left: String, right: String, at: Position },
    NotGeneric { name: String, at: Position },
    WrongSpaceArgCount { name: String, expected: usize, found: usize, at: Position },
    CannotInferSpace { name: String, space_param: String, at: Position },
    GenericInstantiationLimit { name: String, limit: usize, at: Position },
    ExportInModule { at: Position },
    ExportGenericFunc { name: String, at: Position },
    ExportReservedName { name: String, at: Position },
    ExportUnsupportedParam { name: String, found: String, at: Position },
    ExportUnsupportedReturn { name: String, found: String, at: Position },
    ForeignMethods { record_name: String, at: Position },
    DuplicateMethod { record_name: String, method: String, at: Position },
    MethodCollidesWithField { record_name: String, name: String, at: Position },
    UnknownMethod { record_name: String, method: String, at: Position },
    PrivateMethod { record_name: String, method: String, module: String, at: Position },
    MethodOnNonRecord { ty: String, method: String, at: Position },
    AffineDimMismatch { left: String, right: String, at: Position },
    PointNegation { ty: String, at: Position },
    AffineInvalidOp { msg: String, at: Position },
    DuplicateVariant { enum_name: String, variant: String, at: Position },
    DuplicateField { record_name: String, field: String, at: Position },
    CyclicRecord { name: String, at: Position },
    RecordTooLarge { name: String, leaves: usize, limit: usize, at: Position },
    CyclicEnum { name: String, at: Position },
    EnumTooLarge { name: String, leaves: usize, limit: usize, at: Position },
    TooManyVariants { enum_name: String, at: Position },
    UnknownType { name: String, at: Position },
    NotARecord { name: String, at: Position },
    NotAnEnum { name: String, at: Position },
    UnknownVariant { enum_name: String, variant: String, at: Position },
    VariantNeedsPayload { enum_name: String, variant: String, expected: usize, at: Position },
    VariantHasNoPayload { enum_name: String, variant: String, at: Position },
    WrongVariantPayloadCount { enum_name: String, variant: String, expected: usize, found: usize, at: Position },
    WrongBindingCount { enum_name: String, variant: String, expected: usize, found: usize, at: Position },
    DuplicateBinding { name: String, at: Position },
    UnknownField { record_name: String, field: String, at: Position },
    MissingField { record_name: String, field: String, at: Position },
    UnknownMember { base: String, member: String, at: Position },
    FieldOnNonRecord { ty: String, member: String, at: Position },
    AssignToConst { name: String, at: Position },
    UnusedLet { name: String, at: Position },
    UnreachableCode { after: ExitKind, at: Position },
    UnknownName { name: String, at: Position },
    UnknownFunction { name: String, at: Position },
    WrongArgumentCount { name: String, expected: usize, found: usize, at: Position },
    LiteralOutOfRange { ty: IntegerType, at: Position },
    TypeMismatch { expected: String, found: String, at: Position },
    ExpectedArray { name: String, at: Position },
    ExpectedBool { at: Position },
    ArrayElemMismatch { expected: String, found: String, at: Position },
    F64Remainder { at: Position },
    F64WhereInteger { at: Position },
    IntegerLiteralWhereF64 { at: Position },
    UntypedLiteral { at: Position },
    BareLiteralInOp { at: Position },
    ZeroDivisor { at: Position },
    ToF64OfF64 { at: Position },
    NoConversion { from: String, to: String, at: Position },
    UnsignedNegation { ty: IntegerType, at: Position },
    RangeF64Bounds { at: Position },
    RangeBoolBounds { at: Position },
    RangeEnumBounds { at: Position },
    RangeStringBounds { at: Position },
    RangeRecordBounds { at: Position },
    BoolOrderedCompare { at: Position },
    BoolArithmetic { at: Position },
    EnumOrderedCompare { enum_name: String, at: Position },
    EnumArithmetic { enum_name: String, at: Position },
    StringOrderedCompare { at: Position },
    StringArithmetic { at: Position },
    RecordOrderedCompare { record_name: String, at: Position },
    RecordArithmetic { record_name: String, at: Position },
    PrintRecord { record_name: String, at: Position },
    ToStringRecord { record_name: String, at: Position },
    ExpectOnRecord { record_name: String, at: Position },
    PrintPayloadEnum { enum_name: String, at: Position },
    ToStringPayloadEnum { enum_name: String, at: Position },
    ExpectOnPayloadEnum { enum_name: String, at: Position },
    MatchNonEnum { at: Position },
    MatchWrongEnum { expected: String, found: String, at: Position },
    MatchDuplicateArm { enum_name: String, variant: String, at: Position },
    MatchMissingVariant { enum_name: String, variant: String, at: Position },
    MatchWildcardNotLast { at: Position },
    MatchRedundantWildcard { enum_name: String, at: Position },
    OrPatternBinding { name: String, at: Position },
    ArrayWhereScalar { name: String, at: Position },
    EnumAsValue { name: String, at: Position },
    RecordAsValue { name: String, at: Position },
    VoidAsValue { name: String, at: Position },
    ArrayMethodAsValue { method: String, at: Position },
    NonVoidAsStatement { name: String, at: Position },
    ReturnValueInVoid { at: Position },
    MissingReturnValue { at: Position },
    MissingReturn { name: String, at: Position },
    ReturnAtTopLevel { at: Position },
    BreakOutsideLoop { at: Position },
    ContinueOutsideLoop { at: Position },
    ArrayOutsideTopLevel { at: Position },
    LocalArrayInRecursiveFunc { name: String, at: Position },
    DuplicateImport { module: String, at: Position },
    RedundantImportAlias { name: String, at: Position },
    ModuleNotFound { module: String, at: Position },
    AmbiguousModule { module: String, direct: String, modules_dir: String, at: Position },
    ImportCycle { chain: String, at: Position },
    ImportDepthExceeded { module: String, limit: usize, at: Position },
    DisallowedInModule { at: Position },
    MutateReadonlyArray { origin: ReadonlyOrigin, name: String, at: Position },
    PassReadonlyArray { origin: ReadonlyOrigin, name: String, at: Position },
    UnknownModule { name: String, at: Position },
    UnknownModuleMember { module: String, member: String, at: Position },
    NotAFunction { name: String, at: Position },
    PrivateSymbol { module: String, member: String, at: Position },
    ModuleAsValue { name: String, at: Position },
    FunctionAsValue { name: String, at: Position },
    InModule { module: String, message: String },
}

impl Refusal {
    pub(crate) fn in_module(module: &str, text: String) -> Self {
        let stripped = text.strip_prefix("kava: refused: ").unwrap_or(&text);
        Refusal::InModule {
            module: module.to_owned(),
            message: stripped.to_owned(),
        }
    }

    pub fn text(&self) -> String {
        match self {
            Refusal::EmptyProgram => "kava: refused: the program is empty\n".to_owned(),
            Refusal::NothingRuns => {
                "kava: refused: nothing runs; the program only defines functions\n".to_owned()
            }
            Refusal::DuplicateName { name, at } => format!(
                "kava: refused: `{name}` is already defined (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateFunction { name, at } => format!(
                "kava: refused: function `{name}` is already defined (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateEnum { name, at } => format!(
                "kava: refused: enum `{name}` is already defined (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateRecord { name, at } => format!(
                "kava: refused: record `{name}` is already defined (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateSpace { name, at } => format!(
                "kava: refused: space `{name}` is already defined (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateAxis { space, axis, at } => format!(
                "kava: refused: duplicate axis `{axis}` in space `{space}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ReservedAxisName { space, axis, at } => format!(
                "kava: refused: axis `{axis}` in space `{space}` is reserved for vector `.length` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::SpaceDimUnavailable {
                ty,
                space,
                space_dim,
                at,
            } => format!(
                "kava: refused: `{ty}` is not allowed; space `{space}` is {space_dim}D (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownSpace { name, at } => format!(
                "kava: refused: unknown space `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::NotASpace { name, at } => format!(
                "kava: refused: `{name}` is not a space (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::SpaceAsType { name, hint, at } => format!(
                "kava: refused: space `{name}` is not a type; write {hint} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::SpaceAsValue { name, at } => format!(
                "kava: refused: space `{name}` cannot be used as a value (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::SpaceMismatch { left, right, at } => format!(
                "kava: refused: cannot combine `{left}` and `{right}` from different spaces (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::NotGeneric { name, at } => format!(
                "kava: refused: `{name}` does not take space parameters (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::WrongSpaceArgCount {
                name,
                expected,
                found,
                at,
            } => format!(
                "kava: refused: `{name}` expects {expected} space argument{}, got {found} (line {}, column {})\n",
                if *expected == 1 { "" } else { "s" },
                at.line,
                at.column
            ),
            Refusal::CannotInferSpace {
                name,
                space_param,
                at,
            } => format!(
                "kava: refused: cannot infer space parameter `{space_param}` for `{name}`; specify it explicitly as `{name}<Space>(...)` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::GenericInstantiationLimit { name, limit, at } => format!(
                "kava: refused: space-polymorphic instantiation depth/count for `{name}` exceeds limit of {limit} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ForeignMethods { record_name, at } => format!(
                "kava: refused: cannot define `methods` for `{record_name}` outside its defining module (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExportInModule { at } => format!(
                "kava: refused: `export function` is only allowed in the main file (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExportGenericFunc { name, at } => format!(
                "kava: refused: exported function `{name}` cannot declare space parameters (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExportReservedName { name, at } => format!(
                "kava: refused: exported function name `{name}` is reserved (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExportUnsupportedParam { name, found, at } => format!(
                "kava: refused: exported function `{name}` parameters must have type `f64` or `i64`, got `{found}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExportUnsupportedReturn { name, found, at } => format!(
                "kava: refused: exported function `{name}` return type must be `void`, `f64`, or `i64`, got `{found}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateMethod {
                record_name,
                method,
                at,
            } => format!(
                "kava: refused: method `{method}` is already defined on `{record_name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MethodCollidesWithField {
                record_name,
                name,
                at,
            } => format!(
                "kava: refused: method `{name}` collides with field `{name}` on `{record_name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownMethod {
                record_name,
                method,
                at,
            } => format!(
                "kava: refused: record `{record_name}` has no method `{method}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::PrivateMethod {
                record_name,
                method,
                module,
                at,
            } => format!(
                "kava: refused: method `{record_name}.{method}` is private to module `{module}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MethodOnNonRecord { ty, method, at } => format!(
                "kava: refused: cannot call method `.{method}(...)` on non-record type `{ty}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::AffineDimMismatch { left, right, at } => format!(
                "kava: refused: cannot combine 2D and 3D affine values `{left}` and `{right}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::PointNegation { ty, at } => format!(
                "kava: refused: cannot negate point `{ty}`; negate a vector instead (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::AffineInvalidOp { msg, at } => format!(
                "kava: refused: {msg} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateVariant { enum_name, variant, at } => format!(
                "kava: refused: duplicate variant `{variant}` in enum `{enum_name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateField { record_name, field, at } => format!(
                "kava: refused: duplicate field `{field}` in record `{record_name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::CyclicRecord { name, at } => format!(
                "kava: refused: record `{name}` cannot contain itself (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RecordTooLarge { name, leaves, limit, at } => format!(
                "kava: refused: record `{name}` has {leaves} scalar fields, exceeding the limit of {limit} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::CyclicEnum { name, at } => format!(
                "kava: refused: enum `{name}` cannot contain itself (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EnumTooLarge { name, leaves, limit, at } => format!(
                "kava: refused: enum `{name}` has {leaves} scalar slots, exceeding the limit of {limit} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::TooManyVariants { enum_name, at } => format!(
                "kava: refused: enum `{enum_name}` has more than 256 variants (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownType { name, at } => format!(
                "kava: refused: unknown type `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::NotARecord { name, at } => format!(
                "kava: refused: `{name}` is not a record type (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::NotAnEnum { name, at } => format!(
                "kava: refused: `{name}` is not an enum type (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownVariant { enum_name, variant, at } => format!(
                "kava: refused: enum `{enum_name}` has no variant `{variant}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::VariantNeedsPayload { enum_name, variant, expected, at } => format!(
                "kava: refused: variant `{enum_name}.{variant}` expects {expected} payload arguments (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::VariantHasNoPayload { enum_name, variant, at } => format!(
                "kava: refused: variant `{enum_name}.{variant}` takes no payload arguments (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::WrongVariantPayloadCount { enum_name, variant, expected, found, at } => format!(
                "kava: refused: variant `{enum_name}.{variant}` expects {expected} payload arguments, got {found} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::WrongBindingCount { enum_name, variant, expected, found, at } => format!(
                "kava: refused: match arm `{enum_name}.{variant}` expects {expected} bindings, got {found} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateBinding { name, at } => format!(
                "kava: refused: duplicate binding `{name}` in match arm (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownField { record_name, field, at } => format!(
                "kava: refused: record `{record_name}` has no field `{field}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MissingField { record_name, field, at } => format!(
                "kava: refused: missing field `{field}` in `{record_name}` literal (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownMember { base, member, at } => format!(
                "kava: refused: `{base}` has no member `{member}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::FieldOnNonRecord { ty, member, at } => format!(
                "kava: refused: `{ty}` has no field `{member}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::AssignToConst { name, at } => format!(
                "kava: refused: cannot assign to const `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnusedLet { name, at } => format!(
                "kava: refused: `let {name}` is never reassigned; declare it `const` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnreachableCode { after, at } => format!(
                "kava: refused: unreachable code {} (line {}, column {})\n",
                after.phrase(),
                at.line,
                at.column
            ),
            Refusal::UnknownName { name, at } => format!(
                "kava: refused: unknown name `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownFunction { name, at } => format!(
                "kava: refused: unknown function `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::WrongArgumentCount { name, expected, found, at } => format!(
                "kava: refused: `{name}` expects {expected} arguments, got {found} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::LiteralOutOfRange { ty, at } => format!(
                "kava: refused: integer literal does not fit in {} (line {}, column {})\n",
                ty.as_str(),
                at.line,
                at.column
            ),
            Refusal::TypeMismatch { expected, found, at } => format!(
                "kava: refused: expected {expected}, got {found} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectedArray { name, at } => format!(
                "kava: refused: `{name}` is not an array (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectedBool { at } => format!(
                "kava: refused: expected a boolean condition (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ArrayElemMismatch { expected, found, at } => format!(
                "kava: refused: expected {expected}[], got {found}[] (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::F64Remainder { at } => format!(
                "kava: refused: `%` is not defined for f64 (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::F64WhereInteger { at } => format!(
                "kava: refused: f64 where an integer is expected (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::IntegerLiteralWhereF64 { at } => format!(
                "kava: refused: integer literal where f64 is expected (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UntypedLiteral { at } => format!(
                "kava: refused: literal has no declared type; give it one with a typed const or let (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::BareLiteralInOp { at } => format!(
                "kava: refused: inside an integer operation only 0, 1, 2 may stand bare; name this number with a const (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ZeroDivisor { at } => format!(
                "kava: refused: division or remainder by literal 0 always traps (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ToF64OfF64 { at } => format!(
                "kava: refused: to_f64 expects an integer, not f64 (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::NoConversion { from, to, at } => format!(
                "kava: refused: no conversion from {from} to {to} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnsignedNegation { ty, at } => format!(
                "kava: refused: cannot negate unsigned {} (line {}, column {})\n",
                ty.as_str(),
                at.line,
                at.column
            ),
            Refusal::RangeF64Bounds { at } => format!(
                "kava: refused: range bounds must be integers, not f64 (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RangeBoolBounds { at } => format!(
                "kava: refused: range bounds must be integers, not bool (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RangeEnumBounds { at } => format!(
                "kava: refused: range bounds must be integers, not an enum (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RangeStringBounds { at } => format!(
                "kava: refused: range bounds must be integers, not string (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RangeRecordBounds { at } => format!(
                "kava: refused: range bounds must be integers, not a record (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::BoolOrderedCompare { at } => format!(
                "kava: refused: bool only supports `==` and `!=` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::BoolArithmetic { at } => format!(
                "kava: refused: arithmetic is not defined for bool (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EnumOrderedCompare { enum_name, at } => format!(
                "kava: refused: enum `{enum_name}` only supports `==` and `!=` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EnumArithmetic { enum_name, at } => format!(
                "kava: refused: arithmetic is not defined for enum `{enum_name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::StringOrderedCompare { at } => format!(
                "kava: refused: string only supports `==` and `!=` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::StringArithmetic { at } => format!(
                "kava: refused: arithmetic is not defined for string (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RecordOrderedCompare { record_name, at } => format!(
                "kava: refused: record `{record_name}` only supports `==` and `!=` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RecordArithmetic { record_name, at } => format!(
                "kava: refused: arithmetic is not defined for record `{record_name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::PrintRecord { record_name, at } => format!(
                "kava: refused: cannot print record `{record_name}` directly; print its fields instead (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ToStringRecord { record_name, at } => format!(
                "kava: refused: cannot convert record `{record_name}` to string directly (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectOnRecord { record_name, at } => format!(
                "kava: refused: `expect` does not support record `{record_name}` directly; compare its fields or use `if` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::PrintPayloadEnum { enum_name, at } => format!(
                "kava: refused: cannot print payload enum `{enum_name}` directly; match on it instead (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ToStringPayloadEnum { enum_name, at } => format!(
                "kava: refused: cannot convert payload enum `{enum_name}` to string directly (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectOnPayloadEnum { enum_name, at } => format!(
                "kava: refused: `expect` does not support payload enum `{enum_name}` directly; use `match` or `if` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MatchNonEnum { at } => format!(
                "kava: refused: `match` requires an enum value (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MatchWrongEnum { expected, found, at } => format!(
                "kava: refused: `match` arm names `{found}`, expected `{expected}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MatchDuplicateArm { enum_name, variant, at } => format!(
                "kava: refused: duplicate `match` arm `{enum_name}.{variant}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MatchMissingVariant { enum_name, variant, at } => format!(
                "kava: refused: `match` on `{enum_name}` is missing variant `{enum_name}.{variant}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MatchWildcardNotLast { at } => format!(
                "kava: refused: wildcard `match` arm `_` must be the last arm (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MatchRedundantWildcard { enum_name, at } => format!(
                "kava: refused: wildcard `match` arm `_` is redundant because all variants of `{enum_name}` are already handled (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::OrPatternBinding { name, at } => format!(
                "kava: refused: match OR-pattern `|` cannot bind payload variable `{name}`; use `_` or split into separate arms (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ArrayWhereScalar { name, at } => format!(
                "kava: refused: array `{name}` cannot be used as a scalar value (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EnumAsValue { name, at } => format!(
                "kava: refused: enum `{name}` cannot be used as a value; write `{name}.Variant` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RecordAsValue { name, at } => format!(
                "kava: refused: record `{name}` cannot be used as a value; construct it with `{name} {{ ... }}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::VoidAsValue { name, at } => format!(
                "kava: refused: void function `{name}` gives no value (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ArrayMethodAsValue { method, at } => format!(
                "kava: refused: array method `.{method}()` is a statement and gives no value (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::NonVoidAsStatement { name, at } => format!(
                "kava: refused: `{name}` gives a value and cannot stand as a statement (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ReturnValueInVoid { at } => format!(
                "kava: refused: void function cannot return a value (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MissingReturnValue { at } => format!(
                "kava: refused: non-void function must return a value (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MissingReturn { name, at } => format!(
                "kava: refused: function `{name}` may end without returning (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ReturnAtTopLevel { at } => format!(
                "kava: refused: `return` is only valid inside a function (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::BreakOutsideLoop { at } => format!(
                "kava: refused: `break` is only valid inside a loop (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ContinueOutsideLoop { at } => format!(
                "kava: refused: `continue` is only valid inside a loop (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ArrayOutsideTopLevel { at } => format!(
                "kava: refused: arrays can only be declared at top level or directly inside a function body (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::LocalArrayInRecursiveFunc { name, at } => format!(
                "kava: refused: recursive function `{name}` cannot declare local arrays; pass an array parameter instead (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateImport { module, at } => format!(
                "kava: refused: module `{module}` is already imported (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::RedundantImportAlias { name, at } => format!(
                "kava: refused: redundant alias `as {name}` matches the original name (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ModuleNotFound { module, at } => format!(
                "kava: refused: module `{module}` not found (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::AmbiguousModule {
                module,
                direct,
                modules_dir,
                at,
            } => format!(
                "kava: refused: module `{module}` is ambiguous; found both `{direct}` and `{modules_dir}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ImportCycle { chain, at } => format!(
                "kava: refused: cyclic module import: {chain} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ImportDepthExceeded { module, limit, at } => format!(
                "kava: refused: module import chain for `{module}` exceeds depth limit of {limit} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DisallowedInModule { at } => format!(
                "kava: refused: imported modules may only contain `import`, `space`, `enum`, `record`, `methods`, `const`, and `function` definitions (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::MutateReadonlyArray { origin, name, at } => format!(
                "kava: refused: {} cannot be modified (line {}, column {})\n",
                origin.subject(name),
                at.line,
                at.column
            ),
            Refusal::PassReadonlyArray { origin, name, at } => format!(
                "kava: refused: {} cannot be passed to a mutable array parameter (line {}, column {})\n",
                origin.subject(name),
                at.line,
                at.column
            ),
            Refusal::UnknownModule { name, at } => format!(
                "kava: refused: module `{name}` is not imported (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownModuleMember { module, member, at } => format!(
                "kava: refused: module `{module}` has no member `{member}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::NotAFunction { name, at } => format!(
                "kava: refused: `{name}` is not a function (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::PrivateSymbol { module, member, at } => format!(
                "kava: refused: `{module}.{member}` is private to module `{module}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ModuleAsValue { name, at } => format!(
                "kava: refused: module `{name}` cannot be used as a value; access a member with `{name}.member` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::FunctionAsValue { name, at } => format!(
                "kava: refused: function `{name}` cannot be used as a value; call it with `()` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::InModule { module, message } => {
                format!("kava: refused: in module `{module}`: {message}")
            }
        }
    }
}
