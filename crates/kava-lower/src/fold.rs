use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{BinOp, Id, IntegerType, Relation, ScalarType};

use crate::{Cond, GlobalId, IntValue, LowerProgram, Op, OverflowCheck, Stmt, Var};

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

fn single_const_arm(
    stmts: &[Stmt],
    result: IntValue,
    consts: &BTreeMap<IntValue, u64>,
) -> Option<u64> {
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

fn mint_val(value_types: &mut Vec<ScalarType>, ty: ScalarType) -> IntValue {
    let id = IntValue::from_index(value_types.len());
    value_types.push(ty);
    id
}

fn fold_select_block(stmts: &mut [Stmt], value_types: &mut Vec<ScalarType>) {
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
                        let v1 = mint_val(value_types, ScalarType::Int(*ty));
                        let v2 = mint_val(value_types, ScalarType::Int(*ty));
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
                                let tmp = mint_val(value_types, ScalarType::Int(*ty));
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
                fold_select_block(then_stmts, value_types);
                fold_select_block(else_stmts, value_types);
                let pure_arms = single_const_arm(then_stmts, *then_result, &consts).is_some()
                    && single_const_arm(else_stmts, *else_result, &consts).is_some();
                if let (Some(k1), Some(k2)) = (
                    single_const_arm(then_stmts, *then_result, &consts),
                    single_const_arm(else_stmts, *else_result, &consts),
                ) {
                    const_selects.insert(*dst, (cond.clone(), k1, k2));
                }
                if !pure_arms {
                    load_of.clear();
                    const_selects.clear();
                    var_selects.clear();
                }
            }
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                fold_select_block(then_stmts, value_types);
                fold_select_block(else_stmts, value_types);
                load_of.clear();
                const_selects.clear();
                var_selects.clear();
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                fold_select_block(cond_stmts, value_types);
                fold_select_block(body, value_types);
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
            Stmt::Def(_, Op::Call { .. }) | Stmt::CallVoid { .. } => {
                const_selects.retain(|_, (c, _, _)| {
                    let Cond::Compare { left, right, .. } = c;
                    !matches!(load_of.get(left), Some(Var::Global(_)))
                        && !matches!(load_of.get(right), Some(Var::Global(_)))
                });
                var_selects.retain(|k, (c, _, _)| {
                    let Cond::Compare { left, right, .. } = c;
                    !matches!(k, Var::Global(_))
                        && !matches!(load_of.get(left), Some(Var::Global(_)))
                        && !matches!(load_of.get(right), Some(Var::Global(_)))
                });
                load_of.retain(|_, v| !matches!(v, Var::Global(_)));
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::Expect { .. }
            | Stmt::Return(_)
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
        fold_select_block(&mut func.body, &mut func.value_types);
    }
    fold_select_block(&mut program.stmts, &mut program.main_value_types);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LocalId;

    #[test]
    fn folds_write_once_const_globals() {
        let g = GlobalId::from_index(0);
        let v0 = IntValue::from_index(0);
        let v1 = IntValue::from_index(1);
        let u32_ty = ScalarType::Int(IntegerType::U32);
        let mut prog = LowerProgram {
            global_types: vec![u32_ty],
            array_count: 0,
            funcs: vec![crate::LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                returns_value: true,
                value_types: vec![u32_ty],
                body: vec![
                    Stmt::Def(v0, Op::LoadVar(Var::Global(g))),
                    Stmt::Return(Some(v0)),
                ],
            }],
            main_value_types: vec![u32_ty; 2],
            stmts: vec![
                Stmt::Def(v0, Op::ConstBits(10_000_000)),
                Stmt::StoreVar(Var::Global(g), v0),
                Stmt::Def(v1, Op::LoadVar(Var::Global(g))),
            ],
        };
        fold_const_globals(&mut prog);
        assert_eq!(
            prog.funcs[0].body[0],
            Stmt::Def(v0, Op::ConstBits(10_000_000))
        );
        assert_eq!(prog.stmts[2], Stmt::Def(v1, Op::ConstBits(10_000_000)));
    }

    #[test]
    fn folds_const_select_mul_and_unsigned_sub() {
        let s_var = Var::Local(LocalId::from_index(0));
        let v_s1 = IntValue::from_index(0);
        let v_base1 = IntValue::from_index(1);
        let v_one = IntValue::from_index(2);
        let v_zero = IntValue::from_index(3);
        let v_c = IntValue::from_index(4);
        let v_base2 = IntValue::from_index(5);
        let v_prod = IntValue::from_index(6);
        let v_s2 = IntValue::from_index(7);
        let v_diff = IntValue::from_index(8);
        let cond = Cond::Compare {
            rel: Relation::GreaterEqual,
            ty: ScalarType::Int(IntegerType::U32),
            left: v_s1,
            right: v_base1,
        };
        let mut prog = LowerProgram {
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::U32); 9],
            stmts: vec![
                Stmt::Def(v_s1, Op::LoadVar(s_var)),
                Stmt::Def(v_base1, Op::ConstBits(10_000_000)),
                Stmt::IfElse {
                    cond: cond.clone(),
                    then_stmts: vec![Stmt::Def(v_one, Op::ConstBits(1))],
                    then_result: v_one,
                    else_stmts: vec![Stmt::Def(v_zero, Op::ConstBits(0))],
                    else_result: v_zero,
                    dst: v_c,
                },
                Stmt::Def(v_base2, Op::ConstBits(10_000_000)),
                Stmt::Def(
                    v_prod,
                    Op::Binary {
                        op: BinOp::Mul,
                        ty: IntegerType::U32,
                        left: v_c,
                        right: v_base2,
                        overflow: OverflowCheck::Checked,
                    },
                ),
                Stmt::Def(v_s2, Op::LoadVar(s_var)),
                Stmt::Def(
                    v_diff,
                    Op::Binary {
                        op: BinOp::Sub,
                        ty: IntegerType::U32,
                        left: v_s2,
                        right: v_prod,
                        overflow: OverflowCheck::Checked,
                    },
                ),
            ],
        };
        fold_select_arith(&mut prog);
        // `v_prod` folded from Mul to IfElse(10_000_000, 0); `v_diff` folded to
        // IfElse([Binary(Sub, Proven)], v_s2).
        assert!(matches!(prog.stmts[4], Stmt::IfElse { dst, .. } if dst == v_prod));
        let Stmt::IfElse {
            then_stmts,
            else_stmts,
            else_result,
            dst,
            ..
        } = &prog.stmts[6]
        else {
            panic!("expected v_diff to fold into IfElse");
        };
        assert_eq!(*dst, v_diff);
        assert!(else_stmts.is_empty());
        assert_eq!(*else_result, v_s2);
        assert!(matches!(
            then_stmts.as_slice(),
            [Stmt::Def(
                _,
                Op::Binary {
                    op: BinOp::Sub,
                    ty: IntegerType::U32,
                    overflow: OverflowCheck::Proven,
                    ..
                }
            )]
        ));
    }
}
