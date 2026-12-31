use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{BinOp, Id, IntegerType, Relation, ScalarType};

use crate::ir::{collect_mutations, visit_stmts};
use crate::{ArrayRef, BoundsCheck, Cond, LowerProgram, Op, Stmt, ValueId, Var};

/// Records a proven range loop shape: `index` starts non-negative, is never
/// mutated by the loop body (except the trailing step `index = index + k`),
/// and is bounded above by `limit.length`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct RangeBound {
    index: Var,
    limit: ArrayRef,
}

/// An array referenced inside a loop whose header (`ptr`, `len`) is provably
/// invariant across every iteration.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct LoopArrayUse {
    pub array: ArrayRef,
    pub needs_len: bool,
}

/// Declares that if every array in `guarded_arrays` satisfies
/// `array.length >= limit.length` at loop entry, any `Checked` access to those
/// arrays indexed by `index` can be elided in a fast loop clone (sound because
/// `stable_arrays` proves no array resizes inside the loop).
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LoopBoundGuard {
    pub index: Var,
    pub limit: ArrayRef,
    pub guarded_arrays: Vec<ArrayRef>,
}

/// Declares that if `array.length >= min_len` at loop entry, every `Checked`
/// access to `array` inside the loop has a proven in-bounds index `[0, min_len)`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct LoopConstGuard {
    pub array: ArrayRef,
    pub min_len: u64,
}

/// Mutually exclusive loop preheader guard strategies for emitting a fast
/// bounds-check-free loop clone alongside a checked fallback.
#[derive(Clone, Eq, PartialEq, Debug)]
pub enum LoopGuard {
    ArrayLen(LoopBoundGuard),
    ConstLens(Vec<LoopConstGuard>),
}

impl LoopGuard {
    /// Resolves whether a `Checked` access to `array[index]` is proven in bounds
    /// inside a fast loop clone protected by `self`.
    pub fn effective_bounds(
        &self,
        array: ArrayRef,
        index: ValueId,
        bounds: BoundsCheck,
        index_vars: &BTreeMap<ValueId, Var>,
    ) -> BoundsCheck {
        if bounds == BoundsCheck::Proven {
            return BoundsCheck::Proven;
        }
        match self {
            LoopGuard::ArrayLen(g) => {
                if index_vars.get(&index) == Some(&g.index) && g.guarded_arrays.contains(&array) {
                    BoundsCheck::Proven
                } else {
                    BoundsCheck::Checked
                }
            }
            LoopGuard::ConstLens(gs) => {
                if gs.iter().any(|g| g.array == array) {
                    BoundsCheck::Proven
                } else {
                    BoundsCheck::Checked
                }
            }
        }
    }

    /// Resolves `bounds` against an optional active `LoopGuard`.
    pub fn resolve_bounds(
        guard: Option<&LoopGuard>,
        array: ArrayRef,
        index: ValueId,
        bounds: BoundsCheck,
        index_vars: &BTreeMap<ValueId, Var>,
    ) -> BoundsCheck {
        match guard {
            Some(g) => g.effective_bounds(array, index, bounds, index_vars),
            None => bounds,
        }
    }

    /// True when `self` guarantees `array` needs no runtime length check inside
    /// the fast clone (so hoisting `array`'s length register can be skipped).
    pub fn elides_len_hoist(&self, array: ArrayRef) -> bool {
        matches!(self, LoopGuard::ConstLens(gs) if gs.iter().any(|g| g.array == array))
    }
}

/// Shared declarative facts about a `Stmt::While`, computed once in
/// `kava-lower` and consumed by any backend that wants to optimize loops.
#[derive(Clone, Eq, PartialEq, Debug, Default)]
pub struct LoopFacts {
    /// Non-empty when neither `cond_stmts` nor `body` contains `ArrayPush`,
    /// `ArrayPop`, `ArrayClear`, `InitArray`, or any call (so every array's
    /// `ptr` and `len` are loop-invariant).
    pub stable_arrays: Vec<LoopArrayUse>,
    /// True when the loop also avoids `Print`, `Expect`, and `InitArray`
    /// (allowing scratch registers to stay live across the whole loop).
    pub pure_body: bool,
    /// Optional preheader length guard allowing a fast loop clone without
    /// bounds checks on guarded arrays.
    pub guard: Option<LoopGuard>,
}

impl LoopFacts {
    pub fn empty() -> Self {
        Self::default()
    }
}

fn summarize_loop(cond_stmts: &[Stmt], body: &[Stmt]) -> Option<(Vec<LoopArrayUse>, bool)> {
    let mut arrays = BTreeMap::new();
    let mut can_grow = false;
    let mut pure_body = true;
    let mut scan = |stmt: &Stmt| match stmt {
        Stmt::Def(_, op) => match op {
            Op::ArrayGet { array, bounds, .. } => {
                let entry = arrays.entry(*array).or_insert(false);
                if *bounds == BoundsCheck::Checked {
                    *entry = true;
                }
            }
            Op::ArrayLen(array) => {
                arrays.insert(*array, true);
            }
            Op::Call { .. } => {
                can_grow = true;
                pure_body = false;
            }
            Op::StringConcat { .. } | Op::ToString { .. } => {
                pure_body = false;
            }
            Op::ConstBits(_)
            | Op::ConstString(_)
            | Op::StringLen(_)
            | Op::LoadVar(_)
            | Op::Binary { .. }
            | Op::F64Binary { .. }
            | Op::F64Negate(_)
            | Op::Sqrt(_)
            | Op::ToF64 { .. }
            | Op::RoundToI64 { .. }
            | Op::ArrayHandle(_) => {}
        },
        Stmt::ArraySet { array, bounds, .. } => {
            let entry = arrays.entry(*array).or_insert(false);
            if *bounds == BoundsCheck::Checked {
                *entry = true;
            }
        }
        Stmt::InitArray { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::CallVoid { .. }
        | Stmt::CallMulti { .. } => {
            can_grow = true;
            pure_body = false;
        }
        Stmt::Expect { .. }
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::Background { .. }
        | Stmt::Stroke { .. }
        | Stmt::Fill { .. }
        | Stmt::Circle { .. }
        | Stmt::Polygon { .. }
        | Stmt::Frame { .. } => {
            pure_body = false;
        }
        Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
        | Stmt::StoreVar(_, _)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue => {}
    };
    visit_stmts(cond_stmts, &mut scan);
    visit_stmts(body, &mut scan);
    if can_grow {
        return None;
    }
    let stable_arrays = arrays
        .into_iter()
        .map(|(array, needs_len)| LoopArrayUse { array, needs_len })
        .collect();
    Some((stable_arrays, pure_body))
}

fn scan_guarded_arrays(
    stmts: &[Stmt],
    rb: RangeBound,
    index_vals: &mut BTreeSet<ValueId>,
    guarded: &mut BTreeSet<ArrayRef>,
) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::Def(v, Op::LoadVar(var)) if *var == rb.index => {
            index_vals.insert(*v);
        }
        Stmt::Def(
            _,
            Op::ArrayGet {
                array,
                index,
                bounds,
                ..
            },
        )
        | Stmt::ArraySet {
            array,
            index,
            bounds,
            ..
        } if *bounds == BoundsCheck::Checked
            && *array != rb.limit
            && index_vals.contains(index) =>
        {
            guarded.insert(*array);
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
    });
}

fn analyze_loop(
    cond_stmts: &[Stmt],
    body: &[Stmt],
    range_bound: Option<RangeBound>,
) -> LoopFacts {
    let Some((stable_arrays, pure_body)) = summarize_loop(cond_stmts, body) else {
        return LoopFacts::empty();
    };
    let guard = range_bound.and_then(|rb| {
        let mut index_vals = BTreeSet::new();
        let mut guarded = BTreeSet::new();
        // Only scan `body`: `cond_stmts` runs before `index < limit.length` is checked.
        scan_guarded_arrays(body, rb, &mut index_vals, &mut guarded);
        if guarded.is_empty() {
            None
        } else {
            Some(LoopGuard::ArrayLen(LoopBoundGuard {
                index: rb.index,
                limit: rb.limit,
                guarded_arrays: guarded.into_iter().collect(),
            }))
        }
    });
    LoopFacts {
        stable_arrays,
        pure_body,
        guard,
    }
}

#[derive(Clone, Default)]
struct BoundsState {
    nonneg_vals: BTreeSet<ValueId>,
    pos_vals: BTreeSet<ValueId>,
    nonneg_vars: BTreeSet<Var>,
    len_vals: BTreeMap<ValueId, ArrayRef>,
    len_vars: BTreeMap<Var, ArrayRef>,
    proven_index_vars: BTreeMap<Var, ArrayRef>,
    proven_index_vals: BTreeMap<ValueId, ArrayRef>,
}

impl BoundsState {
    fn invalidate_all_arrays(&mut self) {
        self.len_vals.clear();
        self.len_vars.clear();
        self.proven_index_vals.clear();
        self.proven_index_vars.clear();
    }

    fn invalidate_globals(&mut self) {
        self.nonneg_vars.retain(|v| !matches!(v, Var::Global(_)));
        self.invalidate_all_arrays();
    }

    fn invalidate_array(&mut self, array: ArrayRef) {
        self.len_vals.retain(|_, a| *a != array);
        self.len_vars.retain(|_, a| *a != array);
        self.proven_index_vals.retain(|_, a| *a != array);
        self.proven_index_vars.retain(|_, a| *a != array);
    }

    fn invalidate_mutated(&mut self, mutated: &BTreeSet<Var>, has_call: bool) {
        for v in mutated {
            self.nonneg_vars.remove(v);
            self.len_vars.remove(v);
            self.proven_index_vars.remove(v);
        }
        if has_call {
            self.invalidate_globals();
        }
    }
}

fn can_shrink_arrays(stmts: &[Stmt]) -> bool {
    let mut shrinks = false;
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::InitArray { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::Def(_, Op::Call { .. })
        | Stmt::CallVoid { .. }
        | Stmt::CallMulti { .. } => shrinks = true,
        Stmt::Def(_, _)
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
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
        | Stmt::Polygon { .. }
        | Stmt::Frame { .. } => {}
    });
    shrinks
}

fn invalidate_reinit_arrays(stmts: &[Stmt], state: &mut BoundsState) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::InitArray { id, .. } => {
            state.invalidate_array(ArrayRef::Global(*id));
        }
        Stmt::ArrayPop { .. } | Stmt::ArrayClear { .. } => {
            state.invalidate_all_arrays();
        }
        Stmt::Def(_, _)
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
        | Stmt::Expect { .. }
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
    });
}

/// Detects an `i64` range loop `cur < limit.length` (via `end = limit.length`
/// or inline `ArrayLen(limit)`) where `cur` starts non-negative and only
/// increments by a positive constant at the end of `body`.
fn detect_array_range_bound(
    cond_stmts: &[Stmt],
    cond: &Cond,
    body: &[Stmt],
    state: &BoundsState,
    loop_mutated: &BTreeSet<Var>,
    loop_has_call: bool,
) -> Option<RangeBound> {
    let Cond::Compare {
        rel: Relation::Less,
        ty: ScalarType::Int(IntegerType::I64),
        left,
        right,
    } = *cond
    else {
        return None;
    };
    if can_shrink_arrays(cond_stmts) || can_shrink_arrays(body) {
        return None;
    }

    let mut cond_loads: BTreeMap<ValueId, Var> = BTreeMap::new();
    let mut cond_lens: BTreeMap<ValueId, ArrayRef> = BTreeMap::new();
    for s in cond_stmts {
        match s {
            Stmt::Def(v, Op::LoadVar(var)) => {
                cond_loads.insert(*v, *var);
            }
            Stmt::Def(v, Op::ArrayLen(arr)) => {
                cond_lens.insert(*v, *arr);
            }
            _ => {}
        }
    }

    let cur = *cond_loads.get(&left)?;
    if !state.nonneg_vars.contains(&cur) {
        return None;
    }
    if matches!(cur, Var::Global(_)) && loop_has_call {
        return None;
    }

    let limit = if let Some(&arr) = cond_lens.get(&right).or_else(|| state.len_vals.get(&right)) {
        arr
    } else if let Some(&end_var) = cond_loads.get(&right) {
        if loop_mutated.contains(&end_var) || (loop_has_call && matches!(end_var, Var::Global(_))) {
            return None;
        }
        *state.len_vars.get(&end_var)?
    } else {
        return None;
    };

    let last_idx = body.len().checked_sub(1)?;
    let mut prefix_mut = BTreeSet::new();
    let mut prefix_call = false;
    collect_mutations(cond_stmts, &mut prefix_mut, &mut prefix_call);
    collect_mutations(&body[..last_idx], &mut prefix_mut, &mut prefix_call);
    if prefix_mut.contains(&cur) {
        return None;
    }
    let Stmt::StoreVar(stored_var, step_val) = body[last_idx] else {
        return None;
    };
    if stored_var != cur {
        return None;
    }

    let mut body_loads: BTreeMap<ValueId, Var> = BTreeMap::new();
    let mut body_pos_consts: BTreeSet<ValueId> = BTreeSet::new();
    let mut step_ok = false;
    for s in &body[..last_idx] {
        match s {
            Stmt::Def(v, Op::LoadVar(var)) => {
                body_loads.insert(*v, *var);
            }
            Stmt::Def(v, Op::ConstBits(bits)) if (*bits as i64) > 0 => {
                body_pos_consts.insert(*v);
            }
            Stmt::Def(
                v,
                Op::Binary {
                    op: BinOp::Add,
                    ty: IntegerType::I64,
                    left: l,
                    right: r,
                    ..
                },
            ) if *v == step_val => {
                if body_loads.get(l) == Some(&cur)
                    && (body_pos_consts.contains(r) || state.pos_vals.contains(r))
                {
                    step_ok = true;
                }
            }
            _ => {}
        }
    }
    step_ok.then_some(RangeBound { index: cur, limit })
}

fn analyze_stmts(stmts: &mut [Stmt], value_types: &[ScalarType], state: &mut BoundsState) {
    for stmt in stmts.iter_mut() {
        match stmt {
            Stmt::Def(v, op) => match op {
                Op::ConstBits(bits) => {
                    if value_types[v.index()] == ScalarType::Int(IntegerType::I64) {
                        let signed = *bits as i64;
                        if signed >= 0 {
                            state.nonneg_vals.insert(*v);
                        }
                        if signed > 0 {
                            state.pos_vals.insert(*v);
                        }
                    }
                }
                Op::ArrayLen(arr) => {
                    state.nonneg_vals.insert(*v);
                    state.len_vals.insert(*v, *arr);
                }
                Op::StringLen(_) => {
                    state.nonneg_vals.insert(*v);
                }
                Op::LoadVar(var) => {
                    if state.nonneg_vars.contains(var) {
                        state.nonneg_vals.insert(*v);
                    }
                    if let Some(&arr) = state.len_vars.get(var) {
                        state.len_vals.insert(*v, arr);
                    }
                    if let Some(&arr) = state.proven_index_vars.get(var) {
                        state.proven_index_vals.insert(*v, arr);
                    }
                }
                Op::ArrayGet {
                    array,
                    index,
                    bounds,
                    ..
                } => {
                    if *bounds == BoundsCheck::Checked
                        && state.proven_index_vals.get(index) == Some(array)
                    {
                        *bounds = BoundsCheck::Proven;
                    }
                }
                Op::Call { .. } => {
                    state.invalidate_globals();
                }
                Op::ConstString(_)
                | Op::StringConcat { .. }
                | Op::ToString { .. }
                | Op::Binary { .. }
                | Op::F64Binary { .. }
                | Op::F64Negate(_)
                | Op::Sqrt(_)
                | Op::ToF64 { .. }
                | Op::RoundToI64 { .. }
                | Op::ArrayHandle(_) => {}
            },
            Stmt::StoreVar(var, val) => {
                if state.nonneg_vals.contains(val) {
                    state.nonneg_vars.insert(*var);
                } else {
                    state.nonneg_vars.remove(var);
                }
                if let Some(&arr) = state.len_vals.get(val) {
                    state.len_vars.insert(*var, arr);
                } else {
                    state.len_vars.remove(var);
                }
                if let Some(&arr) = state.proven_index_vals.get(val) {
                    state.proven_index_vars.insert(*var, arr);
                } else {
                    state.proven_index_vars.remove(var);
                }
            }
            Stmt::ArraySet {
                array,
                index,
                bounds,
                ..
            } => {
                if *bounds == BoundsCheck::Checked
                    && state.proven_index_vals.get(index) == Some(array)
                {
                    *bounds = BoundsCheck::Proven;
                }
            }
            Stmt::CallVoid { .. } | Stmt::CallMulti { .. } => {
                state.invalidate_globals();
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
                let mut then_state = state.clone();
                analyze_stmts(then_stmts, value_types, &mut then_state);
                let mut else_state = state.clone();
                analyze_stmts(else_stmts, value_types, &mut else_state);
                let mut mutated = BTreeSet::new();
                let mut has_call = false;
                collect_mutations(then_stmts, &mut mutated, &mut has_call);
                collect_mutations(else_stmts, &mut mutated, &mut has_call);
                state.invalidate_mutated(&mutated, has_call);
                invalidate_reinit_arrays(then_stmts, state);
                invalidate_reinit_arrays(else_stmts, state);
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts,
            } => {
                let mut mutated = BTreeSet::new();
                let mut has_call = false;
                collect_mutations(cond_stmts, &mut mutated, &mut has_call);
                collect_mutations(body, &mut mutated, &mut has_call);

                let rb =
                    detect_array_range_bound(cond_stmts, cond, body, state, &mutated, has_call);

                let mut inner = state.clone();
                inner.invalidate_mutated(&mutated, has_call);
                invalidate_reinit_arrays(cond_stmts, &mut inner);
                invalidate_reinit_arrays(body, &mut inner);
                analyze_stmts(cond_stmts, value_types, &mut inner.clone());

                if let Some(rb) = rb {
                    inner.nonneg_vars.insert(rb.index);
                    inner.proven_index_vars.insert(rb.index, rb.limit);
                }
                analyze_stmts(body, value_types, &mut inner);

                *facts = analyze_loop(cond_stmts, body, rb);
                state.invalidate_mutated(&mutated, has_call);
                invalidate_reinit_arrays(cond_stmts, state);
                invalidate_reinit_arrays(body, state);
            }
            Stmt::InitArray { id, .. } => {
                state.invalidate_array(ArrayRef::Global(*id));
            }
            Stmt::ArrayPop { .. } | Stmt::ArrayClear { .. } => {
                state.invalidate_all_arrays();
            }
            Stmt::ArrayPush { .. }
            | Stmt::Expect { .. }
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

/// Runs once after constant-global folding, inlining, and fixed-array
/// optimization to prove `ForRange`-style array bounds (`BoundsCheck::Proven`)
/// and populate every loop's `LoopFacts` (`stable_arrays`, `pure_body`, and
/// `LoopGuard::ArrayLen`).
pub(crate) fn analyze_program(program: &mut LowerProgram) {
    for func in &mut program.funcs {
        let mut state = BoundsState::default();
        analyze_stmts(&mut func.body, &func.value_types, &mut state);
    }
    let mut state = BoundsState::default();
    analyze_stmts(&mut program.stmts, &program.main_value_types, &mut state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArrayParamId, LocalId};

    #[test]
    fn summarizes_loop_array_stability_and_bound_guard() {
        let a = ArrayRef::Param(ArrayParamId::from_index(0));
        let b = ArrayRef::Param(ArrayParamId::from_index(1));
        let i_var = Var::Local(LocalId::from_index(0));
        let idx = ValueId::from_index(0);
        let stable_body = vec![
            Stmt::Def(idx, Op::LoadVar(i_var)),
            Stmt::Def(
                ValueId::from_index(1),
                Op::ArrayGet {
                    array: a,
                    elem_ty: ScalarType::Int(IntegerType::U32),
                    index: idx,
                    bounds: BoundsCheck::Proven,
                },
            ),
            Stmt::ArraySet {
                array: b,
                elem_ty: ScalarType::Int(IntegerType::U32),
                index: idx,
                value: idx,
                bounds: BoundsCheck::Checked,
            },
        ];
        let rb = Some(RangeBound {
            index: i_var,
            limit: a,
        });
        let facts = analyze_loop(&[], &stable_body, rb);
        assert!(facts.pure_body);
        assert_eq!(
            facts.stable_arrays,
            vec![
                LoopArrayUse {
                    array: a,
                    needs_len: false,
                },
                LoopArrayUse {
                    array: b,
                    needs_len: true,
                },
            ]
        );
        assert_eq!(
            facts.guard,
            Some(LoopGuard::ArrayLen(LoopBoundGuard {
                index: i_var,
                limit: a,
                guarded_arrays: vec![b],
            }))
        );

        let push_body = vec![Stmt::ArrayPush {
            array: a,
            elem_ty: ScalarType::Int(IntegerType::U32),
            value: idx,
        }];
        let push_facts = analyze_loop(&[], &push_body, rb);
        assert!(push_facts.stable_arrays.is_empty());
        assert!(!push_facts.pure_body);
        assert!(push_facts.guard.is_none());
    }
}
