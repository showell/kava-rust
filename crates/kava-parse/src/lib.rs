#![deny(dead_code, unused, unreachable_patterns)]

mod ast;
mod parser;

pub use ast::{
    EnumDef, Expr, FuncDef, MatchArm, Param, Program, Refusal, ReturnType, Stmt, TopItem,
    TypeName, TypeSpec,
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
        let funcs: Vec<&FuncDef> = program
            .items
            .iter()
            .filter_map(|i| match i {
                TopItem::Func(f) => Some(f),
                TopItem::Enum(_) | TopItem::Stmt(_) => None,
            })
            .collect();
        let stmts_count = program
            .items
            .iter()
            .filter(|i| matches!(i, TopItem::Stmt(_)))
            .count();
        assert_eq!(funcs.len(), 3);
        assert_eq!(funcs[0].params.len(), 0);
        assert_eq!(funcs[1].params.len(), 3);
        assert_eq!(funcs[2].ret_ty, ReturnType::Void);
        assert_eq!(stmts_count, 1);
    }

    #[test]
    fn refuses_double_negation_subtract_negation_and_block_scoping_rules() {
        let parse_src = |s: &[u8]| run(&kava_lex::run(s).unwrap());
        assert!(matches!(
            parse_src(b"const x: i64 = 1; print_line(--x);"),
            Err(Refusal::DoubleNegation { .. })
        ));
        assert!(matches!(
            parse_src(b"const x: i64 = 1; print_line(x - -x);"),
            Err(Refusal::SubtractNegation { .. })
        ));
        assert!(matches!(
            parse_src(b"const x: i64 = 1; if (x < 2) { const y: i64 = 1; print_line(y); }"),
            Err(Refusal::ConstInIf { .. })
        ));
        assert!(matches!(
            parse_src(b"const x: i64 = 1; while (x < 0) { let y: i64 = 1; print_line(y); }"),
            Err(Refusal::LetInBlock { .. })
        ));
        assert!(matches!(
            parse_src(b"const x: i64 = 1; if (x < 2) {}"),
            Err(Refusal::EmptyBlock { .. })
        ));
    }

    #[test]
    fn parses_enum_and_match() {
        let src = b"enum Status { Searching, Found, }\nconst s: Status = Status.Found;\nmatch (s) { Status.Searching => { print_line(s); } Status.Found => { print_line(s); } }\n";
        let program = run(&kava_lex::run(src).unwrap()).unwrap();
        assert_eq!(program.items.len(), 3);
        assert!(matches!(&program.items[0], TopItem::Enum(e) if e.name == "Status" && e.variants.len() == 2));
        assert!(matches!(&program.items[2], TopItem::Stmt(Stmt::Match { arms, .. }) if arms.len() == 2));
    }
}
