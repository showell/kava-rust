use std::collections::BTreeMap;

use kava_vocab::{BinOp, Id, IntegerType, Relation, ScalarType};

use crate::{Cond, LowerProgram, Op, OverflowCheck, Stmt, ValueId, Var};

fn checked_mul_ty(ty: IntegerType, a: u64, b: u64) -> Option<u64> {
    ty.eval_binary(BinOp::Mul, a, b).ok()
}

fn same_source(a: ValueId, b: ValueId, load_of: &BTreeMap<ValueId, Var>) -> bool {
    a == b || matches!((load_of.get(&a), load_of.get(&b)), (Some(va), Some(vb)) if va == vb)
}

fn single_const_arm(
    stmts: &[Stmt],
    result: ValueId,
    consts: &BTreeMap<ValueId, u64>,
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

fn mint_val(value_types: &mut Vec<ScalarType>, ty: ScalarType) -> ValueId {
    let id = ValueId::from_index(value_types.len());
    value_types.push(ty);
    id
}

fn fold_select_block(stmts: &mut [Stmt], value_types: &mut Vec<ScalarType>) {
    let mut consts: BTreeMap<ValueId, u64> = BTreeMap::new();
    let mut load_of: BTreeMap<ValueId, Var> = BTreeMap::new();
    let mut const_selects: BTreeMap<ValueId, (Cond, u64, u64)> = BTreeMap::new();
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
                    let (left, right) = c.operands();
                    load_of.get(&left) != Some(var) && load_of.get(&right) != Some(var)
                });
                var_selects.retain(|k, (c, _, _)| {
                    let (left, right) = c.operands();
                    k != var && load_of.get(&left) != Some(var) && load_of.get(&right) != Some(var)
                });
                if let Some(sel) = stored_sel {
                    let (left, right) = sel.0.operands();
                    if load_of.get(&left) != Some(var) && load_of.get(&right) != Some(var) {
                        var_selects.insert(*var, sel);
                    }
                }
                load_of.retain(|_, v| v != var);
            }
            Stmt::Def(_, Op::Call { .. })
            | Stmt::CallVoid { .. }
            | Stmt::CallMulti { .. }
            | Stmt::CallSlot { .. } => {
                const_selects.retain(|_, (c, _, _)| {
                    let (left, right) = c.operands();
                    !matches!(load_of.get(&left), Some(Var::Global(_)))
                        && !matches!(load_of.get(&right), Some(Var::Global(_)))
                });
                var_selects.retain(|k, (c, _, _)| {
                    let (left, right) = c.operands();
                    !matches!(k, Var::Global(_))
                        && !matches!(load_of.get(&left), Some(Var::Global(_)))
                        && !matches!(load_of.get(&right), Some(Var::Global(_)))
                });
                load_of.retain(|_, v| !matches!(v, Var::Global(_)));
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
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
    fn folds_const_select_mul_and_unsigned_sub() {
        let s_var = Var::Local(LocalId::from_index(0));
        let v_s1 = ValueId::from_index(0);
        let v_base1 = ValueId::from_index(1);
        let v_one = ValueId::from_index(2);
        let v_zero = ValueId::from_index(3);
        let v_c = ValueId::from_index(4);
        let v_base2 = ValueId::from_index(5);
        let v_prod = ValueId::from_index(6);
        let v_s2 = ValueId::from_index(7);
        let v_diff = ValueId::from_index(8);
        let cond = Cond::Compare {
            rel: Relation::GreaterEqual,
            ty: ScalarType::Int(IntegerType::U32),
            left: v_s1,
            right: v_base1,
        };
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![],
            exports: vec![],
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
