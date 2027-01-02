use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{Id, PrimaryMap, ScalarType, DEPTH_LIMIT, MAX_STMT_NESTING};

use crate::inline_remap::{contains_return, Remap};
use crate::ir::visit_stmts;
use crate::{
    ArrayRef, FuncId, LocalId, LowerArg, LowerFunc, LowerParam, LowerProgram, Op, SlotLocalId,
    Stmt, ValueId, Var, VarFrame,
};

const TINY_CALLEE_STMTS: usize = 16;
const SMALL_CALLEE_STMTS: usize = 40;
const MAX_SMALL_TOTAL_STMTS: usize = 600;
const SMALL_LEAF_STMTS: usize = 85;
const MAX_SINGLE_USE_STMTS: usize = 160;
const MAX_LOOP_CALLEE_STMTS: usize = 300;
const MAX_LOOP_TOTAL_STMTS: usize = 1800;
const MAX_CALLER_STMTS: usize = 2500;

fn is_straight_line_leaf(stmts: &[Stmt]) -> bool {
    let mut ok = true;
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::While { .. }
        | Stmt::Def(_, Op::Call { .. })
        | Stmt::CallVoid { .. }
        | Stmt::CallMulti { .. }
        | Stmt::CallSlot { .. }
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::WriteBin { .. }
        | Stmt::WriteFlush => ok = false,
        Stmt::Def(_, _)
        | Stmt::InitArray { .. }
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::Expect { .. }
        | Stmt::Fail { .. }
        | Stmt::StoreVar(_, _)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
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
    ok
}

pub(crate) fn stmt_count(stmts: &[Stmt]) -> usize {
    let mut n = 0;
    visit_stmts(stmts, &mut |_| n += 1);
    n
}

pub(crate) fn stmt_nesting_depth(stmts: &[Stmt]) -> usize {
    let mut max_d = 0;
    for s in stmts {
        let d = match s {
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            }
            | Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => 1 + stmt_nesting_depth(then_stmts).max(stmt_nesting_depth(else_stmts)),
            Stmt::While {
                cond_stmts, body, ..
            } => 1 + stmt_nesting_depth(cond_stmts).max(stmt_nesting_depth(body)),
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
            | Stmt::CallSlot { .. } => 0,
        };
        max_d = max_d.max(d);
    }
    max_d
}

/// Computes the exact nesting depth produced by `Remap::stmts_with_ret`,
/// accounting for each early-return guard folding trailing statements into its
/// sibling branch.
pub(crate) fn inlined_branch_return_depth(stmts: &[Stmt]) -> usize {
    let mut max_d = 0;
    for (i, s) in stmts.iter().enumerate() {
        match s {
            Stmt::Return(_) => return max_d,
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                let then_has = contains_return(then_stmts);
                let else_has = contains_return(else_stmts);
                match (then_has, else_has) {
                    (false, false) => {
                        let d = 1 + stmt_nesting_depth(then_stmts)
                            .max(stmt_nesting_depth(else_stmts));
                        max_d = max_d.max(d);
                    }
                    (true, true) => {
                        let d = 1 + inlined_branch_return_depth(then_stmts)
                            .max(inlined_branch_return_depth(else_stmts));
                        return max_d.max(d);
                    }
                    (true, false) => {
                        let td = inlined_branch_return_depth(then_stmts);
                        let ed = stmt_nesting_depth(else_stmts)
                            .max(inlined_branch_return_depth(&stmts[i + 1..]));
                        return max_d.max(1 + td.max(ed));
                    }
                    (false, true) => {
                        let td = stmt_nesting_depth(then_stmts)
                            .max(inlined_branch_return_depth(&stmts[i + 1..]));
                        let ed = inlined_branch_return_depth(else_stmts);
                        return max_d.max(1 + td.max(ed));
                    }
                }
            }
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            } => {
                let d = 1 + stmt_nesting_depth(then_stmts).max(stmt_nesting_depth(else_stmts));
                max_d = max_d.max(d);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                let d = 1 + stmt_nesting_depth(cond_stmts).max(stmt_nesting_depth(body));
                max_d = max_d.max(d);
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
    max_d
}

fn collect_calls(stmts: &[Stmt], out: &mut BTreeSet<FuncId>) {
    visit_stmts(stmts, &mut |s| match s {
        Stmt::Def(_, Op::Call { func, .. })
        | Stmt::CallVoid { func, .. }
        | Stmt::CallMulti { func, .. }
        | Stmt::CallSlot { func, .. } => {
            out.insert(*func);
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
}

/// Returns `true` if every path through `stmts` terminates in a `Stmt::Return`.
fn always_returns_in_block(stmts: &[Stmt]) -> bool {
    for s in stmts {
        match s {
            Stmt::Return(_) | Stmt::Fail { .. } => return true,
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } if always_returns_in_block(then_stmts) && always_returns_in_block(else_stmts) => {
                return true;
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
    false
}

/// Returns `true` if `stmts` can be inlined via structured return-to-local
/// lowering: no `Return` inside `While`/`IfElse`, every `Return` matches
/// `expected_ret_len`, and every `IfStmt` branch that contains a `Return`
/// always returns on that branch so trailing statements fold cleanly into the
/// non-returning branch.
pub(crate) fn can_inline_branch_returns(stmts: &[Stmt], expected_ret_len: usize) -> bool {
    if !contains_return(stmts) {
        return expected_ret_len == 0;
    }
    for (i, s) in stmts.iter().enumerate() {
        match s {
            Stmt::Return(vals) => {
                return i + 1 == stmts.len() && vals.len() == expected_ret_len;
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                if contains_return(cond_stmts) || contains_return(body) {
                    return false;
                }
            }
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            } => {
                if contains_return(then_stmts) || contains_return(else_stmts) {
                    return false;
                }
            }
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                let then_has = contains_return(then_stmts);
                let else_has = contains_return(else_stmts);
                match (then_has, else_has) {
                    (false, false) => {}
                    (true, true) => {
                        return i + 1 == stmts.len()
                            && always_returns_in_block(then_stmts)
                            && always_returns_in_block(else_stmts)
                            && can_inline_branch_returns(then_stmts, expected_ret_len)
                            && can_inline_branch_returns(else_stmts, expected_ret_len);
                    }
                    (true, false) => {
                        return always_returns_in_block(then_stmts)
                            && can_inline_branch_returns(then_stmts, expected_ret_len)
                            && can_inline_branch_returns(&stmts[i + 1..], expected_ret_len);
                    }
                    (false, true) => {
                        return always_returns_in_block(else_stmts)
                            && can_inline_branch_returns(else_stmts, expected_ret_len)
                            && can_inline_branch_returns(&stmts[i + 1..], expected_ret_len);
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
            | Stmt::StoreVar(_, _)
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
    false
}

/// Returns `Some(ret_vals)` if `func` has no early returns inside control flow
/// and at most one `Stmt::Return` as its final top-level statement.
pub(crate) fn single_tail_return(func: &LowerFunc) -> Option<Vec<ValueId>> {
    let returns_value = !func.ret_tys.is_empty();
    if func.body.is_empty() {
        return (!returns_value).then_some(Vec::new());
    }
    let last_idx = func.body.len() - 1;
    if contains_return(&func.body[..last_idx]) {
        return None;
    }
    if let Stmt::Return(vals) = &func.body[last_idx] {
        (vals.len() == func.ret_tys.len()).then(|| vals.clone())
    } else if !returns_value && !contains_return(&func.body[last_idx..]) {
        Some(Vec::new())
    } else {
        None
    }
}

fn reachable_from(start: FuncId, adj: &[BTreeSet<FuncId>]) -> Vec<bool> {
    let mut seen = vec![false; adj.len()];
    let mut stack: Vec<FuncId> = adj[start.index()].iter().copied().collect();
    while let Some(cur) = stack.pop() {
        if !seen[cur.index()] {
            seen[cur.index()] = true;
            for &next in &adj[cur.index()] {
                if !seen[next.index()] {
                    stack.push(next);
                }
            }
        }
    }
    seen
}

struct CallerCtx<'a> {
    funcs: &'a [LowerFunc],
    can_inline_callee: &'a [bool],
    call_counts: &'a [usize],
    caller_id: FuncId,
    local_types: Vec<ScalarType>,
    slot_local_words: PrimaryMap<SlotLocalId, u32>,
    value_types: Vec<ScalarType>,
    size: usize,
    depth: usize,
    loop_depth: usize,
}

pub(crate) struct InlineTarget<'a> {
    pub(crate) frame: VarFrame<'a>,
    pub(crate) value_types: &'a mut Vec<ScalarType>,
    pub(crate) size: &'a mut usize,
    pub(crate) out: &'a mut Vec<Stmt>,
}

impl InlineTarget<'_> {
    pub(crate) fn emit_inlined_body(
        &mut self,
        callee: &LowerFunc,
        callee_size: usize,
        single_ret: Option<Vec<ValueId>>,
        scalar_binds: Vec<(LocalId, ValueId)>,
        arr_map: &[ArrayRef],
        ret_dsts: &[ValueId],
    ) {
        let mut local_map = Vec::with_capacity(callee.local_types.len());
        for &ty in &callee.local_types {
            local_map.push(self.frame.mint(ty));
        }

        let Some(ret_vals) = single_ret else {
            let mut val_map = Vec::with_capacity(callee.value_types.len());
            for &ty in &callee.value_types {
                let id = ValueId::from_index(self.value_types.len());
                self.value_types.push(ty);
                val_map.push(id);
            }
            let mut ret_vars = Vec::with_capacity(callee.ret_tys.len());
            for &ty in &callee.ret_tys {
                ret_vars.push(self.frame.mint(ty));
            }
            for (lid, arg_val) in scalar_binds {
                self.out
                    .push(Stmt::StoreVar(local_map[lid.index()], arg_val));
            }
            let remap = Remap {
                val_map: &val_map,
                local_map: &local_map,
                arr_map,
            };
            let before = self.out.len();
            remap.stmts_with_ret(&callee.body, &ret_vars, self.out);
            for (&dst, &rv) in ret_dsts.iter().zip(&ret_vars) {
                self.out.push(Stmt::Def(dst, Op::LoadVar(rv)));
            }
            *self.size += stmt_count(&self.out[before..]);
            return;
        };

        // Map the first return occurrence of each callee ValueId directly to its
        // caller destination only when the types match exactly; any duplicate
        // occurrence or widening return (e.g. `to_i64(expr_of_i32)`) is copied
        // through a fresh temp var of the callee's exact type so callee ops keep
        // exact operand/result types and `LoadVar` widens cleanly into `dst`.
        let mut direct_alias: BTreeMap<ValueId, ValueId> = BTreeMap::new();
        let mut ret_copies: Vec<(ValueId, ValueId)> = Vec::new();
        for (&ret_v, &dst) in ret_vals.iter().zip(ret_dsts.iter()) {
            let same_ty = callee.value_types[ret_v.index()] == self.value_types[dst.index()];
            if same_ty && !direct_alias.contains_key(&ret_v) {
                direct_alias.insert(ret_v, dst);
            } else {
                ret_copies.push((dst, ret_v));
            }
        }

        let mut val_map = Vec::with_capacity(callee.value_types.len());
        for (idx, &ty) in callee.value_types.iter().enumerate() {
            let vid = ValueId::from_index(idx);
            if let Some(&dst) = direct_alias.get(&vid) {
                val_map.push(dst);
                continue;
            }
            let id = ValueId::from_index(self.value_types.len());
            self.value_types.push(ty);
            val_map.push(id);
        }

        for (lid, arg_val) in scalar_binds {
            self.out
                .push(Stmt::StoreVar(local_map[lid.index()], arg_val));
        }

        let remap = Remap {
            val_map: &val_map,
            local_map: &local_map,
            arr_map,
        };
        let body_slice = if matches!(callee.body.last(), Some(Stmt::Return(_))) {
            &callee.body[..callee.body.len() - 1]
        } else {
            &callee.body[..]
        };
        remap.stmts(body_slice, self.out);

        let mut copy_temps: BTreeMap<ValueId, Var> = BTreeMap::new();
        let mut extra_stmts = 0usize;
        for (copy_dst, orig_val) in ret_copies {
            let tmp = *copy_temps.entry(orig_val).or_insert_with(|| {
                let src_val = val_map[orig_val.index()];
                let ty = callee.value_types[orig_val.index()];
                let var = self.frame.mint(ty);
                self.out.push(Stmt::StoreVar(var, src_val));
                extra_stmts += 1;
                var
            });
            self.out.push(Stmt::Def(copy_dst, Op::LoadVar(tmp)));
            extra_stmts += 1;
        }

        *self.size += callee_size + extra_stmts;
    }
}

fn try_inline_call(
    callee_id: FuncId,
    args: &[LowerArg],
    ret_dsts: &[ValueId],
    array_handles: &BTreeMap<ValueId, ArrayRef>,
    caller: &mut CallerCtx<'_>,
    out: &mut Vec<Stmt>,
) -> bool {
    let callee = &caller.funcs[callee_id.index()];
    if callee.uses_slots() {
        return false;
    }
    let callee_size = stmt_count(&callee.body);
    let call_count = caller.call_counts[callee_id.index()].max(1);
    let within_budget = if callee_size <= TINY_CALLEE_STMTS
        || (callee_size <= SMALL_CALLEE_STMTS
            && (caller.loop_depth > 0
                || callee_size.saturating_mul(call_count) <= MAX_SMALL_TOTAL_STMTS))
        || (callee_size <= SMALL_LEAF_STMTS
            && is_straight_line_leaf(&callee.body)
            && callee_size.saturating_mul(call_count)
                <= if caller.loop_depth > 0 {
                    MAX_LOOP_TOTAL_STMTS
                } else {
                    MAX_SMALL_TOTAL_STMTS
                })
    {
        true
    } else if caller.loop_depth > 0 {
        callee_size <= MAX_LOOP_CALLEE_STMTS
            && callee_size.saturating_mul(call_count) <= MAX_LOOP_TOTAL_STMTS
    } else {
        call_count == 1 && callee_size <= MAX_SINGLE_USE_STMTS
    };
    if !within_budget || caller.size + callee_size > MAX_CALLER_STMTS {
        return false;
    }
    if ret_dsts.len() != callee.ret_tys.len() || callee.params.len() != args.len() {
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
    if caller.depth + added_depth > MAX_STMT_NESTING {
        return false;
    }

    let mut scalar_binds: Vec<(LocalId, ValueId)> = Vec::new();
    let mut arr_map: Vec<Option<ArrayRef>> = vec![None; callee.array_param_count];
    for (param, arg) in callee.params.iter().zip(args.iter()) {
        match (*param, *arg) {
            (LowerParam::Scalar(lid), LowerArg::Scalar(v)) => scalar_binds.push((lid, v)),
            (LowerParam::Array(aid), LowerArg::ArrayHandle(v)) => {
                let Some(&arr_ref) = array_handles.get(&v) else {
                    return false;
                };
                arr_map[aid.index()] = Some(arr_ref);
            }
            (LowerParam::Scalar(_), _)
            | (LowerParam::Array(_), _)
            | (LowerParam::Slot(_), _)
            | (LowerParam::SlotArray(_), _) => return false,
        }
    }
    let arr_map: Vec<ArrayRef> = match arr_map.into_iter().collect::<Option<Vec<_>>>() {
        Some(m) => m,
        None => return false,
    };

    let mut target = InlineTarget {
        frame: VarFrame::Local(&mut caller.local_types, &mut caller.slot_local_words),
        value_types: &mut caller.value_types,
        size: &mut caller.size,
        out,
    };
    target.emit_inlined_body(
        callee,
        callee_size,
        single_ret,
        scalar_binds,
        &arr_map,
        ret_dsts,
    );
    true
}

fn inline_stmts(
    stmts: Vec<Stmt>,
    array_handles: &mut BTreeMap<ValueId, ArrayRef>,
    caller: &mut CallerCtx<'_>,
) -> Vec<Stmt> {
    let mut out = Vec::with_capacity(stmts.len());
    for stmt in stmts {
        match stmt {
            Stmt::Def(v, Op::ArrayHandle(r)) => {
                array_handles.insert(v, r);
                out.push(Stmt::Def(v, Op::ArrayHandle(r)));
            }
            Stmt::Def(dst, Op::Call { func, args })
                if func != caller.caller_id && caller.can_inline_callee[func.index()] =>
            {
                if !try_inline_call(func, &args, &[dst], array_handles, caller, &mut out) {
                    out.push(Stmt::Def(dst, Op::Call { func, args }));
                }
            }
            Stmt::CallVoid { func, args }
                if func != caller.caller_id && caller.can_inline_callee[func.index()] =>
            {
                if !try_inline_call(func, &args, &[], array_handles, caller, &mut out) {
                    out.push(Stmt::CallVoid { func, args });
                }
            }
            Stmt::CallMulti { dsts, func, args }
                if func != caller.caller_id && caller.can_inline_callee[func.index()] =>
            {
                if !try_inline_call(func, &args, &dsts, array_handles, caller, &mut out) {
                    out.push(Stmt::CallMulti { dsts, func, args });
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
                caller.depth += 1;
                let mut then_handles = array_handles.clone();
                let ts = inline_stmts(then_stmts, &mut then_handles, caller);
                let mut else_handles = array_handles.clone();
                let es = inline_stmts(else_stmts, &mut else_handles, caller);
                caller.depth -= 1;
                out.push(Stmt::IfElse {
                    cond,
                    then_stmts: ts,
                    then_result,
                    else_stmts: es,
                    else_result,
                    dst,
                });
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                caller.depth += 1;
                let mut then_handles = array_handles.clone();
                let ts = inline_stmts(then_stmts, &mut then_handles, caller);
                let mut else_handles = array_handles.clone();
                let es = inline_stmts(else_stmts, &mut else_handles, caller);
                caller.depth -= 1;
                out.push(Stmt::IfStmt {
                    cond,
                    then_stmts: ts,
                    else_stmts: es,
                });
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts,
            } => {
                caller.depth += 1;
                caller.loop_depth += 1;
                let mut cond_handles = array_handles.clone();
                let cs = inline_stmts(cond_stmts, &mut cond_handles, caller);
                let mut body_handles = cond_handles;
                let bs = inline_stmts(body, &mut body_handles, caller);
                caller.loop_depth -= 1;
                caller.depth -= 1;
                out.push(Stmt::While {
                    cond_stmts: cs,
                    cond,
                    body: bs,
                    facts,
                });
            }
            other => out.push(other),
        }
    }
    out
}

fn post_order(
    u: FuncId,
    adj: &[BTreeSet<FuncId>],
    eligible: &[bool],
    visited: &mut [bool],
    order: &mut Vec<FuncId>,
) {
    if visited[u.index()] {
        return;
    }
    visited[u.index()] = true;
    for &v in &adj[u.index()] {
        if eligible[v.index()] {
            post_order(v, adj, eligible, visited, order);
        }
    }
    order.push(u);
}

/// Bottom-up inliner for small acyclic functions into non-cycle callers.
/// Only inlines when `funcs.len() < DEPTH_LIMIT` and the caller cannot be
/// reached from any cycle, preserving `Trap::CallTooDeep` semantics exactly.
pub(crate) fn inline_small_funcs(program: &mut LowerProgram) {
    let n = program.funcs.len();
    if n == 0 || n >= DEPTH_LIMIT as usize {
        return;
    }
    let mut adj: Vec<BTreeSet<FuncId>> = vec![BTreeSet::new(); n];
    for (i, func) in program.funcs.iter().enumerate() {
        collect_calls(&func.body, &mut adj[i]);
    }
    let reach: Vec<Vec<bool>> = (0..n)
        .map(|i| reachable_from(FuncId::from_index(i), &adj))
        .collect();
    let in_cycle: Vec<bool> = (0..n).map(|i| reach[i][i]).collect();
    let can_reach_cycle: Vec<bool> = (0..n)
        .map(|i| in_cycle[i] || (0..n).any(|w| in_cycle[w] && reach[i][w]))
        .collect();
    let reachable_from_cycle: Vec<bool> = (0..n)
        .map(|i| in_cycle[i] || (0..n).any(|w| in_cycle[w] && reach[w][i]))
        .collect();

    let can_inline_callee: Vec<bool> = (0..n).map(|i| !can_reach_cycle[i]).collect();
    let can_inline_into: Vec<bool> = (0..n).map(|i| !reachable_from_cycle[i]).collect();

    let mut visited = vec![false; n];
    let mut order = Vec::with_capacity(n);
    for i in 0..n {
        if can_inline_into[i] {
            post_order(
                FuncId::from_index(i),
                &adj,
                &can_inline_into,
                &mut visited,
                &mut order,
            );
        }
    }

    let mut call_counts = vec![0usize; n];
    let mut count_calls_in = |stmts: &[Stmt]| {
        visit_stmts(stmts, &mut |stmt| match stmt {
            Stmt::Def(_, Op::Call { func, .. })
            | Stmt::CallVoid { func, .. }
            | Stmt::CallMulti { func, .. }
            | Stmt::CallSlot { func, .. } => {
                call_counts[func.index()] += 1;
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
            | Stmt::WriteBin { .. }
            | Stmt::WriteFlush
            | Stmt::Fail { .. }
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
    for func in &program.funcs {
        count_calls_in(&func.body);
    }
    count_calls_in(&program.stmts);

    for func_id in order {
        let body = std::mem::take(&mut program.funcs[func_id.index()].body);
        let mut caller = CallerCtx {
            funcs: &program.funcs,
            can_inline_callee: &can_inline_callee,
            call_counts: &call_counts,
            caller_id: func_id,
            local_types: program.funcs[func_id.index()].local_types.clone(),
            slot_local_words: program.funcs[func_id.index()].slot_local_words.clone(),
            value_types: program.funcs[func_id.index()].value_types.clone(),
            size: stmt_count(&body),
            depth: 0,
            loop_depth: 0,
        };
        let mut handles = BTreeMap::new();
        let new_body = inline_stmts(body, &mut handles, &mut caller);
        let CallerCtx {
            local_types,
            slot_local_words,
            value_types,
            ..
        } = caller;
        let func = &mut program.funcs[func_id.index()];
        func.local_types = local_types;
        func.slot_local_words = slot_local_words;
        func.value_types = value_types;
        func.body = new_body;
    }

    crate::inline_main::inline_main_const_builders(program, &can_inline_callee);
}
