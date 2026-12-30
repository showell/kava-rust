use std::collections::{BTreeMap, BTreeSet};

use kava_check::RangeBound;
use kava_vocab::{BinOp, Id, IntegerType, Relation, ScalarType};

use crate::{ArrayRef, BoundsCheck, Cond, GlobalId, IntValue, LowerProgram, Op, OverflowCheck, Stmt, Var};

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
            Stmt::InitArray { .. }
            | Stmt::Expect { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. } => {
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
    index_vals: &mut BTreeSet<IntValue>,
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

fn checked_mul_ty(ty: IntegerType, a: u64, b: u64) -> Option<u64> {
    if ty.is_signed() {
        let sa = match ty {
            IntegerType::I32 => i128::from(a as i32),
            IntegerType::I64 => i128::from(a as i64),
            _ => unreachable!(),
        };
        let sb = match ty {
            IntegerType::I32 => i128::from(b as i32),
            IntegerType::I64 => i128::from(b as i64),
            _ => unreachable!(),
        };
        let p = sa.checked_mul(sb)?;
        let min = i128::from(ty.min_bits() as i64);
        let max = i128::from(ty.max_unsigned());
        (p >= min && p <= max).then_some(p as i64 as u64)
    } else {
        let p = u128::from(a).checked_mul(u128::from(b))?;
        (p <= u128::from(ty.max_unsigned())).then_some(p as u64)
    }
}

fn same_source(a: IntValue, b: IntValue, load_of: &BTreeMap<IntValue, Var>) -> bool {
    a == b || matches!((load_of.get(&a), load_of.get(&b)), (Some(va), Some(vb)) if va == vb)
}

fn single_const_arm(stmts: &[Stmt], result: IntValue, consts: &BTreeMap<IntValue, u64>) -> Option<u64> {
    if stmts.is_empty() {
        return consts.get(&result).copied();
    }
    if let [Stmt::Def(v, Op::ConstBits(bits))] = stmts {
        if *v == result {
            return Some(*bits);
        }
    }
    None
}

fn mint_val(next_val: &mut usize) -> IntValue {
    let id = IntValue::from_index(*next_val);
    *next_val += 1;
    id
}

fn fold_select_block(stmts: &mut [Stmt], next_val: &mut usize) {
    let mut consts: BTreeMap<IntValue, u64> = BTreeMap::new();
    let mut load_of: BTreeMap<IntValue, Var> = BTreeMap::new();
    let mut const_selects: BTreeMap<IntValue, (Cond, u64, u64)> = BTreeMap::new();
    let mut var_selects: BTreeMap<Var, (Cond, u64, u64)> = BTreeMap::new();

    for stmt in stmts.iter_mut() {
        match stmt {
            Stmt::Def(v, Op::ConstBits(bits)) => {
                consts.insert(*v, *bits);
            }
            Stmt::Def(v, Op::LoadVar(var)) => {
                load_of.insert(*v, *var);
                if let Some(sel) = var_selects.get(var) {
                    const_selects.insert(*v, sel.clone());
                }
            }
            Stmt::Def(
                v,
                Op::Binary {
                    op: BinOp::Mul,
                    ty,
                    left,
                    right,
                    ..
                },
            ) => {
                let matched = match (const_selects.get(left), consts.get(right)) {
                    (Some((cond, k1, k2)), Some(&m)) => Some((cond.clone(), *k1, *k2, m)),
                    _ => match (const_selects.get(right), consts.get(left)) {
                        (Some((cond, k1, k2)), Some(&m)) => Some((cond.clone(), *k1, *k2, m)),
                        _ => None,
                    },
                };
                if let Some((cond, k1, k2, m)) = matched {
                    if let (Some(p1), Some(p2)) =
                        (checked_mul_ty(*ty, k1, m), checked_mul_ty(*ty, k2, m))
                    {
                        let dst = *v;
                        let v1 = mint_val(next_val);
                        let v2 = mint_val(next_val);
                        consts.insert(v1, p1);
                        consts.insert(v2, p2);
                        const_selects.insert(dst, (cond.clone(), p1, p2));
                        *stmt = Stmt::IfElse {
                            cond,
                            then_stmts: vec![Stmt::Def(v1, Op::ConstBits(p1))],
                            then_result: v1,
                            else_stmts: vec![Stmt::Def(v2, Op::ConstBits(p2))],
                            else_result: v2,
                            dst,
                        };
                    }
                }
            }
            Stmt::Def(
                v,
                Op::Binary {
                    op: BinOp::Sub,
                    ty,
                    left,
                    right,
                    ..
                },
            ) if !ty.is_signed() => {
                if let Some((cond, k_then, k_else)) = const_selects.get(right) {
                    if *k_else == 0 {
                        if let Cond::Compare {
                            rel: Relation::GreaterEqual,
                            ty: ScalarType::Int(ct),
                            left: c_lhs,
                            right: c_rhs,
                        } = cond
                        {
                            if ct == ty
                                && consts.get(c_rhs) == Some(k_then)
                                && same_source(*c_lhs, *left, &load_of)
                            {
                                let dst = *v;
                                let x = *left;
                                let k_val = *c_rhs;
                                let cond_clone = cond.clone();
                                let tmp = mint_val(next_val);
                                *stmt = Stmt::IfElse {
                                    cond: cond_clone,
                                    then_stmts: vec![Stmt::Def(
                                        tmp,
                                        Op::Binary {
                                            op: BinOp::Sub,
                                            ty: *ty,
                                            left: x,
                                            right: k_val,
                                            overflow: OverflowCheck::Proven,
                                        },
                                    )],
                                    then_result: tmp,
                                    else_stmts: Vec::new(),
                                    else_result: x,
                                    dst,
                                };
                            }
                        }
                    }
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
                fold_select_block(then_stmts, next_val);
                fold_select_block(else_stmts, next_val);
                if let (Some(k1), Some(k2)) = (
                    single_const_arm(then_stmts, *then_result, &consts),
                    single_const_arm(else_stmts, *else_result, &consts),
                ) {
                    const_selects.insert(*dst, (cond.clone(), k1, k2));
                }
            }
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                fold_select_block(then_stmts, next_val);
                fold_select_block(else_stmts, next_val);
                load_of.clear();
                const_selects.clear();
                var_selects.clear();
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                fold_select_block(cond_stmts, next_val);
                fold_select_block(body, next_val);
                load_of.clear();
                const_selects.clear();
                var_selects.clear();
            }
            Stmt::StoreVar(var, val) => {
                let stored_sel = const_selects.get(val).cloned();
                const_selects.retain(|_, (c, _, _)| {
                    let Cond::Compare { left, right, .. } = c;
                    load_of.get(left) != Some(var) && load_of.get(right) != Some(var)
                });
                var_selects.retain(|k, (c, _, _)| {
                    let Cond::Compare { left, right, .. } = c;
                    k != var && load_of.get(left) != Some(var) && load_of.get(right) != Some(var)
                });
                if let Some(sel) = stored_sel {
                    let Cond::Compare { left, right, .. } = &sel.0;
                    if load_of.get(left) != Some(var) && load_of.get(right) != Some(var) {
                        var_selects.insert(*var, sel);
                    }
                }
                load_of.retain(|_, v| v != var);
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::Expect { .. }
            | Stmt::Return(_)
            | Stmt::CallVoid { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. } => {}
        }
    }
}

/// Folds two general constant-select arithmetic identities across every backend:
/// 1. `c = (cond ? k1 : k2); c * m` -> `(cond ? k1*m : k2*m)` when both products fit.
/// 2. `p = (x >= k ? k : 0); x - p` (unsigned) -> `(x >= k ? x - k : x)` with `OverflowCheck::Proven`.
pub(crate) fn fold_select_arith(program: &mut LowerProgram) {
    for func in &mut program.funcs {
        fold_select_block(&mut func.body, &mut func.value_count);
    }
    fold_select_block(&mut program.stmts, &mut program.main_value_count);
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
        let facts = analyze_loop(&[], &stable_body, None);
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
        let push_facts = analyze_loop(&[], &push_body, None);
        assert!(push_facts.stable_arrays.is_empty());
        assert!(!push_facts.pure_body);
        assert!(push_facts.bound_guard.is_none());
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
