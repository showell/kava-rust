use kava_lex::Position;
use kava_vocab::{IntegerType, ScalarType};

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    EmptyProgram,
    NothingRuns,
    DuplicateName { name: String, at: Position },
    DuplicateFunction { name: String, at: Position },
    AssignToConst { name: String, at: Position },
    UnusedLet { name: String, at: Position },
    UnreachableCode { at: Position },
    UnknownName { name: String, at: Position },
    UnknownFunction { name: String, at: Position },
    WrongArgumentCount { name: String, expected: usize, found: usize, at: Position },
    LiteralOutOfRange { ty: IntegerType, at: Position },
    TypeMismatch { expected: ScalarType, found: ScalarType, at: Position },
    ExpectedArray { name: String, at: Position },
    ExpectedInt { at: Position },
    ExpectedScalar { at: Position },
    ExpectedBool { at: Position },
    ArrayElemMismatch { expected: ScalarType, found: ScalarType, at: Position },
    F64Remainder { at: Position },
    F64WhereInteger { at: Position },
    IntegerLiteralWhereF64 { at: Position },
    UntypedLiteral { at: Position },
    BareLiteralInOp { at: Position },
    ZeroDivisor { at: Position },
    ToF64OfF64 { at: Position },
    NoConversion { from: ScalarType, to: ScalarType, at: Position },
    UnsignedNegation { ty: IntegerType, at: Position },
    RangeF64Bounds { at: Position },
    ArrayWhereInt { name: String, at: Position },
    VoidAsValue { name: String, at: Position },
    NonVoidAsStatement { name: String, at: Position },
    ReturnValueInVoid { at: Position },
    MissingReturnValue { at: Position },
    MissingReturn { name: String, at: Position },
    ReturnAtTopLevel { at: Position },
    ArrayOutsideTopLevel { at: Position },
}

impl Refusal {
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
            Refusal::AssignToConst { name, at } => format!(
                "kava: refused: cannot assign to const `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnusedLet { name, at } => format!(
                "kava: refused: `let {name}` is never reassigned; declare it `const` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnreachableCode { at } => format!(
                "kava: refused: unreachable code after return (line {}, column {})\n",
                at.line, at.column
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
                "kava: refused: expected {}, got {} (line {}, column {})\n",
                expected.as_str(),
                found.as_str(),
                at.line,
                at.column
            ),
            Refusal::ExpectedArray { name, at } => format!(
                "kava: refused: `{name}` is not an array (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectedInt { at } => format!(
                "kava: refused: expected an integer expression (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectedScalar { at } => format!(
                "kava: refused: expected a numeric expression (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectedBool { at } => format!(
                "kava: refused: expected a boolean condition (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ArrayElemMismatch { expected, found, at } => format!(
                "kava: refused: expected {}[], got {}[] (line {}, column {})\n",
                expected.as_str(),
                found.as_str(),
                at.line,
                at.column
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
                "kava: refused: inside an operation only 0, 1, 2 (or 0.0, 1.0, 2.0) may stand bare; name this number with a const (line {}, column {})\n",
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
                "kava: refused: no conversion from {} to {} (line {}, column {})\n",
                from.as_str(),
                to.as_str(),
                at.line,
                at.column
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
            Refusal::ArrayWhereInt { name, at } => format!(
                "kava: refused: array `{name}` cannot be used as an integer (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::VoidAsValue { name, at } => format!(
                "kava: refused: void function `{name}` gives no value (line {}, column {})\n",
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
            Refusal::ArrayOutsideTopLevel { at } => format!(
                "kava: refused: arrays can only be declared at top level (line {}, column {})\n",
                at.line, at.column
            ),
        }
    }
}
