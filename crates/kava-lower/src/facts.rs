use std::collections::{BTreeMap, BTreeSet};

use crate::ir::visit_stmts;
use crate::{ArrayRef, BoundsCheck, Op, Stmt, ValueId, Var};

pub(crate) use crate::facts_bounds::analyze_program;

/// Records a proven range loop shape: `index` starts non-negative, is never
/// mutated by the loop body (except the trailing step `index = index + k`),
/// and is bounded above by `limit.length`.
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
            Op::StringConcat { .. }
            | Op::ToString { .. }
            | Op::SlotArrayGetWord { .. } => {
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
            | Op::RoundToU8 { .. }
            | Op::ArrayHandle(_)
            | Op::SlotGetWord { .. }
            | Op::SlotArrayLen(_)
            | Op::SlotArrayHandle(_) => {}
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
        | Stmt::CallMulti { .. }
        | Stmt::InitSlotArray { .. }
        | Stmt::SlotArrayPush { .. }
        | Stmt::SlotArrayPop { .. }
        | Stmt::SlotArrayClear { .. }
        | Stmt::CallSlot { .. } => {
            can_grow = true;
            pure_body = false;
        }
        Stmt::Expect { .. }
        | Stmt::Fail { .. }
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::WriteBin { .. }
        | Stmt::WriteFlush
        | Stmt::SlotCopy { .. }
        | Stmt::SlotZero { .. }
        | Stmt::SlotArrayGet { .. }
        | Stmt::SlotArraySet { .. } => {
            pure_body = false;
        }
        Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
        | Stmt::StoreVar(_, _)
        | Stmt::SlotSetWord { .. }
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
        | Stmt::Fail { .. }
        | Stmt::StoreVar(_, _)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::CallVoid { .. }
        | Stmt::CallMulti { .. }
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
        | Stmt::SlotArrayClear { .. }
        | Stmt::CallSlot { .. } => {}
    });
}

pub(crate) fn analyze_loop(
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
