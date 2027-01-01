use super::*;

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

    let err = check_with(
        b"import geom { Frame3 };\nspace World;\nspace Truck;\nconst f: Frame3<World> = Frame3<Truck> { origin: Point3<Truck> { x: 0.0, y: 0.0, z: 0.0 }, fwd: Vec3<Truck> { x: 1.0, y: 0.0, z: 0.0 }, up: Vec3<Truck> { x: 0.0, y: 1.0, z: 0.0 } };\nprint_line(f.origin.x);\n",
        &[("geom", geom_mod)],
    )
    .unwrap_err();
    assert!(matches!(err, Refusal::TypeMismatch { .. }));
    assert!(err.text().contains("Frame3<World>"));
    assert!(err.text().contains("Frame3<Truck>"));

    assert!(matches!(
        check_with(
            b"space World;\nspace Truck;\nfunction dist<space S>(a: Point3<S>, b: Point3<S>): f64 { return (a - b).length; }\nconst pw: Point3<World> = Point3<World> { x: 0.0, y: 0.0, z: 0.0 };\nconst pt: Point3<Truck> = Point3<Truck> { x: 1.0, y: 0.0, z: 0.0 };\nprint_line(dist(pw, pt));\n",
            &[],
        ),
        Err(Refusal::TypeMismatch { .. })
    ));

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
    assert!(matches!(
        check_with(
            b"import geom { fwd3 };\nspace World;\nconst v: Vec3<World> = fwd3(0.0);\nprint_line(v.x);\n",
            &[("geom", geom_mod)],
        ),
        Err(Refusal::CannotInferSpace { space_param, .. }) if space_param == "S"
    ));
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
    assert!(matches!(
        check_with(b"record Loop<space S> { next: Loop<S> }\nprint_line(1);\n", &[]),
        Err(Refusal::CyclicRecord { name, .. }) if name == "Loop"
    ));
    assert!(matches!(
        check_with(b"record Bad<space S> { x: Missing }\nprint_line(1);\n", &[]),
        Err(Refusal::UnknownType { name, .. }) if name == "Missing"
    ));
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
    assert!(matches!(
        check_with(b"record S<space S> { p: Point3<S> }\nprint_line(1);\n", &[]),
        Err(Refusal::DuplicateName { name, .. }) if name == "S"
    ));
    assert!(matches!(
        check_with(b"function f<space f>(p: Point3<f>): f64 { return p.x; }\nprint_line(1);\n", &[]),
        Err(Refusal::DuplicateName { name, .. }) if name == "f"
    ));
    assert!(matches!(
        check_with(b"function bad<space S>(x: Missing): void {}\nprint_line(1);\n", &[]),
        Err(Refusal::UnknownType { name, .. }) if name == "Missing"
    ));
    assert!(matches!(
        check_with(b"function bad<space S>(S: f64): void {}\nprint_line(1);\n", &[]),
        Err(Refusal::DuplicateName { name, .. }) if name == "S"
    ));
    assert!(matches!(
        check_with(
            b"import geom;\nspace Custom(u, v, w);\nconst p: Point3<Custom> = Point3<Custom> { u: 1.0, v: 2.0, w: 3.0 };\ngeom.log_pt(p);\n",
            &[("geom", geom_mod)],
        ),
        Err(Refusal::InModule { module, .. }) if module == "geom"
    ));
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

#[test]
fn checks_record_methods_and_refusals() {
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

    let rig_mod: &[u8] = b"\
record Cam { focal: f64 }
methods Cam {
  function _bias(self): f64 { return self.focal + 1.0; }
  function scale(self, k: f64): f64 { return self._bias() * sin(k); }
  function zoom(self, k: f64): Cam { return Cam { focal: self.focal * k }; }
  function show(self): void { print_line(self.focal); }
}
const DEFAULT_CAM: Cam = Cam { focal: 10.0 };
record Frame3<space S> { origin: Point3<S>, fwd: Vec3<S> }
methods Frame3<space S> {
  function _step(self, d: f64): Vec3<S> { return self.fwd * d; }
  function at(self, d: f64): Point3<S> { return self.origin + self._step(d); }
  function shift(self, d: f64): Frame3<S> { return Frame3<S> { ...self, origin: self.at(d) }; }
  function show(self): void { print_line(self.origin.x); }
}
";
    assert!(check_with(
        b"\
import rig as r;
import rig { Cam, Frame3 };
space World;
space Truck;
record Scene { cam: Cam }
function make_cam(): Cam { return Cam { focal: 5.0 }; }
const sc: Scene = Scene { cam: r.DEFAULT_CAM };
const cams: Cam[] = [sc.cam];
const a: f64 = sc.cam.scale(0.5);
const b: f64 = r.DEFAULT_CAM.zoom(2.0).scale(0.5);
const c: f64 = cams[0].scale(0.5);
const fw: Frame3<World> = Frame3<World> {
  origin: Point3<World> { x: 1.0, y: 0.0, z: 0.0 },
  fwd: Vec3<World> { x: 1.0, y: 0.0, z: 0.0 },
};
const ft: Frame3<Truck> = Frame3<Truck> {
  origin: Point3<Truck> { x: 2.0, y: 0.0, z: 0.0 },
  fwd: Vec3<Truck> { x: 0.0, y: 1.0, z: 0.0 },
};
const pw: Point3<World> = fw.shift(2.0).at(3.0);
const pt: Point3<Truck> = ft.at(4.0);
sc.cam.show();
r.DEFAULT_CAM.show();
cams[0].show();
make_cam().show();
fw.shift(1.0).show();
print_line(a + b + c + pw.x + pt.y);
",
        &[("rig", rig_mod)],
    )
    .is_ok());

    assert!(matches!(
        check_with(
            b"import rig { Cam };\nmethods Cam { function extra(self): f64 { return self.focal; } }\nprint_line(1);\n",
            &[("rig", rig_mod)],
        ),
        Err(Refusal::ForeignMethods { record_name, .. }) if record_name == "Cam"
    ));
    assert!(matches!(
        check_with(
            b"import rig { Frame3 };\nmethods Frame3<space S> { function extra(self): f64 { return self.origin.x; } }\nprint_line(1);\n",
            &[("rig", rig_mod)],
        ),
        Err(Refusal::ForeignMethods { record_name, .. }) if record_name == "Frame3"
    ));
    assert!(matches!(
        check_with(
            b"import rig;\nprint_line(rig.DEFAULT_CAM._bias());\n",
            &[("rig", rig_mod)],
        ),
        Err(Refusal::PrivateMethod { module, method, .. }) if module == "rig" && method == "_bias"
    ));
    assert!(matches!(
        check_with(
            b"import rig { Frame3 };\nspace World;\nconst f: Frame3<World> = Frame3<World> { origin: Point3<World> { x: 0.0, y: 0.0, z: 0.0 }, fwd: Vec3<World> { x: 1.0, y: 0.0, z: 0.0 } };\nconst v: Vec3<World> = f._step(1.0);\nprint_line(v.x);\n",
            &[("rig", rig_mod)],
        ),
        Err(Refusal::PrivateMethod { module, method, .. }) if module == "rig" && method == "_step"
    ));
    assert!(matches!(
        check_with(
            b"record P { x: f64 }\nmethods P { function x(self): f64 { return self.x; } }\nprint_line(1);\n",
            &[],
        ),
        Err(Refusal::MethodCollidesWithField { record_name, name, .. }) if record_name == "P" && name == "x"
    ));
    assert!(matches!(
        check_with(
            b"record P { x: f64 }\nmethods P { function f(self): f64 { return self.x; } }\nmethods P { function f(self): f64 { return self.x; } }\nprint_line(1);\n",
            &[],
        ),
        Err(Refusal::DuplicateMethod { record_name, method, .. }) if record_name == "P" && method == "f"
    ));
    assert!(matches!(
        check_with(
            b"import rig;\nprint_line(rig.DEFAULT_CAM.missing());\n",
            &[("rig", rig_mod)],
        ),
        Err(Refusal::UnknownMethod { method, .. }) if method == "missing"
    ));
    assert!(matches!(
        check_with(
            b"import rig;\nprint_line(rig.DEFAULT_CAM.scale(1.0, 2.0));\n",
            &[("rig", rig_mod)],
        ),
        Err(Refusal::WrongArgumentCount { expected: 1, found: 2, .. })
    ));
    assert!(matches!(
        check_with(
            b"import rig;\nconst x: f64 = rig.DEFAULT_CAM.show();\nprint_line(x);\n",
            &[("rig", rig_mod)],
        ),
        Err(Refusal::VoidAsValue { .. })
    ));
    assert!(matches!(
        check_with(
            b"import rig;\nrig.DEFAULT_CAM.scale(1.0);\n",
            &[("rig", rig_mod)],
        ),
        Err(Refusal::NonVoidAsStatement { .. })
    ));
    assert!(matches!(
        check_with(b"print_line((1 + 2).foo());\n", &[]),
        Err(Refusal::MethodOnNonRecord { method, .. }) if method == "foo"
    ));
    assert!(matches!(
        check_with(
            b"record C { n: i64 }\nmethods C {\n  function rec(self, k: i64): i64 {\n    const tmp: i64[] = [k];\n    if (k <= 0) { return tmp[0]; }\n    return self.rec(k - 1);\n  }\n}\nconst c: C = C { n: 1 };\nprint_line(c.rec(2));\n",
            &[],
        ),
        Err(Refusal::LocalArrayInRecursiveFunc { .. })
    ));

    // Record methods named `push`/`pop`/`clear` (statement, multi-arg, chained), trailing param comma,
    // generic free-fn chained void method call, and module array element void method call.
    let extra_mod: &[u8] = b"\
record Stack { top: i64 }
methods Stack {
  function push(self, a: i64, b: i64,): Stack { return Stack { top: self.top + a + b }; }
  function clear(self): void { print_line(self.top); }
}
const STACKS: Stack[] = [Stack { top: 3 }];
const SCALAR: f64 = 1.0;
";
    assert!(check_with(
        b"\
import extra;
import extra { Stack };
space World;
record Frame<space S> { origin: Point3<S> }
methods Frame<space S> {
  function show(self): void { print_line(self.origin.x); }
}
function mk<space S>(): Frame<S> { return Frame<S> { origin: Point3<S> { x: 1.0, y: 0.0, z: 0.0 } }; }
const s: Stack = Stack { top: 1 };
s.push(2, 3).clear();
s.clear();
extra.STACKS[0].clear();
mk<World>().show();
",
        &[("extra", extra_mod)],
    )
    .is_ok());

    assert!(matches!(
        check_with(b"import extra;\nprint_line(extra.SCALAR.foo());\n", &[("extra", extra_mod)]),
        Err(Refusal::MethodOnNonRecord { method, .. }) if method == "foo"
    ));
}
