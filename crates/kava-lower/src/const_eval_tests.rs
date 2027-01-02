use super::*;
use kava_check::{ModuleConstOrigin, ModuleLoad};

#[cfg(test)]
fn lower_source_with_mod(
    mod_name: &str,
    mod_src: &[u8],
    main_src: &[u8],
) -> Result<LowerProgram, Refusal> {
    let tokens = kava_lex::run(main_src).unwrap();
    let ast = kava_parse::run(&tokens).unwrap();
    let checked = kava_check::run_with_loader(&ast, &mut |name| {
        if name == mod_name {
            ModuleLoad::Loaded(mod_src.to_vec())
        } else {
            ModuleLoad::NotFound
        }
    })
    .unwrap();
    run(&checked)
}

#[test]
fn bakes_trig_loop_scratch_and_readonly_array_builder_to_zero_funcs() {
    let mod_src = br#"
const _W: f64[] = [0.25, 0.5, 0.25];
function _sum(xs: readonly f64[]): f64 {
  let acc: f64 = 0.0;
  for (const i of range(0, xs.length)) {
    acc = acc + xs[i];
  }
  return acc;
}
function _build(s: f64): f64 {
  const scratch: f64[] = [];
  scratch.push(cos(0.0) * s);
  scratch.push(pow(2.0, 3.0));
  return (scratch[0] + scratch[1]) * _sum(_W);
}
const VALUE: f64 = _build(2.0);
"#;
    let main_src = br#"
import m;
print_line(m.VALUE);
"#;
    let lowered = lower_source_with_mod("m", mod_src, main_src).unwrap();
    assert!(
        lowered.funcs.is_empty(),
        "compile-time builder, math helpers, and readonly helper should all prune away; left {:?}",
        lowered.funcs.len()
    );
    assert!(
        lowered.global_types.is_empty(),
        "baked module const global should prune away"
    );
    let expected = 10.0f64.to_bits();
    assert!(
        lowered
            .stmts
            .iter()
            .any(|s| matches!(s, Stmt::Def(_, Op::ConstBits(b)) if *b == expected)),
        "expected baked 10.0 constant in lowered main stmts"
    );
}

#[test]
fn refuses_infinite_loop_in_module_const_at_compile_time() {
    let mod_src = br#"
function spin(): i64 {
  let i: i64 = 0;
  while (true) {
    i = i + 1;
  }
  return i;
}
const INF: i64 = spin();
"#;
    let main_src = br#"
import loopmod;
print_line(loopmod.INF);
"#;
    let err = lower_source_with_mod("loopmod", mod_src, main_src).unwrap_err();
    assert_eq!(err.module.as_deref(), Some("loopmod"));
    assert_eq!(err.name, "INF");
    assert!(err.text().contains("step budget"));
}

#[test]
fn module_const_origin_refusal_formats_cleanly() {
    let origin = ModuleConstOrigin {
        module: Some("spec".to_owned()),
        name: "BAD".to_owned(),
        line: 4,
        column: 7,
    };
    let r = Refusal {
        module: origin.module,
        name: origin.name,
        line: origin.line,
        column: origin.column,
        reason: "division by zero".to_owned(),
    };
    assert!(r.text().contains("in module `spec`"));
    assert!(r.text().contains("`BAD`"));
}

#[test]
fn folds_module_consts_with_temp_globals_match_if_eq_and_large_strings() {
    let big = "a".repeat(300);
    let mod_src = format!(
        r#"
enum Mode {{ A, B }}
record Pair {{ x: i64, y: i64 }}

const P0: Pair = Pair {{ x: 1, y: 2 }};
const P1: Pair = Pair {{ x: 1, y: 2 }};
const MATCHED: i64 = match (Mode.A) {{
  Mode.A => {{ const t: i64 = 2; t + 1 }}
  Mode.B => 0,
}};
const PICKED: Pair = true ? P0 : Pair {{ x: 0, y: 0 }};
const SAME: bool = P0 == P1 and true and MATCHED > 0;
const BIG: string = "{big}";
const BIG_SAME: string = BIG + "";
const BIG_LEN: i64 = (BIG + "xyz").length;
const ARR: Pair[] = [
  true ? P0 : P1,
  match (Mode.B) {{ Mode.A => P0, Mode.B => P1 }},
];
"#
    );
    let main_src = br#"
import m;
print_line(m.MATCHED);
print_line(m.PICKED.y);
print_line(m.SAME);
print_line(m.BIG_SAME.length);
print_line(m.BIG_LEN);
print_line(m.ARR[1].y);
"#;
    let lowered = lower_source_with_mod("m", mod_src.as_bytes(), main_src).unwrap();
    assert!(
        lowered.stmts.iter().any(|s| matches!(s, Stmt::Def(_, Op::ConstBits(303)))),
        "BIG_LEN should fold to 303 even though intermediate string > 256 bytes"
    );
}

