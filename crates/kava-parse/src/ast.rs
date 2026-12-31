use kava_lex::{F64Literal, Magnitude, Position};
use kava_vocab::{BinOp, Relation, ScalarType};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum TypeSpec {
    Scalar(ScalarType),
    Array(ScalarType),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ReturnType {
    Scalar(ScalarType),
    Void,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Expr {
    Integer(Magnitude, Position),
    F64(F64Literal, Position),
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
    Call {
        name: String,
        name_at: Position,
        args: Vec<Expr>,
    },
    Index {
        array: String,
        array_at: Position,
        index: Box<Expr>,
        at: Position,
    },
    Length {
        array: String,
        array_at: Position,
        at: Position,
    },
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
    pub params: Vec<Param>,
    pub ret_ty: ReturnType,
    pub body: Vec<Stmt>,
    pub end_at: Position,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Const {
        name: String,
        name_at: Position,
        ty: ScalarType,
        value: Expr,
    },
    ConstArray {
        name: String,
        name_at: Position,
        elem_ty: ScalarType,
        elements: Vec<Expr>,
    },
    Let {
        name: String,
        name_at: Position,
        ty: ScalarType,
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
    Push {
        array: String,
        array_at: Position,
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
    Expect {
        rel: Relation,
        left: Expr,
        right: Expr,
        at: Position,
    },
    Return {
        value: Option<Expr>,
        at: Position,
    },
    CallStmt {
        name: String,
        name_at: Position,
        args: Vec<Expr>,
    },
    Print {
        value: Expr,
        newline: bool,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum TopItem {
    Func(FuncDef),
    Stmt(Stmt),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Program {
    pub items: Vec<TopItem>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    Expected { expected: &'static str, at: Position },
    EmptyBlock { at: Position },
    ConstInIf { at: Position },
    LetInBlock { at: Position },
    DoubleNegation { at: Position },
    DoubleNot { at: Position },
    SubtractNegation { at: Position },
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
            Refusal::ConstInIf { at } => format!(
                "kava: refused: `const` is not allowed inside `if` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::LetInBlock { at } => format!(
                "kava: refused: `let` is not allowed inside `if` or a loop (line {}, column {})\n",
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
        }
    }
}
