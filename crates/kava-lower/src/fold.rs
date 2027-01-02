use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{
    F64Op, PrimaryMap, Relation, Rounding, ScalarType, I64_MIN_F64, I64_UPPER_F64,
};

use crate::ir::collect_mutations;
use crate::{visit_stmts, Cond, FuncId, GlobalId, LowerProgram, Op, Stmt, ValueId, Var};

fn collect_written_globals(stmts: &[Stmt], out: &mut BTreeMap<GlobalId, usize>) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::StoreVar(Var::Global(g), _) = stmt {
            *out.entry(*g).or_insert(0) += 1;
        }
    });
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum ConstVal {
    Bits(u64),
    String(u32),
}

fn rewrite_const_loads(stmts: &mut [Stmt], consts: &BTreeMap<GlobalId, ConstVal>) -> bool {
    let mut changed = false;
    for stmt in stmts {
        match stmt {
            Stmt::Def(_, op) => {
                if let Op::LoadVar(Var::Global(g)) = op {
                    if let Some(&val) = consts.get(g) {
                        *op = match val {
                            ConstVal::Bits(bits) => Op::ConstBits(bits),
                            ConstVal::String(idx) => Op::ConstString(idx),
                        };
                        changed = true;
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
                changed |= rewrite_const_loads(then_stmts, consts);
                changed |= rewrite_const_loads(else_stmts, consts);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                changed |= rewrite_const_loads(cond_stmts, consts);
                changed |= rewrite_const_loads(body, consts);
            }
            Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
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
        }
    }
    changed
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
            | Stmt::CallMulti { func: callee, .. }
            | Stmt::CallSlot { func: callee, .. } => {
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
            | Stmt::Fail { .. }
            | Stmt::StoreVar(_, _)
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
/// literal in `main` (before the first `While` loop and before any direct or
/// transitive read of that global, scanning `IfStmt`/`IfElse` branches for reads)
/// and never rewritten, replacing `LoadVar(Global(g))` with the constant op for
/// all downstream backends.
pub(crate) fn fold_const_globals(program: &mut LowerProgram) -> bool {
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
    let mut defs: BTreeMap<ValueId, ConstVal> = BTreeMap::new();
    let mut consts: BTreeMap<GlobalId, ConstVal> = BTreeMap::new();
    for stmt in &program.stmts {
        match stmt {
            Stmt::Def(v, Op::ConstBits(bits)) => {
                defs.insert(*v, ConstVal::Bits(*bits));
            }
            Stmt::Def(v, Op::ConstString(idx)) => {
                defs.insert(*v, ConstVal::String(*idx));
            }
            Stmt::Def(v, Op::LoadVar(Var::Global(g))) => {
                seen_reads.insert(*g);
                if let Some(&val) = consts.get(g) {
                    defs.insert(*v, val);
                }
            }
            Stmt::Def(_, Op::Call { func, .. })
            | Stmt::CallVoid { func, .. }
            | Stmt::CallMulti { func, .. }
            | Stmt::CallSlot { func, .. } => {
                seen_reads.extend(func_reads.get(*func));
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
                let mut record_branch_reads = |branch: &[Stmt]| {
                    visit_stmts(branch, &mut |s| match s {
                        Stmt::Def(_, Op::LoadVar(Var::Global(g))) => {
                            seen_reads.insert(*g);
                        }
                        Stmt::Def(_, Op::Call { func, .. })
                        | Stmt::CallVoid { func, .. }
                        | Stmt::CallMulti { func, .. }
                        | Stmt::CallSlot { func, .. } => {
                            seen_reads.extend(func_reads.get(*func));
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
                    });
                };
                record_branch_reads(then_stmts);
                record_branch_reads(else_stmts);
            }
            Stmt::While { .. } => break,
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
            | Stmt::Fail { .. }
            | Stmt::StoreVar(Var::Local(_), _)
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
    if consts.is_empty() {
        return false;
    }
    let mut changed = false;
    for func in &mut program.funcs {
        changed |= rewrite_const_loads(&mut func.body, &consts);
    }
    changed |= rewrite_const_loads(&mut program.stmts, &consts);
    changed
}

fn eval_const_scalar_op(
    op: &Op,
    defs: &BTreeMap<ValueId, ConstVal>,
    var_consts: &BTreeMap<Var, ConstVal>,
) -> Option<ConstVal> {
    match op {
        Op::LoadVar(var) => var_consts.get(var).copied(),
        Op::Binary {
            op: bin_op,
            ty,
            left,
            right,
            ..
        } => {
            if let (Some(&ConstVal::Bits(l)), Some(&ConstVal::Bits(r))) =
                (defs.get(left), defs.get(right))
            {
                ty.eval_binary(*bin_op, l, r).ok().map(ConstVal::Bits)
            } else {
                None
            }
        }
        Op::F64Binary {
            op: fop,
            left,
            right,
        } => {
            if let (Some(&ConstVal::Bits(l)), Some(&ConstVal::Bits(r))) =
                (defs.get(left), defs.get(right))
            {
                let a = f64::from_bits(l);
                let b = f64::from_bits(r);
                let res = match fop {
                    F64Op::Add => a + b,
                    F64Op::Sub => a - b,
                    F64Op::Mul => a * b,
                    F64Op::Div => a / b,
                };
                if res.is_nan() {
                    None
                } else {
                    Some(ConstVal::Bits(res.to_bits()))
                }
            } else {
                None
            }
        }
        Op::F64Negate(x) => {
            if let Some(&ConstVal::Bits(bits)) = defs.get(x) {
                if f64::from_bits(bits).is_nan() {
                    None
                } else {
                    Some(ConstVal::Bits(bits ^ (1u64 << 63)))
                }
            } else {
                None
            }
        }
        Op::Sqrt(x) => {
            if let Some(&ConstVal::Bits(bits)) = defs.get(x) {
                let a = f64::from_bits(bits);
                if a >= 0.0 {
                    let res = a.sqrt();
                    if res.is_nan() {
                        None
                    } else {
                        Some(ConstVal::Bits(res.to_bits()))
                    }
                } else {
                    None
                }
            } else {
                None
            }
        }
        Op::ToF64 { from, value } => {
            if let Some(&ConstVal::Bits(bits)) = defs.get(value) {
                let f = if from.is_signed() {
                    (bits as i64) as f64
                } else {
                    bits as f64
                };
                Some(ConstVal::Bits(f.to_bits()))
            } else {
                None
            }
        }
        Op::RoundToI64 { rounding, value } => {
            if let Some(&ConstVal::Bits(bits)) = defs.get(value) {
                let x = f64::from_bits(bits);
                if (x >= I64_MIN_F64) && (x < I64_UPPER_F64) {
                    let rounded = match rounding {
                        Rounding::TiesToEven => x.round_ties_even(),
                        Rounding::TowardZero => x.trunc(),
                    };
                    Some(ConstVal::Bits((rounded as i64) as u64))
                } else {
                    None
                }
            } else {
                None
            }
        }
        Op::RoundToU8 { value } => {
            if let Some(&ConstVal::Bits(bits)) = defs.get(value) {
                let r = f64::from_bits(bits).round_ties_even();
                if (kava_vocab::U8_MIN_F64..=kava_vocab::U8_MAX_F64).contains(&r) {
                    Some(ConstVal::Bits(r as u64))
                } else {
                    None
                }
            } else {
                None
            }
        }
        Op::ConstBits(_)
        | Op::ConstString(_)
        | Op::StringConcat { .. }
        | Op::StringLen(_)
        | Op::ToString { .. }
        | Op::ArrayGet { .. }
        | Op::ArrayLen(_)
        | Op::ArrayHandle(_)
        | Op::SlotGetWord { .. }
        | Op::SlotArrayGetWord { .. }
        | Op::SlotArrayLen(_)
        | Op::SlotArrayHandle(_)
        | Op::Call { .. } => None,
    }
}

fn invalidate_vars(
    var_consts: &mut BTreeMap<Var, ConstVal>,
    mutated: &BTreeSet<Var>,
    has_call: bool,
) {
    var_consts.retain(|var, _| {
        !mutated.contains(var) && !(has_call && matches!(var, Var::Global(_)))
    });
}

fn eval_const_cond(cond: &Cond, defs: &BTreeMap<ValueId, ConstVal>) -> Option<bool> {
    let Cond::Compare {
        rel,
        ty,
        left,
        right,
    } = cond
    else {
        return None;
    };
    let (Some(&ConstVal::Bits(l)), Some(&ConstVal::Bits(r))) = (defs.get(left), defs.get(right))
    else {
        return None;
    };
    match ty {
        ScalarType::F64 => {
            let a = f64::from_bits(l);
            let b = f64::from_bits(r);
            if a.is_nan() || b.is_nan() {
                return None;
            }
            Some(match rel {
                Relation::Less => a < b,
                Relation::LessEqual => a <= b,
                Relation::Greater => a > b,
                Relation::GreaterEqual => a >= b,
                Relation::Equal => a == b,
                Relation::NotEqual => a != b,
            })
        }
        ScalarType::Int(it) => {
            if it.is_signed() {
                let a = l as i64;
                let b = r as i64;
                Some(match rel {
                    Relation::Less => a < b,
                    Relation::LessEqual => a <= b,
                    Relation::Greater => a > b,
                    Relation::GreaterEqual => a >= b,
                    Relation::Equal => a == b,
                    Relation::NotEqual => a != b,
                })
            } else {
                Some(match rel {
                    Relation::Less => l < r,
                    Relation::LessEqual => l <= r,
                    Relation::Greater => l > r,
                    Relation::GreaterEqual => l >= r,
                    Relation::Equal => l == r,
                    Relation::NotEqual => l != r,
                })
            }
        }
    }
}

fn const_val_op(cv: ConstVal) -> Op {
    match cv {
        ConstVal::Bits(bits) => Op::ConstBits(bits),
        ConstVal::String(idx) => Op::ConstString(idx),
    }
}

fn is_block_terminator(stmt: &Stmt) -> bool {
    matches!(
        stmt,
        Stmt::Return(_) | Stmt::Fail { .. } | Stmt::Break | Stmt::Continue
    )
}

fn fold_const_ops_block(
    stmts: &mut Vec<Stmt>,
    defs: &mut BTreeMap<ValueId, ConstVal>,
    var_consts: &mut BTreeMap<Var, ConstVal>,
) -> bool {
    let old_stmts = std::mem::take(stmts);
    let mut out = Vec::with_capacity(old_stmts.len());
    let mut changed = false;
    let mut terminated = false;
    for mut stmt in old_stmts {
        if terminated {
            changed = true;
            continue;
        }
        match &mut stmt {
            Stmt::Def(v, op) => {
                match op {
                    Op::ConstBits(bits) => {
                        defs.insert(*v, ConstVal::Bits(*bits));
                    }
                    Op::ConstString(idx) => {
                        defs.insert(*v, ConstVal::String(*idx));
                    }
                    Op::Call { .. } => {
                        var_consts.retain(|var, _| !matches!(var, Var::Global(_)));
                    }
                    Op::LoadVar(_)
                    | Op::Binary { .. }
                    | Op::F64Binary { .. }
                    | Op::F64Negate(_)
                    | Op::Sqrt(_)
                    | Op::ToF64 { .. }
                    | Op::RoundToI64 { .. }
                    | Op::RoundToU8 { .. } => {
                        if let Some(cv) = eval_const_scalar_op(op, defs, var_consts) {
                            *op = const_val_op(cv);
                            defs.insert(*v, cv);
                            changed = true;
                        }
                    }
                    Op::StringConcat { .. }
                    | Op::StringLen(_)
                    | Op::ToString { .. }
                    | Op::ArrayGet { .. }
                    | Op::ArrayLen(_)
                    | Op::ArrayHandle(_)
                    | Op::SlotGetWord { .. }
                    | Op::SlotArrayGetWord { .. }
                    | Op::SlotArrayLen(_)
                    | Op::SlotArrayHandle(_) => {}
                }
                out.push(stmt);
            }
            Stmt::StoreVar(var, val) => {
                if let Some(&cv) = defs.get(val) {
                    var_consts.insert(*var, cv);
                } else {
                    var_consts.remove(var);
                }
                out.push(stmt);
            }
            Stmt::CallVoid { .. } | Stmt::CallMulti { .. } | Stmt::CallSlot { .. } => {
                var_consts.retain(|var, _| !matches!(var, Var::Global(_)));
                out.push(stmt);
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                if let Some(take_then) = eval_const_cond(cond, defs) {
                    let mut taken = if take_then {
                        std::mem::take(then_stmts)
                    } else {
                        std::mem::take(else_stmts)
                    };
                    fold_const_ops_block(&mut taken, defs, var_consts);
                    if taken.last().is_some_and(is_block_terminator) {
                        terminated = true;
                    }
                    out.extend(taken);
                    changed = true;
                } else {
                    let mut mutated = BTreeSet::new();
                    let mut has_call = false;
                    collect_mutations(then_stmts, &mut mutated, &mut has_call);
                    collect_mutations(else_stmts, &mut mutated, &mut has_call);
                    let mut then_defs = defs.clone();
                    let mut then_vars = var_consts.clone();
                    changed |= fold_const_ops_block(then_stmts, &mut then_defs, &mut then_vars);
                    let mut else_defs = defs.clone();
                    let mut else_vars = var_consts.clone();
                    changed |= fold_const_ops_block(else_stmts, &mut else_defs, &mut else_vars);
                    invalidate_vars(var_consts, &mutated, has_call);
                    out.push(stmt);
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
                if let Some(take_then) = eval_const_cond(cond, defs) {
                    let (mut taken, res_id) = if take_then {
                        (std::mem::take(then_stmts), *then_result)
                    } else {
                        (std::mem::take(else_stmts), *else_result)
                    };
                    let mut trial_defs = defs.clone();
                    let mut trial_vars = var_consts.clone();
                    let branch_changed =
                        fold_const_ops_block(&mut taken, &mut trial_defs, &mut trial_vars);
                    if let Some(&cv) = trial_defs.get(&res_id) {
                        *defs = trial_defs;
                        *var_consts = trial_vars;
                        defs.insert(*dst, cv);
                        out.extend(taken);
                        out.push(Stmt::Def(*dst, const_val_op(cv)));
                        changed = true;
                    } else {
                        changed |= branch_changed;
                        if take_then {
                            *then_stmts = taken;
                        } else {
                            *else_stmts = taken;
                        }
                        let mut mutated = BTreeSet::new();
                        let mut has_call = false;
                        collect_mutations(then_stmts, &mut mutated, &mut has_call);
                        collect_mutations(else_stmts, &mut mutated, &mut has_call);
                        invalidate_vars(var_consts, &mutated, has_call);
                        out.push(stmt);
                    }
                } else {
                    let mut mutated = BTreeSet::new();
                    let mut has_call = false;
                    collect_mutations(then_stmts, &mut mutated, &mut has_call);
                    collect_mutations(else_stmts, &mut mutated, &mut has_call);
                    let mut then_defs = defs.clone();
                    let mut then_vars = var_consts.clone();
                    changed |= fold_const_ops_block(then_stmts, &mut then_defs, &mut then_vars);
                    let mut else_defs = defs.clone();
                    let mut else_vars = var_consts.clone();
                    changed |= fold_const_ops_block(else_stmts, &mut else_defs, &mut else_vars);
                    invalidate_vars(var_consts, &mutated, has_call);
                    out.push(stmt);
                }
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                let mut mutated = BTreeSet::new();
                let mut has_call = false;
                collect_mutations(cond_stmts, &mut mutated, &mut has_call);
                collect_mutations(body, &mut mutated, &mut has_call);
                invalidate_vars(var_consts, &mutated, has_call);
                let mut loop_defs = defs.clone();
                let mut loop_vars = var_consts.clone();
                changed |= fold_const_ops_block(cond_stmts, &mut loop_defs, &mut loop_vars);
                changed |= fold_const_ops_block(body, &mut loop_defs, &mut loop_vars);
                out.push(stmt);
            }
            Stmt::Return(_) | Stmt::Fail { .. } | Stmt::Break | Stmt::Continue => {
                terminated = true;
                out.push(stmt);
            }
            Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Expect { .. }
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
            | Stmt::SlotArrayClear { .. } => {
                out.push(stmt);
            }
        }
    }
    *stmts = out;
    changed
}

fn fold_const_ops(program: &mut LowerProgram) -> bool {
    let mut changed = false;
    for func in &mut program.funcs {
        let mut defs = BTreeMap::new();
        let mut var_consts = BTreeMap::new();
        changed |= fold_const_ops_block(&mut func.body, &mut defs, &mut var_consts);
    }
    let mut defs = BTreeMap::new();
    let mut var_consts = BTreeMap::new();
    changed |= fold_const_ops_block(&mut program.stmts, &mut defs, &mut var_consts);
    changed
}

/// Runs pure scalar constant folding and write-once global propagation to a
/// bounded fixpoint so derived `const` expressions and inlined pure record
/// builders bake down to immediate `Op::ConstBits` / `Op::ConstString`.
pub(crate) fn fold_constants_fixpoint(program: &mut LowerProgram) {
    const MAX_ROUNDS: usize = 8;
    for _ in 0..MAX_ROUNDS {
        let mut changed = fold_const_ops(program);
        changed |= fold_const_globals(program);
        if !changed {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_vocab::{Id, IntegerType};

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
            slot_global_words: PrimaryMap::new(),
            slot_array_layouts: PrimaryMap::new(),
            funcs: vec![crate::LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_tys: vec![u32_ty],
                value_types: vec![u32_ty],
                slot_local_words: PrimaryMap::new(),
                slot_param_words: PrimaryMap::new(),
                slot_array_param_layouts: PrimaryMap::new(),
                ret_slot_words: None,
                body: vec![
                    Stmt::Def(v0, Op::LoadVar(Var::Global(g))),
                    Stmt::Return(vec![v0]),
                ],
            }],
            exports: vec![],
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
            slot_global_words: PrimaryMap::new(),
            slot_array_layouts: PrimaryMap::new(),
            funcs: vec![crate::LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_tys: vec![u32_ty],
                value_types: vec![u32_ty],
                slot_local_words: PrimaryMap::new(),
                slot_param_words: PrimaryMap::new(),
                slot_array_param_layouts: PrimaryMap::new(),
                ret_slot_words: None,
                body: vec![
                    Stmt::Def(v0, Op::LoadVar(Var::Global(g_read_early))),
                    Stmt::Return(vec![v0]),
                ],
            }],
            exports: vec![],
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
        assert_eq!(
            prog.funcs[0].body[0],
            Stmt::Def(v0, Op::LoadVar(Var::Global(g_read_early)))
        );
        assert_eq!(prog.stmts[6], Stmt::Def(v3, Op::ConstBits(42)));
    }
}
