use kava_vocab::{Id, PrimaryMap, ScalarType};

use crate::{
    visit_stmts, ArrayParamId, Cond, FuncId, GlobalId, LowerArg, LowerFunc, LowerProgram, Op,
    Stmt, ValueId, Var,
};

fn collect_calls_into(stmts: &[Stmt], out: &mut Vec<FuncId>) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::Def(_, Op::Call { func, .. })
        | Stmt::CallVoid { func, .. }
        | Stmt::CallMulti { func, .. } => out.push(*func),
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
}

fn remap_func_ids(stmts: &mut [Stmt], remap: &PrimaryMap<FuncId, Option<FuncId>>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(_, Op::Call { func, .. })
            | Stmt::CallVoid { func, .. }
            | Stmt::CallMulti { func, .. } => {
                if let Some(new_id) = *remap.get(*func) {
                    *func = new_id;
                } else {
                    unreachable!("live call targets pruned function");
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
                remap_func_ids(then_stmts, remap);
                remap_func_ids(else_stmts, remap);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                remap_func_ids(cond_stmts, remap);
                remap_func_ids(body, remap);
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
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
        }
    }
}

fn prune_dead_funcs(
    program: &mut LowerProgram,
    func_array_param_slots: &mut Vec<Vec<Vec<ArrayParamId>>>,
) {
    if program.funcs.is_empty() {
        return;
    }
    let mut old_funcs: PrimaryMap<FuncId, LowerFunc> = PrimaryMap::new();
    for f in std::mem::take(&mut program.funcs) {
        old_funcs.push(f);
    }
    let mut reachable: PrimaryMap<FuncId, bool> = PrimaryMap::new();
    for _ in old_funcs.iter() {
        reachable.push(false);
    }
    let mut worklist = Vec::new();
    collect_calls_into(&program.stmts, &mut worklist);
    while let Some(fid) = worklist.pop() {
        if !*reachable.get(fid) {
            *reachable.get_mut(fid) = true;
            collect_calls_into(&old_funcs.get(fid).body, &mut worklist);
        }
    }

    let mut remap: PrimaryMap<FuncId, Option<FuncId>> = PrimaryMap::new();
    let mut next_id = 0usize;
    let mut all_live = true;
    for (_, &live) in reachable.iter() {
        if live {
            remap.push(Some(FuncId::from_index(next_id)));
            next_id += 1;
        } else {
            remap.push(None);
            all_live = false;
        }
    }
    if all_live {
        program.funcs = old_funcs.into_vec();
        return;
    }

    let old_slots = std::mem::take(func_array_param_slots);
    assert_eq!(old_funcs.len(), old_slots.len());
    let mut new_funcs = Vec::with_capacity(next_id);
    let mut new_slots = Vec::with_capacity(next_id);
    for ((func, slots), (_, &live)) in old_funcs
        .into_vec()
        .into_iter()
        .zip(old_slots)
        .zip(reachable.iter())
    {
        if live {
            new_funcs.push(func);
            new_slots.push(slots);
        }
    }
    for func in &mut new_funcs {
        remap_func_ids(&mut func.body, &remap);
    }
    remap_func_ids(&mut program.stmts, &remap);
    program.funcs = new_funcs;
    *func_array_param_slots = new_slots;
}

fn collect_read_globals(stmts: &[Stmt], read: &mut PrimaryMap<GlobalId, bool>) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::Def(_, Op::LoadVar(Var::Global(g))) = stmt {
            *read.get_mut(*g) = true;
        }
    });
}

fn rewrite_and_drop_dead_globals(
    stmts: &mut Vec<Stmt>,
    remap: &PrimaryMap<GlobalId, Option<GlobalId>>,
) {
    stmts.retain_mut(|stmt| match stmt {
        Stmt::StoreVar(Var::Global(g), _) => match *remap.get(*g) {
            Some(new_g) => {
                *g = new_g;
                true
            }
            None => false,
        },
        Stmt::Def(_, Op::LoadVar(Var::Global(g))) => {
            if let Some(new_g) = *remap.get(*g) {
                *g = new_g;
                true
            } else {
                unreachable!("live load targets pruned global");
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
            rewrite_and_drop_dead_globals(then_stmts, remap);
            rewrite_and_drop_dead_globals(else_stmts, remap);
            true
        }
        Stmt::While {
            cond_stmts, body, ..
        } => {
            rewrite_and_drop_dead_globals(cond_stmts, remap);
            rewrite_and_drop_dead_globals(body, remap);
            true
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
        | Stmt::CallVoid { .. }
        | Stmt::CallMulti { .. }
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::Background { .. }
        | Stmt::Stroke { .. }
        | Stmt::Fill { .. }
        | Stmt::Circle { .. }
        | Stmt::Polygon { .. }
        | Stmt::Frame { .. } => true,
    });
}

fn prune_dead_globals(program: &mut LowerProgram) {
    if program.global_types.is_empty() {
        return;
    }
    let mut read: PrimaryMap<GlobalId, bool> = PrimaryMap::new();
    for _ in &program.global_types {
        read.push(false);
    }
    collect_read_globals(&program.stmts, &mut read);
    for func in &program.funcs {
        collect_read_globals(&func.body, &mut read);
    }

    let mut remap: PrimaryMap<GlobalId, Option<GlobalId>> = PrimaryMap::new();
    let mut new_types: Vec<ScalarType> = Vec::new();
    let mut all_live = true;
    for (&ty, (_, &live)) in program.global_types.iter().zip(read.iter()) {
        if live {
            remap.push(Some(GlobalId::from_index(new_types.len())));
            new_types.push(ty);
        } else {
            remap.push(None);
            all_live = false;
        }
    }
    if all_live {
        return;
    }
    for func in &mut program.funcs {
        rewrite_and_drop_dead_globals(&mut func.body, &remap);
    }
    rewrite_and_drop_dead_globals(&mut program.stmts, &remap);
    program.global_types = new_types;
}

fn mark_args(args: &[LowerArg], used: &mut PrimaryMap<ValueId, bool>) {
    for arg in args {
        match *arg {
            LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) => *used.get_mut(v) = true,
        }
    }
}

fn mark_cond(cond: &Cond, used: &mut PrimaryMap<ValueId, bool>) {
    let (l, r) = cond.operands();
    *used.get_mut(l) = true;
    *used.get_mut(r) = true;
}

fn collect_used_values(stmts: &[Stmt], used: &mut PrimaryMap<ValueId, bool>) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::Def(_, op) => match op {
            Op::ConstBits(_)
            | Op::ConstString(_)
            | Op::LoadVar(_)
            | Op::ArrayLen(_)
            | Op::ArrayHandle(_) => {}
            Op::StringConcat { left, right }
            | Op::Binary { left, right, .. }
            | Op::F64Binary { left, right, .. } => {
                *used.get_mut(*left) = true;
                *used.get_mut(*right) = true;
            }
            Op::StringLen(v)
            | Op::ToString { value: v, .. }
            | Op::F64Negate(v)
            | Op::Sqrt(v)
            | Op::ToF64 { value: v, .. }
            | Op::RoundToI64 { value: v, .. }
            | Op::ArrayGet { index: v, .. } => {
                *used.get_mut(*v) = true;
            }
            Op::Call { args, .. } => mark_args(args, used),
        },
        Stmt::InitArray { elements, .. } => {
            for &e in elements {
                *used.get_mut(e) = true;
            }
        }
        Stmt::ArraySet { index, value, .. } => {
            *used.get_mut(*index) = true;
            *used.get_mut(*value) = true;
        }
        Stmt::ArrayPush { value, .. }
        | Stmt::StoreVar(_, value)
        | Stmt::Print { value, .. } => {
            *used.get_mut(*value) = true;
        }
        Stmt::IfElse {
            cond,
            then_result,
            else_result,
            ..
        } => {
            mark_cond(cond, used);
            *used.get_mut(*then_result) = true;
            *used.get_mut(*else_result) = true;
        }
        Stmt::IfStmt { cond, .. } | Stmt::While { cond, .. } => mark_cond(cond, used),
        Stmt::Expect { left, right, .. } => {
            *used.get_mut(*left) = true;
            *used.get_mut(*right) = true;
        }
        Stmt::Return(vals) => {
            for &v in vals {
                *used.get_mut(v) = true;
            }
        }
        Stmt::CallVoid { args, .. } | Stmt::CallMulti { args, .. } => mark_args(args, used),
        Stmt::Line { x1, y1, x2, y2 } => {
            *used.get_mut(*x1) = true;
            *used.get_mut(*y1) = true;
            *used.get_mut(*x2) = true;
            *used.get_mut(*y2) = true;
        }
        Stmt::Background { color } | Stmt::Fill { color } => {
            *used.get_mut(*color) = true;
        }
        Stmt::Stroke { color, width } => {
            *used.get_mut(*color) = true;
            *used.get_mut(*width) = true;
        }
        Stmt::Circle { cx, cy, r } => {
            *used.get_mut(*cx) = true;
            *used.get_mut(*cy) = true;
            *used.get_mut(*r) = true;
        }
        Stmt::Frame { ms } => {
            *used.get_mut(*ms) = true;
        }
        Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Polygon { .. } => {}
    });
}

fn is_pure_droppable_op(op: &Op) -> bool {
    match op {
        Op::ConstBits(_)
        | Op::ConstString(_)
        | Op::LoadVar(_)
        | Op::ArrayHandle(_)
        | Op::ArrayLen(_) => true,
        Op::StringConcat { .. }
        | Op::StringLen(_)
        | Op::ToString { .. }
        | Op::Binary { .. }
        | Op::F64Binary { .. }
        | Op::F64Negate(_)
        | Op::Sqrt(_)
        | Op::ToF64 { .. }
        | Op::RoundToI64 { .. }
        | Op::ArrayGet { .. }
        | Op::Call { .. } => false,
    }
}

fn drop_dead_pure_defs(stmts: &mut Vec<Stmt>, used: &PrimaryMap<ValueId, bool>) {
    stmts.retain_mut(|stmt| match stmt {
        Stmt::Def(v, op) => *used.get(*v) || !is_pure_droppable_op(op),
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
            drop_dead_pure_defs(then_stmts, used);
            drop_dead_pure_defs(else_stmts, used);
            true
        }
        Stmt::While {
            cond_stmts, body, ..
        } => {
            drop_dead_pure_defs(cond_stmts, used);
            drop_dead_pure_defs(body, used);
            true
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
        | Stmt::Frame { .. } => true,
    });
}

fn prune_block_dead_pure_defs(stmts: &mut Vec<Stmt>, value_count: usize) {
    if value_count == 0 {
        return;
    }
    let mut used: PrimaryMap<ValueId, bool> = PrimaryMap::new();
    for _ in 0..value_count {
        used.push(false);
    }
    collect_used_values(stmts, &mut used);
    drop_dead_pure_defs(stmts, &used);
}

/// Removes functions unreachable from `main` (e.g. after inlining), drops
/// unread globals (e.g. after `fold_const_globals`) together with their
/// dead `StoreVar`s, and drops now-unused pure `Def`s (`ConstBits`,
/// `ConstString`, `LoadVar`, `ArrayHandle`, `ArrayLen`).
pub(crate) fn prune_dead(
    program: &mut LowerProgram,
    func_array_param_slots: &mut Vec<Vec<Vec<ArrayParamId>>>,
) {
    prune_dead_funcs(program, func_array_param_slots);
    prune_dead_globals(program);
    for func in &mut program.funcs {
        prune_block_dead_pure_defs(&mut func.body, func.value_types.len());
    }
    prune_block_dead_pure_defs(&mut program.stmts, program.main_value_types.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_vocab::IntegerType;

    #[test]
    fn prunes_unreachable_funcs_unread_globals_and_dead_pure_defs() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let g_dead = GlobalId::from_index(0);
        let g_live = GlobalId::from_index(1);
        let f_dead = FuncId::from_index(0);
        let f_live = FuncId::from_index(1);
        let v0 = ValueId::from_index(0);
        let v1 = ValueId::from_index(1);
        let v2 = ValueId::from_index(2);
        let v3 = ValueId::from_index(3);
        let v4 = ValueId::from_index(4);

        let mut prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![i64_ty, i64_ty],
            array_count: 0,
            funcs: vec![
                LowerFunc {
                    params: vec![],
                    local_types: vec![],
                    array_param_count: 0,
                    ret_tys: vec![],
                    value_types: vec![i64_ty],
                    body: vec![Stmt::Def(v0, Op::LoadVar(Var::Global(g_dead)))],
                },
                LowerFunc {
                    params: vec![],
                    local_types: vec![],
                    array_param_count: 0,
                    ret_tys: vec![i64_ty],
                    value_types: vec![i64_ty],
                    body: vec![
                        Stmt::Def(v0, Op::LoadVar(Var::Global(g_live))),
                        Stmt::Return(vec![v0]),
                    ],
                },
            ],
            main_value_types: vec![i64_ty; 5],
            stmts: vec![
                Stmt::Def(v0, Op::ConstBits(111)),
                Stmt::StoreVar(Var::Global(g_dead), v0),
                Stmt::Def(v1, Op::ConstBits(222)),
                Stmt::StoreVar(Var::Global(g_live), v1),
                Stmt::Def(
                    v2,
                    Op::Call {
                        func: f_live,
                        args: vec![],
                    },
                ),
                Stmt::Def(v3, Op::ConstBits(999)),
                Stmt::Def(v4, Op::LoadVar(Var::Global(g_live))),
                Stmt::Print {
                    fmt: crate::ValueFmt::Scalar(i64_ty),
                    value: v2,
                    newline: true,
                },
            ],
        };
        let _ = f_dead;
        let mut param_slots = vec![vec![vec![ArrayParamId::from_index(0)]], vec![]];
        prune_dead(&mut prog, &mut param_slots);

        assert_eq!(prog.funcs.len(), 1);
        assert_eq!(param_slots.len(), 1);
        assert!(param_slots[0].is_empty());
        assert_eq!(prog.global_types, vec![i64_ty]);
        // `g_live` remapped to GlobalId(0), `f_live` remapped to FuncId(0),
        // `v0`, `v3`, `v4` dead pure defs dropped.
        assert_eq!(
            prog.funcs[0].body[0],
            Stmt::Def(v0, Op::LoadVar(Var::Global(GlobalId::from_index(0))))
        );
        assert_eq!(
            prog.stmts,
            vec![
                Stmt::Def(v1, Op::ConstBits(222)),
                Stmt::StoreVar(Var::Global(GlobalId::from_index(0)), v1),
                Stmt::Def(
                    v2,
                    Op::Call {
                        func: FuncId::from_index(0),
                        args: vec![],
                    },
                ),
                Stmt::Print {
                    fmt: crate::ValueFmt::Scalar(i64_ty),
                    value: v2,
                    newline: true,
                },
            ]
        );
        assert!(crate::verify(&prog).is_ok());
    }
}
