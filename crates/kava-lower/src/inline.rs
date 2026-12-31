use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{Id, ScalarType, DEPTH_LIMIT};

use crate::{
    ArrayRef, Cond, IntValue, LocalId, LoopArrayUse, LoopBoundGuard, LoopConstGuard, LoopFacts,
    LowerArg, LowerFunc, LowerProgram, Op, ParamSlot, Stmt, Var,
};

const MAX_CALLEE_STMTS: usize = 300;
const MAX_CALLER_STMTS: usize = 2500;

fn stmt_count(stmts: &[Stmt]) -> usize {
    let mut n = 0;
    for s in stmts {
        n += 1;
        match s {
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
                n += stmt_count(then_stmts) + stmt_count(else_stmts);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                n += stmt_count(cond_stmts) + stmt_count(body);
            }
            _ => {}
        }
    }
    n
}

fn collect_calls(stmts: &[Stmt], out: &mut BTreeSet<usize>) {
    for s in stmts {
        match s {
            Stmt::Def(_, Op::Call { func, .. }) | Stmt::CallVoid { func, .. } => {
                out.insert(func.index());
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
                collect_calls(then_stmts, out);
                collect_calls(else_stmts, out);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                collect_calls(cond_stmts, out);
                collect_calls(body, out);
            }
            _ => {}
        }
    }
}

fn contains_return(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match s {
        Stmt::Return(_) => true,
        Stmt::IfElse {
            then_stmts,
            else_stmts,
            ..
        }
        | Stmt::IfStmt {
            then_stmts,
            else_stmts,
            ..
        } => contains_return(then_stmts) || contains_return(else_stmts),
        Stmt::While {
            cond_stmts, body, ..
        } => contains_return(cond_stmts) || contains_return(body),
        _ => false,
    })
}

/// Returns `Some(ret_val)` if `func` has no early returns inside control flow
/// and at most one `Stmt::Return` as its final top-level statement.
fn single_tail_return(func: &LowerFunc) -> Option<Option<IntValue>> {
    if func.body.is_empty() {
        return (!func.returns_value).then_some(None);
    }
    let last_idx = func.body.len() - 1;
    if contains_return(&func.body[..last_idx]) {
        return None;
    }
    match &func.body[last_idx] {
        Stmt::Return(Some(v)) if func.returns_value => Some(Some(*v)),
        Stmt::Return(None) if !func.returns_value => Some(None),
        Stmt::Return(_) => None,
        last if !func.returns_value && !contains_return(std::slice::from_ref(last)) => Some(None),
        _ => None,
    }
}

fn reachable_from(start: usize, adj: &[BTreeSet<usize>]) -> Vec<bool> {
    let mut seen = vec![false; adj.len()];
    let mut stack: Vec<usize> = adj[start].iter().copied().collect();
    while let Some(cur) = stack.pop() {
        if !seen[cur] {
            seen[cur] = true;
            for &next in &adj[cur] {
                if !seen[next] {
                    stack.push(next);
                }
            }
        }
    }
    seen
}

struct Remap<'a> {
    val_map: &'a [IntValue],
    local_map: &'a [LocalId],
    arr_map: &'a [ArrayRef],
}

impl Remap<'_> {
    fn val(&self, v: IntValue) -> IntValue {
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
        }
    }

    fn op(&self, op: &Op) -> Op {
        match op {
            Op::ConstBits(b) => Op::ConstBits(*b),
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

    fn loop_facts(&self, facts: &LoopFacts) -> LoopFacts {
        LoopFacts {
            stable_arrays: facts
                .stable_arrays
                .iter()
                .map(|u| LoopArrayUse {
                    array: self.arr(u.array),
                    needs_len: u.needs_len,
                })
                .collect(),
            pure_body: facts.pure_body,
            bound_guard: facts.bound_guard.as_ref().and_then(|g| {
                let limit = self.arr(g.limit);
                let mut guarded = BTreeSet::new();
                for &a in &g.guarded_arrays {
                    let mapped = self.arr(a);
                    if mapped != limit {
                        guarded.insert(mapped);
                    }
                }
                if guarded.is_empty() {
                    None
                } else {
                    Some(LoopBoundGuard {
                        index: self.var(g.index),
                        limit,
                        guarded_arrays: guarded.into_iter().collect(),
                    })
                }
            }),
            const_guards: facts
                .const_guards
                .iter()
                .map(|g| LoopConstGuard {
                    array: self.arr(g.array),
                    min_len: g.min_len,
                })
                .collect(),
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
                    facts,
                } => {
                    let mut cs = Vec::with_capacity(cond_stmts.len());
                    self.stmts(cond_stmts, &mut cs);
                    let mut bs = Vec::with_capacity(body.len());
                    self.stmts(body, &mut bs);
                    out.push(Stmt::While {
                        cond_stmts: cs,
                        cond: self.cond(cond),
                        body: bs,
                        facts: self.loop_facts(facts),
                    });
                }
                Stmt::Expect {
                    rel,
                    ty,
                    left,
                    right,
                    line,
                    column,
                } => out.push(Stmt::Expect {
                    rel: *rel,
                    ty: *ty,
                    left: self.val(*left),
                    right: self.val(*right),
                    line: *line,
                    column: *column,
                }),
                Stmt::StoreVar(var, v) => out.push(Stmt::StoreVar(self.var(*var), self.val(*v))),
                Stmt::Return(_) => {}
                Stmt::CallVoid { func, args } => out.push(Stmt::CallVoid {
                    func: *func,
                    args: args.iter().map(|a| self.arg(a)).collect(),
                }),
                Stmt::Print { ty, value, newline } => out.push(Stmt::Print {
                    ty: *ty,
                    value: self.val(*value),
                    newline: *newline,
                }),
                Stmt::Line { x1, y1, x2, y2 } => out.push(Stmt::Line {
                    x1: self.val(*x1),
                    y1: self.val(*y1),
                    x2: self.val(*x2),
                    y2: self.val(*y2),
                }),
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn try_inline_call(
    callee: &LowerFunc,
    args: &[LowerArg],
    ret_dst: Option<IntValue>,
    array_handles: &BTreeMap<IntValue, ArrayRef>,
    caller_local_types: &mut Vec<ScalarType>,
    caller_value_types: &mut Vec<ScalarType>,
    caller_size: &mut usize,
    out: &mut Vec<Stmt>,
) -> bool {
    let callee_size = stmt_count(&callee.body);
    if callee_size > MAX_CALLEE_STMTS || *caller_size + callee_size > MAX_CALLER_STMTS {
        return false;
    }
    let Some(ret_val_opt) = single_tail_return(callee) else {
        return false;
    };
    if ret_dst.is_some() != ret_val_opt.is_some() {
        return false;
    }
    if callee.params.len() != args.len() {
        return false;
    }

    let mut scalar_binds: Vec<(LocalId, IntValue)> = Vec::new();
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
            _ => return false,
        }
    }
    let arr_map: Vec<ArrayRef> = match arr_map.into_iter().collect::<Option<Vec<_>>>() {
        Some(m) => m,
        None => return false,
    };

    let mut local_map = Vec::with_capacity(callee.local_types.len());
    for &ty in &callee.local_types {
        let id = LocalId::from_index(caller_local_types.len());
        caller_local_types.push(ty);
        local_map.push(id);
    }

    let mut val_map = Vec::with_capacity(callee.value_types.len());
    for (idx, &ty) in callee.value_types.iter().enumerate() {
        if let (Some(ret_val), Some(dst)) = (ret_val_opt, ret_dst) {
            if ret_val.index() == idx {
                val_map.push(dst);
                continue;
            }
        }
        let id = IntValue::from_index(caller_value_types.len());
        caller_value_types.push(ty);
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
    *caller_size += callee_size;
    true
}

#[allow(clippy::too_many_arguments)]
fn inline_stmts(
    stmts: Vec<Stmt>,
    funcs: &[LowerFunc],
    can_inline_callee: &[bool],
    caller_idx: usize,
    array_handles: &mut BTreeMap<IntValue, ArrayRef>,
    caller_local_types: &mut Vec<ScalarType>,
    caller_value_types: &mut Vec<ScalarType>,
    caller_size: &mut usize,
) -> Vec<Stmt> {
    let mut out = Vec::with_capacity(stmts.len());
    for stmt in stmts {
        match stmt {
            Stmt::Def(v, Op::ArrayHandle(r)) => {
                array_handles.insert(v, r);
                out.push(Stmt::Def(v, Op::ArrayHandle(r)));
            }
            Stmt::Def(dst, Op::Call { func, args })
                if func.index() != caller_idx && can_inline_callee[func.index()] =>
            {
                if !try_inline_call(
                    &funcs[func.index()],
                    &args,
                    Some(dst),
                    array_handles,
                    caller_local_types,
                    caller_value_types,
                    caller_size,
                    &mut out,
                ) {
                    out.push(Stmt::Def(dst, Op::Call { func, args }));
                }
            }
            Stmt::CallVoid { func, args }
                if func.index() != caller_idx && can_inline_callee[func.index()] =>
            {
                if !try_inline_call(
                    &funcs[func.index()],
                    &args,
                    None,
                    array_handles,
                    caller_local_types,
                    caller_value_types,
                    caller_size,
                    &mut out,
                ) {
                    out.push(Stmt::CallVoid { func, args });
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
                let ts = inline_stmts(
                    then_stmts,
                    funcs,
                    can_inline_callee,
                    caller_idx,
                    &mut then_handles,
                    caller_local_types,
                    caller_value_types,
                    caller_size,
                );
                let mut else_handles = array_handles.clone();
                let es = inline_stmts(
                    else_stmts,
                    funcs,
                    can_inline_callee,
                    caller_idx,
                    &mut else_handles,
                    caller_local_types,
                    caller_value_types,
                    caller_size,
                );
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
                let ts = inline_stmts(
                    then_stmts,
                    funcs,
                    can_inline_callee,
                    caller_idx,
                    &mut then_handles,
                    caller_local_types,
                    caller_value_types,
                    caller_size,
                );
                let mut else_handles = array_handles.clone();
                let es = inline_stmts(
                    else_stmts,
                    funcs,
                    can_inline_callee,
                    caller_idx,
                    &mut else_handles,
                    caller_local_types,
                    caller_value_types,
                    caller_size,
                );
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
                let cs = inline_stmts(
                    cond_stmts,
                    funcs,
                    can_inline_callee,
                    caller_idx,
                    array_handles,
                    caller_local_types,
                    caller_value_types,
                    caller_size,
                );
                let mut body_handles = array_handles.clone();
                let bs = inline_stmts(
                    body,
                    funcs,
                    can_inline_callee,
                    caller_idx,
                    &mut body_handles,
                    caller_local_types,
                    caller_value_types,
                    caller_size,
                );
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
    u: usize,
    adj: &[BTreeSet<usize>],
    eligible: &[bool],
    visited: &mut [bool],
    order: &mut Vec<usize>,
) {
    if visited[u] {
        return;
    }
    visited[u] = true;
    for &v in &adj[u] {
        if eligible[v] {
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
    let mut adj: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    for (i, func) in program.funcs.iter().enumerate() {
        collect_calls(&func.body, &mut adj[i]);
    }
    let reach: Vec<Vec<bool>> = (0..n).map(|i| reachable_from(i, &adj)).collect();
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
            post_order(i, &adj, &can_inline_into, &mut visited, &mut order);
        }
    }

    for idx in order {
        let mut local_types = program.funcs[idx].local_types.clone();
        let mut value_types = program.funcs[idx].value_types.clone();
        let mut size = stmt_count(&program.funcs[idx].body);
        let body = std::mem::take(&mut program.funcs[idx].body);
        let mut handles = BTreeMap::new();
        let new_body = inline_stmts(
            body,
            &program.funcs,
            &can_inline_callee,
            idx,
            &mut handles,
            &mut local_types,
            &mut value_types,
            &mut size,
        );
        program.funcs[idx].local_types = local_types;
        program.funcs[idx].value_types = value_types;
        program.funcs[idx].body = new_body;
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
            returns_value: true,
            value_types: vec![i64_ty, f64_ty],
            body: vec![
                Stmt::Def(IntValue::from_index(0), Op::ConstBits(0)),
                Stmt::Def(
                    IntValue::from_index(1),
                    Op::ArrayGet {
                        array: ArrayRef::Param(p_arr),
                        elem_ty: f64_ty,
                        index: IntValue::from_index(0),
                        bounds: BoundsCheck::Checked,
                    },
                ),
                Stmt::Return(Some(IntValue::from_index(1))),
            ],
        };
        // func 1: fn caller(): f64 { return load0(g_arr); }
        let f1 = LowerFunc {
            params: vec![],
            local_types: vec![],
            array_param_count: 0,
            returns_value: true,
            value_types: vec![u64_ty, f64_ty],
            body: vec![
                Stmt::Def(
                    IntValue::from_index(0),
                    Op::ArrayHandle(ArrayRef::Global(g_arr)),
                ),
                Stmt::Def(
                    IntValue::from_index(1),
                    Op::Call {
                        func: FuncId::from_index(0),
                        args: vec![LowerArg::ArrayHandle(IntValue::from_index(0))],
                    },
                ),
                Stmt::Return(Some(IntValue::from_index(1))),
            ],
        };
        let mut prog = LowerProgram {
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
            ) if *v == IntValue::from_index(1) && *a == g_arr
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
            returns_value: false,
            value_types: vec![],
            body: vec![],
        };
        // func 1: recursive, calls leaf and self
        let rec = LowerFunc {
            params: vec![],
            local_types: vec![],
            array_param_count: 0,
            returns_value: false,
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
}
