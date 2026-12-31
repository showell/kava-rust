#![deny(dead_code, unused, unreachable_patterns)]

mod check;
mod env;
mod expr;
mod ir;
mod library;
mod refusal;
mod stmt;

pub use ir::{
    ArgExpr, ArrayExpr, ArrayGlobalId, ArrayParamId, ArrayRef, BoolExpr, BoundsCheck,
    CheckedProgram, FuncDef, FuncId, GlobalId, ScalarExpr, LocalId, OverflowCheck, ParamSlot,
    RangeBound, Stmt, Var,
};
pub use refusal::Refusal;

pub fn run(program: &kava_parse::Program) -> Result<CheckedProgram, Refusal> {
    check::run(program)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_lex::Position;
    use kava_parse as parse;
    use kava_vocab::IntegerType;

    #[test]
    fn checks_fib_recursive_and_rejects_int_condition() {
        let src = b"function fib(n: i64): i64 {\n  return n < 2 ? n : fib(n - 1) + fib(n - 2);\n}\nprint_line(fib(15));\n";
        let checked = run(&parse::run(&kava_lex::run(src).unwrap()).unwrap()).unwrap();
        assert_eq!(checked.funcs.len(), 1);
        assert_eq!(checked.stmts.len(), 1);

        let bad = b"function bad(n: i64): i64 { return n ? 1 : 2; }\n";
        let err = run(&parse::run(&kava_lex::run(bad).unwrap()).unwrap()).unwrap_err();
        assert!(matches!(err, Refusal::ExpectedBool { .. }));
    }

    #[test]
    fn refuses_assigning_to_const_and_bad_void_returns() {
        let bad = b"const x: i64 = 1;\nx = 2;\n";
        assert!(matches!(
            run(&parse::run(&kava_lex::run(bad).unwrap()).unwrap()).unwrap_err(),
            Refusal::AssignToConst { .. }
        ));
        let ret_val = b"function v(): void { return 1; }\n";
        assert!(matches!(
            run(&parse::run(&kava_lex::run(ret_val).unwrap()).unwrap()).unwrap_err(),
            Refusal::ReturnValueInVoid { .. }
        ));
        let void_val = b"function v(): void {}\nconst x: u8 = v();\n";
        assert!(matches!(
            run(&parse::run(&kava_lex::run(void_val).unwrap()).unwrap()).unwrap_err(),
            Refusal::VoidAsValue { .. }
        ));
        let missing = b"function f(): u8 {}\n";
        assert!(matches!(
            run(&parse::run(&kava_lex::run(missing).unwrap()).unwrap()).unwrap_err(),
            Refusal::MissingReturn { .. }
        ));
    }

    #[test]
    fn reports_exact_position_for_less_as_i64() {
        let bad = b"\nconst x: i64 = 1 < 2;\n";
        let err = run(&parse::run(&kava_lex::run(bad).unwrap()).unwrap()).unwrap_err();
        assert_eq!(
            err,
            Refusal::ExpectedScalar {
                at: Position { line: 2, column: 18 }
            }
        );
    }

    #[test]
    fn enforces_integer_ranges_and_mismatches() {
        let over = b"const x: u8 = 256;\n";
        let err = run(&parse::run(&kava_lex::run(over).unwrap()).unwrap()).unwrap_err();
        assert!(matches!(err, Refusal::LiteralOutOfRange { ty: IntegerType::U8, .. }));

        let mismatch = b"const a: u8 = 1;\nconst b: u32 = a;\n";
        let err = run(&parse::run(&kava_lex::run(mismatch).unwrap()).unwrap()).unwrap_err();
        assert!(matches!(err, Refusal::TypeMismatch { .. }));
    }

    #[test]
    fn proves_range_loop_bounds_only_for_matching_array() {
        let src = b"function f(a: u32[], b: u32[]): void {\n  for (const i of range(0, a.length)) {\n    a[i] = b[i];\n  }\n  for (const j of range(a.length, b.length)) {\n    a.push(b[j]);\n  }\n  for (const k of range(-1, a.length)) {\n    a[k] = 0;\n  }\n}\nconst xs: u32[] = [];\nf(xs, xs);\n";
        let checked = run(&parse::run(&kava_lex::run(src).unwrap()).unwrap()).unwrap();
        let body = &checked.funcs[0].body;
        // Loop 1: a[i] = b[i]
        let Stmt::While { body: b1, .. } = &body[2] else {
            panic!("expected while 1");
        };
        let Stmt::ArraySet { bounds: set1, value: ScalarExpr::ArrayGet { bounds: get1, .. }, .. } = &b1[0] else {
            panic!("expected a[i] = b[i]");
        };
        assert_eq!(*set1, BoundsCheck::Proven);
        assert_eq!(*get1, BoundsCheck::Checked);
        // Loop 2: a.push(b[j])
        let Stmt::While { body: b2, .. } = &body[5] else {
            panic!("expected while 2");
        };
        let Stmt::ArrayPush { value: ScalarExpr::ArrayGet { bounds: get2, .. }, .. } = &b2[0] else {
            panic!("expected a.push(b[j])");
        };
        assert_eq!(*get2, BoundsCheck::Proven);
        // Loop 3: range(-1, a.length) must stay Checked
        let Stmt::While { body: b3, .. } = &body[8] else {
            panic!("expected while 3");
        };
        let Stmt::ArraySet { bounds: set3, .. } = &b3[0] else {
            panic!("expected a[k] = 0");
        };
        assert_eq!(*set3, BoundsCheck::Checked);
    }
}
