use kava_vocab::{Id, MAX_STMT_NESTING};

use crate::inline::{
    can_inline_branch_returns, inlined_branch_return_depth, single_tail_return, stmt_count,
    stmt_nesting_depth, InlineTarget,
};
use crate::ir::visit_stmts;
use crate::{LocalId, LowerArg, LowerFunc, LowerParam, LowerProgram, Op, Stmt, ValueId, Var, VarFrame};

const MAX_MAIN_CONST_BUILDER_STMTS: usize = 400;
const MAX_MAIN_STMTS: usize = 5000;

fn is_pure_const_builder(stmts: &[Stmt]) -> bool {
    let mut ok = true;
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::Def(_, op) => match op {
            Op::ConstBits(_)
            | Op::ConstString(_)
            | Op::LoadVar(_)
            | Op::Binary { .. }
            | Op::F64Binary { .. }
            | Op::F64Negate(_)
            | Op::Sqrt(_)
            | Op::ToF64 { .. }
            | Op::RoundToI64 { .. }
            | Op::RoundToU8 { .. } => {}
            Op::StringConcat { .. }
            | Op::StringLen(_)
            | Op::ToString { .. }
            | Op::ArrayGet { .. }
            | Op::ArrayLen(_)
            | Op::ArrayHandle(_)
            | Op::SlotGetWord { .. }
            | Op::SlotArrayGetWord { .. }
            | Op::SlotArrayLen(_)
            | Op::SlotArrayHandle(_)
            | Op::Call { .. } => ok = false,
        },
        Stmt::StoreVar(Var::Local(_), _)
        | Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::Return(_) => {}
        Stmt::StoreVar(Var::Global(_), _)
        | Stmt::While { .. }
        | Stmt::InitArray { .. }
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::Expect { .. }
        | Stmt::Fail { .. }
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
        | Stmt::CallSlot { .. } => ok = false,
    });
    ok
}

fn try_inline_main_builder(
    callee: &LowerFunc,
    args: &[LowerArg],
    ret_dsts: &[ValueId],
    target: &mut InlineTarget<'_>,
) -> bool {
    if callee.array_param_count != 0
        || callee.uses_slots()
        || !is_pure_const_builder(&callee.body)
        || ret_dsts.len() != callee.ret_tys.len()
        || callee.params.len() != args.len()
    {
        return false;
    }
    let callee_size = stmt_count(&callee.body);
    if callee_size > MAX_MAIN_CONST_BUILDER_STMTS || *target.size + callee_size > MAX_MAIN_STMTS {
        return false;
    }
    let single_ret = single_tail_return(callee);
    if single_ret.is_none() && !can_inline_branch_returns(&callee.body, ret_dsts.len()) {
        return false;
    }
    let added_depth = if single_ret.is_some() {
        stmt_nesting_depth(&callee.body)
    } else {
        inlined_branch_return_depth(&callee.body)
    };
    if added_depth > MAX_STMT_NESTING {
        return false;
    }

    let mut scalar_binds: Vec<(LocalId, ValueId)> = Vec::new();
    for (param, arg) in callee.params.iter().zip(args.iter()) {
        match (*param, *arg) {
            (LowerParam::Scalar(lid), LowerArg::Scalar(v)) => scalar_binds.push((lid, v)),
            (LowerParam::Scalar(_), _)
            | (LowerParam::Array(_), _)
            | (LowerParam::Slot(_), _)
            | (LowerParam::SlotArray(_), _) => return false,
        }
    }

    target.emit_inlined_body(
        callee,
        callee_size,
        single_ret,
        scalar_binds,
        &[],
        ret_dsts,
    );
    true
}

/// Inlines pure straight-line scalar/record builder calls in the top-level
/// prefix of `main` (before the first `While`) so downstream
/// `fold_constants_fixpoint` and `prune_dead` bake derived `const` records
/// (e.g. `_scale_rig(0.0112)`) into immediate `Op::ConstBits` at zero runtime
/// cost.
pub(crate) fn inline_main_const_builders(program: &mut LowerProgram, can_inline_callee: &[bool]) {
    let old_stmts = std::mem::take(&mut program.stmts);
    let mut main_size = stmt_count(&old_stmts);
    let mut out = Vec::with_capacity(old_stmts.len());
    let mut in_prefix = true;
    for stmt in old_stmts {
        if !in_prefix {
            out.push(stmt);
            continue;
        }
        match stmt {
            Stmt::While { .. } => {
                in_prefix = false;
                out.push(stmt);
            }
            Stmt::Def(dst, Op::Call { func, args }) => {
                let mut target = InlineTarget {
                    frame: VarFrame::Global(
                        &mut program.global_types,
                        &mut program.slot_global_words,
                    ),
                    value_types: &mut program.main_value_types,
                    size: &mut main_size,
                    out: &mut out,
                };
                let inlined = can_inline_callee[func.index()]
                    && try_inline_main_builder(
                        &program.funcs[func.index()],
                        &args,
                        &[dst],
                        &mut target,
                    );
                if !inlined {
                    out.push(Stmt::Def(dst, Op::Call { func, args }));
                }
            }
            Stmt::CallMulti { dsts, func, args } => {
                let mut target = InlineTarget {
                    frame: VarFrame::Global(
                        &mut program.global_types,
                        &mut program.slot_global_words,
                    ),
                    value_types: &mut program.main_value_types,
                    size: &mut main_size,
                    out: &mut out,
                };
                let inlined = can_inline_callee[func.index()]
                    && try_inline_main_builder(
                        &program.funcs[func.index()],
                        &args,
                        &dsts,
                        &mut target,
                    );
                if !inlined {
                    out.push(Stmt::CallMulti { dsts, func, args });
                }
            }
            Stmt::Def(_, _)
            | Stmt::IfElse { .. }
            | Stmt::IfStmt { .. }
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
        | Stmt::CallSlot { .. } => out.push(stmt),
        }
    }
    program.stmts = out;
}
