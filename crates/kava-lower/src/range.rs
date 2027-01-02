use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{BinOp, Id, IntegerType, Relation, ScalarType, HEAP_BUDGET};

use crate::ir::collect_mutations;
use crate::{
    ArrayRef, BoundsCheck, Cond, LoopConstGuard, LoopGuard, LowerProgram, Op, OverflowCheck, Stmt,
    ValueId, Var,
};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Interval {
    lo: i128,
    hi: i128,
}

impl Interval {
    fn const_val(ty: IntegerType, bits: u64) -> Self {
        let v = ty.bits_to_i128(bits);
        Self { lo: v, hi: v }
    }

    fn type_bounds(ty: IntegerType) -> (i128, i128) {
        (ty.min_i128(), ty.max_i128())
    }
}

struct LoopMutations<'a> {
    mutated: &'a BTreeSet<Var>,
    has_call: bool,
}

struct RangeEnv<'a> {
    vals: &'a BTreeMap<ValueId, Interval>,
    vars: &'a BTreeMap<Var, Interval>,
}

/// Detects a monotonic `ForRange`-style induction variable:
/// - `cond` is `cur < hi` (signed or unsigned integer) where `cur` is loaded in `cond_stmts`
/// - `cur` is not written in `cond_stmts` and written only at the very end of `body`
///   via `cur + k` (`k > 0`)
/// - `cur` has a known initial lower bound `lo_min` and `hi` has a known upper bound `hi_max`
/// Returns `Some((cur, Interval { lo: lo_min, hi: hi_max - 1 }))` for `body[..body.len()-1]`.
fn detect_for_range_bound(
    cond_stmts: &[Stmt],
    cond: &Cond,
    body: &[Stmt],
    env: RangeEnv<'_>,
    loop_muts: LoopMutations<'_>,
) -> Option<(Var, Interval)> {
    let ranges = env.vals;
    let var_ranges = env.vars;
    let mutated = loop_muts.mutated;
    let has_call = loop_muts.has_call;
    let Cond::Compare {
        rel: Relation::Less,
        ty: ScalarType::Int(_),
        left,
        right,
    } = *cond
    else {
        return None;
    };

    let mut cond_loads: BTreeMap<ValueId, Var> = BTreeMap::new();
    let mut cond_consts: BTreeMap<ValueId, Interval> = BTreeMap::new();
    for s in cond_stmts {
        match s {
            Stmt::Def(v, Op::LoadVar(var)) => {
                cond_loads.insert(*v, *var);
            }
            Stmt::Def(v, Op::ConstBits(bits)) => {
                if let Cond::Compare {
                    ty: ScalarType::Int(it),
                    ..
                } = *cond
                {
                    cond_consts.insert(*v, Interval::const_val(it, *bits));
                }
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
            | Stmt::Fail { .. }
            | Stmt::StoreVar(_, _)
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::CallVoid { .. }
            | Stmt::CallMulti { .. }
            | Stmt::CallSlot { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::WriteBin { .. }
            | Stmt::WriteFlush
            | Stmt::SlotCopy { .. }
            | Stmt::SlotSetWord { .. }
            | Stmt::SlotZero { .. }
            | Stmt::InitSlotArray { .. }
            | Stmt::SlotArrayGet { .. }
            | Stmt::SlotArraySet { .. }
            | Stmt::SlotArrayPush { .. }
            | Stmt::SlotArrayPop { .. }
            | Stmt::SlotArrayClear { .. } => {}
        }
    }
    let cur = *cond_loads.get(&left)?;
    let init_lo = var_ranges.get(&cur)?.lo;

    let hi_max = if let Some(iv) = cond_consts.get(&right).or_else(|| ranges.get(&right)) {
        iv.hi
    } else if let Some(&end_var) = cond_loads.get(&right) {
        if mutated.contains(&end_var) || (has_call && matches!(end_var, Var::Global(_))) {
            return None;
        }
        var_ranges.get(&end_var)?.hi
    } else {
        return None;
    };

    if init_lo >= hi_max {
        return None;
    }

    // Verify `cur` is mutated ONLY as the last statement of `body` via `cur + positive_const`.
    let mut cond_mut = BTreeSet::new();
    let mut cond_call = false;
    collect_mutations(cond_stmts, &mut cond_mut, &mut cond_call);
    if cond_mut.contains(&cur) || (matches!(cur, Var::Global(_)) && (cond_call || has_call)) {
        return None;
    }
    let last_idx = body.len().checked_sub(1)?;
    let mut prefix_mut = BTreeSet::new();
    let mut prefix_call = false;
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
    // Check `step_val` is `Binary { Add, left = LoadVar(cur), right = positive const }`
    let mut body_loads: BTreeMap<ValueId, Var> = BTreeMap::new();
    let mut body_consts: BTreeMap<ValueId, i128> = BTreeMap::new();
    let mut step_ok = false;
    for s in &body[..last_idx] {
        match s {
            Stmt::Def(v, Op::LoadVar(var)) => {
                body_loads.insert(*v, *var);
            }
            Stmt::Def(v, Op::ConstBits(bits)) => {
                if let Cond::Compare {
                    ty: ScalarType::Int(it),
                    ..
                } = *cond
                {
                    body_consts.insert(*v, Interval::const_val(it, *bits).lo);
                }
            }
            Stmt::Def(
                v,
                Op::Binary {
                    op: BinOp::Add,
                    left: l,
                    right: r,
                    ..
                },
            ) if *v == step_val => {
                let l_is_cur = body_loads.get(l) == Some(&cur);
                let r_pos = body_consts.get(r).is_some_and(|&c| c > 0)
                    || ranges.get(r).is_some_and(|iv| iv.lo > 0);
                if l_is_cur && r_pos {
                    step_ok = true;
                }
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
            | Stmt::Fail { .. }
            | Stmt::StoreVar(_, _)
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::CallVoid { .. }
            | Stmt::CallMulti { .. }
            | Stmt::CallSlot { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::WriteBin { .. }
            | Stmt::WriteFlush
            | Stmt::SlotCopy { .. }
            | Stmt::SlotSetWord { .. }
            | Stmt::SlotZero { .. }
            | Stmt::InitSlotArray { .. }
            | Stmt::SlotArrayGet { .. }
            | Stmt::SlotArraySet { .. }
            | Stmt::SlotArrayPush { .. }
            | Stmt::SlotArrayPop { .. }
            | Stmt::SlotArrayClear { .. } => {}
        }
    }
    if !step_ok {
        return None;
    }

    Some((
        cur,
        Interval {
            lo: init_lo,
            hi: hi_max - 1,
        },
    ))
}

#[derive(Default)]
struct GuardCollector {
    max_idx: BTreeMap<ArrayRef, u64>,
    blocked: BTreeSet<ArrayRef>,
}

impl GuardCollector {
    fn record(
        &mut self,
        array: ArrayRef,
        bounds: BoundsCheck,
        index: ValueId,
        ranges: &BTreeMap<ValueId, Interval>,
    ) {
        if bounds == BoundsCheck::Proven || self.blocked.contains(&array) {
            return;
        }
        if let Some(iv) = ranges.get(&index) {
            if iv.lo >= 0 && iv.hi < i128::from(HEAP_BUDGET) {
                let entry = self.max_idx.entry(array).or_insert(0);
                *entry = (*entry).max(iv.hi as u64);
                return;
            }
        }
        self.blocked.insert(array);
        self.max_idx.remove(&array);
    }

    fn merge_into(&self, parent: &mut GuardCollector) {
        for &arr in &self.blocked {
            parent.blocked.insert(arr);
            parent.max_idx.remove(&arr);
        }
        for (&arr, &max_i) in &self.max_idx {
            if !parent.blocked.contains(&arr) {
                let entry = parent.max_idx.entry(arr).or_insert(0);
                *entry = (*entry).max(max_i);
            }
        }
    }

    fn finish(self) -> Vec<LoopConstGuard> {
        self.max_idx
            .into_iter()
            .filter_map(|(array, max_i)| {
                let min_len = max_i.checked_add(1)?;
                Some(LoopConstGuard { array, min_len })
            })
            .collect()
    }
}

fn analyze_stmts(
    stmts: &mut [Stmt],
    value_types: &[ScalarType],
    ranges: &mut BTreeMap<ValueId, Interval>,
    var_ranges: &mut BTreeMap<Var, Interval>,
    mut guards: Option<&mut GuardCollector>,
) {
    for stmt in stmts.iter_mut() {
        match stmt {
            Stmt::Def(v, op) => match op {
                Op::ConstBits(bits) => {
                    if let ScalarType::Int(it) = value_types[v.index()] {
                        ranges.insert(*v, Interval::const_val(it, *bits));
                    }
                }
                Op::LoadVar(var) => {
                    if let Some(&iv) = var_ranges.get(var) {
                        ranges.insert(*v, iv);
                    }
                }
                Op::ArrayLen(_) | Op::StringLen(_) => {
                    ranges.insert(
                        *v,
                        Interval {
                            lo: 0,
                            hi: i128::from(i64::MAX),
                        },
                    );
                }
                Op::SlotArrayLen(_) => {
                    ranges.insert(
                        *v,
                        Interval {
                            lo: 0,
                            hi: i128::from(HEAP_BUDGET),
                        },
                    );
                }
                Op::Binary {
                    op,
                    ty,
                    left,
                    right,
                    overflow,
                } => {
                    let (ty_min, ty_max) = Interval::type_bounds(*ty);
                    if let (Some(&l), Some(&r)) = (ranges.get(left), ranges.get(right)) {
                        match *op {
                            BinOp::Add => {
                                let lo = l.lo + r.lo;
                                let hi = l.hi + r.hi;
                                if lo >= ty_min && hi <= ty_max {
                                    *overflow = OverflowCheck::Proven;
                                    ranges.insert(*v, Interval { lo, hi });
                                }
                            }
                            BinOp::Sub => {
                                let lo = l.lo - r.hi;
                                let hi = l.hi - r.lo;
                                if lo >= ty_min && hi <= ty_max {
                                    *overflow = OverflowCheck::Proven;
                                    ranges.insert(*v, Interval { lo, hi });
                                }
                            }
                            BinOp::Mul => {
                                let p0 = l.lo.saturating_mul(r.lo);
                                let p1 = l.lo.saturating_mul(r.hi);
                                let p2 = l.hi.saturating_mul(r.lo);
                                let p3 = l.hi.saturating_mul(r.hi);
                                let lo = p0.min(p1).min(p2).min(p3);
                                let hi = p0.max(p1).max(p2).max(p3);
                                if lo >= ty_min && hi <= ty_max {
                                    *overflow = OverflowCheck::Proven;
                                    ranges.insert(*v, Interval { lo, hi });
                                }
                            }
                            BinOp::Div => {
                                if l.lo >= 0 && r.lo > 0 {
                                    *overflow = OverflowCheck::NonNegDiv;
                                    ranges.insert(
                                        *v,
                                        Interval {
                                            lo: l.lo / r.hi,
                                            hi: l.hi / r.lo,
                                        },
                                    );
                                }
                            }
                            BinOp::Rem => {
                                if l.lo >= 0 && r.lo > 0 {
                                    *overflow = OverflowCheck::NonNegDiv;
                                    ranges.insert(
                                        *v,
                                        Interval {
                                            lo: 0,
                                            hi: l.hi.min(r.hi - 1),
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
                Op::ArrayGet {
                    array,
                    index,
                    bounds,
                    ..
                } => {
                    if let Some(gc) = guards.as_deref_mut() {
                        gc.record(*array, *bounds, *index, ranges);
                    }
                }
                Op::Call { .. } => {
                    var_ranges.retain(|var, _| matches!(var, Var::Local(_)));
                }
                Op::ConstString(_)
                | Op::StringConcat { .. }
                | Op::ToString { .. }
                | Op::F64Binary { .. }
                | Op::F64Negate(_)
                | Op::Sqrt(_)
                | Op::ToF64 { .. }
                | Op::RoundToI64 { .. }
                | Op::RoundToU8 { .. }
                | Op::ArrayHandle(_)
                | Op::SlotGetWord { .. }
                | Op::SlotArrayGetWord { .. }
                | Op::SlotArrayHandle(_) => {}
            },
            Stmt::ArraySet {
                array,
                index,
                bounds,
                ..
            } => {
                if let Some(gc) = guards.as_deref_mut() {
                    gc.record(*array, *bounds, *index, ranges);
                }
            }
            Stmt::StoreVar(var, val) => {
                if let Some(&iv) = ranges.get(val) {
                    var_ranges.insert(*var, iv);
                } else {
                    var_ranges.remove(var);
                }
            }
            Stmt::CallVoid { .. } | Stmt::CallMulti { .. } | Stmt::CallSlot { .. } => {
                var_ranges.retain(|var, _| matches!(var, Var::Local(_)));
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
                let mut mutated = BTreeSet::new();
                let mut has_call = false;
                collect_mutations(then_stmts, &mut mutated, &mut has_call);
                collect_mutations(else_stmts, &mut mutated, &mut has_call);
                let mut then_vars = var_ranges.clone();
                analyze_stmts(
                    then_stmts,
                    value_types,
                    ranges,
                    &mut then_vars,
                    guards.as_deref_mut(),
                );
                let mut else_vars = var_ranges.clone();
                analyze_stmts(
                    else_stmts,
                    value_types,
                    ranges,
                    &mut else_vars,
                    guards.as_deref_mut(),
                );
                for v in &mutated {
                    var_ranges.remove(v);
                }
                if has_call {
                    var_ranges.retain(|var, _| matches!(var, Var::Local(_)));
                }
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
                let bound_var = detect_for_range_bound(
                    cond_stmts,
                    cond,
                    body,
                    RangeEnv {
                        vals: ranges,
                        vars: var_ranges,
                    },
                    LoopMutations {
                        mutated: &mutated,
                        has_call,
                    },
                );
                for v in &mutated {
                    var_ranges.remove(v);
                }
                if has_call {
                    var_ranges.retain(|var, _| matches!(var, Var::Local(_)));
                }
                let mut cond_vars = var_ranges.clone();
                let collect_const_guards = !facts.stable_arrays.is_empty() && facts.guard.is_none();
                let mut local_gc = GuardCollector::default();
                let mut active_gc = if collect_const_guards {
                    Some(&mut local_gc)
                } else {
                    guards.as_deref_mut()
                };
                analyze_stmts(
                    cond_stmts,
                    value_types,
                    ranges,
                    &mut cond_vars,
                    active_gc.as_deref_mut(),
                );
                let mut body_vars = cond_vars;
                if let Some((cur, iv)) = bound_var {
                    body_vars.insert(cur, iv);
                    let last = body.len() - 1;
                    analyze_stmts(
                        &mut body[..last],
                        value_types,
                        ranges,
                        &mut body_vars,
                        active_gc.as_deref_mut(),
                    );
                    // Last statement is `StoreVar(cur, cur + k)` — already proven.
                } else {
                    analyze_stmts(
                        body,
                        value_types,
                        ranges,
                        &mut body_vars,
                        active_gc.as_deref_mut(),
                    );
                }
                if collect_const_guards {
                    if let Some(parent_gc) = guards.as_deref_mut() {
                        local_gc.merge_into(parent_gc);
                    }
                    let cgs = local_gc.finish();
                    if !cgs.is_empty() {
                        facts.guard = Some(LoopGuard::ConstLens(cgs));
                    }
                }
            }
            Stmt::InitArray { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Expect { .. }
            | Stmt::Fail { .. }
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::WriteBin { .. }
            | Stmt::WriteFlush
            | Stmt::SlotCopy { .. }
            | Stmt::SlotSetWord { .. }
            | Stmt::SlotZero { .. }
            | Stmt::InitSlotArray { .. }
            | Stmt::SlotArrayGet { .. }
            | Stmt::SlotArraySet { .. }
            | Stmt::SlotArrayPush { .. }
            | Stmt::SlotArrayPop { .. }
            | Stmt::SlotArrayClear { .. } => {}
        }
    }
}

/// Propagates integer intervals across `ForRange` loops and straight-line
/// arithmetic, upgrading provably safe operations to `OverflowCheck::Proven`
/// (including non-negative `Div`/`Rem` by positive divisors) and recording
/// constant minimum-length loop preheader guards in `LoopFacts::guard`.
pub(crate) fn prove_ranges(program: &mut LowerProgram) {
    for func in &mut program.funcs {
        let mut ranges = BTreeMap::new();
        let mut var_ranges = BTreeMap::new();
        analyze_stmts(
            &mut func.body,
            &func.value_types,
            &mut ranges,
            &mut var_ranges,
            None,
        );
    }
    let mut ranges = BTreeMap::new();
    let mut var_ranges = BTreeMap::new();
    analyze_stmts(
        &mut program.stmts,
        &program.main_value_types,
        &mut ranges,
        &mut var_ranges,
        None,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArrayGlobalId, LocalId, LoopArrayUse, LoopFacts, LowerFunc};

    #[test]
    fn proves_range_loop_overflow_div_rem_and_const_array_guards() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let f64_ty = ScalarType::F64;
        let pts = ArrayRef::Global(ArrayGlobalId::from_index(0));
        let j = Var::Local(LocalId::from_index(0));
        let v_zero = ValueId::from_index(0);
        let v_1000 = ValueId::from_index(1);
        let v_jc = ValueId::from_index(2);
        let v_jb = ValueId::from_index(3);
        let v_63 = ValueId::from_index(4);
        let v_rem = ValueId::from_index(5);
        let v_3 = ValueId::from_index(6);
        let v_mul = ValueId::from_index(7);
        let v_2 = ValueId::from_index(8);
        let v_idx = ValueId::from_index(9);
        let v_get = ValueId::from_index(10);
        let v_1 = ValueId::from_index(11);
        let v_next = ValueId::from_index(12);

        let f = LowerFunc {
            params: vec![],
            local_types: vec![i64_ty],
            array_param_count: 0,
            ret_tys: vec![],
            value_types: vec![
                i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty,
                f64_ty, i64_ty, i64_ty,
            ],
            slot_local_words: kava_vocab::PrimaryMap::new(),
            slot_param_words: kava_vocab::PrimaryMap::new(),
            slot_array_param_layouts: kava_vocab::PrimaryMap::new(),
            ret_slot_words: None,
            body: vec![
                Stmt::Def(v_zero, Op::ConstBits(0)),
                Stmt::StoreVar(j, v_zero),
                Stmt::Def(v_1000, Op::ConstBits(1000)),
                Stmt::While {
                    cond_stmts: vec![Stmt::Def(v_jc, Op::LoadVar(j))],
                    cond: Cond::Compare {
                        rel: Relation::Less,
                        ty: i64_ty,
                        left: v_jc,
                        right: v_1000,
                    },
                    body: vec![
                        Stmt::Def(v_jb, Op::LoadVar(j)),
                        Stmt::Def(v_63, Op::ConstBits(63)),
                        Stmt::Def(
                            v_rem,
                            Op::Binary {
                                op: BinOp::Rem,
                                ty: IntegerType::I64,
                                left: v_jb,
                                right: v_63,
                                overflow: OverflowCheck::Checked,
                            },
                        ),
                        Stmt::Def(v_3, Op::ConstBits(3)),
                        Stmt::Def(
                            v_mul,
                            Op::Binary {
                                op: BinOp::Mul,
                                ty: IntegerType::I64,
                                left: v_jb,
                                right: v_3,
                                overflow: OverflowCheck::Checked,
                            },
                        ),
                        Stmt::Def(v_2, Op::ConstBits(2)),
                        Stmt::Def(
                            v_idx,
                            Op::Binary {
                                op: BinOp::Add,
                                ty: IntegerType::I64,
                                left: v_mul,
                                right: v_2,
                                overflow: OverflowCheck::Checked,
                            },
                        ),
                        Stmt::Def(
                            v_get,
                            Op::ArrayGet {
                                array: pts,
                                elem_ty: f64_ty,
                                index: v_idx,
                                bounds: BoundsCheck::Checked,
                            },
                        ),
                        Stmt::Def(v_1, Op::ConstBits(1)),
                        Stmt::Def(
                            v_next,
                            Op::Binary {
                                op: BinOp::Add,
                                ty: IntegerType::I64,
                                left: v_jb,
                                right: v_1,
                                overflow: OverflowCheck::Proven,
                            },
                        ),
                        Stmt::StoreVar(j, v_next),
                    ],
                    facts: LoopFacts {
                        stable_arrays: vec![LoopArrayUse {
                            array: pts,
                            needs_len: true,
                        }],
                        pure_body: true,
                        guard: None,
                    },
                },
            ],
        };
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 1,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![f],
            exports: vec![],
            main_value_types: vec![],
            stmts: vec![],
        };
        prove_ranges(&mut prog);
        let Stmt::While { body, facts, .. } = &prog.funcs[0].body[3] else {
            panic!("expected While");
        };
        assert!(matches!(
            body[2],
            Stmt::Def(_, Op::Binary { op: BinOp::Rem, overflow: OverflowCheck::NonNegDiv, .. })
        ));
        assert!(matches!(
            body[4],
            Stmt::Def(_, Op::Binary { op: BinOp::Mul, overflow: OverflowCheck::Proven, .. })
        ));
        assert!(matches!(
            body[6],
            Stmt::Def(_, Op::Binary { op: BinOp::Add, overflow: OverflowCheck::Proven, .. })
        ));
        assert_eq!(
            facts.guard,
            Some(LoopGuard::ConstLens(vec![LoopConstGuard {
                array: pts,
                min_len: 3000,
            }]))
        );
    }

    #[test]
    fn nested_loop_merges_guard_bounds_and_blocks_into_outer_loop() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let arr = ArrayRef::Global(ArrayGlobalId::from_index(0));
        let i = Var::Local(LocalId::from_index(0));
        let j = Var::Local(LocalId::from_index(1));
        let v_0 = ValueId::from_index(0);
        let v_2 = ValueId::from_index(1);
        let v_100 = ValueId::from_index(2);
        let v_1 = ValueId::from_index(3);
        let v_ic = ValueId::from_index(4);
        let v_ib = ValueId::from_index(5);
        let v_get1 = ValueId::from_index(6);
        let v_jc = ValueId::from_index(7);
        let v_jb = ValueId::from_index(8);
        let v_get2 = ValueId::from_index(9);
        let v_jnext = ValueId::from_index(10);
        let v_inext = ValueId::from_index(11);

        let stable = LoopFacts {
            stable_arrays: vec![LoopArrayUse {
                array: arr,
                needs_len: true,
            }],
            pure_body: true,
            guard: None,
        };
        let f = LowerFunc {
            params: vec![],
            local_types: vec![i64_ty, i64_ty],
            array_param_count: 0,
            ret_tys: vec![],
            value_types: vec![i64_ty; 12],
            slot_local_words: kava_vocab::PrimaryMap::new(),
            slot_param_words: kava_vocab::PrimaryMap::new(),
            slot_array_param_layouts: kava_vocab::PrimaryMap::new(),
            ret_slot_words: None,
            body: vec![
                Stmt::Def(v_0, Op::ConstBits(0)),
                Stmt::Def(v_2, Op::ConstBits(2)),
                Stmt::Def(v_100, Op::ConstBits(100)),
                Stmt::Def(v_1, Op::ConstBits(1)),
                Stmt::StoreVar(i, v_0),
                Stmt::While {
                    cond_stmts: vec![Stmt::Def(v_ic, Op::LoadVar(i))],
                    cond: Cond::Compare {
                        rel: Relation::Less,
                        ty: i64_ty,
                        left: v_ic,
                        right: v_2,
                    },
                    body: vec![
                        Stmt::Def(v_ib, Op::LoadVar(i)),
                        Stmt::Def(
                            v_get1,
                            Op::ArrayGet {
                                array: arr,
                                elem_ty: i64_ty,
                                index: v_ib,
                                bounds: BoundsCheck::Checked,
                            },
                        ),
                        Stmt::StoreVar(j, v_0),
                        Stmt::While {
                            cond_stmts: vec![Stmt::Def(v_jc, Op::LoadVar(j))],
                            cond: Cond::Compare {
                                rel: Relation::Less,
                                ty: i64_ty,
                                left: v_jc,
                                right: v_100,
                            },
                            body: vec![
                                Stmt::Def(v_jb, Op::LoadVar(j)),
                                Stmt::Def(
                                    v_get2,
                                    Op::ArrayGet {
                                        array: arr,
                                        elem_ty: i64_ty,
                                        index: v_jb,
                                        bounds: BoundsCheck::Checked,
                                    },
                                ),
                                Stmt::Def(
                                    v_jnext,
                                    Op::Binary {
                                        op: BinOp::Add,
                                        ty: IntegerType::I64,
                                        left: v_jb,
                                        right: v_1,
                                        overflow: OverflowCheck::Proven,
                                    },
                                ),
                                Stmt::StoreVar(j, v_jnext),
                            ],
                            facts: stable.clone(),
                        },
                        Stmt::Def(
                            v_inext,
                            Op::Binary {
                                op: BinOp::Add,
                                ty: IntegerType::I64,
                                left: v_ib,
                                right: v_1,
                                overflow: OverflowCheck::Proven,
                            },
                        ),
                        Stmt::StoreVar(i, v_inext),
                    ],
                    facts: stable,
                },
            ],
        };
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 1,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![f],
            exports: vec![],
            main_value_types: vec![],
            stmts: vec![],
        };
        prove_ranges(&mut prog);
        let Stmt::While { facts, .. } = &prog.funcs[0].body[5] else {
            panic!("expected outer While");
        };
        // Outer loop MUST require min_len = 100 (merged from inner loop), never 2!
        assert_eq!(
            facts.guard,
            Some(LoopGuard::ConstLens(vec![LoopConstGuard {
                array: arr,
                min_len: 100,
            }]))
        );
    }
}
