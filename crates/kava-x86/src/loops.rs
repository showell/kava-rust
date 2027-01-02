use std::collections::BTreeMap;

use kava_lower::{ArrayRef, Cond, LoopArrayUse, LoopFacts, LoopGuard, Stmt};

use crate::ir::{BlockId, Instr, Term};
use crate::regs::HoistReg;
use crate::select::{select_cond, select_stmts, CfgBuilder, SelectCtx, SelectScope};

pub(crate) struct HoistState {
    active: BTreeMap<ArrayRef, (HoistReg, Option<HoistReg>)>,
    used: [bool; 4],
}

impl HoistState {
    pub(crate) fn new() -> Self {
        Self {
            active: BTreeMap::new(),
            used: [false; 4],
        }
    }

    fn alloc_reg(&mut self) -> Option<HoistReg> {
        for reg in HoistReg::ALL {
            if !self.used[reg.index()] {
                self.used[reg.index()] = true;
                return Some(reg);
            }
        }
        None
    }

    fn free_reg(&mut self, reg: HoistReg) {
        self.used[reg.index()] = false;
    }

    pub(crate) fn get(&self, array: ArrayRef) -> (Option<HoistReg>, Option<HoistReg>) {
        match self.active.get(&array).copied() {
            Some((p, l)) => (Some(p), l),
            None => (None, None),
        }
    }
}

type SavedHoist = Vec<(ArrayRef, Option<(HoistReg, Option<HoistReg>)>, Vec<HoistReg>)>;

fn hoist_loop_arrays(
    b: &mut CfgBuilder,
    hoist: &mut HoistState,
    stable_arrays: &[LoopArrayUse],
    guard: Option<&LoopGuard>,
) -> SavedHoist {
    let mut saved = Vec::new();
    for u in stable_arrays {
        let guarded = guard.is_some_and(|g| g.elides_len_hoist(u.array));
        let needs_len = u.needs_len && !guarded;
        let prev = hoist.active.get(&u.array).copied();
        let already_ok = matches!(prev, Some((_, len)) if !needs_len || len.is_some());
        if already_ok {
            continue;
        }
        let mut claimed = Vec::new();
        let (ptr_reg, load_ptr) = match prev {
            Some((p, _)) => (p, None),
            None => match hoist.alloc_reg() {
                Some(p) => {
                    claimed.push(p);
                    (p, Some(p))
                }
                None => break,
            },
        };
        let (len_reg, load_len) = if needs_len {
            match prev.and_then(|(_, l)| l) {
                Some(l) => (Some(l), None),
                None => match hoist.alloc_reg() {
                    Some(l) => {
                        claimed.push(l);
                        (Some(l), Some(l))
                    }
                    None => (None, None),
                },
            }
        } else {
            (prev.and_then(|(_, l)| l), None)
        };
        if load_ptr.is_some() || load_len.is_some() {
            b.push(Instr::HoistArray {
                array: u.array,
                ptr_reg: load_ptr,
                len_reg: load_len,
            });
            saved.push((u.array, prev, claimed));
            hoist.active.insert(u.array, (ptr_reg, len_reg));
        }
    }
    saved
}

fn restore_hoist(hoist: &mut HoistState, saved: SavedHoist) {
    for (arr, prev, claimed) in saved.into_iter().rev() {
        for r in claimed {
            hoist.free_reg(r);
        }
        match prev {
            Some(p) => {
                hoist.active.insert(arr, p);
            }
            None => {
                hoist.active.remove(&arr);
            }
        }
    }
}

/// Lowers one `cond_bb -> body_bb -> cond_bb` loop in strict RPO order and
/// returns `(cond_bb, cond_end_bb, branch_info)` so the caller can allocate
/// `after_bb` *after* all loop blocks and back-patch `cond_end_bb`.
fn emit_single_loop(
    cond_stmts: &[Stmt],
    cond: &Cond,
    body: &[Stmt],
    ctx: &mut SelectCtx<'_>,
    scope: SelectScope<'_>,
) -> (BlockId, BlockId, Term, Vec<BlockId>) {
    let layout = ctx.b.layout();
    let cond_bb = ctx.b.new_block(scope.fallthrough_term.clone());
    ctx.b.switch_to(cond_bb);
    // `LoopGuard::ArrayLen` only holds inside `body` after `index < limit.length` passes.
    let cond_guard = match scope.guard {
        Some(LoopGuard::ArrayLen(_)) => None,
        other => other,
    };
    select_stmts(
        cond_stmts,
        ctx,
        SelectScope {
            guard: cond_guard,
            ..scope
        },
    );
    let cond_end = ctx.b.current();
    let scond = select_cond(cond, layout);

    let body_bb = ctx.b.new_block(scope.fallthrough_term.clone());
    ctx.b.switch_to(body_bb);
    ctx.loop_stack.push((cond_bb, Vec::new()));
    select_stmts(body, ctx, scope);
    let (_, break_blocks) = ctx.loop_stack.pop().expect("balanced loop_stack");
    ctx.b.set_term(Term::Jump(cond_bb));

    // Caller fills in `else_block = after_bb` once `after_bb` is allocated.
    let cond_branch = scond.into_term(body_bb, cond_bb);
    (cond_bb, cond_end, cond_branch, break_blocks)
}

fn patch_breaks(b: &mut CfgBuilder, break_blocks: &[BlockId], after_bb: BlockId) {
    for &bb in break_blocks {
        b.set_block_term(bb, Term::Jump(after_bb));
    }
}

fn patch_branch_else(b: &mut CfgBuilder, block: BlockId, mut branch: Term, after_bb: BlockId) {
    match &mut branch {
        Term::Branch { else_block, .. } | Term::BranchStringEq { else_block, .. } => {
            *else_block = after_bb;
        }
        Term::Jump(_)
        | Term::BranchArrayLenGe { .. }
        | Term::BranchArrayLenGeImm { .. }
        | Term::Return(_)
        | Term::ReturnMulti(_)
        | Term::Fail { .. }
        | Term::Exit => {}
    }
    b.set_block_term(block, branch);
}

/// Lowers `Stmt::While` (unversioned, `ArrayLen`-versioned, or `ConstLens`-versioned)
/// maintaining strict RPO block ordering: every guard-check block precedes the
/// fast and slow loops, and `after_bb` is allocated last so `succ <= src` holds
/// exclusively on true loop back-edges.
pub(crate) fn select_while(
    cond_stmts: &[Stmt],
    cond: &Cond,
    body: &[Stmt],
    facts: &LoopFacts,
    ctx: &mut SelectCtx<'_>,
    scope: SelectScope<'_>,
) {
    if scope.allow_versioning {
        if let Some(loop_guard) = &facts.guard {
            let shared_saved = match loop_guard {
                LoopGuard::ArrayLen(_) if facts.pure_body => {
                    hoist_loop_arrays(ctx.b, ctx.hoist, &facts.stable_arrays, None)
                }
                LoopGuard::ArrayLen(_) | LoopGuard::ConstLens(_) => Vec::new(),
            };

            let check_count = match loop_guard {
                LoopGuard::ArrayLen(bg) => bg.guarded_arrays.len(),
                LoopGuard::ConstLens(cgs) => cgs.len(),
            };
            // Allocate every guard-check block *before* fast/slow loops so no
            // guard edge ever points backwards in BlockId order.
            let mut check_bbs = Vec::with_capacity(check_count);
            check_bbs.push(ctx.b.current());
            for _ in 1..check_count {
                check_bbs.push(ctx.b.new_block(scope.fallthrough_term.clone()));
            }

            // Fast loop: optional hoisting preheader for ConstLens, then fast cond/body.
            let (fast_entry_bb, fast_saved) = match loop_guard {
                LoopGuard::ConstLens(_) => {
                    let pre_bb = ctx.b.new_block(scope.fallthrough_term.clone());
                    ctx.b.switch_to(pre_bb);
                    let saved = if facts.pure_body {
                        hoist_loop_arrays(ctx.b, ctx.hoist, &facts.stable_arrays, Some(loop_guard))
                    } else {
                        Vec::new()
                    };
                    (Some(pre_bb), saved)
                }
                LoopGuard::ArrayLen(_) => (None, Vec::new()),
            };
            let fast_scope = SelectScope {
                guard: Some(loop_guard),
                allow_versioning: false,
                fallthrough_term: scope.fallthrough_term,
            };
            let (fast_cond_bb, fast_cond_end, fast_branch, fast_breaks) =
                emit_single_loop(cond_stmts, cond, body, ctx, fast_scope);
            if let Some(pre_bb) = fast_entry_bb {
                ctx.b.set_block_term(pre_bb, Term::Jump(fast_cond_bb));
            }
            restore_hoist(ctx.hoist, fast_saved);

            // Slow fallback loop.
            let slow_scope = SelectScope {
                allow_versioning: false,
                ..scope
            };
            let (slow_cond_bb, slow_cond_end, slow_branch, slow_breaks) =
                emit_single_loop(cond_stmts, cond, body, ctx, slow_scope);
            restore_hoist(ctx.hoist, shared_saved);

            // Allocate `after_bb` *after* both loops so it never sits inside a loop span.
            let after_bb = ctx.b.new_block(scope.fallthrough_term.clone());
            patch_branch_else(ctx.b, fast_cond_end, fast_branch, after_bb);
            patch_branch_else(ctx.b, slow_cond_end, slow_branch, after_bb);
            patch_breaks(ctx.b, &fast_breaks, after_bb);
            patch_breaks(ctx.b, &slow_breaks, after_bb);

            let fast_target = fast_entry_bb.unwrap_or(fast_cond_bb);
            for (idx, &chk_bb) in check_bbs.iter().enumerate() {
                let then_block = if idx + 1 < check_bbs.len() {
                    check_bbs[idx + 1]
                } else {
                    fast_target
                };
                let term = match loop_guard {
                    LoopGuard::ArrayLen(bg) => Term::BranchArrayLenGe {
                        other: bg.guarded_arrays[idx],
                        limit: bg.limit,
                        then_block,
                        else_block: slow_cond_bb,
                    },
                    LoopGuard::ConstLens(cgs) => Term::BranchArrayLenGeImm {
                        array: cgs[idx].array,
                        min_len: cgs[idx].min_len,
                        then_block,
                        else_block: slow_cond_bb,
                    },
                };
                ctx.b.set_block_term(chk_bb, term);
            }

            ctx.b.switch_to(after_bb);
            return;
        }
    }

    let saved = if facts.pure_body {
        hoist_loop_arrays(ctx.b, ctx.hoist, &facts.stable_arrays, None)
    } else {
        Vec::new()
    };
    let pre_bb = ctx.b.current();
    let (cond_bb, cond_end, cond_branch, breaks) =
        emit_single_loop(cond_stmts, cond, body, ctx, scope);
    ctx.b.set_block_term(pre_bb, Term::Jump(cond_bb));
    restore_hoist(ctx.hoist, saved);

    let after_bb = ctx.b.new_block(scope.fallthrough_term.clone());
    patch_branch_else(ctx.b, cond_end, cond_branch, after_bb);
    patch_breaks(ctx.b, &breaks, after_bb);
    ctx.b.switch_to(after_bb);
}

#[cfg(test)]
mod tests {
    use kava_lower::{
        ArrayGlobalId, ArrayRef, BoundsCheck, Cond, LoopArrayUse, LoopConstGuard, LoopFacts,
        LoopGuard, LowerFunc, LowerProgram, Op, Stmt, ValueId,
    };
    use kava_vocab::{Id, IntegerType, Relation, ScalarType};

    use crate::facts::successors;
    use crate::select::select;

    #[test]
    fn multi_guard_versioned_loop_with_inner_if_has_no_false_back_edges() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let a0 = ArrayRef::Global(ArrayGlobalId::from_index(0));
        let a1 = ArrayRef::Global(ArrayGlobalId::from_index(1));
        let a2 = ArrayRef::Global(ArrayGlobalId::from_index(2));
        let v0 = ValueId::from_index(0);
        let v1 = ValueId::from_index(1);
        let v2 = ValueId::from_index(2);

        let prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 3,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_tys: vec![],
                value_types: vec![i64_ty; 3],
                slot_local_words: kava_vocab::PrimaryMap::new(),
                slot_param_words: kava_vocab::PrimaryMap::new(),
                slot_array_param_layouts: kava_vocab::PrimaryMap::new(),
                ret_slot_words: None,
                body: vec![Stmt::While {
                    cond_stmts: vec![Stmt::Def(v0, Op::ConstBits(0)), Stmt::Def(v1, Op::ConstBits(1))],
                    cond: Cond::Compare {
                        rel: Relation::Less,
                        ty: i64_ty,
                        left: v0,
                        right: v1,
                    },
                    body: vec![Stmt::IfStmt {
                        cond: Cond::Compare {
                            rel: Relation::Equal,
                            ty: i64_ty,
                            left: v0,
                            right: v1,
                        },
                        then_stmts: vec![Stmt::Def(
                            v2,
                            Op::ArrayGet {
                                array: a0,
                                elem_ty: i64_ty,
                                index: v0,
                                bounds: BoundsCheck::Checked,
                            },
                        )],
                        else_stmts: vec![],
                    }],
                    facts: LoopFacts {
                        stable_arrays: vec![
                            LoopArrayUse {
                                array: a0,
                                needs_len: true,
                            },
                            LoopArrayUse {
                                array: a1,
                                needs_len: true,
                            },
                            LoopArrayUse {
                                array: a2,
                                needs_len: true,
                            },
                        ],
                        pure_body: true,
                        guard: Some(LoopGuard::ConstLens(vec![
                            LoopConstGuard {
                                array: a0,
                                min_len: 4,
                            },
                            LoopConstGuard {
                                array: a1,
                                min_len: 4,
                            },
                            LoopConstGuard {
                                array: a2,
                                min_len: 4,
                            },
                        ])),
                    },
                }],
            }],
            main_value_types: vec![],
            exports: vec![],
            stmts: vec![],
        };

        let cfg = select(&prog);
        let blocks = &cfg.funcs[0].blocks;
        let mut back_edges = Vec::new();
        for (id, block) in blocks.iter() {
            for succ in successors(&block.term) {
                if succ.index() <= id.index() {
                    back_edges.push((id.index(), succ.index()));
                }
            }
        }
        // Exactly two back-edges: fast loop latch -> fast cond, slow loop latch -> slow cond.
        assert_eq!(back_edges.len(), 2, "unexpected back-edges: {back_edges:?}");
        // Neither back-edge originates from a guard check block.
        for &(src, dst) in &back_edges {
            assert!(
                matches!(blocks.get(crate::ir::BlockId::from_index(src)).term, crate::ir::Term::Jump(_)),
                "back-edge from non-latch block {src} -> {dst}"
            );
        }
        // Fast loop span and slow loop span must be strictly disjoint!
        let (f_end, f_start) = back_edges[0];
        let (s_end, s_start) = back_edges[1];
        assert!(f_end < s_start, "fast loop [{f_start}..={f_end}] overlaps slow loop [{s_start}..={s_end}]");
    }
}
