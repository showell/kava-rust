use std::collections::{BTreeMap, BTreeSet};

use crate::{ArrayRef, BoundsCheck, Op, Stmt, ValueId, Var};

/// Records a proven range loop shape lowered from `CheckedStmt::ForRange`:
/// `index` starts non-negative, is never mutated by the loop body, and is
/// bounded above by `limit.length`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct RangeBound {
    pub(crate) index: Var,
    pub(crate) limit: ArrayRef,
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
/// `stable_arrays` proves no array grows inside the loop).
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

/// Shared declarative facts about a `Stmt::While`, computed once in
/// `kava-lower` and consumed by any backend that wants to optimize loops.
#[derive(Clone, Eq, PartialEq, Debug, Default)]
pub struct LoopFacts {
    /// Non-empty when neither `cond_stmts` nor `body` contains `ArrayPush`
    /// or any call (so every array's `ptr` and `len` are loop-invariant).
    pub stable_arrays: Vec<LoopArrayUse>,
    /// True when the loop also avoids `Print`, `Expect`, and `InitArray`
    /// (allowing scratch registers to stay live across the whole loop).
    pub pure_body: bool,
    /// Optional preheader length guard allowing a fast clone without bounds
    /// checks on sibling arrays indexed by the range loop variable.
    pub bound_guard: Option<LoopBoundGuard>,
    /// Optional preheader constant-length guards allowing a fast clone without
    /// bounds checks on arrays whose indices are proven in `[0, min_len)`.
    pub const_guards: Vec<LoopConstGuard>,
}

impl LoopFacts {
    pub fn empty() -> Self {
        Self::default()
    }
}

fn scan_loop_stmts(
    stmts: &[Stmt],
    arrays: &mut BTreeMap<ArrayRef, bool>,
    can_grow: &mut bool,
    pure_body: &mut bool,
) {
    for stmt in stmts {
        match stmt {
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
                    *can_grow = true;
                    *pure_body = false;
                }
                Op::ConstBits(_)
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
            Stmt::InitArray { .. } | Stmt::ArrayPush { .. } | Stmt::CallVoid { .. } => {
                *can_grow = true;
                *pure_body = false;
            }
            Stmt::Expect { .. } | Stmt::Print { .. } | Stmt::Line { .. } => {
                *pure_body = false;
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
                scan_loop_stmts(then_stmts, arrays, can_grow, pure_body);
                scan_loop_stmts(else_stmts, arrays, can_grow, pure_body);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                scan_loop_stmts(cond_stmts, arrays, can_grow, pure_body);
                scan_loop_stmts(body, arrays, can_grow, pure_body);
            }
            Stmt::StoreVar(_, _) | Stmt::Return(_) => {}
        }
    }
}

fn scan_guarded_arrays(
    stmts: &[Stmt],
    rb: RangeBound,
    index_vals: &mut BTreeSet<ValueId>,
    guarded: &mut BTreeSet<ArrayRef>,
) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(v, op) => match op {
                Op::LoadVar(var) if *var == rb.index => {
                    index_vals.insert(*v);
                }
                Op::ArrayGet {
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
                _ => {}
            },
            Stmt::ArraySet {
                array,
                index,
                bounds,
                ..
            } => {
                if *bounds == BoundsCheck::Checked
                    && *array != rb.limit
                    && index_vals.contains(index)
                {
                    guarded.insert(*array);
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
                scan_guarded_arrays(then_stmts, rb, index_vals, guarded);
                scan_guarded_arrays(else_stmts, rb, index_vals, guarded);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                scan_guarded_arrays(cond_stmts, rb, index_vals, guarded);
                scan_guarded_arrays(body, rb, index_vals, guarded);
            }
            Stmt::InitArray { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::Expect { .. }
            | Stmt::StoreVar(_, _)
            | Stmt::Return(_)
            | Stmt::CallVoid { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. } => {}
        }
    }
}

pub(crate) fn analyze_loop(
    cond_stmts: &[Stmt],
    body: &[Stmt],
    range_bound: Option<RangeBound>,
) -> LoopFacts {
    let mut arrays = BTreeMap::new();
    let mut can_grow = false;
    let mut pure_body = true;
    scan_loop_stmts(cond_stmts, &mut arrays, &mut can_grow, &mut pure_body);
    scan_loop_stmts(body, &mut arrays, &mut can_grow, &mut pure_body);
    if can_grow {
        return LoopFacts::empty();
    }
    let bound_guard = range_bound.and_then(|rb| {
        let mut index_vals = BTreeSet::new();
        let mut guarded = BTreeSet::new();
        scan_guarded_arrays(cond_stmts, rb, &mut index_vals, &mut guarded);
        scan_guarded_arrays(body, rb, &mut index_vals, &mut guarded);
        if guarded.is_empty() {
            None
        } else {
            Some(LoopBoundGuard {
                index: rb.index,
                limit: rb.limit,
                guarded_arrays: guarded.into_iter().collect(),
            })
        }
    });
    let stable_arrays = arrays
        .into_iter()
        .map(|(array, needs_len)| LoopArrayUse { array, needs_len })
        .collect();
    LoopFacts {
        stable_arrays,
        pure_body,
        bound_guard,
        const_guards: Vec::new(),
    }
}

fn refresh_stmts(stmts: &mut [Stmt]) {
    for stmt in stmts {
        match stmt {
            Stmt::While {
                cond_stmts,
                body,
                facts,
                ..
            } => {
                refresh_stmts(cond_stmts);
                refresh_stmts(body);
                let mut arrays = BTreeMap::new();
                let mut can_grow = false;
                let mut pure_body = true;
                scan_loop_stmts(cond_stmts, &mut arrays, &mut can_grow, &mut pure_body);
                scan_loop_stmts(body, &mut arrays, &mut can_grow, &mut pure_body);
                if can_grow {
                    *facts = LoopFacts::empty();
                } else {
                    facts.stable_arrays = arrays
                        .into_iter()
                        .map(|(array, needs_len)| LoopArrayUse { array, needs_len })
                        .collect();
                    facts.pure_body = pure_body;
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
                refresh_stmts(then_stmts);
                refresh_stmts(else_stmts);
            }
            _ => {}
        }
    }
}

pub(crate) fn refresh_loop_facts(program: &mut crate::LowerProgram) {
    for func in &mut program.funcs {
        refresh_stmts(&mut func.body);
    }
    refresh_stmts(&mut program.stmts);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArrayParamId, LocalId, ScalarType};
    use kava_vocab::{Id, IntegerType};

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
            facts.bound_guard,
            Some(LoopBoundGuard {
                index: i_var,
                limit: a,
                guarded_arrays: vec![b],
            })
        );

        let push_body = vec![Stmt::ArrayPush {
            array: a,
            elem_ty: ScalarType::Int(IntegerType::U32),
            value: idx,
        }];
        let push_facts = analyze_loop(&[], &push_body, rb);
        assert!(push_facts.stable_arrays.is_empty());
        assert!(!push_facts.pure_body);
        assert!(push_facts.bound_guard.is_none());
    }
}
