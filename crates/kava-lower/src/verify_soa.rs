use std::collections::BTreeMap;

use crate::verify::slice_get;
use crate::{
    ArrayGlobalId, ArrayParamId, ArrayRef, BoundsCheck, LowerArg, LowerParam, LowerProgram, Op,
    Stmt, ValueId,
};

#[derive(Copy, Clone, Eq, PartialEq)]
enum MutKind {
    Init(usize),
    Push,
    Pop,
    Clear,
}

fn mut_op_info(stmt: &Stmt) -> Option<(MutKind, ArrayRef, Option<BoundsCheck>)> {
    match stmt {
        Stmt::InitArray { id, elements, .. } => {
            Some((MutKind::Init(elements.len()), ArrayRef::Global(*id), None))
        }
        Stmt::ArrayPush { array, .. } => Some((MutKind::Push, *array, None)),
        Stmt::ArrayPop { array, bounds, .. } => Some((MutKind::Pop, *array, Some(*bounds))),
        Stmt::ArrayClear { array, .. } => Some((MutKind::Clear, *array, None)),
        Stmt::Def(_, _)
        | Stmt::ArraySet { .. }
        | Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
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
        | Stmt::CallSlot { .. } => None,
    }
}

struct LockstepCtx<'a> {
    ctx: &'a str,
    program: &'a LowerProgram,
    func_param_groups: &'a [Vec<Vec<ArrayParamId>>],
    groups: &'a [Vec<ArrayRef>],
    lookup: &'a BTreeMap<ArrayRef, (usize, usize)>,
}

fn check_call_handle_groups(
    lc: &LockstepCtx<'_>,
    func: crate::FuncId,
    args: &[LowerArg],
    handles: &BTreeMap<ValueId, ArrayRef>,
) -> Result<(), String> {
    let callee = slice_get(&lc.program.funcs, func);
    let callee_pgroups = slice_get(lc.func_param_groups, func)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut callee_param_len: BTreeMap<ArrayParamId, usize> = BTreeMap::new();
    for g in callee_pgroups {
        if let Some(&first) = g.first() {
            callee_param_len.insert(first, g.len());
        }
    }

    let mut j = 0;
    while j < args.len() {
        let expected_callee_len = callee
            .and_then(|c| c.params.get(j))
            .and_then(|p| match *p {
                LowerParam::Array(pid) => Some(callee_param_len.get(&pid).copied().unwrap_or(1)),
                LowerParam::Scalar(_) | LowerParam::Slot(_) | LowerParam::SlotArray(_) => None,
            });
        if let LowerArg::ArrayHandle(v) = args[j] {
            if let Some(&arr) = handles.get(&v) {
                let caller_group = lc.lookup.get(&arr).copied();
                let caller_len = caller_group.map_or(1, |(gidx, _)| lc.groups[gidx].len());
                if let Some(k) = expected_callee_len {
                    if caller_len != k {
                        return Err(format!(
                            "{}: SoA lockstep violated: call passes {caller_len}-column handle {arr:?} to {k}-column param",
                            lc.ctx
                        ));
                    }
                }
                if let Some((gidx, col)) = caller_group {
                    let cols = &lc.groups[gidx];
                    if col != 0 {
                        return Err(format!(
                            "{}: SoA lockstep violated: call passes non-leading column handle {arr:?} without column 0",
                            lc.ctx
                        ));
                    }
                    if j + cols.len() > args.len() {
                        return Err(format!(
                            "{}: SoA lockstep violated: call passes truncated column handles starting at {arr:?}",
                            lc.ctx
                        ));
                    }
                    for (c, &expected_arr) in cols.iter().enumerate() {
                        let LowerArg::ArrayHandle(av) = args[j + c] else {
                            return Err(format!(
                                "{}: SoA lockstep violated: expected ArrayHandle for {expected_arr:?} at arg column {c}",
                                lc.ctx
                            ));
                        };
                        if handles.get(&av) != Some(&expected_arr) {
                            return Err(format!(
                                "{}: SoA lockstep violated: call arg column {c} expected {expected_arr:?}, got {:?}",
                                lc.ctx,
                                handles.get(&av)
                            ));
                        }
                    }
                    j += cols.len();
                    continue;
                }
            }
        }
        j += 1;
    }
    Ok(())
}

fn check_lockstep_stmts(
    lc: &LockstepCtx<'_>,
    stmts: &[Stmt],
    handles: &mut BTreeMap<ValueId, ArrayRef>,
) -> Result<(), String> {
    let mut i = 0;
    while i < stmts.len() {
        if let Some((kind, arr, bounds)) = mut_op_info(&stmts[i]) {
            if let Some(&(gidx, col)) = lc.lookup.get(&arr) {
                let cols = &lc.groups[gidx];
                if col != 0 {
                    return Err(format!(
                        "{}: SoA lockstep violated: non-leading column {arr:?} mutated without column 0",
                        lc.ctx
                    ));
                }
                if kind == MutKind::Pop && bounds != Some(BoundsCheck::Checked) {
                    return Err(format!(
                        "{}: SoA lockstep violated: leading column {arr:?} ArrayPop must be Checked",
                        lc.ctx
                    ));
                }
                if i + cols.len() > stmts.len() {
                    return Err(format!(
                        "{}: SoA lockstep violated: truncated column mutation at {arr:?}",
                        lc.ctx
                    ));
                }
                for (c, &expected_arr) in cols.iter().enumerate() {
                    let Some((k2, a2, _)) = mut_op_info(&stmts[i + c]) else {
                        return Err(format!(
                            "{}: SoA lockstep violated: missing column {c} mutation for {expected_arr:?}",
                            lc.ctx
                        ));
                    };
                    if k2 != kind || a2 != expected_arr {
                        return Err(format!(
                            "{}: SoA lockstep violated: expected {expected_arr:?} at column {c}, got {a2:?}",
                            lc.ctx
                        ));
                    }
                }
                i += cols.len();
                continue;
            }
            if kind == MutKind::Pop && bounds == Some(BoundsCheck::Proven) {
                return Err(format!(
                    "{}: single-column ArrayPop on {arr:?} cannot be BoundsCheck::Proven",
                    lc.ctx
                ));
            }
        }
        match &stmts[i] {
            Stmt::Def(v, Op::ArrayHandle(arr)) => {
                handles.insert(*v, *arr);
            }
            Stmt::Def(_, Op::Call { func, args })
            | Stmt::CallVoid { func, args }
            | Stmt::CallMulti { func, args, .. }
            | Stmt::CallSlot { func, args, .. } => {
                check_call_handle_groups(lc, *func, args, handles)?;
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
                let mut then_handles = handles.clone();
                check_lockstep_stmts(lc, then_stmts, &mut then_handles)?;
                let mut else_handles = handles.clone();
                check_lockstep_stmts(lc, else_stmts, &mut else_handles)?;
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                let mut cond_handles = handles.clone();
                check_lockstep_stmts(lc, cond_stmts, &mut cond_handles)?;
                let mut body_handles = cond_handles;
                check_lockstep_stmts(lc, body, &mut body_handles)?;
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
        i += 1;
    }
    Ok(())
}

/// Verifies that every multi-column SoA `Record[]`/`Enum[]` array group keeps
/// all length-mutating operations (`InitArray`, `ArrayPush`, `ArrayPop`,
/// `ArrayClear`) and `ArrayHandle` call arguments in strict adjacent lockstep,
/// justifying `BoundsCheck::Proven` on trailing SoA columns after column 0 is checked.
pub(crate) fn verify_soa_lockstep(
    program: &LowerProgram,
    global_groups: &[Vec<ArrayGlobalId>],
    func_param_groups: &[Vec<Vec<ArrayParamId>>],
) -> Result<(), String> {
    let build_lookup = |param_groups: &[Vec<ArrayParamId>]| {
        let mut groups: Vec<Vec<ArrayRef>> = Vec::new();
        let mut lookup: BTreeMap<ArrayRef, (usize, usize)> = BTreeMap::new();
        for g in global_groups {
            if g.len() >= 2 {
                let gidx = groups.len();
                let refs: Vec<ArrayRef> = g.iter().map(|&id| ArrayRef::Global(id)).collect();
                for (c, &r) in refs.iter().enumerate() {
                    lookup.insert(r, (gidx, c));
                }
                groups.push(refs);
            }
        }
        for g in param_groups {
            if g.len() >= 2 {
                let gidx = groups.len();
                let refs: Vec<ArrayRef> = g.iter().map(|&id| ArrayRef::Param(id)).collect();
                for (c, &r) in refs.iter().enumerate() {
                    lookup.insert(r, (gidx, c));
                }
                groups.push(refs);
            }
        }
        (groups, lookup)
    };

    for (idx, func) in program.funcs.iter().enumerate() {
        let pgroups = func_param_groups.get(idx).map(Vec::as_slice).unwrap_or(&[]);
        let (groups, lookup) = build_lookup(pgroups);
        let ctx = format!("func#{idx}");
        let lc = LockstepCtx {
            ctx: &ctx,
            program,
            func_param_groups,
            groups: &groups,
            lookup: &lookup,
        };
        let mut handles = BTreeMap::new();
        check_lockstep_stmts(&lc, &func.body, &mut handles)?;
    }
    let (groups, lookup) = build_lookup(&[]);
    let lc = LockstepCtx {
        ctx: "main",
        program,
        func_param_groups,
        groups: &groups,
        lookup: &lookup,
    };
    let mut handles = BTreeMap::new();
    check_lockstep_stmts(&lc, &program.stmts, &mut handles)
}
