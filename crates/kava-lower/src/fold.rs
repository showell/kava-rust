use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::{visit_stmts, Cond, FuncId, GlobalId, LowerProgram, Op, OverflowCheck, Stmt, ValueId, Var};

fn collect_written_globals(stmts: &[Stmt], out: &mut BTreeMap<GlobalId, usize>) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::StoreVar(Var::Global(g), _) = stmt {
            *out.entry(*g).or_insert(0) += 1;
        }
    });
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum ConstGlobal {
    Bits(u64),
    String(u32),
}

fn rewrite_const_loads(stmts: &mut [Stmt], consts: &BTreeMap<GlobalId, ConstGlobal>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(_, op) => {
                if let Op::LoadVar(Var::Global(g)) = op {
                    if let Some(&val) = consts.get(g) {
                        *op = match val {
                            ConstGlobal::Bits(bits) => Op::ConstBits(bits),
                            ConstGlobal::String(idx) => Op::ConstString(idx),
                        };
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
            Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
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
        }
    }
}

fn collect_func_read_globals(program: &LowerProgram) -> PrimaryMap<FuncId, BTreeSet<GlobalId>> {
    let mut reads: PrimaryMap<FuncId, BTreeSet<GlobalId>> = PrimaryMap::new();
    let mut callees: PrimaryMap<FuncId, BTreeSet<FuncId>> = PrimaryMap::new();
    for func in &program.funcs {
        let mut r = BTreeSet::new();
        let mut c = BTreeSet::new();
        visit_stmts(&func.body, &mut |stmt| match stmt {
            Stmt::Def(_, Op::LoadVar(Var::Global(g))) => {
                r.insert(*g);
            }
            Stmt::Def(_, Op::Call { func: callee, .. })
            | Stmt::CallVoid { func: callee, .. }
            | Stmt::CallMulti { func: callee, .. } => {
                c.insert(*callee);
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
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::Background { .. }
            | Stmt::Stroke { .. }
            | Stmt::Fill { .. }
            | Stmt::Circle { .. }
            | Stmt::Polygon { .. }
            | Stmt::Frame { .. } => {}
        });
        let fid = reads.push(r);
        let cid = callees.push(c);
        debug_assert_eq!(fid, cid);
    }
    loop {
        let mut changed = false;
        for (fid, cs) in callees.iter() {
            let mut extra = Vec::new();
            for &callee in cs {
                for &g in reads.get(callee) {
                    if !reads.get(fid).contains(&g) {
                        extra.push(g);
                    }
                }
            }
            if !extra.is_empty() {
                reads.get_mut(fid).extend(extra);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    reads
}

/// Folds top-level globals initialized once from a `ConstBits` or `ConstString`
/// literal in straight-line `main` code before any read of that global (or any
/// control flow) and never rewritten, replacing `LoadVar(Global(g))` with the
/// constant op for all downstream backends.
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

    let func_reads = collect_func_read_globals(program);
    let mut seen_reads: BTreeSet<GlobalId> = BTreeSet::new();
    let mut defs: BTreeMap<ValueId, ConstGlobal> = BTreeMap::new();
    let mut consts: BTreeMap<GlobalId, ConstGlobal> = BTreeMap::new();
    for stmt in &program.stmts {
        match stmt {
            Stmt::Def(v, Op::ConstBits(bits)) => {
                defs.insert(*v, ConstGlobal::Bits(*bits));
            }
            Stmt::Def(v, Op::ConstString(idx)) => {
                defs.insert(*v, ConstGlobal::String(*idx));
            }
            Stmt::Def(v, Op::LoadVar(Var::Global(g))) => {
                seen_reads.insert(*g);
                if let Some(&val) = consts.get(g) {
                    defs.insert(*v, val);
                }
            }
            Stmt::Def(_, Op::Call { func, .. })
            | Stmt::CallVoid { func, .. }
            | Stmt::CallMulti { func, .. } => {
                seen_reads.extend(func_reads.get(*func));
            }
            Stmt::IfElse { .. } | Stmt::IfStmt { .. } | Stmt::While { .. } => break,
            Stmt::StoreVar(Var::Global(g), v) => {
                if !banned.contains(g) && !seen_reads.contains(g) {
                    if let Some(&val) = defs.get(v) {
                        consts.insert(*g, val);
                    }
                }
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Expect { .. }
            | Stmt::StoreVar(Var::Local(_), _)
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
    if consts.is_empty() {
        return;
    }
    for func in &mut program.funcs {
        rewrite_const_loads(&mut func.body, &consts);
    }
    rewrite_const_loads(&mut program.stmts, &consts);
}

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
            | Stmt::CallMulti { .. } => {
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
        let v0 = ValueId::from_index(0);
        let v1 = ValueId::from_index(1);
        let u32_ty = ScalarType::Int(IntegerType::U32);
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![u32_ty],
            array_count: 0,
            funcs: vec![crate::LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_tys: vec![u32_ty],
                value_types: vec![u32_ty],
                body: vec![
                    Stmt::Def(v0, Op::LoadVar(Var::Global(g))),
                    Stmt::Return(vec![v0]),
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
    fn folds_const_after_init_array_and_unrelated_call_but_not_read_before_write() {
        let g_read_early = GlobalId::from_index(0);
        let g_after_init = GlobalId::from_index(1);
        let v0 = ValueId::from_index(0);
        let v1 = ValueId::from_index(1);
        let v2 = ValueId::from_index(2);
        let v3 = ValueId::from_index(3);
        let u32_ty = ScalarType::Int(IntegerType::U32);
        let f_reader = FuncId::from_index(0);
        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![u32_ty, u32_ty],
            array_count: 1,
            funcs: vec![crate::LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_tys: vec![u32_ty],
                value_types: vec![u32_ty],
                body: vec![
                    Stmt::Def(v0, Op::LoadVar(Var::Global(g_read_early))),
                    Stmt::Return(vec![v0]),
                ],
            }],
            main_value_types: vec![u32_ty; 4],
            stmts: vec![
                Stmt::InitArray {
                    id: crate::ArrayGlobalId::from_index(0),
                    elem_ty: u32_ty,
                    elements: vec![],
                },
                Stmt::Def(
                    v0,
                    Op::Call {
                        func: f_reader,
                        args: vec![],
                    },
                ),
                Stmt::Def(v1, Op::ConstBits(7)),
                Stmt::StoreVar(Var::Global(g_read_early), v1),
                Stmt::Def(v2, Op::ConstBits(42)),
                Stmt::StoreVar(Var::Global(g_after_init), v2),
                Stmt::Def(v3, Op::LoadVar(Var::Global(g_after_init))),
            ],
        };
        fold_const_globals(&mut prog);
        // `g_read_early` was read by `f_reader` before its StoreVar -> must NOT fold!
        assert_eq!(
            prog.funcs[0].body[0],
            Stmt::Def(v0, Op::LoadVar(Var::Global(g_read_early)))
        );
        // `g_after_init` was never read before its StoreVar -> MUST fold despite earlier InitArray & Call!
        assert_eq!(prog.stmts[6], Stmt::Def(v3, Op::ConstBits(42)));
    }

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
