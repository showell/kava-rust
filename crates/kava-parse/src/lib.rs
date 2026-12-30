#![deny(dead_code, unused, unreachable_patterns)]

mod ast;
mod parser;

pub use ast::{
    BinOp, Expr, FuncDef, Param, Program, Refusal, Relation, ReturnType, ScalarType, Stmt,
    TypeSpec,
};
use kava_lex::Tokens;

pub fn run(tokens: &Tokens) -> Result<Program, Refusal> {
    parser::run(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zero_multi_and_void_functions() {
        let src = b"function seven(): u8 { return 7; }\nfunction sum3(a: u8, b: u8, c: u8): u8 { return a + b + c; }\nfunction noop(): void {}\nnoop();\n";
        let program = run(&kava_lex::run(src).unwrap()).unwrap();
        assert_eq!(program.funcs.len(), 3);
        assert_eq!(program.funcs[0].params.len(), 0);
        assert_eq!(program.funcs[1].params.len(), 3);
        assert_eq!(program.funcs[2].ret_ty, ReturnType::Void);
        assert_eq!(program.stmts.len(), 1);
    }
}
