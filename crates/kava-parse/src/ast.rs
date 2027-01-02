use kava_lex::{F64Literal, Magnitude, Position};
use kava_vocab::{BinOp, Relation, ScalarType};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum AffineKind {
    Point2,
    Vec2,
    Point3,
    Vec3,
}

impl AffineKind {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Point2" => Some(AffineKind::Point2),
            "Vec2" => Some(AffineKind::Vec2),
            "Point3" => Some(AffineKind::Point3),
            "Vec3" => Some(AffineKind::Vec3),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AffineKind::Point2 => "Point2",
            AffineKind::Vec2 => "Vec2",
            AffineKind::Point3 => "Point3",
            AffineKind::Vec3 => "Vec3",
        }
    }

    pub fn dim(self) -> usize {
        match self {
            AffineKind::Point2 | AffineKind::Vec2 => 2,
            AffineKind::Point3 | AffineKind::Vec3 => 3,
        }
    }

    pub fn is_point(self) -> bool {
        matches!(self, AffineKind::Point2 | AffineKind::Point3)
    }

    pub fn as_vec(self) -> Self {
        match self {
            AffineKind::Point2 | AffineKind::Vec2 => AffineKind::Vec2,
            AffineKind::Point3 | AffineKind::Vec3 => AffineKind::Vec3,
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct SpaceRef {
    pub module: Option<(String, Position)>,
    pub name: String,
    pub at: Position,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum TypeName {
    Scalar(ScalarType),
    Bool,
    String,
    Named {
        module: Option<(String, Position)>,
        name: String,
        space_args: Vec<SpaceRef>,
        at: Position,
    },
    Affine {
        kind: AffineKind,
        space_module: Option<(String, Position)>,
        space_name: String,
        space_at: Position,
        at: Position,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct ImportItem {
    pub name: String,
    pub name_at: Position,
    pub alias: Option<(String, Position)>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum ImportKind {
    Module { alias: Option<(String, Position)> },
    Items(Vec<ImportItem>),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct ImportDecl {
    pub module: String,
    pub module_at: Position,
    pub kind: ImportKind,
    pub at: Position,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum TypeSpec {
    Single(TypeName),
    Array { elem: TypeName, readonly: bool },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum ReturnType {
    Value(TypeName),
    Void,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct ExprConstBind {
    pub name: String,
    pub name_at: Position,
    pub ty: Option<TypeName>,
    pub value: Expr,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct ExprBlock {
    pub binds: Vec<ExprConstBind>,
    pub tail: Box<Expr>,
    pub at: Position,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Expr {
    Bool(bool, Position),
    Integer(Magnitude, Position),
    F64(F64Literal, Position),
    String(String, Position),
    Negate(Box<Expr>, Position),
    Name(String, Position),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
        at: Position,
    },
    Compare {
        rel: Relation,
        left: Box<Expr>,
        right: Box<Expr>,
        at: Position,
    },
    Not(Box<Expr>, Position),
    And {
        left: Box<Expr>,
        right: Box<Expr>,
        at: Position,
    },
    Or {
        left: Box<Expr>,
        right: Box<Expr>,
        at: Position,
    },
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
        at: Position,
    },
    If {
        cond: Box<Expr>,
        then_branch: ExprBlock,
        else_branch: ExprBlock,
        at: Position,
    },
    Call {
        name: String,
        name_at: Position,
        space_args: Vec<SpaceRef>,
        args: Vec<Expr>,
    },
    Index {
        module: Option<(String, Position)>,
        array: String,
        array_at: Position,
        index: Box<Expr>,
        at: Position,
    },
    Field {
        base: Box<Expr>,
        member: String,
        member_at: Position,
        at: Position,
    },
    VariantCall {
        module: Option<(String, Position)>,
        enum_name: String,
        enum_at: Position,
        variant: String,
        variant_at: Position,
        space_args: Vec<SpaceRef>,
        args: Vec<Expr>,
        at: Position,
    },
    RecordLit {
        module: Option<(String, Position)>,
        name: String,
        name_at: Position,
        space_args: Vec<SpaceRef>,
        base: Option<Box<Expr>>,
        fields: Vec<(String, Position, Expr)>,
        at: Position,
    },
    MethodCall {
        receiver: Box<Expr>,
        method: String,
        method_at: Position,
        args: Vec<Expr>,
        at: Position,
    },
    AffineLit {
        kind: AffineKind,
        space_module: Option<(String, Position)>,
        space_name: String,
        space_at: Position,
        base: Option<Box<Expr>>,
        fields: Vec<(String, Position, Expr)>,
        at: Position,
    },
    Match {
        scrutinee: Box<Expr>,
        scrutinee_at: Position,
        arms: Vec<MatchExprArm>,
        at: Position,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct VariantPattern {
    pub module: Option<(String, Position)>,
    pub enum_name: String,
    pub enum_at: Position,
    pub variant: String,
    pub variant_at: Position,
    pub bindings: Vec<(String, Position)>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum MatchPattern {
    Variants(Vec<VariantPattern>),
    Wildcard {
        at: Position,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct MatchExprArm {
    pub pattern: MatchPattern,
    pub value: ExprBlock,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Param {
    pub name: String,
    pub at: Position,
    pub ty: TypeSpec,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FuncDef {
    pub name: String,
    pub name_at: Position,
    pub exported: Option<Position>,
    pub space_params: Vec<(String, Position)>,
    pub params: Vec<Param>,
    pub ret_ty: ReturnType,
    pub body: Vec<Stmt>,
    pub end_at: Position,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct EnumVariantDef {
    pub name: String,
    pub name_at: Position,
    pub fields: Vec<TypeName>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct EnumDef {
    pub name: String,
    pub name_at: Position,
    pub variants: Vec<EnumVariantDef>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct RecordFieldDef {
    pub name: String,
    pub name_at: Position,
    pub ty: TypeName,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct RecordDef {
    pub name: String,
    pub name_at: Position,
    pub space_params: Vec<(String, Position)>,
    pub fields: Vec<RecordFieldDef>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct MethodDef {
    pub name: String,
    pub name_at: Position,
    pub self_at: Position,
    pub params: Vec<Param>,
    pub ret_ty: ReturnType,
    pub body: Vec<Stmt>,
    pub end_at: Position,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct MethodsDef {
    pub record_name: String,
    pub record_at: Position,
    pub space_params: Vec<(String, Position)>,
    pub methods: Vec<MethodDef>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum SpaceAxes {
    Two([(String, Position); 2]),
    Three([(String, Position); 3]),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct SpaceDef {
    pub name: String,
    pub name_at: Position,
    pub axes: Option<SpaceAxes>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct MatchArm {
    pub pattern: MatchPattern,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Const {
        name: String,
        name_at: Position,
        ty: Option<TypeName>,
        value: Expr,
    },
    ConstArray {
        name: String,
        name_at: Position,
        elem_ty: TypeName,
        readonly: bool,
        elements: Vec<Expr>,
    },
    Let {
        name: String,
        name_at: Position,
        ty: TypeName,
        value: Expr,
    },
    Assign {
        name: String,
        name_at: Position,
        value: Expr,
    },
    StoreIndex {
        array: String,
        array_at: Position,
        index: Expr,
        value: Expr,
        at: Position,
    },
    While {
        cond: Expr,
        cond_at: Position,
        body: Vec<Stmt>,
    },
    ForRange {
        name: String,
        name_at: Position,
        ty: Option<(TypeName, Position)>,
        lo: Expr,
        hi: Expr,
        body: Vec<Stmt>,
    },
    If {
        cond: Expr,
        cond_at: Position,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Match {
        scrutinee: Expr,
        scrutinee_at: Position,
        arms: Vec<MatchArm>,
        at: Position,
    },
    Expect {
        rel: Relation,
        left: Expr,
        right: Expr,
        at: Position,
    },
    Ensure {
        cond: Expr,
        cond_at: Position,
        msg: Expr,
        at: Position,
    },
    Return {
        value: Option<Expr>,
        at: Position,
    },
    Break {
        at: Position,
    },
    Continue {
        at: Position,
    },
    CallStmt {
        module: Option<(String, Position)>,
        name: String,
        name_at: Position,
        space_args: Vec<SpaceRef>,
        args: Vec<Expr>,
    },
    MethodCallStmt {
        receiver: Expr,
        method: String,
        method_at: Position,
        args: Vec<Expr>,
        at: Position,
    },
    Print {
        value: Expr,
        newline: bool,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum TopItem {
    Enum(EnumDef),
    Record(RecordDef),
    Methods(MethodsDef),
    Space(SpaceDef),
    Func(FuncDef),
    Stmt(Stmt),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Program {
    pub imports: Vec<ImportDecl>,
    pub items: Vec<TopItem>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    Expected { expected: &'static str, at: Position },
    EmptyBlock { at: Position },
    LetInBlock { at: Position },
    LetInMatch { at: Position },
    DoubleNegation { at: Position },
    DoubleNot { at: Position },
    SubtractNegation { at: Position },
    EmptyRecord { at: Position },
    EmptyRecordUpdate { at: Position },
    ArrayFieldInRecord { at: Position },
    ArrayFieldInEnum { at: Position },
    EmptyVariantPayload { at: Position },
    ImmutableRecordField { at: Position },
    TooDeeplyNested { at: Position },
    ImportNotAtTop { at: Position },
    InvalidModuleName { name: String, at: Position },
    EmptyImportList { at: Position },
    EmptySpaceParams { at: Position },
    ExportNotFunction { at: Position },
    ReadonlyNonArray { at: Position },
    WildcardInOrPattern { at: Position },
    UntypedArrayConst { at: Position },
}

impl Refusal {
    pub fn text(&self) -> String {
        match self {
            Refusal::Expected { expected, at } => format!(
                "kava: refused: expected {expected} (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EmptyBlock { at } => format!(
                "kava: refused: empty block is not allowed (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::LetInBlock { at } => format!(
                "kava: refused: `let` is not allowed inside `if` or a loop (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::LetInMatch { at } => format!(
                "kava: refused: `let` is not allowed inside `match` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DoubleNegation { at } => format!(
                "kava: refused: double negation (`--x` or `- -x`) is not allowed; write `x` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DoubleNot { at } => format!(
                "kava: refused: double `not` (`not not x`) is not allowed; write `x` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::SubtractNegation { at } => format!(
                "kava: refused: subtracting a negation (`x - -y`) is not allowed; write `x + y` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EmptyRecord { at } => format!(
                "kava: refused: record must declare at least one field (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EmptyRecordUpdate { at } => format!(
                "kava: refused: record update must override at least one field (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ArrayFieldInRecord { at } => format!(
                "kava: refused: array fields inside records are not supported (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ArrayFieldInEnum { at } => format!(
                "kava: refused: array payloads inside enums are not supported (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EmptyVariantPayload { at } => format!(
                "kava: refused: empty variant parentheses `()` are not allowed; omit `()` for unit variants (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ImmutableRecordField { at } => format!(
                "kava: refused: record fields are immutable; assign a new or updated record instead (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::TooDeeplyNested { at } => format!(
                "kava: refused: statement nesting exceeds limit (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ImportNotAtTop { at } => format!(
                "kava: refused: `import` must appear at the top of the file (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::InvalidModuleName { name, at } => format!(
                "kava: refused: invalid module name `{name}`; use lowercase letters, digits, and `_` starting with a letter (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EmptyImportList { at } => format!(
                "kava: refused: selective import list must name at least one symbol (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::EmptySpaceParams { at } => format!(
                "kava: refused: space parameter list `<>` must declare at least one space (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExportNotFunction { at } => format!(
                "kava: refused: `export` is only allowed before a top-level `function` declaration (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ReadonlyNonArray { at } => format!(
                "kava: refused: `readonly` is only allowed on array types like `readonly f64[]` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::WildcardInOrPattern { at } => format!(
                "kava: refused: wildcard `_` cannot be combined with `|` in a match arm (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UntypedArrayConst { at } => format!(
                "kava: refused: array declarations must specify an explicit element type like `const xs: f64[] = [...]` (line {}, column {})\n",
                at.line, at.column
            ),
        }
    }
}
