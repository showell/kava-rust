use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{Id, ScalarType, DEPTH_LIMIT};

use crate::ir::visit_stmts;
use crate::{
    ArrayRef, Cond, FuncId, LocalId, LoopFacts, LowerArg, LowerFunc, LowerProgram, Op, ParamSlot,
    Stmt, ValueId, Var,
};

const MAX_CALLEE_STMTS: usize = 300;
const MAX_CALLER_STMTS: usize = 2500;

fn stmt_count(stmts: &[Stmt]) -> usize {
    let mut n = 0;
    visit_stmts(stmts, &mut |_| n += 1);
    n
}

fn collect_calls(stmts: &[Stmt], out: &mut BTreeSet<FuncId>) {
    visit_stmts(stmts, &mut |s| match s {
        Stmt::Def(_, Op::Call { func, .. })
        | Stmt::CallVoid { func, .. }
        | Stmt::CallMulti { func, .. } => {
            out.insert(*func);
        }
        Stmt::Def(_, _)
        | Stmt::InitArray { .. }
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
        | Stmt::Expect { .. }
        | Stmt::StoreVar(_, _)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::Background { .. }
        | Stmt::Stroke { .. }
        | Stmt::Fill { .. }
        | Stmt::Circle { .. }
        | Stmt::Polygon { .. } => {}
    });
}

fn contains_return(stmts: &[Stmt]) -> bool {
    let mut found = false;
    visit_stmts(stmts, &mut |s| {
        if matches!(s, Stmt::Return(_)) {
            found = true;
        }
    });
    found
}

/// Returns `true` if every path through `stmts` terminates in a `Stmt::Return`.
fn always_returns_in_block(stmts: &[Stmt]) -> bool {
    for s in stmts {
        match s {
            Stmt::Return(_) => return true,
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } if always_returns_in_block(then_stmts) && always_returns_in_block(else_stmts) => {
                return true;
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::IfElse { .. }
            | Stmt::IfStmt { .. }
            | Stmt::While { .. }
            | Stmt::Expect { .. }
            | Stmt::StoreVar(_, _)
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
            | Stmt::Polygon { .. } => {}
        }
    }
    false
}

/// Returns `true` if `stmts` can be inlined via structured return-to-local
/// lowering: no `Return` inside `While`/`IfElse`, every `Return` matches
/// `expected_ret_len`, and every `IfStmt` branch that contains a `Return`
/// always returns on that branch so trailing statements fold cleanly into the
/// non-returning branch.
fn can_inline_branch_returns(stmts: &[Stmt], expected_ret_len: usize) -> bool {
    if !contains_return(stmts) {
        return expected_ret_len == 0;
    }
    for (i, s) in stmts.iter().enumerate() {
        match s {
            Stmt::Return(vals) => {
                return i + 1 == stmts.len() && vals.len() == expected_ret_len;
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                if contains_return(cond_stmts) || contains_return(body) {
                    return false;
                }
            }
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            } => {
                if contains_return(then_stmts) || contains_return(else_stmts) {
                    return false;
                }
            }
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                let then_has = contains_return(then_stmts);
                let else_has = contains_return(else_stmts);
                match (then_has, else_has) {
                    (false, false) => {}
                    (true, true) => {
                        return i + 1 == stmts.len()
                            && always_returns_in_block(then_stmts)
                            && always_returns_in_block(else_stmts)
                            && can_inline_branch_returns(then_stmts, expected_ret_len)
                            && can_inline_branch_returns(else_stmts, expected_ret_len);
                    }
                    (true, false) => {
                        return always_returns_in_block(then_stmts)
                            && can_inline_branch_returns(then_stmts, expected_ret_len)
                            && can_inline_branch_returns(&stmts[i + 1..], expected_ret_len);
                    }
                    (false, true) => {
                        return always_returns_in_block(else_stmts)
                            && can_inline_branch_returns(else_stmts, expected_ret_len)
                            && can_inline_branch_returns(&stmts[i + 1..], expected_ret_len);
                    }
                }
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Expect { .. }
            | Stmt::StoreVar(_, _)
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
            | Stmt::Polygon { .. } => {}
        }
    }
    false
}

/// Returns `Some(ret_vals)` if `func` has no early returns inside control flow
/// and at most one `Stmt::Return` as its final top-level statement.
fn single_tail_return(func: &LowerFunc) -> Option<Vec<ValueId>> {
    let returns_value = !func.ret_tys.is_empty();
    if func.body.is_empty() {
        return (!returns_value).then_some(Vec::new());
    }
    let last_idx = func.body.len() - 1;
    if contains_return(&func.body[..last_idx]) {
        return None;
    }
    match &func.body[last_idx] {
        Stmt::Return(vals) if vals.len() == func.ret_tys.len() => Some(vals.clone()),
        Stmt::Return(_) => None,
        last if !returns_value && !contains_return(std::slice::from_ref(last)) => Some(Vec::new()),
        _ => None,
    }
}

fn reachable_from(start: FuncId, adj: &[BTreeSet<FuncId>]) -> Vec<bool> {
    let mut seen = vec![false; adj.len()];
    let mut stack: Vec<FuncId> = adj[start.index()].iter().copied().collect();
    while let Some(cur) = stack.pop() {
        if !seen[cur.index()] {
            seen[cur.index()] = true;
            for &next in &adj[cur.index()] {
                if !seen[next.index()] {
                    stack.push(next);
                }
            }
        }
    }
    seen
}

struct Remap<'a> {
    val_map: &'a [ValueId],
    local_map: &'a [LocalId],
    arr_map: &'a [ArrayRef],
}

impl Remap<'_> {
    fn val(&self, v: ValueId) -> ValueId {
        self.val_map[v.index()]
    }

    fn var(&self, var: Var) -> Var {
        match var {
            Var::Global(g) => Var::Global(g),
            Var::Local(l) => Var::Local(self.local_map[l.index()]),
        }
    }

    fn arr(&self, a: ArrayRef) -> ArrayRef {
        match a {
            ArrayRef::Global(g) => ArrayRef::Global(g),
            ArrayRef::Param(p) => self.arr_map[p.index()],
        }
    }

    fn arg(&self, a: &LowerArg) -> LowerArg {
        match *a {
            LowerArg::Scalar(v) => LowerArg::Scalar(self.val(v)),
            LowerArg::ArrayHandle(v) => LowerArg::ArrayHandle(self.val(v)),
        }
    }

    fn cond(&self, c: &Cond) -> Cond {
        match *c {
            Cond::Compare {
                rel,
                ty,
                left,
                right,
            } => Cond::Compare {
                rel,
                ty,
                left: self.val(left),
                right: self.val(right),
            },
            Cond::StringEq { equal, left, right } => Cond::StringEq {
                equal,
                left: self.val(left),
                right: self.val(right),
            },
        }
    }

    fn op(&self, op: &Op) -> Op {
        match op {
            Op::ConstBits(b) => Op::ConstBits(*b),
            Op::ConstString(idx) => Op::ConstString(*idx),
            Op::StringConcat { left, right } => Op::StringConcat {
                left: self.val(*left),
                right: self.val(*right),
            },
            Op::StringLen(s) => Op::StringLen(self.val(*s)),
            Op::ToString { fmt, value } => Op::ToString {
                fmt: *fmt,
                value: self.val(*value),
            },
            Op::LoadVar(v) => Op::LoadVar(self.var(*v)),
            Op::Binary {
                op,
                ty,
                left,
                right,
                overflow,
            } => Op::Binary {
                op: *op,
                ty: *ty,
                left: self.val(*left),
                right: self.val(*right),
                overflow: *overflow,
            },
            Op::F64Binary { op, left, right } => Op::F64Binary {
                op: *op,
                left: self.val(*left),
                right: self.val(*right),
            },
            Op::F64Negate(v) => Op::F64Negate(self.val(*v)),
            Op::Sqrt(v) => Op::Sqrt(self.val(*v)),
            Op::ToF64 { from, value } => Op::ToF64 {
                from: *from,
                value: self.val(*value),
            },
            Op::RoundToI64 { rounding, value } => Op::RoundToI64 {
                rounding: *rounding,
                value: self.val(*value),
            },
            Op::ArrayGet {
                array,
                elem_ty,
                index,
                bounds,
            } => Op::ArrayGet {
                array: self.arr(*array),
                elem_ty: *elem_ty,
                index: self.val(*index),
                bounds: *bounds,
            },
            Op::ArrayLen(a) => Op::ArrayLen(self.arr(*a)),
            Op::ArrayHandle(a) => Op::ArrayHandle(self.arr(*a)),
            Op::Call { func, args } => Op::Call {
                func: *func,
                args: args.iter().map(|a| self.arg(a)).collect(),
            },
        }
    }

    fn stmts(&self, stmts: &[Stmt], out: &mut Vec<Stmt>) {
        for s in stmts {
            match s {
                Stmt::Def(v, op) => out.push(Stmt::Def(self.val(*v), self.op(op))),
                Stmt::InitArray {
                    id,
                    elem_ty,
                    elements,
                } => out.push(Stmt::InitArray {
                    id: *id,
                    elem_ty: *elem_ty,
                    elements: elements.iter().map(|&v| self.val(v)).collect(),
                }),
                Stmt::ArraySet {
                    array,
                    elem_ty,
                    index,
                    value,
                    bounds,
                } => out.push(Stmt::ArraySet {
                    array: self.arr(*array),
                    elem_ty: *elem_ty,
                    index: self.val(*index),
                    value: self.val(*value),
                    bounds: *bounds,
                }),
                Stmt::ArrayPush {
                    array,
                    elem_ty,
                    value,
                } => out.push(Stmt::ArrayPush {
                    array: self.arr(*array),
                    elem_ty: *elem_ty,
                    value: self.val(*value),
                }),
                Stmt::ArrayPop {
                    array,
                    elem_ty,
                    bounds,
                } => out.push(Stmt::ArrayPop {
                    array: self.arr(*array),
                    elem_ty: *elem_ty,
                    bounds: *bounds,
                }),
                Stmt::ArrayClear { array, elem_ty } => out.push(Stmt::ArrayClear {
                    array: self.arr(*array),
                    elem_ty: *elem_ty,
                }),
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    let mut ts = Vec::with_capacity(then_stmts.len());
                    self.stmts(then_stmts, &mut ts);
                    let mut es = Vec::with_capacity(else_stmts.len());
                    self.stmts(else_stmts, &mut es);
                    out.push(Stmt::IfElse {
                        cond: self.cond(cond),
                        then_stmts: ts,
                        then_result: self.val(*then_result),
                        else_stmts: es,
                        else_result: self.val(*else_result),
                        dst: self.val(*dst),
                    });
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    let mut ts = Vec::with_capacity(then_stmts.len());
                    self.stmts(then_stmts, &mut ts);
                    let mut es = Vec::with_capacity(else_stmts.len());
                    self.stmts(else_stmts, &mut es);
                    out.push(Stmt::IfStmt {
                        cond: self.cond(cond),
                        then_stmts: ts,
                        else_stmts: es,
                    });
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    facts: _,
                } => {
                    let mut cs = Vec::with_capacity(cond_stmts.len());
                    self.stmts(cond_stmts, &mut cs);
                    let mut bs = Vec::with_capacity(body.len());
                    self.stmts(body, &mut bs);
                    out.push(Stmt::While {
                        cond_stmts: cs,
                        cond: self.cond(cond),
                        body: bs,
                        facts: LoopFacts::empty(),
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
                    rel: *rel,
                    fmt: *fmt,
                    left: self.val(*left),
                    right: self.val(*right),
                    line: *line,
                    column: *column,
                }),
                Stmt::StoreVar(var, v) => out.push(Stmt::StoreVar(self.var(*var), self.val(*v))),
                Stmt::Return(_) => {}
                Stmt::Break => out.push(Stmt::Break),
                Stmt::Continue => out.push(Stmt::Continue),
                Stmt::CallVoid { func, args } => out.push(Stmt::CallVoid {
                    func: *func,
                    args: args.iter().map(|a| self.arg(a)).collect(),
                }),
                Stmt::CallMulti { dsts, func, args } => out.push(Stmt::CallMulti {
                    dsts: dsts.iter().map(|&v| self.val(v)).collect(),
                    func: *func,
                    args: args.iter().map(|a| self.arg(a)).collect(),
                }),
                Stmt::Print {
                    fmt,
                    value,
                    newline,
                } => out.push(Stmt::Print {
                    fmt: *fmt,
                    value: self.val(*value),
                    newline: *newline,
                }),
                Stmt::Line { x1, y1, x2, y2 } => out.push(Stmt::Line {
                    x1: self.val(*x1),
                    y1: self.val(*y1),
                    x2: self.val(*x2),
                    y2: self.val(*y2),
                }),
                Stmt::Background { color } => out.push(Stmt::Background {
                    color: self.val(*color),
                }),
                Stmt::Stroke { color, width } => out.push(Stmt::Stroke {
                    color: self.val(*color),
                    width: self.val(*width),
                }),
                Stmt::Fill { color } => out.push(Stmt::Fill {
                    color: self.val(*color),
                }),
                Stmt::Circle { cx, cy, r } => out.push(Stmt::Circle {
                    cx: self.val(*cx),
                    cy: self.val(*cy),
                    r: self.val(*r),
                }),
                Stmt::Polygon { xs, ys } => out.push(Stmt::Polygon {
                    xs: self.arr(*xs),
                    ys: self.arr(*ys),
                }),
            }
        }
    }

    fn stmts_with_ret(&self, stmts: &[Stmt], ret_vars: &[LocalId], out: &mut Vec<Stmt>) {
        for (i, s) in stmts.iter().enumerate() {
            match s {
                Stmt::Return(vals) => {
                    for (&rv, &v) in ret_vars.iter().zip(vals.iter()) {
                        out.push(Stmt::StoreVar(Var::Local(rv), self.val(v)));
                    }
                    return;
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    let then_has = contains_return(then_stmts);
                    let else_has = contains_return(else_stmts);
                    match (then_has, else_has) {
                        (false, false) => {
                            self.stmts(std::slice::from_ref(s), out);
                        }
                        (true, true) => {
                            let mut ts = Vec::with_capacity(then_stmts.len());
                            self.stmts_with_ret(then_stmts, ret_vars, &mut ts);
                            let mut es = Vec::with_capacity(else_stmts.len());
                            self.stmts_with_ret(else_stmts, ret_vars, &mut es);
                            out.push(Stmt::IfStmt {
                                cond: self.cond(cond),
                                then_stmts: ts,
                                else_stmts: es,
                            });
                            return;
                        }
                        (true, false) => {
                            let mut ts = Vec::with_capacity(then_stmts.len());
                            self.stmts_with_ret(then_stmts, ret_vars, &mut ts);
                            let mut es = Vec::with_capacity(else_stmts.len() + stmts.len() - i - 1);
                            self.stmts(else_stmts, &mut es);
                            self.stmts_with_ret(&stmts[i + 1..], ret_vars, &mut es);
                            out.push(Stmt::IfStmt {
                                cond: self.cond(cond),
                                then_stmts: ts,
                                else_stmts: es,
                            });
                            return;
                        }
                        (false, true) => {
                            let mut ts = Vec::with_capacity(then_stmts.len() + stmts.len() - i - 1);
                            self.stmts(then_stmts, &mut ts);
                            self.stmts_with_ret(&stmts[i + 1..], ret_vars, &mut ts);
                            let mut es = Vec::with_capacity(else_stmts.len());
                            self.stmts_with_ret(else_stmts, ret_vars, &mut es);
                            out.push(Stmt::IfStmt {
                                cond: self.cond(cond),
                                then_stmts: ts,
                                else_stmts: es,
                            });
                            return;
                        }
                    }
                }
                Stmt::Def(_, _)
                | Stmt::InitArray { .. }
                | Stmt::ArraySet { .. }
                | Stmt::ArrayPush { .. }
                | Stmt::ArrayPop { .. }
                | Stmt::ArrayClear { .. }
                | Stmt::IfElse { .. }
                | Stmt::While { .. }
                | Stmt::Expect { .. }
                | Stmt::StoreVar(_, _)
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
                | Stmt::Polygon { .. } => self.stmts(std::slice::from_ref(s), out),
            }
        }
    }
}

struct CallerCtx<'a> {
    funcs: &'a [LowerFunc],
    can_inline_callee: &'a [bool],
    caller_id: FuncId,
    local_types: Vec<ScalarType>,
    value_types: Vec<ScalarType>,
    size: usize,
}

fn try_inline_call(
    callee: &LowerFunc,
    args: &[LowerArg],
    ret_dsts: &[ValueId],
    array_handles: &BTreeMap<ValueId, ArrayRef>,
    caller: &mut CallerCtx<'_>,
    out: &mut Vec<Stmt>,
) -> bool {
    let callee_size = stmt_count(&callee.body);
    if callee_size > MAX_CALLEE_STMTS || caller.size + callee_size > MAX_CALLER_STMTS {
        return false;
    }
    if ret_dsts.len() != callee.ret_tys.len() || callee.params.len() != args.len() {
        return false;
    }
    let single_ret = single_tail_return(callee);
    if single_ret.is_none() && !can_inline_branch_returns(&callee.body, ret_dsts.len()) {
        return false;
    }

    let mut scalar_binds: Vec<(LocalId, ValueId)> = Vec::new();
    let mut arr_map: Vec<Option<ArrayRef>> = vec![None; callee.array_param_count];
    for (param, arg) in callee.params.iter().zip(args.iter()) {
        match (*param, *arg) {
            (ParamSlot::Scalar(lid), LowerArg::Scalar(v)) => scalar_binds.push((lid, v)),
            (ParamSlot::Array(aid), LowerArg::ArrayHandle(v)) => {
                let Some(&arr_ref) = array_handles.get(&v) else {
                    return false;
                };
                arr_map[aid.index()] = Some(arr_ref);
            }
            (ParamSlot::Scalar(_), LowerArg::ArrayHandle(_))
            | (ParamSlot::Array(_), LowerArg::Scalar(_)) => return false,
        }
    }
    let arr_map: Vec<ArrayRef> = match arr_map.into_iter().collect::<Option<Vec<_>>>() {
        Some(m) => m,
        None => return false,
    };

    let mut local_map = Vec::with_capacity(callee.local_types.len());
    for &ty in &callee.local_types {
        let id = LocalId::from_index(caller.local_types.len());
        caller.local_types.push(ty);
        local_map.push(id);
    }

    let Some(ret_vals) = single_ret else {
        let mut val_map = Vec::with_capacity(callee.value_types.len());
        for &ty in &callee.value_types {
            let id = ValueId::from_index(caller.value_types.len());
            caller.value_types.push(ty);
            val_map.push(id);
        }
        let mut ret_vars = Vec::with_capacity(callee.ret_tys.len());
        for &ty in &callee.ret_tys {
            let id = LocalId::from_index(caller.local_types.len());
            caller.local_types.push(ty);
            ret_vars.push(id);
        }
        for (lid, arg_val) in scalar_binds {
            out.push(Stmt::StoreVar(Var::Local(local_map[lid.index()]), arg_val));
        }
        let remap = Remap {
            val_map: &val_map,
            local_map: &local_map,
            arr_map: &arr_map,
        };
        let before = out.len();
        remap.stmts_with_ret(&callee.body, &ret_vars, out);
        for (&dst, &rv) in ret_dsts.iter().zip(&ret_vars) {
            out.push(Stmt::Def(dst, Op::LoadVar(Var::Local(rv))));
        }
        caller.size += stmt_count(&out[before..]);
        return true;
    };

    // Map the first return occurrence of each callee ValueId directly to its
    // caller destination; any duplicate ValueId in `ret_vals` (e.g. `Pair { a: x, b: x }`)
    // is copied through a fresh temp local to preserve SSA single-def.
    let mut direct_alias: BTreeMap<ValueId, ValueId> = BTreeMap::new();
    let mut dup_copies: Vec<(ValueId, ValueId)> = Vec::new();
    for (&ret_v, &dst) in ret_vals.iter().zip(ret_dsts.iter()) {
        if direct_alias.contains_key(&ret_v) {
            dup_copies.push((dst, ret_v));
        } else {
            direct_alias.insert(ret_v, dst);
        }
    }

    let mut val_map = Vec::with_capacity(callee.value_types.len());
    for (idx, &ty) in callee.value_types.iter().enumerate() {
        let vid = ValueId::from_index(idx);
        if let Some(&dst) = direct_alias.get(&vid) {
            val_map.push(dst);
            continue;
        }
        let id = ValueId::from_index(caller.value_types.len());
        caller.value_types.push(ty);
        val_map.push(id);
    }

    for (lid, arg_val) in scalar_binds {
        out.push(Stmt::StoreVar(Var::Local(local_map[lid.index()]), arg_val));
    }

    let remap = Remap {
        val_map: &val_map,
        local_map: &local_map,
        arr_map: &arr_map,
    };
    let body_slice = match callee.body.last() {
        Some(Stmt::Return(_)) => &callee.body[..callee.body.len() - 1],
        _ => &callee.body[..],
    };
    remap.stmts(body_slice, out);

    let mut dup_temps: BTreeMap<ValueId, LocalId> = BTreeMap::new();
    let mut extra_stmts = 0usize;
    for (dup_dst, orig_val) in dup_copies {
        let tmp = *dup_temps.entry(orig_val).or_insert_with(|| {
            let src_val = val_map[orig_val.index()];
            let ty = callee.value_types[orig_val.index()];
            let id = LocalId::from_index(caller.local_types.len());
            caller.local_types.push(ty);
            out.push(Stmt::StoreVar(Var::Local(id), src_val));
            extra_stmts += 1;
            id
        });
        out.push(Stmt::Def(dup_dst, Op::LoadVar(Var::Local(tmp))));
        extra_stmts += 1;
    }

    caller.size += callee_size + extra_stmts;
    true
}

fn inline_stmts(
    stmts: Vec<Stmt>,
    array_handles: &mut BTreeMap<ValueId, ArrayRef>,
    caller: &mut CallerCtx<'_>,
) -> Vec<Stmt> {
    let mut out = Vec::with_capacity(stmts.len());
    for stmt in stmts {
        match stmt {
            Stmt::Def(v, Op::ArrayHandle(r)) => {
                array_handles.insert(v, r);
                out.push(Stmt::Def(v, Op::ArrayHandle(r)));
            }
            Stmt::Def(dst, Op::Call { func, args })
                if func != caller.caller_id && caller.can_inline_callee[func.index()] =>
            {
                if !try_inline_call(
                    &caller.funcs[func.index()],
                    &args,
                    &[dst],
                    array_handles,
                    caller,
                    &mut out,
                ) {
                    out.push(Stmt::Def(dst, Op::Call { func, args }));
                }
            }
            Stmt::CallVoid { func, args }
                if func != caller.caller_id && caller.can_inline_callee[func.index()] =>
            {
                if !try_inline_call(
                    &caller.funcs[func.index()],
                    &args,
                    &[],
                    array_handles,
                    caller,
                    &mut out,
                ) {
                    out.push(Stmt::CallVoid { func, args });
                }
            }
            Stmt::CallMulti { dsts, func, args }
                if func != caller.caller_id && caller.can_inline_callee[func.index()] =>
            {
                if !try_inline_call(
                    &caller.funcs[func.index()],
                    &args,
                    &dsts,
                    array_handles,
                    caller,
                    &mut out,
                ) {
                    out.push(Stmt::CallMulti { dsts, func, args });
                }
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                let mut then_handles = array_handles.clone();
                let ts = inline_stmts(then_stmts, &mut then_handles, caller);
                let mut else_handles = array_handles.clone();
                let es = inline_stmts(else_stmts, &mut else_handles, caller);
                out.push(Stmt::IfElse {
                    cond,
                    then_stmts: ts,
                    then_result,
                    else_stmts: es,
                    else_result,
                    dst,
                });
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                let mut then_handles = array_handles.clone();
                let ts = inline_stmts(then_stmts, &mut then_handles, caller);
                let mut else_handles = array_handles.clone();
                let es = inline_stmts(else_stmts, &mut else_handles, caller);
                out.push(Stmt::IfStmt {
                    cond,
                    then_stmts: ts,
                    else_stmts: es,
                });
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts,
            } => {
                let cs = inline_stmts(cond_stmts, array_handles, caller);
                let mut body_handles = array_handles.clone();
                let bs = inline_stmts(body, &mut body_handles, caller);
                out.push(Stmt::While {
                    cond_stmts: cs,
                    cond,
                    body: bs,
                    facts,
                });
            }
            other => out.push(other),
        }
    }
    out
}

fn post_order(
    u: FuncId,
    adj: &[BTreeSet<FuncId>],
    eligible: &[bool],
    visited: &mut [bool],
    order: &mut Vec<FuncId>,
) {
    if visited[u.index()] {
        return;
    }
    visited[u.index()] = true;
    for &v in &adj[u.index()] {
        if eligible[v.index()] {
            post_order(v, adj, eligible, visited, order);
        }
    }
    order.push(u);
}

/// Bottom-up inliner for small acyclic functions into non-cycle callers.
/// Only inlines when `funcs.len() < DEPTH_LIMIT` and the caller cannot be
/// reached from any cycle, preserving `Trap::CallTooDeep` semantics exactly.
pub(crate) fn inline_small_funcs(program: &mut LowerProgram) {
    let n = program.funcs.len();
    if n == 0 || n >= DEPTH_LIMIT as usize {
        return;
    }
    let mut adj: Vec<BTreeSet<FuncId>> = vec![BTreeSet::new(); n];
    for (i, func) in program.funcs.iter().enumerate() {
        collect_calls(&func.body, &mut adj[i]);
    }
    let reach: Vec<Vec<bool>> = (0..n)
        .map(|i| reachable_from(FuncId::from_index(i), &adj))
        .collect();
    let in_cycle: Vec<bool> = (0..n).map(|i| reach[i][i]).collect();
    let can_reach_cycle: Vec<bool> = (0..n)
        .map(|i| in_cycle[i] || (0..n).any(|w| in_cycle[w] && reach[i][w]))
        .collect();
    let reachable_from_cycle: Vec<bool> = (0..n)
        .map(|i| in_cycle[i] || (0..n).any(|w| in_cycle[w] && reach[w][i]))
        .collect();

    let can_inline_callee: Vec<bool> = (0..n).map(|i| !can_reach_cycle[i]).collect();
    let can_inline_into: Vec<bool> = (0..n).map(|i| !reachable_from_cycle[i]).collect();

    let mut visited = vec![false; n];
    let mut order = Vec::with_capacity(n);
    for i in 0..n {
        if can_inline_into[i] {
            post_order(
                FuncId::from_index(i),
                &adj,
                &can_inline_into,
                &mut visited,
                &mut order,
            );
        }
    }

    for func_id in order {
        let body = std::mem::take(&mut program.funcs[func_id.index()].body);
        let mut caller = CallerCtx {
            funcs: &program.funcs,
            can_inline_callee: &can_inline_callee,
            caller_id: func_id,
            local_types: program.funcs[func_id.index()].local_types.clone(),
            value_types: program.funcs[func_id.index()].value_types.clone(),
            size: stmt_count(&body),
        };
        let mut handles = BTreeMap::new();
        let new_body = inline_stmts(body, &mut handles, &mut caller);
        let CallerCtx {
            local_types,
            value_types,
            ..
        } = caller;
        let func = &mut program.funcs[func_id.index()];
        func.local_types = local_types;
        func.value_types = value_types;
        func.body = new_body;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArrayGlobalId, ArrayParamId, BoundsCheck, FuncId};
    use kava_vocab::IntegerType;

    #[test]
    fn inlines_acyclic_helper_with_array_substitution() {
        let g_arr = ArrayGlobalId::from_index(0);
        let p_arr = ArrayParamId::from_index(0);
        let f64_ty = ScalarType::F64;
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u64_ty = ScalarType::Int(IntegerType::U64);

        // func 0: fn load0(a: f64[]): f64 { return a[0]; }
        let f0 = LowerFunc {
            params: vec![ParamSlot::Array(p_arr)],
            local_types: vec![],
            array_param_count: 1,
            ret_tys: vec![f64_ty],
            value_types: vec![i64_ty, f64_ty],
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(0)),
                Stmt::Def(
                    ValueId::from_index(1),
                    Op::ArrayGet {
                        array: ArrayRef::Param(p_arr),
                        elem_ty: f64_ty,
                        index: ValueId::from_index(0),
                        bounds: BoundsCheck::Checked,
                    },
                ),
                Stmt::Return(vec![ValueId::from_index(1)]),
            ],
        };
        // func 1: fn caller(): f64 { return load0(g_arr); }
        let f1 = LowerFunc {
            params: vec![],
            local_types: vec![],
            array_param_count: 0,
            ret_tys: vec![f64_ty],
            value_types: vec![u64_ty, f64_ty],
            body: vec![
                Stmt::Def(
                    ValueId::from_index(0),
                    Op::ArrayHandle(ArrayRef::Global(g_arr)),
                ),
                Stmt::Def(
                    ValueId::from_index(1),
                    Op::Call {
                        func: FuncId::from_index(0),
                        args: vec![LowerArg::ArrayHandle(ValueId::from_index(0))],
                    },
                ),
                Stmt::Return(vec![ValueId::from_index(1)]),
            ],
        };
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 1,
            funcs: vec![f0, f1],
            main_value_types: vec![],
            stmts: vec![],
        };
        inline_small_funcs(&mut prog);
        // Caller now reads `ArrayRef::Global(g_arr)` directly with no `Op::Call`.
        assert!(prog.funcs[1]
            .body
            .iter()
            .all(|s| !matches!(s, Stmt::Def(_, Op::Call { .. }))));
        assert!(prog.funcs[1].body.iter().any(|s| matches!(
            s,
            Stmt::Def(
                v,
                Op::ArrayGet {
                    array: ArrayRef::Global(a),
                    ..
                }
            ) if *v == ValueId::from_index(1) && *a == g_arr
        )));
    }

    #[test]
    fn skips_inlining_into_recursive_caller() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        // func 0: leaf
        let leaf = LowerFunc {
            params: vec![],
            local_types: vec![],
            array_param_count: 0,
            ret_tys: vec![],
            value_types: vec![],
            body: vec![],
        };
        // func 1: recursive, calls leaf and self
        let rec = LowerFunc {
            params: vec![],
            local_types: vec![],
            array_param_count: 0,
            ret_tys: vec![],
            value_types: vec![],
            body: vec![
                Stmt::CallVoid {
                    func: FuncId::from_index(0),
                    args: vec![],
                },
                Stmt::CallVoid {
                    func: FuncId::from_index(1),
                    args: vec![],
                },
            ],
        };
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![i64_ty],
            array_count: 0,
            funcs: vec![leaf, rec],
            main_value_types: vec![],
            stmts: vec![],
        };
        inline_small_funcs(&mut prog);
        // Call to leaf inside recursive func must remain intact for DEPTH_LIMIT.
        assert!(matches!(
            prog.funcs[1].body[0],
            Stmt::CallVoid { func, .. } if func == FuncId::from_index(0)
        ));
    }

    #[test]
    fn inlines_multi_return_with_duplicate_return_values_preserving_ssa() {
        let f64_ty = ScalarType::F64;
        let x_local = LocalId::from_index(0);
        // func 0: dup(x) -> (x, x)
        let dup = LowerFunc {
            params: vec![ParamSlot::Scalar(x_local)],
            local_types: vec![f64_ty],
            array_param_count: 0,
            ret_tys: vec![f64_ty, f64_ty],
            value_types: vec![f64_ty],
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(x_local))),
                Stmt::Return(vec![ValueId::from_index(0), ValueId::from_index(0)]),
            ],
        };
        // func 1: caller(a) -> dup(a)
        let a_local = LocalId::from_index(0);
        let caller = LowerFunc {
            params: vec![ParamSlot::Scalar(a_local)],
            local_types: vec![f64_ty],
            array_param_count: 0,
            ret_tys: vec![f64_ty, f64_ty],
            value_types: vec![f64_ty, f64_ty, f64_ty],
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(a_local))),
                Stmt::CallMulti {
                    dsts: vec![ValueId::from_index(1), ValueId::from_index(2)],
                    func: FuncId::from_index(0),
                    args: vec![LowerArg::Scalar(ValueId::from_index(0))],
                },
                Stmt::Return(vec![ValueId::from_index(1), ValueId::from_index(2)]),
            ],
        };
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![dup, caller],
            main_value_types: vec![],
            stmts: vec![],
        };
        inline_small_funcs(&mut prog);
        assert!(prog.funcs[1]
            .body
            .iter()
            .all(|s| !matches!(s, Stmt::CallMulti { .. })));
        crate::verify::verify(&prog).expect("inlined duplicate multi-return verifies cleanly");
    }

    #[test]
    fn inlines_acyclic_branch_returns_preserving_ssa() {
        let f64_ty = ScalarType::F64;
        let x_local = LocalId::from_index(0);
        // func 0: fn clamp_pair(x: f64) -> (f64, f64) { if x == 0.0 { return (0.0, 1.0); } return (x, x); }
        let clamp_pair = LowerFunc {
            params: vec![ParamSlot::Scalar(x_local)],
            local_types: vec![f64_ty],
            array_param_count: 0,
            ret_tys: vec![f64_ty, f64_ty],
            value_types: vec![f64_ty, f64_ty, f64_ty, f64_ty],
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(x_local))),
                Stmt::Def(ValueId::from_index(1), Op::ConstBits(0.0f64.to_bits())),
                Stmt::IfStmt {
                    cond: Cond::Compare {
                        rel: kava_vocab::Relation::Equal,
                        ty: f64_ty,
                        left: ValueId::from_index(0),
                        right: ValueId::from_index(1),
                    },
                    then_stmts: vec![
                        Stmt::Def(ValueId::from_index(2), Op::ConstBits(1.0f64.to_bits())),
                        Stmt::Return(vec![ValueId::from_index(1), ValueId::from_index(2)]),
                    ],
                    else_stmts: vec![],
                },
                Stmt::Def(ValueId::from_index(3), Op::LoadVar(Var::Local(x_local))),
                Stmt::Return(vec![ValueId::from_index(3), ValueId::from_index(3)]),
            ],
        };
        let a_local = LocalId::from_index(0);
        let caller = LowerFunc {
            params: vec![ParamSlot::Scalar(a_local)],
            local_types: vec![f64_ty],
            array_param_count: 0,
            ret_tys: vec![f64_ty, f64_ty],
            value_types: vec![f64_ty, f64_ty, f64_ty],
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(a_local))),
                Stmt::CallMulti {
                    dsts: vec![ValueId::from_index(1), ValueId::from_index(2)],
                    func: FuncId::from_index(0),
                    args: vec![LowerArg::Scalar(ValueId::from_index(0))],
                },
                Stmt::Return(vec![ValueId::from_index(1), ValueId::from_index(2)]),
            ],
        };
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![clamp_pair, caller],
            main_value_types: vec![],
            stmts: vec![],
        };
        inline_small_funcs(&mut prog);
        assert!(prog.funcs[1]
            .body
            .iter()
            .all(|s| !matches!(s, Stmt::CallMulti { .. })));
        crate::verify::verify(&prog).expect("inlined branch multi-return verifies cleanly");
    }

    #[test]
    fn inlines_void_early_return_and_multi_arm_branch_call_multi() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u8_ty = ScalarType::Int(IntegerType::U8);
        let f64_ty = ScalarType::F64;
        // func 0: void fn maybe_print(x: i64) { if x == 0 { return; } print_line(x); }
        let x_local = LocalId::from_index(0);
        let maybe_print = LowerFunc {
            params: vec![ParamSlot::Scalar(x_local)],
            local_types: vec![i64_ty],
            array_param_count: 0,
            ret_tys: vec![],
            value_types: vec![i64_ty, i64_ty],
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(x_local))),
                Stmt::Def(ValueId::from_index(1), Op::ConstBits(0)),
                Stmt::IfStmt {
                    cond: Cond::Compare {
                        rel: kava_vocab::Relation::Equal,
                        ty: i64_ty,
                        left: ValueId::from_index(0),
                        right: ValueId::from_index(1),
                    },
                    then_stmts: vec![Stmt::Return(vec![])],
                    else_stmts: vec![],
                },
                Stmt::Print {
                    fmt: crate::ValueFmt::Scalar(i64_ty),
                    value: ValueId::from_index(0),
                    newline: true,
                },
            ],
        };
        // func 1: match-shaped 3-arm multi-return returning (u8, f64)
        let tag_local = LocalId::from_index(0);
        let classify_shape = LowerFunc {
            params: vec![ParamSlot::Scalar(tag_local)],
            local_types: vec![u8_ty],
            array_param_count: 0,
            ret_tys: vec![u8_ty, f64_ty],
            value_types: vec![u8_ty, u8_ty, f64_ty, u8_ty, f64_ty, u8_ty, f64_ty],
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(tag_local))),
                Stmt::Def(ValueId::from_index(1), Op::ConstBits(0)),
                Stmt::IfStmt {
                    cond: Cond::Compare {
                        rel: kava_vocab::Relation::Equal,
                        ty: u8_ty,
                        left: ValueId::from_index(0),
                        right: ValueId::from_index(1),
                    },
                    then_stmts: vec![
                        Stmt::Def(ValueId::from_index(2), Op::ConstBits(1.0f64.to_bits())),
                        Stmt::Return(vec![ValueId::from_index(1), ValueId::from_index(2)]),
                    ],
                    else_stmts: vec![
                        Stmt::Def(ValueId::from_index(3), Op::ConstBits(1)),
                        Stmt::IfStmt {
                            cond: Cond::Compare {
                                rel: kava_vocab::Relation::Equal,
                                ty: u8_ty,
                                left: ValueId::from_index(0),
                                right: ValueId::from_index(3),
                            },
                            then_stmts: vec![
                                Stmt::Def(ValueId::from_index(4), Op::ConstBits(2.0f64.to_bits())),
                                Stmt::Return(vec![ValueId::from_index(3), ValueId::from_index(4)]),
                            ],
                            else_stmts: vec![
                                Stmt::Def(ValueId::from_index(5), Op::ConstBits(2)),
                                Stmt::Def(ValueId::from_index(6), Op::ConstBits(3.0f64.to_bits())),
                                Stmt::Return(vec![ValueId::from_index(5), ValueId::from_index(6)]),
                            ],
                        },
                    ],
                },
            ],
        };
        let caller = LowerFunc {
            params: vec![],
            local_types: vec![],
            array_param_count: 0,
            ret_tys: vec![u8_ty, f64_ty],
            value_types: vec![i64_ty, u8_ty, u8_ty, f64_ty],
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(5)),
                Stmt::CallVoid {
                    func: FuncId::from_index(0),
                    args: vec![LowerArg::Scalar(ValueId::from_index(0))],
                },
                Stmt::Def(ValueId::from_index(1), Op::ConstBits(1)),
                Stmt::CallMulti {
                    dsts: vec![ValueId::from_index(2), ValueId::from_index(3)],
                    func: FuncId::from_index(1),
                    args: vec![LowerArg::Scalar(ValueId::from_index(1))],
                },
                Stmt::Return(vec![ValueId::from_index(2), ValueId::from_index(3)]),
            ],
        };
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![maybe_print, classify_shape, caller],
            main_value_types: vec![],
            stmts: vec![],
        };
        inline_small_funcs(&mut prog);
        assert!(prog.funcs[2]
            .body
            .iter()
            .all(|s| !matches!(s, Stmt::CallVoid { .. } | Stmt::CallMulti { .. })));
        crate::verify::verify(&prog).expect("void early-return and match multi-return verify");
    }
}
