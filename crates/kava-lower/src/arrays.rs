use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{BinOp, IntegerType};

use crate::{
    visit_stmts, ArrayGlobalId, ArrayRef, BoundsCheck, Cond, LowerArg, LowerProgram, Op, Stmt,
    ValueId, Var,
};

fn collect_escaping_handles_in_stmts(
    stmts: &[Stmt],
    handle_of: &mut BTreeMap<ValueId, BTreeSet<ArrayGlobalId>>,
    escaping: &mut BTreeSet<ArrayGlobalId>,
    grows: &mut BTreeSet<ArrayGlobalId>,
) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(v, Op::ArrayHandle(ArrayRef::Global(g))) => {
                handle_of.entry(*v).or_default().insert(*g);
            }
            Stmt::Def(_, Op::Call { args, .. })
            | Stmt::CallVoid { args, .. }
            | Stmt::CallMulti { args, .. } => {
                for arg in args {
                    if let LowerArg::ArrayHandle(v) = arg {
                        if let Some(gs) = handle_of.get(v) {
                            escaping.extend(gs.iter().copied());
                        }
                    }
                }
            }
            Stmt::ArrayPush {
                array: ArrayRef::Global(g),
                ..
            }
            | Stmt::ArrayPop {
                array: ArrayRef::Global(g),
                ..
            }
            | Stmt::ArrayClear {
                array: ArrayRef::Global(g),
                ..
            } => {
                grows.insert(*g);
            }
            Stmt::IfElse {
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
                ..
            } => {
                collect_escaping_handles_in_stmts(then_stmts, handle_of, escaping, grows);
                collect_escaping_handles_in_stmts(else_stmts, handle_of, escaping, grows);
                let mut merged = BTreeSet::new();
                if let Some(gs) = handle_of.get(then_result) {
                    merged.extend(gs.iter().copied());
                }
                if let Some(gs) = handle_of.get(else_result) {
                    merged.extend(gs.iter().copied());
                }
                if !merged.is_empty() {
                    handle_of.insert(*dst, merged);
                }
            }
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                collect_escaping_handles_in_stmts(then_stmts, handle_of, escaping, grows);
                collect_escaping_handles_in_stmts(else_stmts, handle_of, escaping, grows);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                collect_escaping_handles_in_stmts(cond_stmts, handle_of, escaping, grows);
                collect_escaping_handles_in_stmts(body, handle_of, escaping, grows);
            }
            Stmt::StoreVar(_, v) => {
                if let Some(gs) = handle_of.get(v) {
                    escaping.extend(gs.iter().copied());
                }
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush {
                array: ArrayRef::Param(_),
                ..
            }
            | Stmt::ArrayPop {
                array: ArrayRef::Param(_),
                ..
            }
            | Stmt::ArrayClear {
                array: ArrayRef::Param(_),
                ..
            }
            | Stmt::Expect { .. }
            | Stmt::Fail { .. }
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::Background { .. }
            | Stmt::Stroke { .. }
            | Stmt::Fill { .. }
            | Stmt::Circle { .. }
            | Stmt::Polygon { .. }
            | Stmt::Frame { .. } => {}
        }
    }
}

fn collect_nested_inits(stmts: &[Stmt], out: &mut BTreeSet<ArrayGlobalId>) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::InitArray { id, .. } = stmt {
            out.insert(*id);
        }
    });
}

/// Computes `(fixed_lens, escaping_globals)`:
/// - `fixed_lens`: global arrays initialized once by top-level `InitArray`,
///   never resized (`ArrayPush`, `ArrayPop`, `ArrayClear`), and never passed as
///   an `ArrayHandle` to any remaining call.
/// - `escaping_globals`: global arrays whose `ArrayHandle` reaches any remaining call.
fn analyze_global_arrays(
    program: &LowerProgram,
) -> (BTreeMap<ArrayGlobalId, usize>, BTreeSet<ArrayGlobalId>) {
    let mut init_lens: BTreeMap<ArrayGlobalId, usize> = BTreeMap::new();
    let mut multi_init: BTreeSet<ArrayGlobalId> = BTreeSet::new();
    for stmt in &program.stmts {
        match stmt {
            Stmt::InitArray { id, elements, .. } => {
                if init_lens.insert(*id, elements.len()).is_some() {
                    multi_init.insert(*id);
                }
            }
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            }
            | Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                collect_nested_inits(then_stmts, &mut multi_init);
                collect_nested_inits(else_stmts, &mut multi_init);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                collect_nested_inits(cond_stmts, &mut multi_init);
                collect_nested_inits(body, &mut multi_init);
            }
            Stmt::Def(_, _)
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Expect { .. }
            | Stmt::Fail { .. }
            | Stmt::StoreVar(_, _)
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::CallVoid { .. }
            | Stmt::CallMulti { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::Background { .. }
            | Stmt::Stroke { .. }
            | Stmt::Fill { .. }
            | Stmt::Circle { .. }
            | Stmt::Polygon { .. }
            | Stmt::Frame { .. } => {}
        }
    }
    for func in &program.funcs {
        collect_nested_inits(&func.body, &mut multi_init);
    }

    let mut escaping = BTreeSet::new();
    let mut grows = BTreeSet::new();
    let mut main_handles = BTreeMap::new();
    collect_escaping_handles_in_stmts(&program.stmts, &mut main_handles, &mut escaping, &mut grows);
    for func in &program.funcs {
        let mut handles = BTreeMap::new();
        collect_escaping_handles_in_stmts(&func.body, &mut handles, &mut escaping, &mut grows);
    }

    let fixed_lens = init_lens
        .into_iter()
        .filter(|(g, _)| !multi_init.contains(g) && !grows.contains(g) && !escaping.contains(g))
        .collect();
    (fixed_lens, escaping)
}

fn resolve(aliases: &BTreeMap<ValueId, ValueId>, mut v: ValueId) -> ValueId {
    while let Some(&next) = aliases.get(&v) {
        if next == v {
            break;
        }
        v = next;
    }
    v
}

fn rewrite_cond(cond: &mut Cond, aliases: &BTreeMap<ValueId, ValueId>) {
    match cond {
        Cond::Compare { left, right, .. } | Cond::StringEq { left, right, .. } => {
            *left = resolve(aliases, *left);
            *right = resolve(aliases, *right);
        }
    }
}

fn rewrite_args(args: &mut [LowerArg], aliases: &BTreeMap<ValueId, ValueId>) {
    for arg in args {
        match arg {
            LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) => *v = resolve(aliases, *v),
        }
    }
}

fn checked_const_binop(ty: IntegerType, op: BinOp, l: u64, r: u64) -> Option<u64> {
    if matches!(op, BinOp::Div | BinOp::Rem) {
        return None;
    }
    ty.eval_binary(op, l, r).ok()
}

#[derive(Default)]
struct Mutations {
    vars: BTreeSet<Var>,
    arrays: BTreeSet<ArrayGlobalId>,
    has_call: bool,
    writes_param_array: bool,
}

fn collect_mutations(stmts: &[Stmt], out: &mut Mutations) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::StoreVar(var, _) => {
            out.vars.insert(*var);
        }
        Stmt::ArraySet { array, .. }
        | Stmt::ArrayPush { array, .. }
        | Stmt::ArrayPop { array, .. }
        | Stmt::ArrayClear { array, .. } => match *array {
            ArrayRef::Global(g) => {
                out.arrays.insert(g);
            }
            ArrayRef::Param(_) => out.writes_param_array = true,
        },
        Stmt::Def(_, Op::Call { .. }) | Stmt::CallVoid { .. } | Stmt::CallMulti { .. } => {
            out.has_call = true;
        }
        Stmt::Def(_, _)
        | Stmt::InitArray { .. }
        | Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
        | Stmt::Expect { .. }
        | Stmt::Fail { .. }
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::Background { .. }
        | Stmt::Stroke { .. }
        | Stmt::Fill { .. }
        | Stmt::Circle { .. }
        | Stmt::Polygon { .. }
        | Stmt::Frame { .. } => {}
    });
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct ArrayElemKey {
    array: ArrayGlobalId,
    index: u64,
}

fn apply_mutations(
    muts: &Mutations,
    var_vals: &mut BTreeMap<Var, ValueId>,
    known_elems: &mut BTreeMap<ArrayElemKey, ValueId>,
) {
    for v in &muts.vars {
        var_vals.remove(v);
    }
    if muts.has_call {
        var_vals.retain(|v, _| matches!(v, Var::Local(_)));
        known_elems.clear();
    } else if muts.writes_param_array {
        known_elems.clear();
    } else if !muts.arrays.is_empty() {
        known_elems.retain(|k, _| !muts.arrays.contains(&k.array));
    }
}

struct BlockSimplifier<'a> {
    fixed_lens: &'a BTreeMap<ArrayGlobalId, usize>,
    aliases: &'a mut BTreeMap<ValueId, ValueId>,
    consts: &'a mut BTreeMap<ValueId, u64>,
}

impl BlockSimplifier<'_> {
    fn simplify_op(
        &mut self,
        v: ValueId,
        op: Op,
        var_vals: &mut BTreeMap<Var, ValueId>,
        known_elems: &mut BTreeMap<ArrayElemKey, ValueId>,
    ) -> Option<Stmt> {
        match op {
            Op::ConstBits(bits) => {
                self.consts.insert(v, bits);
                Some(Stmt::Def(v, Op::ConstBits(bits)))
            }
            Op::ConstString(idx) => Some(Stmt::Def(v, Op::ConstString(idx))),
            Op::StringConcat { left, right } => Some(Stmt::Def(
                v,
                Op::StringConcat {
                    left: resolve(self.aliases, left),
                    right: resolve(self.aliases, right),
                },
            )),
            Op::StringLen(s) => Some(Stmt::Def(v, Op::StringLen(resolve(self.aliases, s)))),
            Op::ToString { fmt, value } => Some(Stmt::Def(
                v,
                Op::ToString {
                    fmt,
                    value: resolve(self.aliases, value),
                },
            )),
            Op::LoadVar(var) => {
                if let Some(&src) = var_vals.get(&var) {
                    let root = resolve(self.aliases, src);
                    self.aliases.insert(v, root);
                    None
                } else {
                    Some(Stmt::Def(v, Op::LoadVar(var)))
                }
            }
            Op::Binary {
                op,
                ty,
                left,
                right,
                overflow,
            } => {
                let l = resolve(self.aliases, left);
                let r = resolve(self.aliases, right);
                if let (Some(&lc), Some(&rc)) = (self.consts.get(&l), self.consts.get(&r)) {
                    if let Some(res) = checked_const_binop(ty, op, lc, rc) {
                        self.consts.insert(v, res);
                        return Some(Stmt::Def(v, Op::ConstBits(res)));
                    }
                }
                let l_const = self.consts.get(&l).copied();
                let r_const = self.consts.get(&r).copied();
                let identity = match op {
                    BinOp::Add if r_const == Some(0) => Some(l),
                    BinOp::Add if l_const == Some(0) => Some(r),
                    BinOp::Sub if r_const == Some(0) => Some(l),
                    BinOp::Mul if r_const == Some(1) => Some(l),
                    BinOp::Mul if l_const == Some(1) => Some(r),
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem => None,
                };
                if let Some(id_val) = identity {
                    self.aliases.insert(v, id_val);
                    return None;
                }
                Some(Stmt::Def(
                    v,
                    Op::Binary {
                        op,
                        ty,
                        left: l,
                        right: r,
                        overflow,
                    },
                ))
            }
            Op::F64Binary { op, left, right } => Some(Stmt::Def(
                v,
                Op::F64Binary {
                    op,
                    left: resolve(self.aliases, left),
                    right: resolve(self.aliases, right),
                },
            )),
            Op::F64Negate(x) => Some(Stmt::Def(v, Op::F64Negate(resolve(self.aliases, x)))),
            Op::Sqrt(x) => Some(Stmt::Def(v, Op::Sqrt(resolve(self.aliases, x)))),
            Op::ToF64 { from, value } => Some(Stmt::Def(
                v,
                Op::ToF64 {
                    from,
                    value: resolve(self.aliases, value),
                },
            )),
            Op::RoundToI64 { rounding, value } => Some(Stmt::Def(
                v,
                Op::RoundToI64 {
                    rounding,
                    value: resolve(self.aliases, value),
                },
            )),
            Op::ArrayGet {
                array,
                elem_ty,
                index,
                mut bounds,
            } => {
                let idx = resolve(self.aliases, index);
                if let ArrayRef::Global(g) = array {
                    if let Some(&k) = self.consts.get(&idx) {
                        if self.fixed_lens.get(&g).is_some_and(|&len| {
                            (k as i64) >= 0 && usize::try_from(k).is_ok_and(|u| u < len)
                        }) {
                            bounds = BoundsCheck::Proven;
                            if let Some(&fwd) = known_elems.get(&ArrayElemKey { array: g, index: k }) {
                                let root = resolve(self.aliases, fwd);
                                self.aliases.insert(v, root);
                                return None;
                            }
                        }
                    }
                }
                Some(Stmt::Def(
                    v,
                    Op::ArrayGet {
                        array,
                        elem_ty,
                        index: idx,
                        bounds,
                    },
                ))
            }
            Op::ArrayLen(a) => Some(Stmt::Def(v, Op::ArrayLen(a))),
            Op::ArrayHandle(a) => Some(Stmt::Def(v, Op::ArrayHandle(a))),
            Op::Call { func, mut args } => {
                rewrite_args(&mut args, self.aliases);
                var_vals.retain(|var, _| matches!(var, Var::Local(_)));
                known_elems.clear();
                Some(Stmt::Def(v, Op::Call { func, args }))
            }
        }
    }

    fn simplify_array_set(
        &self,
        array: ArrayRef,
        elem_ty: kava_vocab::ScalarType,
        index: ValueId,
        value: ValueId,
        mut bounds: BoundsCheck,
        known_elems: &mut BTreeMap<ArrayElemKey, ValueId>,
    ) -> Stmt {
        let idx = resolve(self.aliases, index);
        let val = resolve(self.aliases, value);
        match array {
            ArrayRef::Global(g) => {
                if let Some(&k) = self.consts.get(&idx) {
                    if self.fixed_lens.get(&g).is_some_and(|&len| {
                        (k as i64) >= 0 && usize::try_from(k).is_ok_and(|u| u < len)
                    }) {
                        bounds = BoundsCheck::Proven;
                        known_elems.insert(ArrayElemKey { array: g, index: k }, val);
                    } else {
                        known_elems.retain(|key, _| key.array != g);
                    }
                } else {
                    known_elems.retain(|key, _| key.array != g);
                }
            }
            ArrayRef::Param(_) => known_elems.clear(),
        }
        Stmt::ArraySet {
            array,
            elem_ty,
            index: idx,
            value: val,
            bounds,
        }
    }

    fn simplify_block(
        &mut self,
        stmts: Vec<Stmt>,
        var_vals: &mut BTreeMap<Var, ValueId>,
        known_elems: &mut BTreeMap<ArrayElemKey, ValueId>,
    ) -> Vec<Stmt> {
        let mut out = Vec::with_capacity(stmts.len());
        for stmt in stmts {
            match stmt {
                Stmt::Def(v, op) => {
                    if let Some(s) = self.simplify_op(v, op, var_vals, known_elems) {
                        out.push(s);
                    }
                }
                Stmt::InitArray {
                    id,
                    elem_ty,
                    mut elements,
                } => {
                    for e in &mut elements {
                        *e = resolve(self.aliases, *e);
                    }
                    out.push(Stmt::InitArray {
                        id,
                        elem_ty,
                        elements,
                    });
                }
                Stmt::ArraySet {
                    array,
                    elem_ty,
                    index,
                    value,
                    bounds,
                } => out.push(self.simplify_array_set(
                    array,
                    elem_ty,
                    index,
                    value,
                    bounds,
                    known_elems,
                )),
                Stmt::ArrayPush {
                    array,
                    elem_ty,
                    value,
                } => {
                    let val = resolve(self.aliases, value);
                    match array {
                        ArrayRef::Global(g) => known_elems.retain(|key, _| key.array != g),
                        ArrayRef::Param(_) => known_elems.clear(),
                    }
                    out.push(Stmt::ArrayPush {
                        array,
                        elem_ty,
                        value: val,
                    });
                }
                Stmt::ArrayPop {
                    array,
                    elem_ty,
                    bounds,
                } => {
                    match array {
                        ArrayRef::Global(g) => known_elems.retain(|key, _| key.array != g),
                        ArrayRef::Param(_) => known_elems.clear(),
                    }
                    out.push(Stmt::ArrayPop {
                        array,
                        elem_ty,
                        bounds,
                    });
                }
                Stmt::ArrayClear { array, elem_ty } => {
                    match array {
                        ArrayRef::Global(g) => known_elems.retain(|key, _| key.array != g),
                        ArrayRef::Param(_) => known_elems.clear(),
                    }
                    out.push(Stmt::ArrayClear { array, elem_ty });
                }
                Stmt::IfElse {
                    mut cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    rewrite_cond(&mut cond, self.aliases);
                    let mut muts = Mutations::default();
                    collect_mutations(&then_stmts, &mut muts);
                    collect_mutations(&else_stmts, &mut muts);
                    let mut then_vars = var_vals.clone();
                    let mut then_elems = known_elems.clone();
                    let ts = self.simplify_block(then_stmts, &mut then_vars, &mut then_elems);
                    let tr = resolve(self.aliases, then_result);
                    let mut else_vars = var_vals.clone();
                    let mut else_elems = known_elems.clone();
                    let es = self.simplify_block(else_stmts, &mut else_vars, &mut else_elems);
                    let er = resolve(self.aliases, else_result);
                    apply_mutations(&muts, var_vals, known_elems);
                    out.push(Stmt::IfElse {
                        cond,
                        then_stmts: ts,
                        then_result: tr,
                        else_stmts: es,
                        else_result: er,
                        dst,
                    });
                }
                Stmt::IfStmt {
                    mut cond,
                    then_stmts,
                    else_stmts,
                } => {
                    rewrite_cond(&mut cond, self.aliases);
                    let mut muts = Mutations::default();
                    collect_mutations(&then_stmts, &mut muts);
                    collect_mutations(&else_stmts, &mut muts);
                    let mut then_vars = var_vals.clone();
                    let mut then_elems = known_elems.clone();
                    let ts = self.simplify_block(then_stmts, &mut then_vars, &mut then_elems);
                    let mut else_vars = var_vals.clone();
                    let mut else_elems = known_elems.clone();
                    let es = self.simplify_block(else_stmts, &mut else_vars, &mut else_elems);
                    apply_mutations(&muts, var_vals, known_elems);
                    out.push(Stmt::IfStmt {
                        cond,
                        then_stmts: ts,
                        else_stmts: es,
                    });
                }
                Stmt::While {
                    cond_stmts,
                    mut cond,
                    body,
                    facts,
                } => {
                    let mut muts = Mutations::default();
                    collect_mutations(&cond_stmts, &mut muts);
                    collect_mutations(&body, &mut muts);
                    apply_mutations(&muts, var_vals, known_elems);
                    let mut loop_vars = var_vals.clone();
                    let mut loop_elems = known_elems.clone();
                    let cs = self.simplify_block(cond_stmts, &mut loop_vars, &mut loop_elems);
                    rewrite_cond(&mut cond, self.aliases);
                    let bs = self.simplify_block(body, &mut loop_vars, &mut loop_elems);
                    out.push(Stmt::While {
                        cond_stmts: cs,
                        cond,
                        body: bs,
                        facts,
                    });
                }
                Stmt::Expect {
                    rel,
                    fmt,
                    left,
                    right,
                    line,
                    column,
                } => out.push(Stmt::Expect {
                    rel,
                    fmt,
                    left: resolve(self.aliases, left),
                    right: resolve(self.aliases, right),
                    line,
                    column,
                }),
                Stmt::Fail {
                    kind,
                    msg,
                    line,
                    column,
                } => out.push(Stmt::Fail {
                    kind,
                    msg: resolve(self.aliases, msg),
                    line,
                    column,
                }),
                Stmt::StoreVar(var, val) => {
                    let resolved = resolve(self.aliases, val);
                    var_vals.insert(var, resolved);
                    out.push(Stmt::StoreVar(var, resolved));
                }
                Stmt::Return(vals) => out.push(Stmt::Return(
                    vals.into_iter().map(|v| resolve(self.aliases, v)).collect(),
                )),
                Stmt::Break | Stmt::Continue => {
                    var_vals.clear();
                    known_elems.clear();
                    out.push(stmt);
                }
                Stmt::CallVoid { func, mut args } => {
                    rewrite_args(&mut args, self.aliases);
                    var_vals.retain(|var, _| matches!(var, Var::Local(_)));
                    known_elems.clear();
                    out.push(Stmt::CallVoid { func, args });
                }
                Stmt::CallMulti {
                    dsts,
                    func,
                    mut args,
                } => {
                    rewrite_args(&mut args, self.aliases);
                    var_vals.retain(|var, _| matches!(var, Var::Local(_)));
                    known_elems.clear();
                    out.push(Stmt::CallMulti { dsts, func, args });
                }
                Stmt::Print {
                    fmt,
                    value,
                    newline,
                } => out.push(Stmt::Print {
                    fmt,
                    value: resolve(self.aliases, value),
                    newline,
                }),
                Stmt::Line { x1, y1, x2, y2 } => out.push(Stmt::Line {
                    x1: resolve(self.aliases, x1),
                    y1: resolve(self.aliases, y1),
                    x2: resolve(self.aliases, x2),
                    y2: resolve(self.aliases, y2),
                }),
                Stmt::Background { color } => out.push(Stmt::Background {
                    color: resolve(self.aliases, color),
                }),
                Stmt::Stroke { color, width } => out.push(Stmt::Stroke {
                    color: resolve(self.aliases, color),
                    width: resolve(self.aliases, width),
                }),
                Stmt::Fill { color } => out.push(Stmt::Fill {
                    color: resolve(self.aliases, color),
                }),
                Stmt::Circle { cx, cy, r } => out.push(Stmt::Circle {
                    cx: resolve(self.aliases, cx),
                    cy: resolve(self.aliases, cy),
                    r: resolve(self.aliases, r),
                }),
                Stmt::Polygon { xs, ys } => out.push(Stmt::Polygon { xs, ys }),
                Stmt::Frame { ms } => out.push(Stmt::Frame {
                    ms: resolve(self.aliases, ms),
                }),
            }
        }
        out
    }
}

fn collect_read_globals(stmts: &[Stmt], reads: &mut BTreeSet<ArrayGlobalId>) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::Def(
            _,
            Op::ArrayGet {
                array: ArrayRef::Global(g),
                ..
            },
        ) = stmt
        {
            reads.insert(*g);
        } else if let Stmt::Polygon { xs, ys } = stmt {
            if let ArrayRef::Global(g) = xs {
                reads.insert(*g);
            }
            if let ArrayRef::Global(g) = ys {
                reads.insert(*g);
            }
        }
    });
}

fn drop_write_only_sets(stmts: &mut Vec<Stmt>, readable: &BTreeSet<ArrayGlobalId>) {
    stmts.retain_mut(|stmt| match stmt {
        Stmt::ArraySet {
            array: ArrayRef::Global(g),
            bounds: BoundsCheck::Proven,
            ..
        } if !readable.contains(g) => false,
        Stmt::IfElse {
            then_stmts,
            else_stmts,
            ..
        }
        | Stmt::IfStmt {
            then_stmts,
            else_stmts,
            ..
        } => {
            drop_write_only_sets(then_stmts, readable);
            drop_write_only_sets(else_stmts, readable);
            true
        }
        Stmt::While {
            cond_stmts, body, ..
        } => {
            drop_write_only_sets(cond_stmts, readable);
            drop_write_only_sets(body, readable);
            true
        }
        Stmt::Def(_, _)
        | Stmt::InitArray { .. }
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::Expect { .. }
        | Stmt::Fail { .. }
        | Stmt::StoreVar(_, _)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::CallVoid { .. }
        | Stmt::CallMulti { .. }
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::Background { .. }
        | Stmt::Stroke { .. }
        | Stmt::Fill { .. }
        | Stmt::Circle { .. }
        | Stmt::Polygon { .. }
        | Stmt::Frame { .. } => true,
    });
}

/// Simplifies straight-line scalar/constant arithmetic, proves constant-index
/// bounds on non-growing global arrays, forwards straight-line stores to loads
/// on those arrays, and drops proven-in-bounds writes to never-read global arrays.
pub(crate) fn optimize_fixed_arrays(program: &mut LowerProgram) {
    let (fixed_lens, escaping) = analyze_global_arrays(program);

    for func in &mut program.funcs {
        let mut aliases = BTreeMap::new();
        let mut consts = BTreeMap::new();
        let mut var_vals = BTreeMap::new();
        let mut known_elems = BTreeMap::new();
        let body = std::mem::take(&mut func.body);
        let mut simplifier = BlockSimplifier {
            fixed_lens: &fixed_lens,
            aliases: &mut aliases,
            consts: &mut consts,
        };
        func.body = simplifier.simplify_block(body, &mut var_vals, &mut known_elems);
    }

    let mut aliases = BTreeMap::new();
    let mut consts = BTreeMap::new();
    let mut var_vals = BTreeMap::new();
    let mut known_elems = BTreeMap::new();
    let stmts = std::mem::take(&mut program.stmts);
    let mut simplifier = BlockSimplifier {
        fixed_lens: &fixed_lens,
        aliases: &mut aliases,
        consts: &mut consts,
    };
    program.stmts = simplifier.simplify_block(stmts, &mut var_vals, &mut known_elems);

    let mut readable = escaping;
    collect_read_globals(&program.stmts, &mut readable);
    for func in &program.funcs {
        collect_read_globals(&func.body, &mut readable);
    }
    for func in &mut program.funcs {
        drop_write_only_sets(&mut func.body, &readable);
    }
    drop_write_only_sets(&mut program.stmts, &readable);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LocalId, LowerFunc, OverflowCheck};
    use kava_vocab::{F64Op, Id, ScalarType};

    #[test]
    fn forwards_fixed_scratch_stores_and_drops_dead_writes() {
        let scratch = ArrayGlobalId::from_index(0);
        let f64_ty = ScalarType::F64;
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let v0 = ValueId::from_index(0);
        let v1 = ValueId::from_index(1);
        let v2 = ValueId::from_index(2);
        let v3 = ValueId::from_index(3);
        let v4 = ValueId::from_index(4);
        let v5 = ValueId::from_index(5);
        let v6 = ValueId::from_index(6);

        // func 0: scratch[0] = x; scratch[0 + 1] = x; return scratch[0] + scratch[1];
        let x_local = LocalId::from_index(0);
        let f0 = LowerFunc {
            params: vec![crate::ParamSlot::Scalar(x_local)],
            local_types: vec![f64_ty],
            array_param_count: 0,
            ret_tys: vec![f64_ty],
            value_types: vec![f64_ty, i64_ty, i64_ty, i64_ty, f64_ty, f64_ty, f64_ty],
            body: vec![
                Stmt::Def(v0, Op::LoadVar(Var::Local(x_local))),
                Stmt::Def(v1, Op::ConstBits(0)),
                Stmt::ArraySet {
                    array: ArrayRef::Global(scratch),
                    elem_ty: f64_ty,
                    index: v1,
                    value: v0,
                    bounds: BoundsCheck::Checked,
                },
                Stmt::Def(v2, Op::ConstBits(1)),
                Stmt::Def(
                    v3,
                    Op::Binary {
                        op: BinOp::Add,
                        ty: IntegerType::I64,
                        left: v1,
                        right: v2,
                        overflow: OverflowCheck::Checked,
                    },
                ),
                Stmt::ArraySet {
                    array: ArrayRef::Global(scratch),
                    elem_ty: f64_ty,
                    index: v3,
                    value: v0,
                    bounds: BoundsCheck::Checked,
                },
                Stmt::Def(
                    v4,
                    Op::ArrayGet {
                        array: ArrayRef::Global(scratch),
                        elem_ty: f64_ty,
                        index: v1,
                        bounds: BoundsCheck::Checked,
                    },
                ),
                Stmt::Def(
                    v5,
                    Op::ArrayGet {
                        array: ArrayRef::Global(scratch),
                        elem_ty: f64_ty,
                        index: v2,
                        bounds: BoundsCheck::Checked,
                    },
                ),
                Stmt::Def(
                    v6,
                    Op::F64Binary {
                        op: F64Op::Add,
                        left: v4,
                        right: v5,
                    },
                ),
                Stmt::Return(vec![v6]),
            ],
        };
        let m0 = ValueId::from_index(0);
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 1,
            funcs: vec![f0],
            main_value_types: vec![f64_ty],
            stmts: vec![
                Stmt::Def(m0, Op::ConstBits(0)),
                Stmt::InitArray {
                    id: scratch,
                    elem_ty: f64_ty,
                    elements: vec![m0, m0],
                },
            ],
        };
        optimize_fixed_arrays(&mut prog);
        // Both ArrayGets forwarded to v0, and both write-only ArraySets dropped!
        assert!(prog.funcs[0]
            .body
            .iter()
            .all(|s| !matches!(s, Stmt::ArraySet { .. } | Stmt::Def(_, Op::ArrayGet { .. }))));
        assert!(prog.funcs[0].body.iter().any(|s| matches!(
            s,
            Stmt::Def(
                v,
                Op::F64Binary {
                    op: F64Op::Add,
                    left,
                    right,
                }
            ) if *v == v6 && *left == v0 && *right == v0
        )));
    }
}
