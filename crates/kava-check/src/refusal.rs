use kava_lex::Position;
use kava_vocab::IntegerType;

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    EmptyProgram,
    DuplicateName { name: String, at: Position },
    DuplicateFunction { name: String, at: Position },
    AssignToConst { name: String, at: Position },
    UnknownName { name: String, at: Position },
    UnknownFunction { name: String, at: Position },
    WrongArgumentCount { name: String, expected: usize, found: usize, at: Position },
    LiteralOutOfRange { ty: IntegerType, at: Position },
    TypeMismatch { expected: IntegerType, found: IntegerType, at: Position },
    ExpectedArray { name: String, at: Position },
    ExpectedInt { at: Position },
    ExpectedBool { at: Position },
    ArrayElemMismatch { expected: IntegerType, found: IntegerType, at: Position },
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
