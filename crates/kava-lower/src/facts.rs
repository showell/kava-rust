use std::collections::{BTreeMap, BTreeSet};

use crate::{ArrayRef, BoundsCheck, GlobalId, IntValue, LowerProgram, Op, Stmt, Var};

/// An array referenced inside a loop whose header (`ptr`, `len`) is provably
/// invariant across every iteration.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct LoopArrayUse {
    pub array: ArrayRef,
    pub needs_len: bool,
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
            Stmt::ArrayPush { .. } | Stmt::CallVoid { .. } => {
                *can_grow = true;
                *pure_body = false;
            }
            Stmt::InitArray { .. } | Stmt::Expect { .. } | Stmt::Print { .. } => {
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

pub(crate) fn analyze_loop(cond_stmts: &[Stmt], body: &[Stmt]) -> LoopFacts {
    let mut arrays = BTreeMap::new();
    let mut can_grow = false;
    let mut pure_body = true;
    scan_loop_stmts(cond_stmts, &mut arrays, &mut can_grow, &mut pure_body);
    scan_loop_stmts(body, &mut arrays, &mut can_grow, &mut pure_body);
    if can_grow {
        return LoopFacts::empty();
    }
    let stable_arrays = arrays
        .into_iter()
        .map(|(array, needs_len)| LoopArrayUse { array, needs_len })
        .collect();
    LoopFacts {
        stable_arrays,
        pure_body,
    }
}

fn collect_written_globals(stmts: &[Stmt], out: &mut BTreeMap<GlobalId, usize>) {
    for stmt in stmts {
        match stmt {
            Stmt::StoreVar(Var::Global(g), _) => {
                *out.entry(*g).or_insert(0) += 1;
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
                collect_written_globals(then_stmts, out);
                collect_written_globals(else_stmts, out);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                collect_written_globals(cond_stmts, out);
                collect_written_globals(body, out);
            }
            _ => {}
        }
    }
}

fn rewrite_const_loads(stmts: &mut [Stmt], consts: &BTreeMap<GlobalId, u64>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(_, op) => {
                if let Op::LoadVar(Var::Global(g)) = op {
                    if let Some(&bits) = consts.get(g) {
                        *op = Op::ConstBits(bits);
                    }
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
                rewrite_const_loads(then_stmts, consts);
                rewrite_const_loads(else_stmts, consts);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                rewrite_const_loads(cond_stmts, consts);
                rewrite_const_loads(body, consts);
            }
            _ => {}
        }
    }
}

/// Folds top-level globals initialized once from a `ConstBits` literal in
/// straight-line `main` code before any call/branch/loop/array-init and never
/// rewritten, replacing `LoadVar(Global(g))` with `ConstBits(bits)` for all
/// downstream backends.
pub(crate) fn fold_const_globals(program: &mut LowerProgram) {
    let mut write_counts: BTreeMap<GlobalId, usize> = BTreeMap::new();
    collect_written_globals(&program.stmts, &mut write_counts);
    for func in &program.funcs {
        collect_written_globals(&func.body, &mut write_counts);
    }

    let mut banned: BTreeSet<GlobalId> = BTreeSet::new();
    for (&g, &count) in &write_counts {
        if count != 1 {
            banned.insert(g);
        }
    }

    let mut defs: BTreeMap<IntValue, u64> = BTreeMap::new();
    let mut consts: BTreeMap<GlobalId, u64> = BTreeMap::new();
    for stmt in &program.stmts {
        match stmt {
            Stmt::Def(v, Op::ConstBits(bits)) => {
                defs.insert(*v, *bits);
            }
            Stmt::Def(_, Op::Call { .. })
            | Stmt::InitArray { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::IfElse { .. }
            | Stmt::IfStmt { .. }
            | Stmt::While { .. }
            | Stmt::CallVoid { .. } => break,
            Stmt::StoreVar(Var::Global(g), v) => {
                if !banned.contains(g) {
                    if let Some(&bits) = defs.get(v) {
                        consts.insert(*g, bits);
                    }
                }
            }
            _ => {}
        }
    }
    if consts.is_empty() {
        return;
    }
    for func in &mut program.funcs {
        rewrite_const_loads(&mut func.body, &consts);
    }
    rewrite_const_loads(&mut program.stmts, &consts);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArrayParamId, ScalarType};
    use kava_vocab::{Id, IntegerType};

    #[test]
    fn summarizes_loop_array_stability() {
        let a = ArrayRef::Param(ArrayParamId::from_index(0));
        let b = ArrayRef::Param(ArrayParamId::from_index(1));
        let idx = IntValue::from_index(0);
        let stable_body = vec![
            Stmt::Def(
                idx,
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
        let facts = analyze_loop(&[], &stable_body);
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

        let push_body = vec![Stmt::ArrayPush {
            array: a,
            elem_ty: ScalarType::Int(IntegerType::U32),
            value: idx,
        }];
        let push_facts = analyze_loop(&[], &push_body);
        assert!(push_facts.stable_arrays.is_empty());
        assert!(!push_facts.pure_body);
    }

    #[test]
    fn folds_write_once_const_globals() {
        let g = GlobalId::from_index(0);
        let v0 = IntValue::from_index(0);
        let v1 = IntValue::from_index(1);
        let mut prog = LowerProgram {
            global_count: 1,
            array_count: 0,
            funcs: vec![crate::LowerFunc {
                params: vec![],
                local_count: 0,
                array_param_count: 0,
                returns_value: true,
                value_count: 1,
                body: vec![
                    Stmt::Def(v0, Op::LoadVar(Var::Global(g))),
                    Stmt::Return(Some(v0)),
                ],
            }],
            main_value_count: 2,
            stmts: vec![
                Stmt::Def(v0, Op::ConstBits(10_000_000)),
                Stmt::StoreVar(Var::Global(g), v0),
                Stmt::Def(v1, Op::LoadVar(Var::Global(g))),
            ],
        };
        fold_const_globals(&mut prog);
        assert_eq!(prog.funcs[0].body[0], Stmt::Def(v0, Op::ConstBits(10_000_000)));
        assert_eq!(prog.stmts[2], Stmt::Def(v1, Op::ConstBits(10_000_000)));
    }
}
