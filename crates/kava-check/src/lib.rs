#![deny(dead_code, unused, unreachable_patterns)]

mod builtins;
mod check;
mod env;
mod expr;
mod ir;
mod library;
mod refusal;
mod resolve;
mod stmt;

pub use ir::{
    ArgExpr, ArrayExpr, ArrayGlobalId, ArrayParamId, ArrayRef, BoolExpr, CheckedProgram, EnumDef,
    EnumId, EnumVariant, FuncDef, FuncId, GlobalId, LocalId, MatchArm, ParamSlot, RecordDef,
    RecordField, RecordId, ScalarExpr, Stmt, ToStringType, ValueType, Var,
};
pub use refusal::{ExitKind, Refusal};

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
    fn preserves_for_range_in_checked_ir() {
        let src = b"function f(a: u32[]): void {\n  for (const i of range(0, a.length)) {\n    a[i] = 0;\n  }\n}\nconst xs: u32[] = [];\nf(xs);\n";
        let checked = run(&parse::run(&kava_lex::run(src).unwrap()).unwrap()).unwrap();
        let body = &checked.funcs[0].body;
        assert_eq!(body.len(), 1);
        assert!(matches!(
            &body[0],
            Stmt::ForRange {
                ty: IntegerType::I64,
                ..
            }
        ));
    }

    #[test]
    fn refuses_bare_literal_in_to_f64_and_builtin_position_mismatches() {
        let check = |src: &[u8]| run(&parse::run(&kava_lex::run(src).unwrap()).unwrap());
        assert!(matches!(
            check(b"const x: f64 = to_f64(42);\nprint_line(x);\n"),
            Err(Refusal::UntypedLiteral { .. })
        ));
        assert!(matches!(
            check(b"const x: f64 = line(0.0, 0.0, 1.0, 1.0);\nprint_line(x);\n"),
            Err(Refusal::VoidAsValue { name, .. }) if name == "line"
        ));
        assert!(matches!(
            check(b"let x: i64 = print_line(1);\nprint_line(x);\n"),
            Err(Refusal::VoidAsValue { name, .. }) if name == "print_line"
        ));
        assert!(matches!(
            check(b"sqrt(2.0);\n"),
            Err(Refusal::NonVoidAsStatement { name, .. }) if name == "sqrt"
        ));
        assert!(matches!(
            check(b"print_line(unknown_var);\n"),
            Err(Refusal::UnknownName { name, .. }) if name == "unknown_var"
        ));
        assert!(matches!(
            check(b"enum Light { Red, Green }\nprint_line(Light);\n"),
            Err(Refusal::EnumAsValue { name, .. }) if name == "Light"
        ));
        assert!(matches!(
            check(b"enum Light { Red, Green }\nconst x: Light = Ligh.Red;\nprint_line(x);\n"),
            Err(Refusal::UnknownName { name, .. }) if name == "Ligh"
        ));
    }

    #[test]
    fn checks_nested_records_updates_and_refusals() {
        let check = |src: &[u8]| run(&parse::run(&kava_lex::run(src).unwrap()).unwrap());
        let ok = check(
            b"record Vec2 { x: f64, y: f64 }\n\
              record Seg { a: Vec2, b: Vec2, label: string }\n\
              function shift(v: Vec2, dx: f64): Vec2 {\n\
                return Vec2 { ...v, x: v.x + dx };\n\
              }\n\
              const s: Seg = Seg { a: Vec2 { x: 1.5, y: 2.5 }, b: shift(Vec2 { x: 0.0, y: 1.0 }, 3.0), label: \"ok\" };\n\
              if (s.a == s.b) {\n\
                print_line(s.label.length);\n\
              }\n\
              print_line(s.b.x);\n",
        )
        .unwrap();
        assert_eq!(ok.records.len(), 2);

        assert!(matches!(
            check(b"record A { a: A }\nprint_line(1);\n"),
            Err(Refusal::CyclicRecord { .. })
        ));
        assert!(matches!(
            check(b"record A { x: i64, x: i64 }\nprint_line(1);\n"),
            Err(Refusal::DuplicateField { .. })
        ));
        assert!(matches!(
            check(b"record A { x: i64, y: i64 }\nconst a: A = A { x: 1 };\nprint_line(a.x);\n"),
            Err(Refusal::MissingField { .. })
        ));
        assert!(matches!(
            check(b"record A { x: i64 }\nconst a: A = A { x: 1 };\nprint_line(a);\n"),
            Err(Refusal::PrintRecord { .. })
        ));
        assert!(matches!(
            check(b"record A { x: i64 }\nconst a: A = A { x: 1 };\nprint_line(to_string(a));\n"),
            Err(Refusal::ToStringRecord { .. })
        ));
        assert!(check(b"record A { x: i64 }\nconst xs: A[] = [];\nprint_line(xs.length);\n").is_ok());
        assert!(matches!(
            check(
                b"record A { x: i64 }\nrecord B { x: i64 }\nconst xs: A[] = [];\nxs.push(B { x: 1 });\nprint_line(xs.length);\n"
            ),
            Err(Refusal::TypeMismatch { .. })
        ));
        assert!(matches!(
            check(b"record A { x: i64 }\nconst a: A = A { x: 1 };\nexpect a == a;\n"),
            Err(Refusal::ExpectOnRecord { .. })
        ));
        assert!(matches!(
            check(b"print_line((1).x);\n"),
            Err(Refusal::FieldOnNonRecord { .. })
        ));
    }

    #[test]
    fn checks_payload_enums_and_refusals() {
        let check = |src: &[u8]| run(&parse::run(&kava_lex::run(src).unwrap()).unwrap());
        let ok = check(
            b"record Vec2 { x: f64, y: f64 }\n\
              enum Shape { Empty, Circle(f64), Box(Vec2, string) }\n\
              const s: Shape = Shape.Box(Vec2 { x: 1.0, y: 2.0 }, \"hi\");\n\
              match (s) {\n\
                Shape.Empty => { print_line(0.0); }\n\
                Shape.Circle(r) => { print_line(r); }\n\
                Shape.Box(v, lbl) => { print_line(v.x); print_line(lbl); }\n\
              }\n",
        )
        .unwrap();
        assert!(ok.enums[0].has_payload());

        assert!(matches!(
            check(b"enum A { X(A) }\nprint_line(1);\n"),
            Err(Refusal::CyclicEnum { .. })
        ));
        assert!(matches!(
            check(b"enum E { A(i64) }\nconst e: E = E.A;\nprint_line(1);\n"),
            Err(Refusal::VariantNeedsPayload { .. })
        ));
        assert!(matches!(
            check(b"enum E { A }\nconst e: E = E.A(1);\nprint_line(1);\n"),
            Err(Refusal::VariantHasNoPayload { .. })
        ));
        assert!(matches!(
            check(b"enum E { A(i64, i64) }\nconst e: E = E.A(1);\nprint_line(1);\n"),
            Err(Refusal::WrongVariantPayloadCount { .. })
        ));
        assert!(matches!(
            check(b"enum E { A(i64) }\nconst e: E = E.A(1);\nmatch (e) { E.A(x, y) => { print_line(x); } }\n"),
            Err(Refusal::WrongBindingCount { .. })
        ));
        assert!(matches!(
            check(b"enum E { A(i64, i64) }\nconst e: E = E.A(1, 2);\nmatch (e) { E.A(x, x) => { print_line(x); } }\n"),
            Err(Refusal::DuplicateBinding { .. })
        ));
        assert!(matches!(
            check(b"enum E { A(i64) }\nconst e: E = E.A(1);\nprint_line(e);\n"),
            Err(Refusal::PrintPayloadEnum { .. })
        ));
        assert!(matches!(
            check(b"enum E { A(i64) }\nconst e: E = E.A(1);\nprint_line(to_string(e));\n"),
            Err(Refusal::ToStringPayloadEnum { .. })
        ));
        assert!(matches!(
            check(b"enum E { A(i64) }\nconst e: E = E.A(1);\nexpect e == e;\n"),
            Err(Refusal::ExpectOnPayloadEnum { .. })
        ));
        assert!(matches!(
            check(b"const x: i64 = unknown_type.Foo(1);\nprint_line(x);\n"),
            Err(Refusal::UnknownName { name, .. }) if name == "unknown_type"
        ));
        assert!(matches!(
            check(b"record R { x: i64 }\nconst x: i64 = R.Foo(1);\nprint_line(x);\n"),
            Err(Refusal::NotAnEnum { name, .. }) if name == "R"
        ));
        // `const` inside `match` arms: allowed, sibling arms may reuse names,
        // cannot shadow arm bindings, and cannot declare arrays.
        assert!(check(
            b"enum E { A(f64), B(f64) }\n\
              const e: E = E.A(2.0);\n\
              match (e) {\n\
                E.A(x) => { const sq: f64 = x * x; print_line(sq); }\n\
                E.B(y) => { const sq: f64 = y + y; print_line(sq); }\n\
              }\n"
        )
        .is_ok());
        assert!(matches!(
            check(
                b"enum E { A(f64) }\n\
                  const e: E = E.A(2.0);\n\
                  match (e) { E.A(x) => { const x: f64 = 1.0; print_line(x); } }\n"
            ),
            Err(Refusal::DuplicateName { name, .. }) if name == "x"
        ));
        assert!(matches!(
            check(
                b"enum E { A(f64) }\n\
                  const e: E = E.A(2.0);\n\
                  match (e) { E.A(x) => { const xs: f64[] = [x]; print_line(xs.length); } }\n"
            ),
            Err(Refusal::ArrayOutsideTopLevel { .. })
        ));
    }
}
