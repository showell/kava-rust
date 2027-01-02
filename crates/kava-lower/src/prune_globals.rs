use kava_vocab::PrimaryMap;

use crate::{visit_stmts, LowerArg, LowerProgram, Op, SlotGlobalId, SlotRef, Stmt};

fn mark_slot_ref(slot: SlotRef, live: &mut PrimaryMap<SlotGlobalId, bool>) {
    if let SlotRef::Global(sg) = slot {
        *live.get_mut(sg) = true;
    }
}

fn mark_arg_slots(args: &[LowerArg], live: &mut PrimaryMap<SlotGlobalId, bool>) {
    for arg in args {
        if let LowerArg::Slot { slot, .. } = *arg {
            mark_slot_ref(slot, live);
        }
    }
}

fn collect_live_slot_globals(stmts: &[Stmt], live: &mut PrimaryMap<SlotGlobalId, bool>) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::Def(_, Op::SlotGetWord { src, .. }) => mark_slot_ref(*src, live),
        Stmt::Def(_, Op::Call { args, .. })
        | Stmt::CallVoid { args, .. }
        | Stmt::CallMulti { args, .. } => mark_arg_slots(args, live),
        Stmt::CallSlot { args, ret_dst, .. } => {
            mark_arg_slots(args, live);
            // Never drop an effectful CallSlot; its destination must stay live.
            mark_slot_ref(*ret_dst, live);
        }
        Stmt::SlotCopy { src, .. } => mark_slot_ref(*src, live),
        Stmt::SlotArrayGet { dst, .. } => {
            // Never drop a trapping SlotArrayGet; its destination must stay live.
            mark_slot_ref(*dst, live);
        }
        Stmt::SlotArraySet { src, .. } | Stmt::SlotArrayPush { src, .. } => {
            mark_slot_ref(*src, live);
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
        | Stmt::SlotSetWord { .. }
        | Stmt::SlotZero { .. }
        | Stmt::InitSlotArray { .. }
        | Stmt::SlotArrayPop { .. }
        | Stmt::SlotArrayClear { .. } => {}
    });
}

fn remap_slot_ref(slot: &mut SlotRef, remap: &PrimaryMap<SlotGlobalId, Option<SlotGlobalId>>) {
    if let SlotRef::Global(sg) = slot {
        if let Some(new_sg) = *remap.get(*sg) {
            *sg = new_sg;
        } else {
            unreachable!("live slot reference targets pruned SlotGlobalId");
        }
    }
}

fn remap_arg_slots(args: &mut [LowerArg], remap: &PrimaryMap<SlotGlobalId, Option<SlotGlobalId>>) {
    for arg in args {
        if let LowerArg::Slot { slot, .. } = arg {
            remap_slot_ref(slot, remap);
        }
    }
}

fn rewrite_and_drop_dead_slot_globals(
    stmts: &mut Vec<Stmt>,
    remap: &PrimaryMap<SlotGlobalId, Option<SlotGlobalId>>,
) {
    stmts.retain_mut(|stmt| match stmt {
        Stmt::SlotSetWord { dst, .. } | Stmt::SlotZero { dst, .. } => match dst {
            SlotRef::Global(sg) => match *remap.get(*sg) {
                Some(new_sg) => {
                    *sg = new_sg;
                    true
                }
                None => false,
            },
            SlotRef::Local(_) | SlotRef::Param(_) | SlotRef::Ret => true,
        },
        Stmt::SlotCopy { dst, src, .. } => {
            if let SlotRef::Global(sg) = dst {
                match *remap.get(*sg) {
                    Some(new_sg) => *sg = new_sg,
                    None => return false,
                }
            }
            remap_slot_ref(src, remap);
            true
        }
        Stmt::Def(_, Op::SlotGetWord { src, .. }) => {
            remap_slot_ref(src, remap);
            true
        }
        Stmt::Def(_, Op::Call { args, .. })
        | Stmt::CallVoid { args, .. }
        | Stmt::CallMulti { args, .. } => {
            remap_arg_slots(args, remap);
            true
        }
        Stmt::CallSlot { args, ret_dst, .. } => {
            remap_arg_slots(args, remap);
            remap_slot_ref(ret_dst, remap);
            true
        }
        Stmt::SlotArrayGet { dst, .. } => {
            remap_slot_ref(dst, remap);
            true
        }
        Stmt::SlotArraySet { src, .. } | Stmt::SlotArrayPush { src, .. } => {
            remap_slot_ref(src, remap);
            true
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
            rewrite_and_drop_dead_slot_globals(then_stmts, remap);
            rewrite_and_drop_dead_slot_globals(else_stmts, remap);
            true
        }
        Stmt::While {
            cond_stmts, body, ..
        } => {
            rewrite_and_drop_dead_slot_globals(cond_stmts, remap);
            rewrite_and_drop_dead_slot_globals(body, remap);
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
        | Stmt::StoreVar(_, _)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::WriteBin { .. }
        | Stmt::WriteFlush
        | Stmt::InitSlotArray { .. }
        | Stmt::SlotArrayPop { .. }
        | Stmt::SlotArrayClear { .. } => true,
    });
}

/// Drops dead `SlotGlobalId`s (never read and never written by an effectful
/// `CallSlot`/`SlotArrayGet`) together with pure writes (`SlotSetWord`,
/// `SlotZero`, `SlotCopy`) targeting them, and compacts `slot_global_words`.
pub(crate) fn prune_dead_slot_globals(program: &mut LowerProgram) {
    loop {
        if program.slot_global_words.is_empty() {
            return;
        }
        let mut live: PrimaryMap<SlotGlobalId, bool> = PrimaryMap::new();
        for _ in program.slot_global_words.iter() {
            live.push(false);
        }
        collect_live_slot_globals(&program.stmts, &mut live);
        for func in &program.funcs {
            collect_live_slot_globals(&func.body, &mut live);
        }

        let mut remap: PrimaryMap<SlotGlobalId, Option<SlotGlobalId>> = PrimaryMap::new();
        let mut new_words: PrimaryMap<SlotGlobalId, u32> = PrimaryMap::new();
        let mut all_live = true;
        for (sg, &words) in program.slot_global_words.iter() {
            if *live.get(sg) {
                remap.push(Some(new_words.push(words)));
            } else {
                remap.push(None);
                all_live = false;
            }
        }
        if all_live {
            return;
        }
        for func in &mut program.funcs {
            rewrite_and_drop_dead_slot_globals(&mut func.body, &remap);
        }
        rewrite_and_drop_dead_slot_globals(&mut program.stmts, &remap);
        program.slot_global_words = new_words;
    }
}
