use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{BinOp, Id, IntegerType, Relation, ScalarType, HEAP_BUDGET};

use crate::{
    ArrayRef, BoundsCheck, Cond, IntValue, LoopConstGuard, LowerProgram, Op, OverflowCheck, Stmt,
    Var,
};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Interval {
    lo: i128,
    hi: i128,
}

impl Interval {
    fn const_val(ty: IntegerType, bits: u64) -> Self {
        let v = if ty.is_signed() {
            match ty {
                IntegerType::I32 => i128::from(bits as i32),
                IntegerType::I64 => i128::from(bits as i64),
                _ => unreachable!(),
            }
        } else {
            i128::from(bits)
        };
        Self { lo: v, hi: v }
    }

    fn type_bounds(ty: IntegerType) -> (i128, i128) {
        if ty.is_signed() {
            (i128::from(ty.min_bits() as i64), i128::from(ty.max_unsigned()))
        } else {
            (0, i128::from(ty.max_unsigned()))
        }
    }
}

fn collect_mutated_vars(stmts: &[Stmt], out: &mut BTreeSet<Var>, has_call: &mut bool) {
    for stmt in stmts {
        match stmt {
            Stmt::StoreVar(v, _) => {
                out.insert(*v);
            }
            Stmt::Def(_, Op::Call { .. }) | Stmt::CallVoid { .. } => {
                *has_call = true;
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
                collect_mutated_vars(then_stmts, out, has_call);
                collect_mutated_vars(else_stmts, out, has_call);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                collect_mutated_vars(cond_stmts, out, has_call);
                collect_mutated_vars(body, out, has_call);
            }
            _ => {}
        }
    }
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
    ranges: &BTreeMap<IntValue, Interval>,
    var_ranges: &BTreeMap<Var, Interval>,
    mutated: &BTreeSet<Var>,
    has_call: bool,
) -> Option<(Var, Interval)> {
    let Cond::Compare {
        rel: Relation::Less,
        ty: ScalarType::Int(_),
        left,
        right,
    } = *cond
    else {
        return None;
    };

    let mut cond_loads: BTreeMap<IntValue, Var> = BTreeMap::new();
    let mut cond_consts: BTreeMap<IntValue, Interval> = BTreeMap::new();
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
            _ => {}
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
    collect_mutated_vars(cond_stmts, &mut cond_mut, &mut cond_call);
    if cond_mut.contains(&cur) || (matches!(cur, Var::Global(_)) && (cond_call || has_call)) {
        return None;
    }
    let last_idx = body.len().checked_sub(1)?;
    let mut prefix_mut = BTreeSet::new();
    let mut prefix_call = false;
    collect_mutated_vars(&body[..last_idx], &mut prefix_mut, &mut prefix_call);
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
    let mut body_loads: BTreeMap<IntValue, Var> = BTreeMap::new();
    let mut body_consts: BTreeMap<IntValue, i128> = BTreeMap::new();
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
            _ => {}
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
        index: IntValue,
        ranges: &BTreeMap<IntValue, Interval>,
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
    ranges: &mut BTreeMap<IntValue, Interval>,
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
                Op::ArrayLen(_) => {
                    ranges.insert(
                        *v,
                        Interval {
                            lo: 0,
                            hi: i128::from(i64::MAX),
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
                                let ps = [
                                    l.lo.saturating_mul(r.lo),
                                    l.lo.saturating_mul(r.hi),
                                    l.hi.saturating_mul(r.lo),
                                    l.hi.saturating_mul(r.hi),
                                ];
                                let lo = *ps.iter().min().unwrap();
                                let hi = *ps.iter().max().unwrap();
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
                _ => {}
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
            Stmt::CallVoid { .. } => {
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
                collect_mutated_vars(then_stmts, &mut mutated, &mut has_call);
                collect_mutated_vars(else_stmts, &mut mutated, &mut has_call);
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
                collect_mutated_vars(cond_stmts, &mut mutated, &mut has_call);
                collect_mutated_vars(body, &mut mutated, &mut has_call);
                let bound_var = detect_for_range_bound(
                    cond_stmts,
                    cond,
                    body,
                    ranges,
                    var_ranges,
                    &mutated,
                    has_call,
                );
                for v in &mutated {
                    var_ranges.remove(v);
                }
                if has_call {
                    var_ranges.retain(|var, _| matches!(var, Var::Local(_)));
                }
                let mut cond_vars = var_ranges.clone();
                let collect_const_guards =
                    !facts.stable_arrays.is_empty() && facts.bound_guard.is_none();
                let mut local_gc = GuardCollector::default();
                let active_gc = if collect_const_guards {
                    Some(&mut local_gc)
                } else {
                    guards.as_deref_mut()
                };
                if let Some(gc) = active_gc {
                    analyze_stmts(cond_stmts, value_types, ranges, &mut cond_vars, Some(gc));
                    let mut body_vars = cond_vars;
                    if let Some((cur, iv)) = bound_var {
                        body_vars.insert(cur, iv);
                        let last = body.len() - 1;
                        analyze_stmts(&mut body[..last], value_types, ranges, &mut body_vars, Some(gc));
                        // Last statement is `StoreVar(cur, cur + k)` — already proven.
                    } else {
                        analyze_stmts(body, value_types, ranges, &mut body_vars, Some(gc));
                    }
                } else {
                    analyze_stmts(cond_stmts, value_types, ranges, &mut cond_vars, None);
                    let mut body_vars = cond_vars;
                    if let Some((cur, iv)) = bound_var {
                        body_vars.insert(cur, iv);
                        let last = body.len() - 1;
                        analyze_stmts(&mut body[..last], value_types, ranges, &mut body_vars, None);
                    } else {
                        analyze_stmts(body, value_types, ranges, &mut body_vars, None);
                    }
                }
                if collect_const_guards {
                    if let Some(parent_gc) = guards.as_deref_mut() {
                        local_gc.merge_into(parent_gc);
                    }
                    facts.const_guards = local_gc.finish();
                }
            }
            _ => {}
        }
    }
}

/// Propagates integer intervals across `ForRange` loops and straight-line
/// arithmetic, upgrading provably safe operations to `OverflowCheck::Proven`
/// (including non-negative `Div`/`Rem` by positive divisors) and recording
/// constant minimum-length loop preheader guards in `LoopFacts::const_guards`.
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
        let v_zero = IntValue::from_index(0);
        let v_1000 = IntValue::from_index(1);
        let v_jc = IntValue::from_index(2);
        let v_jb = IntValue::from_index(3);
        let v_63 = IntValue::from_index(4);
        let v_rem = IntValue::from_index(5);
        let v_3 = IntValue::from_index(6);
        let v_mul = IntValue::from_index(7);
        let v_2 = IntValue::from_index(8);
        let v_idx = IntValue::from_index(9);
        let v_get = IntValue::from_index(10);
        let v_1 = IntValue::from_index(11);
        let v_next = IntValue::from_index(12);

        let f = LowerFunc {
            params: vec![],
            local_types: vec![i64_ty],
            array_param_count: 0,
            returns_value: false,
            value_types: vec![
                i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty, i64_ty,
                f64_ty, i64_ty, i64_ty,
            ],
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
                        bound_guard: None,
                        const_guards: vec![],
                    },
                },
            ],
        };
        let mut prog = LowerProgram {
            global_types: vec![],
            array_count: 1,
            funcs: vec![f],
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
            facts.const_guards,
            vec![LoopConstGuard {
                array: pts,
                min_len: 3000,
            }]
        );
    }

    #[test]
    fn nested_loop_merges_guard_bounds_and_blocks_into_outer_loop() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let arr = ArrayRef::Global(ArrayGlobalId::from_index(0));
        let i = Var::Local(LocalId::from_index(0));
        let j = Var::Local(LocalId::from_index(1));
        let v_0 = IntValue::from_index(0);
        let v_2 = IntValue::from_index(1);
        let v_100 = IntValue::from_index(2);
        let v_1 = IntValue::from_index(3);
        let v_ic = IntValue::from_index(4);
        let v_ib = IntValue::from_index(5);
        let v_get1 = IntValue::from_index(6);
        let v_jc = IntValue::from_index(7);
        let v_jb = IntValue::from_index(8);
        let v_get2 = IntValue::from_index(9);
        let v_jnext = IntValue::from_index(10);
        let v_inext = IntValue::from_index(11);

        let stable = LoopFacts {
            stable_arrays: vec![LoopArrayUse {
                array: arr,
                needs_len: true,
            }],
            pure_body: true,
            bound_guard: None,
            const_guards: vec![],
        };
        let f = LowerFunc {
            params: vec![],
            local_types: vec![i64_ty, i64_ty],
            array_param_count: 0,
            returns_value: false,
            value_types: vec![i64_ty; 12],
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
            global_types: vec![],
            array_count: 1,
            funcs: vec![f],
            main_value_types: vec![],
            stmts: vec![],
        };
        prove_ranges(&mut prog);
        let Stmt::While { facts, .. } = &prog.funcs[0].body[5] else {
            panic!("expected outer While");
        };
        // Outer loop MUST require min_len = 100 (merged from inner loop), never 2!
        assert_eq!(
            facts.const_guards,
            vec![LoopConstGuard {
                array: arr,
                min_len: 100,
            }]
        );
    }
}
