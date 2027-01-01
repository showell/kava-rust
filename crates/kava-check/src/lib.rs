#![deny(dead_code, unused, unreachable_patterns)]

mod affine;
mod builtins;
mod call_scan;
mod check;
mod env;
mod expr;
mod generics;
mod infer;
mod ir;
mod library;
mod match_expr;
mod modules;
mod refusal;
mod resolve;
mod stmt;
mod stmt_call;

pub use ir::{
    ArgExpr, ArrayExpr, ArrayGlobalId, ArrayParamId, ArrayRef, BoolExpr, CheckedProgram, EnumDef,
    EnumId, EnumVariant, FuncDef, FuncId, GlobalId, LocalId, MatchArm, MatchBindId, MatchExprArm,
    ParamSlot, PrintableType, RecordDef, RecordField, RecordId, ScalarExpr, Stmt, ToStringType,
    ValueType, Var,
};
pub use modules::ModuleLoad;
pub use refusal::{ExitKind, Refusal};

pub fn run(program: &kava_parse::Program) -> Result<CheckedProgram, Refusal> {
    modules::run_with_loader(program, &mut |_| ModuleLoad::NotFound)
}

pub fn run_with_loader(
    program: &kava_parse::Program,
    load: &mut dyn FnMut(&str) -> ModuleLoad,
) -> Result<CheckedProgram, Refusal> {
    modules::run_with_loader(program, load)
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
    fn refuses_all_mutations_and_mutable_passes_of_readonly_module_arrays() {
        let check_mod = |mod_src: &'static [u8]| {
            let main_src = b"import m;\nprint_line(1);\n";
            let prog = parse::run(&kava_lex::run(main_src).unwrap()).unwrap();
            run_with_loader(&prog, &mut |name| {
                if name == "m" {
                    ModuleLoad::Loaded(mod_src.to_vec())
                } else {
                    ModuleLoad::NotFound
                }
            })
        };
        for bad_body in [
            b"const a: i64[] = [1]; function f(): void { a[0] = 2; }\n".as_slice(),
            b"const a: i64[] = [1]; function f(): void { a.push(2); }\n".as_slice(),
            b"const a: i64[] = [1]; function f(): void { a.pop(); }\n".as_slice(),
            b"const a: i64[] = [1]; function f(): void { a.clear(); }\n".as_slice(),
            b"const a: i64[] = [1]; function g(x: i64[]): void {} function f(): void { g(a); }\n"
                .as_slice(),
            b"const a: i64[] = [1]; function g(x: i64[]): void {} function f(): void { const b: i64[] = [2]; g(a.length == b.length ? a : b); }\n"
                .as_slice(),
        ] {
            let err = check_mod(bad_body).unwrap_err();
            assert!(
                err.text().contains("is read-only"),
                "expected read-only refusal, got: {}",
                err.text()
            );
        }

        // Importer-side diagnostics: kind mismatches, privacy, non-module index, polygon, trailing commas.
        let tbl_mod = b"const XS: f64[] = [0.0, 1.0, 2.0,]; const _PRIV: i64[] = [7];\n";
        let check_tbl = |src: &[u8]| {
            let prog = parse::run(&kava_lex::run(src).unwrap()).unwrap();
            run_with_loader(&prog, &mut |name| {
                if name == "t" {
                    ModuleLoad::Loaded(tbl_mod.to_vec())
                } else {
                    ModuleLoad::NotFound
                }
            })
        };
        assert!(check_tbl(b"import t;\npolygon(t.XS, t.XS);\nprint_line(t.XS.length);\n").is_ok());
        assert!(matches!(
            check_tbl(b"import t;\nprint_line(t._PRIV.length);\n"),
            Err(Refusal::PrivateSymbol { .. })
        ));
        assert!(matches!(
            check_tbl(b"import t;\nconst x: t.XS = 1;\n"),
            Err(Refusal::UnknownType { .. })
        ));
        assert!(matches!(
            check_tbl(b"import t;\nt.XS();\n"),
            Err(Refusal::NotAFunction { .. })
        ));
        assert!(matches!(
            check_tbl(b"record R { x: i64, }\nconst r: R = R { x: 1 };\nprint_line(r.x[0]);\n"),
            Err(Refusal::ExpectedArray { .. })
        ));
    }

    #[test]
    fn refuses_local_array_when_recursive_in_initializer_or_branch() {
        let check = |src: &[u8]| run(&parse::run(&kava_lex::run(src).unwrap()).unwrap());
        assert!(matches!(
            check(b"function f(n: i64): i64 {\n  const xs: i64[] = [n > 0 ? f(n - 1) : 0];\n  return xs[0];\n}\n"),
            Err(Refusal::LocalArrayInRecursiveFunc { .. })
        ));
        assert!(matches!(
            check(b"function g(n: i64): i64 {\n  const xs: i64[] = [1];\n  if (n > 0) {\n    if (g(n - 1) > 0) { return xs[0]; }\n  }\n  return xs[0];\n}\n"),
            Err(Refusal::LocalArrayInRecursiveFunc { .. })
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

    #[test]
    fn checks_static_imports_diamond_and_refusals() {
        use std::collections::BTreeMap;

        let check_with = |main_src: &[u8], files: &[(&str, &[u8])]| {
            let map: BTreeMap<&str, &[u8]> = files.iter().copied().collect();
            let prog = parse::run(&kava_lex::run(main_src).unwrap()).unwrap();
            run_with_loader(&prog, &mut |name| match map.get(name) {
                Some(bytes) => ModuleLoad::Loaded(bytes.to_vec()),
                None => ModuleLoad::NotFound,
            })
        };

        let vec_mod: &[u8] = b"\
record Vec2 { x: f64, y: f64 }
const EPS: f64 = 0.001;
const ORIGIN: Vec2 = Vec2 { x: 0.0, y: 0.0 };
const _SECRET: f64 = 9.0;
function _bump(a: f64): f64 { return a + _SECRET; }
function v2(x: f64, y: f64): Vec2 { return Vec2 { x: x, y: y }; }
function rot_x(a: f64): f64 { return cos(a) + PI - PI + _bump(0.0) - _SECRET; }
function push_origin(out: Vec2[]): void { out.push(ORIGIN); }
";
        let cam_mod: &[u8] = b"\
import vec;
enum Mode { Hold, At(f64) }
function sample(m: Mode): vec.Vec2 {
  match (m) {
    Mode.Hold => { return vec.ORIGIN; }
    Mode.At(t) => { return vec.v2(t, vec.EPS); }
  }
}
";
        let main_ok: &[u8] = b"\
import vec;
import cam;
const p: vec.Vec2 = vec.Vec2 { ...vec.ORIGIN, x: vec.rot_x(0.0) };
const pts: vec.Vec2[] = [p];
vec.push_origin(pts);
const m: cam.Mode = cam.Mode.At(2.5);
const q: vec.Vec2 = cam.sample(m);
match (m) {
  cam.Mode.Hold => { print_line(vec.ORIGIN.x); }
  cam.Mode.At(v) => { print_line(v + q.x); }
}
";
        let checked = check_with(main_ok, &[("vec", vec_mod), ("cam", cam_mod)]).unwrap();
        assert_eq!(checked.records.len(), 1);
        assert_eq!(checked.enums.len(), 1);

        // Same-named enums in two modules stay distinct in match arms.
        let mod_a: &[u8] = b"enum Mode { A }\nfunction get(): Mode { return Mode.A; }\n";
        let mod_b: &[u8] = b"enum Mode { A }\n";
        assert!(matches!(
            check_with(
                b"import a;\nimport b;\nconst m: a.Mode = a.get();\nmatch (m) { b.Mode.A => { print_line(1); } }\n",
                &[("a", mod_a), ("b", mod_b)],
            ),
            Err(Refusal::MatchWrongEnum { .. })
        ));
        assert!(matches!(
            check_with(
                b"import a;\nenum Mode { A }\nconst m: a.Mode = a.get();\nmatch (m) { Mode.A => { print_line(1); } }\n",
                &[("a", mod_a)],
            ),
            Err(Refusal::MatchWrongEnum { .. })
        ));

        // Duplicate import, missing module, reserved name import.
        assert!(matches!(
            check_with(b"import vec;\nimport vec;\nprint_line(1);\n", &[("vec", vec_mod)]),
            Err(Refusal::DuplicateImport { .. })
        ));
        assert!(matches!(
            check_with(b"import missing;\nprint_line(1);\n", &[]),
            Err(Refusal::ModuleNotFound { .. })
        ));
        assert!(matches!(
            check_with(b"import sin;\nprint_line(1);\n", &[]),
            Err(Refusal::DuplicateName { name, .. }) if name == "sin"
        ));

        // Ambiguous module.
        let prog = parse::run(&kava_lex::run(b"import dup;\nprint_line(1);\n").unwrap()).unwrap();
        assert!(matches!(
            run_with_loader(&prog, &mut |_| ModuleLoad::Ambiguous {
                direct: "dup.kava".to_owned(),
                modules_dir: "modules/dup.kava".to_owned(),
            }),
            Err(Refusal::AmbiguousModule { .. })
        ));

        // Import cycles: 2-node and self-import.
        let cyc_err = check_with(
            b"import a;\nprint_line(1);\n",
            &[("a", b"import b;\nconst X: i64 = 1;\n"), ("b", b"import a;\nconst Y: i64 = 2;\n")],
        )
        .unwrap_err();
        assert!(cyc_err.text().contains("cyclic module import: a -> b -> a"));
        let self_err = check_with(
            b"import a;\nprint_line(1);\n",
            &[("a", b"import a;\nconst X: i64 = 1;\n")],
        )
        .unwrap_err();
        assert!(self_err.text().contains("cyclic module import: a -> a"));

        // Impure module: let, print_line, global array.
        assert!(check_with(
            b"import m;\nprint_line(1);\n",
            &[("m", b"let x: i64 = 1;\n")],
        )
        .unwrap_err()
        .text()
        .contains("may only contain"));
        assert!(check_with(
            b"import m;\nprint_line(1);\n",
            &[("m", b"print_line(1);\n")],
        )
        .unwrap_err()
        .text()
        .contains("may only contain"));
        assert!(check_with(
            b"import m;\nprint_line(1);\n",
            &[(
                "m",
                b"const xs: i64[] = []; function bad(): void { xs.push(1); }\n",
            )],
        )
        .unwrap_err()
        .text()
        .contains("is read-only"));

        // Privacy (`_` prefix), unknown member, non-transitivity, name collision, value/stmt misuse.
        assert!(matches!(
            check_with(b"import vec;\nprint_line(vec._SECRET);\n", &[("vec", vec_mod)]),
            Err(Refusal::PrivateSymbol { .. })
        ));
        assert!(matches!(
            check_with(b"import vec;\nprint_line(vec._bump(1.0));\n", &[("vec", vec_mod)]),
            Err(Refusal::PrivateSymbol { .. })
        ));
        assert!(matches!(
            check_with(b"import vec;\nprint_line(vec.nope);\n", &[("vec", vec_mod)]),
            Err(Refusal::UnknownModuleMember { .. })
        ));
        assert!(matches!(
            check_with(
                b"import cam;\nconst p: vec.Vec2 = cam.sample(cam.Mode.Hold);\nprint_line(p.x);\n",
                &[("vec", vec_mod), ("cam", cam_mod)],
            ),
            Err(Refusal::UnknownModule { name, .. }) if name == "vec"
        ));
        assert!(matches!(
            check_with(b"import vec;\nconst vec: i64 = 1;\nprint_line(vec);\n", &[("vec", vec_mod)]),
            Err(Refusal::DuplicateName { name, .. }) if name == "vec"
        ));
        assert!(matches!(
            check_with(b"import vec;\nprint_line(vec);\n", &[("vec", vec_mod)]),
            Err(Refusal::ModuleAsValue { name, .. }) if name == "vec"
        ));
        assert!(matches!(
            check_with(b"import vec;\nprint_line(vec.v2);\n", &[("vec", vec_mod)]),
            Err(Refusal::FunctionAsValue { .. })
        ));
        assert!(matches!(
            check_with(b"import vec;\nvec.v2(1.0, 2.0);\n", &[("vec", vec_mod)]),
            Err(Refusal::NonVoidAsStatement { .. })
        ));
        assert!(matches!(
            check_with(
                b"import vec;\nconst xs: vec.Vec2[] = [];\nconst x: i64 = vec.push_origin(xs);\nprint_line(x);\n",
                &[("vec", vec_mod)],
            ),
            Err(Refusal::VoidAsValue { .. })
        ));
        // Calling non-function module exports gives NotAFunction (not UnknownModuleMember).
        assert!(matches!(
            check_with(b"import vec;\nprint_line(vec.EPS(1.0));\n", &[("vec", vec_mod)]),
            Err(Refusal::NotAFunction { name, .. }) if name == "vec.EPS"
        ));
        assert!(matches!(
            check_with(b"import vec;\nvec.EPS();\n", &[("vec", vec_mod)]),
            Err(Refusal::NotAFunction { name, .. }) if name == "vec.EPS"
        ));
        // Cross-module type & match diagnostics qualify foreign types to avoid self-contradiction.
        let match_err = check_with(
            b"import a;\nenum Mode { A }\nconst m: a.Mode = a.get();\nmatch (m) { Mode.A => { print_line(1); } }\n",
            &[("a", mod_a)],
        )
        .unwrap_err();
        assert!(match_err.text().contains("names `Mode`, expected `a.Mode`"));
        let rec_a: &[u8] = b"record P { x: i64 }\n";
        let rec_b: &[u8] = b"record P { x: i64 }\n";
        let mismatch_err = check_with(
            b"import a;\nimport b;\nconst p: a.P = b.P { x: 1 };\nprint_line(p.x);\n",
            &[("a", rec_a), ("b", rec_b)],
        )
        .unwrap_err();
        assert!(mismatch_err.text().contains("expected a.P, got b.P"));
        // Mistyped array method gives UnknownMember, not UnknownModule.
        assert!(matches!(
            check_with(b"const xs: i64[] = [];\nxs.append(1);\n", &[]),
            Err(Refusal::UnknownMember { base, member, .. }) if base == "xs" && member == "append"
        ));

        // Aliased & selective imports: funcs, records, enums, spaces, const vars, readonly arrays,
        // non-transitivity, privacy, duplicates, and module-name hiding.
        let geo_mod: &[u8] = b"\
space World;
record Box { w: f64 }
enum Kind { Solid, Hollow(f64) }
const UNIT: f64 = 1.0;
const TABLE: f64[] = [2.0, 4.0];
const _PRIV: f64 = 9.0;
function mk(x: f64): Point3<World> { return Point3<World> { x: x, y: UNIT, z: 0.0 }; }
";
        let reexp_mod: &[u8] = b"\
import geo { UNIT, World, mk };
function bumped(): Point3<World> { return mk(UNIT); }
";
        assert!(check_with(
            b"\
import geo as g;
import geo { World, Box as B, Kind, UNIT as U, TABLE, mk };
const p: Point3<World> = mk(U + g.UNIT);
const b: B = B { w: TABLE[1] };
const k: Kind = Kind.Hollow(b.w);
const as: f64 = p.x;
match (k) {
  Kind.Solid => { print_line(as); }
  Kind.Hollow(v) => { print_line(v + g.mk(1.0).x); }
}
",
            &[("geo", geo_mod)],
        )
        .is_ok());
        // Aliased module hides original module name.
        assert!(matches!(
            check_with(b"import geo as g;\nprint_line(geo.UNIT);\n", &[("geo", geo_mod)]),
            Err(Refusal::UnknownName { name, .. }) if name == "geo"
        ));
        // Selective import does not bind module namespace.
        assert!(matches!(
            check_with(b"import geo { UNIT };\nprint_line(geo.UNIT);\n", &[("geo", geo_mod)]),
            Err(Refusal::UnknownName { name, .. }) if name == "geo"
        ));
        // Selective imports are NOT transitively re-exported.
        assert!(matches!(
            check_with(
                b"import reexp;\nprint_line(reexp.UNIT);\n",
                &[("geo", geo_mod), ("reexp", reexp_mod)],
            ),
            Err(Refusal::UnknownModuleMember { module, member, .. }) if module == "reexp" && member == "UNIT"
        ));
        // Selective import respects privacy, readonly arrays, and duplicate/reserved collisions.
        assert!(matches!(
            check_with(b"import geo { _PRIV };\nprint_line(1);\n", &[("geo", geo_mod)]),
            Err(Refusal::PrivateSymbol { member, .. }) if member == "_PRIV"
        ));
        assert!(matches!(
            check_with(b"import geo { TABLE };\nTABLE.push(1.0);\n", &[("geo", geo_mod)]),
            Err(Refusal::MutateReadonlyArray { name, .. }) if name == "TABLE"
        ));
        assert!(matches!(
            check_with(b"import geo { UNIT, UNIT };\nprint_line(UNIT);\n", &[("geo", geo_mod)]),
            Err(Refusal::DuplicateName { name, .. }) if name == "UNIT"
        ));
        assert!(matches!(
            check_with(b"import geo as g;\nimport geo { UNIT as g };\nprint_line(1);\n", &[("geo", geo_mod)]),
            Err(Refusal::DuplicateName { name, .. }) if name == "g"
        ));
        assert!(matches!(
            check_with(b"import geo { UNIT as sin };\nprint_line(1);\n", &[("geo", geo_mod)]),
            Err(Refusal::DuplicateName { name, .. }) if name == "sin"
        ));
        // Alias diagnostics report canonical owning module name, not the alias.
        assert!(matches!(
            check_with(b"import geo as g;\nprint_line(g._PRIV);\n", &[("geo", geo_mod)]),
            Err(Refusal::PrivateSymbol { module, member, .. }) if module == "geo" && member == "_PRIV"
        ));
        assert!(matches!(
            check_with(b"import geo as g;\nprint_line(g.MISSING);\n", &[("geo", geo_mod)]),
            Err(Refusal::UnknownModuleMember { module, member, .. }) if module == "geo" && member == "MISSING"
        ));
        // Redundant self-aliases refused.
        assert!(matches!(
            check_with(b"import geo as geo;\nprint_line(1);\n", &[("geo", geo_mod)]),
            Err(Refusal::RedundantImportAlias { name, .. }) if name == "geo"
        ));
        assert!(matches!(
            check_with(b"import geo { UNIT as UNIT };\nprint_line(1);\n", &[("geo", geo_mod)]),
            Err(Refusal::RedundantImportAlias { name, .. }) if name == "UNIT"
        ));
        // Duplicate module import (bare + aliased), private alias, passing readonly array, match-expr module misuse.
        assert!(matches!(
            check_with(b"import geo;\nimport geo as g;\nprint_line(1);\n", &[("geo", geo_mod)]),
            Err(Refusal::DuplicateImport { module, .. }) if module == "geo"
        ));
        assert!(matches!(
            check_with(b"import geo { _PRIV as P };\nprint_line(1);\n", &[("geo", geo_mod)]),
            Err(Refusal::PrivateSymbol { module, member, .. }) if module == "geo" && member == "_PRIV"
        ));
        assert!(matches!(
            check_with(
                b"import geo { TABLE };\nfunction f(xs: f64[]): f64 { return xs[0]; }\nprint_line(f(TABLE));\n",
                &[("geo", geo_mod)],
            ),
            Err(Refusal::PassReadonlyArray { name, .. }) if name == "TABLE"
        ));
        assert!(matches!(
            check_with(
                b"import geo as g;\nconst k: g.Kind = g.Kind.Solid;\nprint_line(match (k) { g.Solid => 1 });\n",
                &[("geo", geo_mod)],
            ),
            Err(Refusal::NotAnEnum { name, .. }) if name == "g"
        ));
    }

    #[test]
    fn checks_space_polymorphic_records_functions_and_refusals() {
        let check_with = |main_src: &[u8], mods: &[(&str, &[u8])]| {
            let tokens = kava_lex::run(main_src).unwrap();
            let program = kava_parse::run(&tokens).unwrap();
            let map: std::collections::BTreeMap<String, Vec<u8>> = mods
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.to_vec()))
                .collect();
            run_with_loader(&program, &mut |name| match map.get(name) {
                Some(b) => ModuleLoad::Loaded(b.clone()),
                None => ModuleLoad::NotFound,
            })
        };

        let geom_mod: &[u8] = b"\
record Frame3<space S> { origin: Point3<S>, fwd: Vec3<S>, up: Vec3<S> }
function fwd3<space S>(h: f64): Vec3<S> {
  return Vec3<S> { x: sin(h), y: 0.0, z: cos(h) };
}
function frame_at<space S>(fr: Frame3<S>, f: f64, u: f64): Point3<S> {
  return fr.origin + fr.fwd * f + fr.up * u;
}
function step_n<space S>(p: Point3<S>, d: Vec3<S>, n: i64): Point3<S> {
  if (n <= 0) { return p; }
  return step_n(p + d, d, n - 1);
}
function log_pt<space S>(p: Point3<S>): void { print_line(p.x); }
function sum_x<space S>(pts: Point3<S>[]): f64 {
  let acc: f64 = 0.0;
  for (const i of range(0, pts.length)) { acc = acc + pts[i].x; }
  return acc;
}
record _Hidden<space S> { p: Point3<S> }
function _priv_fn<space S>(p: Point3<S>): f64 { return p.x; }
";
        let reexp_mod: &[u8] = b"\
import geom { Frame3, fwd3 };
space Local;
function unit_fwd(): Vec3<Local> { return fwd3<Local>(0.0); }
";

        // Full positive test: qualified + selective generic records & functions across 2 spaces,
        // inference from Point3<S>, Frame3<S>, Point3<S>[], explicit <Space>, recursion, void call, math lib.
        assert!(check_with(
            b"\
import geom as g;
import geom { Frame3, frame_at, step_n };
space World;
space Truck;
const fw: Frame3<World> = Frame3<World> {
  origin: Point3<World> { x: 1.0, y: 2.0, z: 3.0 },
  fwd: g.fwd3<World>(0.0),
  up: Vec3<World> { x: 0.0, y: 1.0, z: 0.0 },
};
const ft: g.Frame3<Truck> = g.Frame3<Truck> {
  origin: Point3<Truck> { x: 0.0, y: 0.0, z: 0.0 },
  fwd: g.fwd3<Truck>(PI * 0.5),
  up: Vec3<Truck> { x: 0.0, y: 1.0, z: 0.0 },
};
const pw: Point3<World> = frame_at(fw, 2.0, 1.0);
const pt: Point3<Truck> = g.frame_at(ft, 3.0, 0.5);
const stepped: Point3<World> = step_n(pw, Vec3<World> { x: 1.0, y: 0.0, z: 0.0 }, 3);
const arr: Point3<World>[] = [pw, stepped];
print_line(g.sum_x(arr));
g.log_pt(pt);
g.log_pt<World>(stepped);
",
            &[("geom", geom_mod)],
        )
        .is_ok());

        // Cross-space Frame3 mismatch rejected cleanly.
        let err = check_with(
            b"import geom { Frame3 };\nspace World;\nspace Truck;\nconst f: Frame3<World> = Frame3<Truck> { origin: Point3<Truck> { x: 0.0, y: 0.0, z: 0.0 }, fwd: Vec3<Truck> { x: 1.0, y: 0.0, z: 0.0 }, up: Vec3<Truck> { x: 0.0, y: 1.0, z: 0.0 } };\nprint_line(f.origin.x);\n",
            &[("geom", geom_mod)],
        )
        .unwrap_err();
        assert!(matches!(err, Refusal::TypeMismatch { .. }));
        assert!(err.text().contains("Frame3<World>"));
        assert!(err.text().contains("Frame3<Truck>"));

        // Mixing two spaces in one inferred generic call rejected.
        assert!(matches!(
            check_with(
                b"space World;\nspace Truck;\nfunction dist<space S>(a: Point3<S>, b: Point3<S>): f64 { return (a - b).length; }\nconst pw: Point3<World> = Point3<World> { x: 0.0, y: 0.0, z: 0.0 };\nconst pt: Point3<Truck> = Point3<Truck> { x: 1.0, y: 0.0, z: 0.0 };\nprint_line(dist(pw, pt));\n",
                &[],
            ),
            Err(Refusal::TypeMismatch { .. })
        ));

        // 2D space passed to 3D generic record or function refused with SpaceDimUnavailable.
        assert!(matches!(
            check_with(
                b"import geom { Frame3 };\nspace Floor(x, z);\nconst f: Frame3<Floor> = Frame3<Floor> { origin: Point3<Floor> { x: 0.0, y: 0.0, z: 0.0 }, fwd: Vec3<Floor> { x: 1.0, y: 0.0, z: 0.0 }, up: Vec3<Floor> { x: 0.0, y: 1.0, z: 0.0 } };\nprint_line(f.origin.x);\n",
                &[("geom", geom_mod)],
            ),
            Err(Refusal::SpaceDimUnavailable { space_dim: 2, .. })
        ));
        assert!(matches!(
            check_with(
                b"import geom { fwd3 };\nspace Floor(x, z);\nconst v: Vec3<Floor> = fwd3<Floor>(0.0);\nprint_line(v.x);\n",
                &[("geom", geom_mod)],
            ),
            Err(Refusal::SpaceDimUnavailable { space_dim: 2, .. })
        ));

        // Cannot infer unconstrained return-only space param.
        assert!(matches!(
            check_with(
                b"import geom { fwd3 };\nspace World;\nconst v: Vec3<World> = fwd3(0.0);\nprint_line(v.x);\n",
                &[("geom", geom_mod)],
            ),
            Err(Refusal::CannotInferSpace { space_param, .. }) if space_param == "S"
        ));

        // Wrong space arg count & non-generic misuse.
        assert!(matches!(
            check_with(
                b"import geom { Frame3 };\nconst f: Frame3 = Frame3 { origin: 1.0 };\nprint_line(1);\n",
                &[("geom", geom_mod)],
            ),
            Err(Refusal::WrongSpaceArgCount { expected: 1, found: 0, .. })
        ));
        assert!(matches!(
            check_with(
                b"space World;\nrecord Plain { x: f64 }\nconst p: Plain<World> = Plain { x: 1.0 };\nprint_line(p.x);\n",
                &[],
            ),
            Err(Refusal::NotGeneric { name, .. }) if name == "Plain"
        ));
        assert!(matches!(
            check_with(
                b"space World;\nfunction add(a: f64, b: f64): f64 { return a + b; }\nprint_line(add<World>(1.0, 2.0));\n",
                &[],
            ),
            Err(Refusal::NotGeneric { name, .. }) if name == "add"
        ));

        // Cyclic generic record & invalid uninstantiated field type caught eagerly.
        assert!(matches!(
            check_with(b"record Loop<space S> { next: Loop<S> }\nprint_line(1);\n", &[]),
            Err(Refusal::CyclicRecord { name, .. }) if name == "Loop"
        ));
        assert!(matches!(
            check_with(b"record Bad<space S> { x: Missing }\nprint_line(1);\n", &[]),
            Err(Refusal::UnknownType { name, .. }) if name == "Missing"
        ));

        // Privacy & non-transitivity for generic exports.
        assert!(matches!(
            check_with(b"import geom { _Hidden };\nprint_line(1);\n", &[("geom", geom_mod)]),
            Err(Refusal::PrivateSymbol { member, .. }) if member == "_Hidden"
        ));
        assert!(matches!(
            check_with(b"import geom { _priv_fn };\nprint_line(1);\n", &[("geom", geom_mod)]),
            Err(Refusal::PrivateSymbol { member, .. }) if member == "_priv_fn"
        ));
        assert!(matches!(
            check_with(
                b"import reexp;\nspace World;\nconst v: Vec3<World> = reexp.fwd3<World>(0.0);\nprint_line(v.x);\n",
                &[("geom", geom_mod), ("reexp", reexp_mod)],
            ),
            Err(Refusal::UnknownModuleMember { module, member, .. }) if module == "reexp" && member == "fwd3"
        ));

        // Polymorphic mutual recursion (`ping<A, B>` -> `ping<B, A>`) with local array refused!
        assert!(matches!(
            check_with(
                b"\
space World;
space Truck;
function ping<space A, space B>(n: i64): i64 {
  const tmp: i64[] = [n];
  if (n <= 0) { return tmp[0]; }
  const r: i64 = ping<B, A>(n - 1);
  return tmp[0] + r;
}
print_line(ping<World, Truck>(2));
",
                &[],
            ),
            Err(Refusal::LocalArrayInRecursiveFunc { name, .. }) if name == "ping"
        ));

        // Space param cannot shadow its own record or function name.
        assert!(matches!(
            check_with(b"record S<space S> { p: Point3<S> }\nprint_line(1);\n", &[]),
            Err(Refusal::DuplicateName { name, .. }) if name == "S"
        ));
        assert!(matches!(
            check_with(b"function f<space f>(p: Point3<f>): f64 { return p.x; }\nprint_line(1);\n", &[]),
            Err(Refusal::DuplicateName { name, .. }) if name == "f"
        ));

        // Uncalled generic functions eagerly validate signatures (unknown types, duplicate params, space shadowing).
        assert!(matches!(
            check_with(b"function bad<space S>(x: Missing): void {}\nprint_line(1);\n", &[]),
            Err(Refusal::UnknownType { name, .. }) if name == "Missing"
        ));
        assert!(matches!(
            check_with(b"function bad<space S>(S: f64): void {}\nprint_line(1);\n", &[]),
            Err(Refusal::DuplicateName { name, .. }) if name == "S"
        ));

        // Cross-module instantiation error (e.g. custom axes missing `.x`) identifies owning module.
        assert!(matches!(
            check_with(
                b"import geom;\nspace Custom(u, v, w);\nconst p: Point3<Custom> = Point3<Custom> { u: 1.0, v: 2.0, w: 3.0 };\ngeom.log_pt(p);\n",
                &[("geom", geom_mod)],
            ),
            Err(Refusal::InModule { module, .. }) if module == "geom"
        ));

        // Wrong AffineKind doesn't hijack inference to a 2D space.
        assert!(matches!(
            check_with(
                b"\
space Floor(x, z);
space World;
function take<space S>(v: Vec3<S>, p: Point3<S>): f64 { return v.x + p.x; }
const fl: Point2<Floor> = Point2<Floor> { x: 1.0, z: 2.0 };
const pw: Point3<World> = Point3<World> { x: 1.0, y: 2.0, z: 3.0 };
print_line(take(fl, pw));
",
                &[],
            ),
            Err(Refusal::TypeMismatch { expected, found, .. })
                if expected == "Vec3<World>" && found == "Point2<Floor>"
        ));
    }
}
