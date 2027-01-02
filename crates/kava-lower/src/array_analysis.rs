use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::Id;

use crate::{
    visit_stmts, ArrayGlobalId, ArrayParamId, ArrayRef, FuncId, LowerArg, LowerFunc, LowerParam,
    LowerProgram, Op, Stmt, ValueId,
};

fn record_forwarded_params(
    func: FuncId,
    args: &[LowerArg],
    funcs: &[LowerFunc],
    param_handles: &BTreeMap<ValueId, BTreeSet<ArrayParamId>>,
    forwarded: &mut Vec<(ArrayParamId, FuncId, ArrayParamId)>,
) {
    let callee = &funcs[func.index()];
    for (arg, slot) in args.iter().zip(&callee.params) {
        if let (LowerArg::ArrayHandle(v), LowerParam::Array(callee_pid)) = (arg, slot) {
            if let Some(ps) = param_handles.get(v) {
                for &p in ps {
                    forwarded.push((p, func, *callee_pid));
                }
            }
        }
    }
}

fn collect_param_resizes(
    stmts: &[Stmt],
    param_handles: &mut BTreeMap<ValueId, BTreeSet<ArrayParamId>>,
    direct_resizes: &mut BTreeSet<ArrayParamId>,
    forwarded: &mut Vec<(ArrayParamId, FuncId, ArrayParamId)>,
    funcs: &[LowerFunc],
) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(v, op) => {
                if let Op::ArrayHandle(ArrayRef::Param(p)) = op {
                    param_handles.entry(*v).or_default().insert(*p);
                } else if let Op::Call { func, args } = op {
                    record_forwarded_params(*func, args, funcs, param_handles, forwarded);
                }
            }
            Stmt::CallVoid { func, args }
            | Stmt::CallMulti { func, args, .. }
            | Stmt::CallSlot { func, args, .. } => {
                record_forwarded_params(*func, args, funcs, param_handles, forwarded);
            }
            Stmt::ArrayPush { array, .. }
            | Stmt::ArrayPop { array, .. }
            | Stmt::ArrayClear { array, .. } => {
                if let ArrayRef::Param(p) = array {
                    direct_resizes.insert(*p);
                }
            }
            Stmt::IfElse {
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
                ..
            } => {
                collect_param_resizes(then_stmts, param_handles, direct_resizes, forwarded, funcs);
                collect_param_resizes(else_stmts, param_handles, direct_resizes, forwarded, funcs);
                let mut merged = BTreeSet::new();
                if let Some(ps) = param_handles.get(then_result) {
                    merged.extend(ps.iter().copied());
                }
                if let Some(ps) = param_handles.get(else_result) {
                    merged.extend(ps.iter().copied());
                }
                if !merged.is_empty() {
                    param_handles.insert(*dst, merged);
                }
            }
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                collect_param_resizes(then_stmts, param_handles, direct_resizes, forwarded, funcs);
                collect_param_resizes(else_stmts, param_handles, direct_resizes, forwarded, funcs);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                collect_param_resizes(cond_stmts, param_handles, direct_resizes, forwarded, funcs);
                collect_param_resizes(body, param_handles, direct_resizes, forwarded, funcs);
            }
            Stmt::StoreVar(_, v) => {
                if let Some(ps) = param_handles.get(v) {
                    direct_resizes.extend(ps.iter().copied());
                }
            }
            Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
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

fn compute_resizing_params(program: &LowerProgram) -> BTreeSet<(FuncId, ArrayParamId)> {
    let mut resizing: BTreeSet<(FuncId, ArrayParamId)> = BTreeSet::new();
    let mut edges: Vec<((FuncId, ArrayParamId), (FuncId, ArrayParamId))> = Vec::new();
    for (idx, func) in program.funcs.iter().enumerate() {
        let fid = FuncId::from_index(idx);
        let mut param_handles = BTreeMap::new();
        let mut direct = BTreeSet::new();
        let mut forwarded = Vec::new();
        collect_param_resizes(
            &func.body,
            &mut param_handles,
            &mut direct,
            &mut forwarded,
            &program.funcs,
        );
        for p in direct {
            resizing.insert((fid, p));
        }
        for (p, callee, callee_pid) in forwarded {
            edges.push(((fid, p), (callee, callee_pid)));
        }
    }
    loop {
        let mut changed = false;
        for &(caller_key, callee_key) in &edges {
            if resizing.contains(&callee_key) && resizing.insert(caller_key) {
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    resizing
}

struct EscapeScan<'a> {
    funcs: &'a [LowerFunc],
    resizing_params: &'a BTreeSet<(FuncId, ArrayParamId)>,
    handle_of: BTreeMap<ValueId, BTreeSet<ArrayGlobalId>>,
    escaping: BTreeSet<ArrayGlobalId>,
    grows: BTreeSet<ArrayGlobalId>,
}

fn record_call_escapes(func: FuncId, args: &[LowerArg], scan: &mut EscapeScan<'_>) {
    let callee = &scan.funcs[func.index()];
    for (arg, slot) in args.iter().zip(&callee.params) {
        if let LowerArg::ArrayHandle(v) = arg {
            if let Some(gs) = scan.handle_of.get(v) {
                scan.escaping.extend(gs.iter().copied());
                let resizes = match slot {
                    LowerParam::Array(pid) => scan.resizing_params.contains(&(func, *pid)),
                    LowerParam::Scalar(_) | LowerParam::Slot(_) | LowerParam::SlotArray(_) => true,
                };
                if resizes {
                    scan.grows.extend(gs.iter().copied());
                }
            }
        }
    }
}

fn collect_escaping_handles_in_stmts(stmts: &[Stmt], scan: &mut EscapeScan<'_>) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(v, op) => {
                if let Op::ArrayHandle(ArrayRef::Global(g)) = op {
                    scan.handle_of.entry(*v).or_default().insert(*g);
                } else if let Op::Call { func, args } = op {
                    record_call_escapes(*func, args, scan);
                }
            }
            Stmt::CallVoid { func, args }
            | Stmt::CallMulti { func, args, .. }
            | Stmt::CallSlot { func, args, .. } => {
                record_call_escapes(*func, args, scan);
            }
            Stmt::ArrayPush { array, .. }
            | Stmt::ArrayPop { array, .. }
            | Stmt::ArrayClear { array, .. } => {
                if let ArrayRef::Global(g) = array {
                    scan.grows.insert(*g);
                }
            }
            Stmt::IfElse {
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
                ..
            } => {
                collect_escaping_handles_in_stmts(then_stmts, scan);
                collect_escaping_handles_in_stmts(else_stmts, scan);
                let mut merged = BTreeSet::new();
                if let Some(gs) = scan.handle_of.get(then_result) {
                    merged.extend(gs.iter().copied());
                }
                if let Some(gs) = scan.handle_of.get(else_result) {
                    merged.extend(gs.iter().copied());
                }
                if !merged.is_empty() {
                    scan.handle_of.insert(*dst, merged);
                }
            }
            Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                collect_escaping_handles_in_stmts(then_stmts, scan);
                collect_escaping_handles_in_stmts(else_stmts, scan);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                collect_escaping_handles_in_stmts(cond_stmts, scan);
                collect_escaping_handles_in_stmts(body, scan);
            }
            Stmt::StoreVar(_, v) => {
                if let Some(gs) = scan.handle_of.get(v) {
                    scan.escaping.extend(gs.iter().copied());
                    scan.grows.extend(gs.iter().copied());
                }
            }
            Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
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

fn collect_nested_inits(stmts: &[Stmt], out: &mut BTreeSet<ArrayGlobalId>) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::InitArray { id, .. } = stmt {
            out.insert(*id);
        }
    });
}

/// Computes `(fixed_lens, escaping_globals)`:
/// - `fixed_lens`: global arrays initialized once by top-level `InitArray`,
///   never resized directly, and never passed into a callee parameter that can
///   resize it (passing a read-only array to a non-resizing helper keeps its
///   fixed length proven).
/// - `escaping_globals`: global arrays whose `ArrayHandle` reaches any remaining call.
pub(crate) fn analyze_global_arrays(
    program: &LowerProgram,
) -> (BTreeMap<ArrayGlobalId, usize>, BTreeSet<ArrayGlobalId>) {
    let mut init_lens: BTreeMap<ArrayGlobalId, usize> = BTreeMap::new();
    let mut multi_init: BTreeSet<ArrayGlobalId> = BTreeSet::new();
    for stmt in &program.stmts {
        match stmt {
            Stmt::InitArray { id, elements, .. } => {
                if init_lens.insert(*id, elements.len()).is_some() {
                    multi_init.insert(*id);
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
                collect_nested_inits(then_stmts, &mut multi_init);
                collect_nested_inits(else_stmts, &mut multi_init);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                collect_nested_inits(cond_stmts, &mut multi_init);
                collect_nested_inits(body, &mut multi_init);
            }
            Stmt::Def(_, _)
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
            | Stmt::CallSlot { .. }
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
    for func in &program.funcs {
        collect_nested_inits(&func.body, &mut multi_init);
    }

    let resizing_params = compute_resizing_params(program);
    let mut scan = EscapeScan {
        funcs: &program.funcs,
        resizing_params: &resizing_params,
        handle_of: BTreeMap::new(),
        escaping: BTreeSet::new(),
        grows: BTreeSet::new(),
    };
    collect_escaping_handles_in_stmts(&program.stmts, &mut scan);
    for func in &program.funcs {
        scan.handle_of.clear();
        collect_escaping_handles_in_stmts(&func.body, &mut scan);
    }

    let fixed_lens = init_lens
        .into_iter()
        .filter(|(g, _)| !multi_init.contains(g) && !scan.grows.contains(g))
        .collect();
    (fixed_lens, scan.escaping)
}
