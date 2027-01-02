use kava_vocab::{Id, PrimaryMap, ScalarType};

use crate::{
    visit_stmts, ArrayParamId, Cond, FuncId, GlobalId, LowerArg, LowerFunc, LowerProgram, Op,
    Stmt, ValueId, Var,
};

fn collect_calls_into(stmts: &[Stmt], out: &mut Vec<FuncId>) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::Def(_, Op::Call { func, .. })
        | Stmt::CallVoid { func, .. }
        | Stmt::CallMulti { func, .. }
        | Stmt::CallSlot { func, .. } => out.push(*func),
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
}

fn remap_func_ids(stmts: &mut [Stmt], remap: &PrimaryMap<FuncId, Option<FuncId>>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(_, Op::Call { func, .. })
            | Stmt::CallVoid { func, .. }
            | Stmt::CallMulti { func, .. }
            | Stmt::CallSlot { func, .. } => {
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
        }
    }
}

fn prune_dead_funcs(
    program: &mut LowerProgram,
    func_array_param_slots: &mut Vec<Vec<Vec<ArrayParamId>>>,
    func_names: &mut Vec<String>,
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
    for &(_, fid) in &program.exports {
        worklist.push(fid);
    }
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
    let old_names = std::mem::take(func_names);
    assert_eq!(old_funcs.len(), old_slots.len());
    assert_eq!(old_funcs.len(), old_names.len());
    let mut new_funcs = Vec::with_capacity(next_id);
    let mut new_slots = Vec::with_capacity(next_id);
    let mut new_names = Vec::with_capacity(next_id);
    for (((func, slots), name), (_, &live)) in old_funcs
        .into_vec()
        .into_iter()
        .zip(old_slots)
        .zip(old_names)
        .zip(reachable.iter())
    {
        if live {
            new_funcs.push(func);
            new_slots.push(slots);
            new_names.push(name);
        }
    }
    for func in &mut new_funcs {
        remap_func_ids(&mut func.body, &remap);
    }
    remap_func_ids(&mut program.stmts, &remap);
    for (_, fid) in &mut program.exports {
        if let Some(new_id) = *remap.get(*fid) {
            *fid = new_id;
        } else {
            unreachable!("exported function must remain live");
        }
    }
    program.funcs = new_funcs;
    *func_array_param_slots = new_slots;
    *func_names = new_names;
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
        | Stmt::Fail { .. }
        | Stmt::StoreVar(Var::Local(_), _)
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
        | Stmt::CallSlot { .. } => true,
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
            LowerArg::Scalar(v)
            | LowerArg::ArrayHandle(v)
            | LowerArg::SlotArrayHandle(v) => *used.get_mut(v) = true,
            LowerArg::Slot { .. } => {}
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
            | Op::ArrayHandle(_)
            | Op::SlotGetWord { .. }
            | Op::SlotArrayLen(_)
            | Op::SlotArrayHandle(_) => {}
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
            | Op::RoundToU8 { value: v }
            | Op::ArrayGet { index: v, .. }
            | Op::SlotArrayGetWord { index: v, .. } => {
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
        | Stmt::Print { value, .. }
        | Stmt::SlotSetWord { value, .. } => {
            *used.get_mut(*value) = true;
        }
        Stmt::SlotArrayGet { index, .. } | Stmt::SlotArraySet { index, .. } => {
            *used.get_mut(*index) = true;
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
        Stmt::Fail { msg, .. } => {
            *used.get_mut(*msg) = true;
        }
        Stmt::Return(vals) => {
            for &v in vals {
                *used.get_mut(v) = true;
            }
        }
        Stmt::CallVoid { args, .. }
        | Stmt::CallMulti { args, .. }
        | Stmt::CallSlot { args, .. } => mark_args(args, used),
        Stmt::Line { x1, y1, x2, y2 } => {
            *used.get_mut(*x1) = true;
            *used.get_mut(*y1) = true;
            *used.get_mut(*x2) = true;
            *used.get_mut(*y2) = true;
        }
        Stmt::WriteBin { value, .. } => {
            *used.get_mut(*value) = true;
        }
        Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::Break
        | Stmt::Continue
        | Stmt::WriteFlush
        | Stmt::SlotCopy { .. }
        | Stmt::SlotZero { .. }
        | Stmt::InitSlotArray { .. }
        | Stmt::SlotArrayPush { .. }
        | Stmt::SlotArrayPop { .. }
        | Stmt::SlotArrayClear { .. } => {}
    });
}

fn is_pure_droppable_op(op: &Op) -> bool {
    match op {
        Op::ConstBits(_)
        | Op::ConstString(_)
        | Op::LoadVar(_)
        | Op::ArrayHandle(_)
        | Op::ArrayLen(_)
        | Op::SlotGetWord { .. }
        | Op::SlotArrayLen(_)
        | Op::SlotArrayHandle(_) => true,
        Op::StringConcat { .. }
        | Op::StringLen(_)
        | Op::ToString { .. }
        | Op::Binary { .. }
        | Op::F64Binary { .. }
        | Op::F64Negate(_)
        | Op::Sqrt(_)
        | Op::ToF64 { .. }
        | Op::RoundToI64 { .. }
        | Op::RoundToU8 { .. }
        | Op::ArrayGet { .. }
        | Op::SlotArrayGetWord { .. }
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
        | Stmt::CallSlot { .. } => true,
    });
}

fn collect_defined_values(stmts: &[Stmt], live: &mut PrimaryMap<ValueId, bool>) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::Def(v, _) => *live.get_mut(*v) = true,
        Stmt::IfElse { dst, .. } => *live.get_mut(*dst) = true,
        Stmt::CallMulti { dsts, .. } => {
            for &d in dsts {
                *live.get_mut(d) = true;
            }
        }
        Stmt::InitArray { .. }
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
        | Stmt::Expect { .. }
        | Stmt::Fail { .. }
        | Stmt::StoreVar(_, _)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::CallVoid { .. }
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

fn map_val(v: &mut ValueId, remap: &PrimaryMap<ValueId, Option<ValueId>>) {
    if let Some(new_v) = *remap.get(*v) {
        *v = new_v;
    } else {
        unreachable!("live value targets pruned ValueId");
    }
}

fn remap_args(args: &mut [LowerArg], remap: &PrimaryMap<ValueId, Option<ValueId>>) {
    for arg in args {
        match arg {
            LowerArg::Scalar(v)
            | LowerArg::ArrayHandle(v)
            | LowerArg::SlotArrayHandle(v) => map_val(v, remap),
            LowerArg::Slot { .. } => {}
        }
    }
}

fn remap_cond(cond: &mut Cond, remap: &PrimaryMap<ValueId, Option<ValueId>>) {
    match cond {
        Cond::Compare { left, right, .. } | Cond::StringEq { left, right, .. } => {
            map_val(left, remap);
            map_val(right, remap);
        }
    }
}

fn remap_value_ids(stmts: &mut [Stmt], remap: &PrimaryMap<ValueId, Option<ValueId>>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(v, op) => {
                map_val(v, remap);
                match op {
                    Op::ConstBits(_)
                    | Op::ConstString(_)
                    | Op::LoadVar(_)
                    | Op::ArrayLen(_)
                    | Op::ArrayHandle(_)
                    | Op::SlotGetWord { .. }
                    | Op::SlotArrayLen(_)
                    | Op::SlotArrayHandle(_) => {}
                    Op::StringConcat { left, right }
                    | Op::Binary { left, right, .. }
                    | Op::F64Binary { left, right, .. } => {
                        map_val(left, remap);
                        map_val(right, remap);
                    }
                    Op::StringLen(x)
                    | Op::ToString { value: x, .. }
                    | Op::F64Negate(x)
                    | Op::Sqrt(x)
                    | Op::ToF64 { value: x, .. }
                    | Op::RoundToI64 { value: x, .. }
                    | Op::RoundToU8 { value: x }
                    | Op::ArrayGet { index: x, .. }
                    | Op::SlotArrayGetWord { index: x, .. } => map_val(x, remap),
                    Op::Call { args, .. } => remap_args(args, remap),
                }
            }
            Stmt::InitArray { elements, .. } => {
                for e in elements {
                    map_val(e, remap);
                }
            }
            Stmt::ArraySet { index, value, .. } => {
                map_val(index, remap);
                map_val(value, remap);
            }
            Stmt::ArrayPush { value, .. }
            | Stmt::StoreVar(_, value)
            | Stmt::Print { value, .. }
            | Stmt::SlotSetWord { value, .. } => map_val(value, remap),
            Stmt::SlotArrayGet { index, .. } | Stmt::SlotArraySet { index, .. } => {
                map_val(index, remap);
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                remap_cond(cond, remap);
                remap_value_ids(then_stmts, remap);
                map_val(then_result, remap);
                remap_value_ids(else_stmts, remap);
                map_val(else_result, remap);
                map_val(dst, remap);
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                remap_cond(cond, remap);
                remap_value_ids(then_stmts, remap);
                remap_value_ids(else_stmts, remap);
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                ..
            } => {
                remap_value_ids(cond_stmts, remap);
                remap_cond(cond, remap);
                remap_value_ids(body, remap);
            }
            Stmt::Expect { left, right, .. } => {
                map_val(left, remap);
                map_val(right, remap);
            }
            Stmt::Fail { msg, .. } => map_val(msg, remap),
            Stmt::Return(vals) => {
                for v in vals {
                    map_val(v, remap);
                }
            }
            Stmt::CallVoid { args, .. } | Stmt::CallSlot { args, .. } => remap_args(args, remap),
            Stmt::CallMulti { dsts, args, .. } => {
                for d in dsts {
                    map_val(d, remap);
                }
                remap_args(args, remap);
            }
            Stmt::Line { x1, y1, x2, y2 } => {
                map_val(x1, remap);
                map_val(y1, remap);
                map_val(x2, remap);
                map_val(y2, remap);
            }
            Stmt::WriteBin { value, .. } => map_val(value, remap),
            Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Break
            | Stmt::Continue
            | Stmt::WriteFlush
            | Stmt::SlotCopy { .. }
            | Stmt::SlotZero { .. }
            | Stmt::InitSlotArray { .. }
            | Stmt::SlotArrayPush { .. }
            | Stmt::SlotArrayPop { .. }
            | Stmt::SlotArrayClear { .. } => {}
        }
    }
}

fn compact_value_ids(stmts: &mut [Stmt], value_types: &mut Vec<ScalarType>) {
    if value_types.is_empty() {
        return;
    }
    let mut live: PrimaryMap<ValueId, bool> = PrimaryMap::new();
    for _ in value_types.iter() {
        live.push(false);
    }
    collect_defined_values(stmts, &mut live);
    collect_used_values(stmts, &mut live);

    let mut remap: PrimaryMap<ValueId, Option<ValueId>> = PrimaryMap::new();
    let mut new_types: Vec<ScalarType> = Vec::new();
    let mut all_live = true;
    for (&ty, (_, &keep)) in value_types.iter().zip(live.iter()) {
        if keep {
            remap.push(Some(ValueId::from_index(new_types.len())));
            new_types.push(ty);
        } else {
            remap.push(None);
            all_live = false;
        }
    }
    if all_live {
        return;
    }
    remap_value_ids(stmts, &remap);
    *value_types = new_types;
}

fn prune_block_dead_pure_defs(stmts: &mut Vec<Stmt>, value_types: &mut Vec<ScalarType>) {
    if value_types.is_empty() {
        return;
    }
    let mut used: PrimaryMap<ValueId, bool> = PrimaryMap::new();
    for _ in 0..value_types.len() {
        used.push(false);
    }
    collect_used_values(stmts, &mut used);
    drop_dead_pure_defs(stmts, &used);
    compact_value_ids(stmts, value_types);
}

/// Removes functions unreachable from `main` (e.g. after inlining), drops
/// unread globals (e.g. after `fold_const_globals`) together with their
/// dead `StoreVar`s, drops now-unused pure `Def`s (`ConstBits`, `ConstString`,
/// `LoadVar`, `ArrayHandle`, `ArrayLen`), and compacts surviving `ValueId`s so
/// backends do not allocate dead temp locals/slots.
pub(crate) fn prune_dead(
    program: &mut LowerProgram,
    func_array_param_slots: &mut Vec<Vec<Vec<ArrayParamId>>>,
    func_names: &mut Vec<String>,
) {
    prune_dead_funcs(program, func_array_param_slots, func_names);
    prune_dead_globals(program);
    crate::prune_globals::prune_dead_slot_globals(program);
    for func in &mut program.funcs {
        prune_block_dead_pure_defs(&mut func.body, &mut func.value_types);
    }
    prune_block_dead_pure_defs(&mut program.stmts, &mut program.main_value_types);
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
            slot_global_words: PrimaryMap::new(),
            slot_array_layouts: PrimaryMap::new(),
            funcs: vec![
                LowerFunc {
                    params: vec![],
                    local_types: vec![],
                    array_param_count: 0,
                    ret_tys: vec![],
                    value_types: vec![i64_ty],
                    slot_local_words: PrimaryMap::new(),
                    slot_param_words: PrimaryMap::new(),
                    slot_array_param_layouts: PrimaryMap::new(),
                    ret_slot_words: None,
                    body: vec![Stmt::Def(v0, Op::LoadVar(Var::Global(g_dead)))],
                },
                LowerFunc {
                    params: vec![],
                    local_types: vec![],
                    array_param_count: 0,
                    ret_tys: vec![i64_ty],
                    value_types: vec![i64_ty],
                    slot_local_words: PrimaryMap::new(),
                    slot_param_words: PrimaryMap::new(),
                    slot_array_param_layouts: PrimaryMap::new(),
                    ret_slot_words: None,
                    body: vec![
                        Stmt::Def(v0, Op::LoadVar(Var::Global(g_live))),
                        Stmt::Return(vec![v0]),
                    ],
                },
            ],
            exports: vec![],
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
        let mut names = vec!["dead".to_owned(), "live".to_owned()];
        prune_dead(&mut prog, &mut param_slots, &mut names);
        assert_eq!(names, vec!["live".to_owned()]);

        assert_eq!(prog.funcs.len(), 1);
        assert_eq!(param_slots.len(), 1);
        assert!(param_slots[0].is_empty());
        assert_eq!(prog.global_types, vec![i64_ty]);
        // `g_live` remapped to GlobalId(0), `f_live` remapped to FuncId(0),
        // `v0`, `v3`, `v4` dead pure defs dropped and surviving ValueIds compacted to 0..2.
        assert_eq!(prog.main_value_types, vec![i64_ty; 2]);
        assert_eq!(
            prog.funcs[0].body[0],
            Stmt::Def(v0, Op::LoadVar(Var::Global(GlobalId::from_index(0))))
        );
        assert_eq!(
            prog.stmts,
            vec![
                Stmt::Def(v0, Op::ConstBits(222)),
                Stmt::StoreVar(Var::Global(GlobalId::from_index(0)), v0),
                Stmt::Def(
                    v1,
                    Op::Call {
                        func: FuncId::from_index(0),
                        args: vec![],
                    },
                ),
                Stmt::Print {
                    fmt: crate::ValueFmt::Scalar(i64_ty),
                    value: v1,
                    newline: true,
                },
            ]
        );
        assert!(crate::verify(&prog).is_ok());
    }
}
