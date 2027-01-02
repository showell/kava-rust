#![deny(dead_code, unused, unreachable_patterns)]

mod ast;
mod decls;
mod expr;
mod expr_compound;
mod parser;
mod stmt;

pub use ast::{
    AffineKind, EnumDef, EnumVariantDef, Expr, ExprBlock, ExprConstBind, FuncDef, ImportDecl,
    ImportItem, ImportKind, MatchArm, MatchExprArm, MatchPattern, MethodDef, MethodsDef, Param,
    Program, RecordDef, RecordFieldDef, Refusal, ReturnType, SpaceAxes, SpaceDef, SpaceRef, Stmt,
    TopItem, TypeName, TypeSpec, VariantPattern,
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
                TopItem::Enum(_)
                | TopItem::Record(_)
                | TopItem::Methods(_)
                | TopItem::Space(_)
                | TopItem::Stmt(_) => None,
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
        assert!(parse_src(b"const x: i64 = 1; if (x < 2) { const y: i64 = 1; print_line(y); }").is_ok());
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

    #[test]
    fn parses_payload_enums_and_refuses_empty_or_array_payloads() {
        let src = b"enum Shape { Empty, Circle(f64), Rect(f64, f64) }\nconst s: Shape = Shape.Rect(2.0, 3.0);\nmatch (s) { Shape.Empty => { print_line(0); } Shape.Circle(r) => { print_line(r); } Shape.Rect(w, h) => { print_line(w + h); } }\n";
        let program = run(&kava_lex::run(src).unwrap()).unwrap();
        assert_eq!(program.items.len(), 3);
        let TopItem::Enum(e) = &program.items[0] else {
            panic!("expected enum");
        };
        assert_eq!(e.variants[0].fields.len(), 0);
        assert_eq!(e.variants[1].fields.len(), 1);
        assert_eq!(e.variants[2].fields.len(), 2);
        assert!(matches!(
            run(&kava_lex::run(b"enum Bad { A() }").unwrap()),
            Err(Refusal::EmptyVariantPayload { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"enum Bad { A(i64[]) }").unwrap()),
            Err(Refusal::ArrayFieldInEnum { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"match (s) { E.A() => { print_line(1); } }").unwrap()),
            Err(Refusal::EmptyVariantPayload { .. })
        ));
        assert!(run(&kava_lex::run(b"match (s) { E.A(x) => { const y: f64 = x; print_line(y); } }").unwrap()).is_ok());
        assert!(matches!(
            run(&kava_lex::run(b"match (s) { E.A(x) => { let y: f64 = x; print_line(y); } }").unwrap()),
            Err(Refusal::LetInMatch { .. })
        ));
    }

    #[test]
    fn parses_records_updates_and_chained_fields() {
        let src = b"record Vec3 { x: f64, y: f64, z: f64, }\nrecord Lens { pos: Vec3, fov: f64 }\nconst v: Vec3 = Vec3 { x: 1.0, y: 2.0, z: 3.0 };\nconst u: Vec3 = Vec3 { ...v, x: -v.x };\nconst l: Lens = Lens { pos: u, fov: 45.0 };\nprint_line(l.pos.x);\n";
        let program = run(&kava_lex::run(src).unwrap()).unwrap();
        assert_eq!(program.items.len(), 6);
        assert!(matches!(&program.items[0], TopItem::Record(r) if r.name == "Vec3" && r.fields.len() == 3));
        assert!(matches!(&program.items[1], TopItem::Record(r) if r.name == "Lens" && r.fields.len() == 2));
        assert!(matches!(
            run(&kava_lex::run(b"record Empty {}").unwrap()),
            Err(Refusal::EmptyRecord { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"record Bad { xs: f64[] }").unwrap()),
            Err(Refusal::ArrayFieldInRecord { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"const v: Vec3 = Vec3 { ...a };").unwrap()),
            Err(Refusal::EmptyRecordUpdate { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"v.x = 1.0;").unwrap()),
            Err(Refusal::ImmutableRecordField { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"l.pos.x = 1.0;").unwrap()),
            Err(Refusal::ImmutableRecordField { .. })
        ));
        assert!(matches!(
            kava_lex::run(b"a..b"),
            Err(kava_lex::Refusal::UnexpectedDoubleDot(_))
        ));
    }

    #[test]
    fn parses_imports_and_qualified_syntax() {
        let src = b"\
import vec;
import cam;
const v: vec.Vec3 = vec.Vec3 { x: 1.0, y: 2.0, z: 3.0 };
const u: vec.Vec3 = vec.Vec3 { ...v, x: vec.EPS };
const xs: vec.Vec3[] = [u];
const f: cam.FeetSpec = cam.FeetSpec.AtFraction(0.12);
const g: cam.FeetSpec = cam.FeetSpec.HoldTilt;
cam.draw(v);
match (f) {
  cam.FeetSpec.HoldTilt => { print_line(0); }
  cam.FeetSpec.AtFraction(t) => { print_line(t); }
}
";
        let program = run(&kava_lex::run(src).unwrap()).unwrap();
        assert_eq!(program.imports.len(), 2);
        assert_eq!(program.imports[0].module, "vec");
        assert_eq!(program.imports[1].module, "cam");
        assert_eq!(program.items.len(), 7);
        assert!(matches!(
            &program.items[5],
            TopItem::Stmt(Stmt::CallStmt { module: Some((m, _)), name, .. })
                if m == "cam" && name == "draw"
        ));
        assert!(matches!(
            &program.items[6],
            TopItem::Stmt(Stmt::Match { arms, .. })
                if arms.len() == 2
                    && matches!(
                        &arms[0].pattern,
                        MatchPattern::Variants(pats)
                            if pats.len() == 1
                                && matches!(&pats[0].module, Some((m, _)) if m == "cam")
                                && pats[0].enum_name == "FeetSpec"
                    )
        ));

        assert!(matches!(
            run(&kava_lex::run(b"const x: i64 = 1;\nimport vec;\n").unwrap()),
            Err(Refusal::ImportNotAtTop { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"function f(): void { import vec; }\n").unwrap()),
            Err(Refusal::ImportNotAtTop { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"import Vec;\n").unwrap()),
            Err(Refusal::InvalidModuleName { name, .. }) if name == "Vec"
        ));
        assert!(matches!(
            run(&kava_lex::run(b"import _priv;\n").unwrap()),
            Err(Refusal::InvalidModuleName { name, .. }) if name == "_priv"
        ));

        // Aliased & selective imports, plus contextual `as` still usable as a variable name.
        let aliased = run(&kava_lex::run(
            b"import vec as v;\nimport vec { Vec2, EPS as E, };\nconst as: i64 = 3;\nprint_line(as);\n",
        )
        .unwrap())
        .unwrap();
        assert_eq!(aliased.imports.len(), 2);
        assert!(matches!(
            &aliased.imports[0].kind,
            ImportKind::Module { alias: Some((a, _)) } if a == "v"
        ));
        assert!(matches!(
            &aliased.imports[1].kind,
            ImportKind::Items(items) if items.len() == 2 && items[1].alias.as_ref().is_some_and(|(a, _)| a == "E")
        ));
        assert!(matches!(
            run(&kava_lex::run(b"import vec {};\n").unwrap()),
            Err(Refusal::EmptyImportList { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"import vec as Bad;\n").unwrap()),
            Err(Refusal::InvalidModuleName { name, .. }) if name == "Bad"
        ));
    }

    #[test]
    fn parses_space_polymorphic_records_and_functions() {
        let src = b"\
space World;
record Frame3<space S> { origin: Point3<S>, fwd: Vec3<S> }
function fwd3<space S>(h: f64): Vec3<S> {
  return Vec3<S> { x: h, y: 0.0, z: 0.0 };
}
function move_it<space S>(f: Frame3<S>): Point3<S> {
  const g: Frame3<S> = Frame3<S> { ...f, fwd: fwd3<S>(1.0) };
  return g.origin + g.fwd;
}
function log_pt<space S>(p: Point3<S>): void { print_line(p.x); }
const f: Frame3<World> = Frame3<World> { origin: Point3<World> { x: 0.0, y: 0.0, z: 0.0 }, fwd: fwd3<World>(1.0) };
const p: Point3<World> = move_it(f);
log_pt<World>(p);
";
        let program = run(&kava_lex::run(src).unwrap()).unwrap();
        assert!(matches!(
            &program.items[1],
            TopItem::Record(r) if r.name == "Frame3" && r.space_params.len() == 1 && r.space_params[0].0 == "S"
        ));
        assert!(matches!(
            &program.items[2],
            TopItem::Func(f) if f.name == "fwd3" && f.space_params.len() == 1
        ));
        assert!(matches!(
            run(&kava_lex::run(b"record Bad<> { x: f64 }").unwrap()),
            Err(Refusal::EmptySpaceParams { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"function bad<>(): void {}").unwrap()),
            Err(Refusal::EmptySpaceParams { .. })
        ));
    }

    #[test]
    fn parses_methods_blocks_and_chained_calls() {
        let src = b"\
space World;
record Frame3<space S> { origin: Point3<S>, fwd: Vec3<S> }
methods Frame3<space S> {
  function at(self, d: f64): Point3<S> { return self.origin + self.fwd * d; }
  function shift(self, d: f64): Frame3<S> { return Frame3<S> { ...self, origin: self.at(d) }; }
  function show(self): void { print_line(self.origin.x); }
}
const methods: i64 = 7;
const f: Frame3<World> = Frame3<World> { origin: Point3<World> { x: 0.0, y: 0.0, z: 0.0 }, fwd: Vec3<World> { x: 1.0, y: 0.0, z: 0.0 } };
const p: Point3<World> = f.shift(2.0).at(3.0);
f.shift(1.0).show();
print_line(methods);
";
        let program = run(&kava_lex::run(src).unwrap()).unwrap();
        assert!(matches!(
            &program.items[2],
            TopItem::Methods(m) if m.record_name == "Frame3" && m.space_params.len() == 1 && m.methods.len() == 3
        ));
        assert!(matches!(
            run(&kava_lex::run(b"methods Foo {}").unwrap()),
            Err(Refusal::EmptyBlock { .. })
        ));
        assert!(matches!(
            run(&kava_lex::run(b"methods Foo { function bad(x: f64): f64 { return x; } }").unwrap()),
            Err(Refusal::Expected { expected: "`self`", .. })
        ));
    }

    #[test]
    fn match_expr_nesting_depth_refused_and_readonly_parsed() {
        let mut deep = String::from("enum E { A, B } const x: i64 = ");
        for _ in 0..35 {
            deep.push_str("match (E.A) { E.A => ");
        }
        deep.push('0');
        for _ in 0..35 {
            deep.push_str(", E.B => 1 }");
        }
        deep.push(';');
        assert!(matches!(
            run(&kava_lex::run(deep.as_bytes()).unwrap()),
            Err(Refusal::TooDeeplyNested { .. })
        ));

        let semi = b"enum E { A } const x: i64 = match (E.A) { E.A => { const a: i64 = 1; a; } };";
        assert!(matches!(
            run(&kava_lex::run(semi).unwrap()),
            Err(Refusal::Expected { expected: "`}`", .. })
        ));

        let ro_bad = b"function f(x: readonly i64): i64 { return x; }";
        assert!(matches!(
            run(&kava_lex::run(ro_bad).unwrap()),
            Err(Refusal::ReadonlyNonArray { .. })
        ));
    }
}
