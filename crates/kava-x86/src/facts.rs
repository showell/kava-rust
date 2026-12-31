use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{BinOp, F64Op, Id, PrimaryMap};

use crate::ir::{Block, BlockId, Instr, Rhs, Term};
use crate::regs::{FrameSlot, HoistReg};

/// Pure analysis facts collected over a function's basic-block CFG before any
/// optimization or register-allocation algorithm runs.
pub(crate) struct CfgFacts {
    pub(crate) live_out: Vec<BTreeSet<FrameSlot>>,
    pub(crate) slot_scores: BTreeMap<FrameSlot, u64>,
    pub(crate) interference: BTreeMap<FrameSlot, BTreeSet<FrameSlot>>,
    pub(crate) live_across_clobber: BTreeSet<FrameSlot>,
    pub(crate) live_across_call: BTreeSet<FrameSlot>,
    pub(crate) live_across_xmm1: BTreeSet<FrameSlot>,
    pub(crate) prefer_same: BTreeMap<FrameSlot, BTreeMap<FrameSlot, u64>>,
    pub(crate) avoid_same: BTreeMap<FrameSlot, BTreeMap<FrameSlot, u64>>,
    pub(crate) hoisted_regs: BTreeSet<HoistReg>,
}

fn add_pair_weight(
    table: &mut BTreeMap<FrameSlot, BTreeMap<FrameSlot, u64>>,
    a: FrameSlot,
    b: FrameSlot,
    weight: u64,
) {
    if a == b {
        return;
    }
    let e = table.entry(a).or_default().entry(b).or_insert(0);
    *e = e.saturating_add(weight);
    let e = table.entry(b).or_default().entry(a).or_insert(0);
    *e = e.saturating_add(weight);
}

/// Computes block successors from a terminator.
pub(crate) fn successors(term: &Term) -> Vec<BlockId> {
    match term {
        Term::Jump(t) => vec![*t],
        Term::Branch {
            then_block,
            else_block,
            ..
        }
        | Term::BranchStringEq {
            then_block,
            else_block,
            ..
        }
        | Term::BranchArrayLenGe {
            then_block,
            else_block,
            ..
        }
        | Term::BranchArrayLenGeImm {
            then_block,
            else_block,
            ..
        } => vec![*then_block, *else_block],
        Term::Return(_) | Term::ReturnMulti(_) | Term::Exit => Vec::new(),
    }
}

/// Calls `f(slot, is_def)` for every frame slot read or written by `instr`.
/// Always visits uses before defs so liveness tracks `x = x + 1` accurately.
pub(crate) fn visit_instr_slots(instr: &Instr, mut f: impl FnMut(FrameSlot, bool)) {
    instr.visit_uses(|s| f(s, false));
    instr.visit_defs(|s| f(s, true));
}

/// Calls `on_use(slot)` for every frame slot read by a block terminator.
pub(crate) fn visit_term_uses(term: &Term, on_use: impl FnMut(FrameSlot)) {
    term.visit_uses(on_use);
}

/// Identifies blocks inside natural back-edge loops (where an edge targets a
/// block with index <= source index) so hot loop slots dominate scoring.
/// Multiple back-edges targeting the same loop header (e.g. `continue`) belong
/// to one loop and multiply weights by 10 once per header, not once per edge.
fn compute_loop_weights(blocks: &PrimaryMap<BlockId, Block>) -> Vec<u64> {
    let n = blocks.len();
    let mut weights = vec![1u64; n];
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut latches_by_header: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (id, block) in blocks.iter() {
        for succ in successors(&block.term) {
            preds[succ.index()].push(id.index());
            if succ.index() <= id.index() {
                latches_by_header
                    .entry(succ.index())
                    .or_default()
                    .push(id.index());
            }
        }
    }
    for (header, latches) in latches_by_header {
        let mut seen = BTreeSet::new();
        let mut stack = latches;
        seen.insert(header);
        while let Some(cur) = stack.pop() {
            if seen.insert(cur) {
                for &p in &preds[cur] {
                    if !seen.contains(&p) {
                        stack.push(p);
                    }
                }
            }
        }
        for b in seen {
            weights[b] = weights[b].saturating_mul(10);
        }
    }
    weights
}

/// Computes backward liveness (`live_in[b]`, `live_out[b]`) over the CFG.
pub(crate) fn compute_liveness(
    blocks: &PrimaryMap<BlockId, Block>,
) -> (Vec<BTreeSet<FrameSlot>>, Vec<BTreeSet<FrameSlot>>) {
    let n = blocks.len();
    let mut uses: Vec<BTreeSet<FrameSlot>> = vec![BTreeSet::new(); n];
    let mut defs: Vec<BTreeSet<FrameSlot>> = vec![BTreeSet::new(); n];
    for (id, block) in blocks.iter() {
        let u = &mut uses[id.index()];
        let d = &mut defs[id.index()];
        for instr in &block.instrs {
            visit_instr_slots(instr, |s, is_def| {
                if is_def {
                    d.insert(s);
                } else if !d.contains(&s) {
                    u.insert(s);
                }
            });
        }
        visit_term_uses(&block.term, |s| {
            if !d.contains(&s) {
                u.insert(s);
            }
        });
    }

    let mut live_in: Vec<BTreeSet<FrameSlot>> = vec![BTreeSet::new(); n];
    let mut live_out: Vec<BTreeSet<FrameSlot>> = vec![BTreeSet::new(); n];
    let mut changed = true;
    while changed {
        changed = false;
        for idx in (0..n).rev() {
            let block = blocks.get(BlockId::from_index(idx));
            let mut new_out = BTreeSet::new();
            for succ in successors(&block.term) {
                for &s in &live_in[succ.index()] {
                    new_out.insert(s);
                }
            }
            let mut new_in = uses[idx].clone();
            for &s in &new_out {
                if !defs[idx].contains(&s) {
                    new_in.insert(s);
                }
            }
            if new_out != live_out[idx] || new_in != live_in[idx] {
                live_out[idx] = new_out;
                live_in[idx] = new_in;
                changed = true;
            }
        }
    }
    (live_in, live_out)
}

fn clobbers_caller_saved(instr: &Instr) -> bool {
    match instr {
        Instr::Call { .. }
        | Instr::CallMulti { .. }
        | Instr::ArrayPush { .. }
        | Instr::StringConcat { .. }
        | Instr::ToString { .. }
        | Instr::CallPrint { .. }
        | Instr::Line { .. }
        | Instr::Background { .. }
        | Instr::Stroke { .. }
        | Instr::Expect { .. }
        | Instr::InitArray { .. } => true,
        Instr::Binary {
            op,
            ty,
            rhs,
            overflow,
            ..
        } => {
            if !ty.is_signed() || !matches!(op, BinOp::Div | BinOp::Rem) {
                return false;
            }
            !crate::arith::is_fast_i64_div_rem(*op, *ty, *rhs, *overflow)
        }
        Instr::MovImm64 { .. }
        | Instr::ConstString { .. }
        | Instr::StringLen { .. }
        | Instr::Copy { .. }
        | Instr::LoadGlobal { .. }
        | Instr::StoreGlobal { .. }
        | Instr::Select { .. }
        | Instr::F64Binary { .. }
        | Instr::F64Negate { .. }
        | Instr::Sqrt { .. }
        | Instr::ToF64 { .. }
        | Instr::RoundToI64 { .. }
        | Instr::HoistArray { .. }
        | Instr::ArrayGet { .. }
        | Instr::ArrayLen { .. }
        | Instr::ArrayHandle { .. }
        | Instr::ArraySet { .. }
        | Instr::ArrayPop { .. }
        | Instr::ArrayClear { .. } => false,
    }
}

/// Collects loop weights, liveness, interference, clobber crossings, and
/// hoisted-register usage in one call. `param_slots` are treated as sequential
/// definitions in the function entry prologue so live-in parameters interfere.
pub(crate) fn collect_facts(
    blocks: &PrimaryMap<BlockId, Block>,
    param_slots: &[FrameSlot],
) -> CfgFacts {
    let loop_weights = compute_loop_weights(blocks);
    let (live_in, live_out) = compute_liveness(blocks);
    let mut slot_scores: BTreeMap<FrameSlot, u64> = BTreeMap::new();
    let mut interference: BTreeMap<FrameSlot, BTreeSet<FrameSlot>> = BTreeMap::new();
    let mut live_across_clobber: BTreeSet<FrameSlot> = BTreeSet::new();
    let mut live_across_call: BTreeSet<FrameSlot> = BTreeSet::new();
    let mut live_across_xmm1: BTreeSet<FrameSlot> = BTreeSet::new();
    let mut prefer_same: BTreeMap<FrameSlot, BTreeMap<FrameSlot, u64>> = BTreeMap::new();
    let mut avoid_same: BTreeMap<FrameSlot, BTreeMap<FrameSlot, u64>> = BTreeMap::new();
    let mut hoisted_regs: BTreeSet<HoistReg> = BTreeSet::new();

    for (id, block) in blocks.iter() {
        let w = loop_weights[id.index()];
        for instr in &block.instrs {
            match instr {
                Instr::HoistArray {
                    ptr_reg, len_reg, ..
                } => {
                    if let Some(p) = ptr_reg {
                        hoisted_regs.insert(*p);
                    }
                    if let Some(l) = len_reg {
                        hoisted_regs.insert(*l);
                    }
                }
                Instr::Copy { dst, src } => {
                    add_pair_weight(&mut prefer_same, *dst, *src, w);
                }
                Instr::F64Binary { dst, op, lhs, rhs } => {
                    add_pair_weight(&mut prefer_same, *dst, *lhs, w);
                    match op {
                        F64Op::Add | F64Op::Mul => {
                            add_pair_weight(&mut prefer_same, *dst, *rhs, w);
                        }
                        F64Op::Sub | F64Op::Div => {
                            add_pair_weight(&mut avoid_same, *dst, *rhs, w);
                        }
                    }
                }
                Instr::Binary {
                    dst: Some(dst),
                    op,
                    lhs,
                    rhs,
                    ..
                } => match op {
                    BinOp::Add => {
                        add_pair_weight(&mut prefer_same, *dst, *lhs, w);
                        if let Rhs::Slot(rhs) = rhs {
                            add_pair_weight(&mut prefer_same, *dst, *rhs, w);
                        }
                    }
                    BinOp::Sub => {
                        add_pair_weight(&mut prefer_same, *dst, *lhs, w);
                        if let Rhs::Slot(rhs) = rhs {
                            add_pair_weight(&mut avoid_same, *dst, *rhs, w);
                        }
                    }
                    BinOp::Mul | BinOp::Div | BinOp::Rem => {}
                },
                Instr::MovImm64 { .. }
                | Instr::ConstString { .. }
                | Instr::StringConcat { .. }
                | Instr::StringLen { .. }
                | Instr::ToString { .. }
                | Instr::LoadGlobal { .. }
                | Instr::StoreGlobal { .. }
                | Instr::Binary { .. }
                | Instr::Select { .. }
                | Instr::F64Negate { .. }
                | Instr::Sqrt { .. }
                | Instr::ToF64 { .. }
                | Instr::RoundToI64 { .. }
                | Instr::InitArray { .. }
                | Instr::ArrayGet { .. }
                | Instr::ArrayLen { .. }
                | Instr::ArrayHandle { .. }
                | Instr::ArraySet { .. }
                | Instr::ArrayPush { .. }
                | Instr::ArrayPop { .. }
                | Instr::ArrayClear { .. }
                | Instr::Expect { .. }
                | Instr::Call { .. }
                | Instr::CallMulti { .. }
                | Instr::CallPrint { .. }
                | Instr::Line { .. }
                | Instr::Background { .. }
                | Instr::Stroke { .. } => {}
            }
            visit_instr_slots(instr, |s, _is_def| {
                let e = slot_scores.entry(s).or_insert(0);
                *e = e.saturating_add(w);
            });
        }
        visit_term_uses(&block.term, |s| {
            let e = slot_scores.entry(s).or_insert(0);
            *e = e.saturating_add(w);
        });

        let mut live = live_out[id.index()].clone();
        visit_term_uses(&block.term, |s| {
            live.insert(s);
        });
        for instr in block.instrs.iter().rev() {
            let mut defs = Vec::new();
            let mut uses = Vec::new();
            visit_instr_slots(instr, |s, is_def| {
                if is_def {
                    defs.push(s);
                } else {
                    uses.push(s);
                }
            });
            // Every def interferes with every live slot AND every sibling def
            // (including dead defs, whose write still clobbers its home reg).
            for (i, &d) in defs.iter().enumerate() {
                for &l in &live {
                    if l != d {
                        interference.entry(d).or_default().insert(l);
                        interference.entry(l).or_default().insert(d);
                    }
                }
                for &other_d in &defs[i + 1..] {
                    if other_d != d {
                        interference.entry(d).or_default().insert(other_d);
                        interference.entry(other_d).or_default().insert(d);
                    }
                }
            }
            for &d in &defs {
                live.remove(&d);
            }
            if matches!(instr, Instr::Call { .. } | Instr::CallMulti { .. }) {
                for &l in &live {
                    live_across_call.insert(l);
                }
            }
            if matches!(instr, Instr::RoundToI64 { .. }) {
                for &l in &live {
                    live_across_xmm1.insert(l);
                }
            }
            if clobbers_caller_saved(instr) {
                for &l in &live {
                    live_across_clobber.insert(l);
                }
                // `Expect` and `InitArray` read their operands after clobbering
                // caller-saved scratch registers (write literal / bump alloc).
                if matches!(
                    instr,
                    Instr::Expect { .. } | Instr::InitArray { .. } | Instr::Line { .. }
                ) {
                    for &u in &uses {
                        live_across_clobber.insert(u);
                    }
                }
            }
            for u in uses {
                live.insert(u);
            }
        }
    }

    if !param_slots.is_empty() && !live_in.is_empty() {
        let mut live = live_in[0].clone();
        for &p in param_slots.iter().rev() {
            for &l in &live {
                if l != p {
                    interference.entry(p).or_default().insert(l);
                    interference.entry(l).or_default().insert(p);
                }
            }
            live.remove(&p);
        }
    }

    CfgFacts {
        live_out,
        slot_scores,
        interference,
        live_across_clobber,
        live_across_call,
        live_across_xmm1,
        prefer_same,
        avoid_same,
        hoisted_regs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::Rhs;
    use kava_vocab::Relation;

    #[test]
    fn computes_liveness_across_loop_back_edge() {
        let s0 = FrameSlot::from_index(0);
        let s1 = FrameSlot::from_index(1);
        let mut blocks = PrimaryMap::new();
        let b0 = blocks.push(Block {
            instrs: vec![Instr::MovImm64 { dst: s0, bits: 0 }],
            term: Term::Jump(BlockId::from_index(1)),
        });
        let b1 = blocks.push(Block {
            instrs: vec![Instr::Copy { dst: s0, src: s0 }],
            term: Term::Branch {
                rel: Relation::Less,
                ty: kava_vocab::ScalarType::Int(kava_vocab::IntegerType::I64),
                lhs: s0,
                rhs: Rhs::Slot(s1),
                then_block: BlockId::from_index(1),
                else_block: BlockId::from_index(2),
            },
        });
        let b2 = blocks.push(Block {
            instrs: vec![],
            term: Term::Return(None),
        });
        let (live_in, live_out) = compute_liveness(&blocks);
        assert!(live_in[b1.index()].contains(&s0));
        assert!(live_in[b1.index()].contains(&s1));
        assert!(live_out[b0.index()].contains(&s0));
        assert!(live_out[b1.index()].contains(&s1));
        assert!(live_in[b2.index()].is_empty());

        let weights = compute_loop_weights(&blocks);
        assert_eq!(weights, vec![1, 10, 1]);
    }

    #[test]
    fn live_in_params_interfere_without_body_stores() {
        let p0 = FrameSlot::from_index(0);
        let p1 = FrameSlot::from_index(1);
        let mut blocks = PrimaryMap::new();
        blocks.push(Block {
            instrs: vec![Instr::Binary {
                dst: None,
                op: BinOp::Add,
                ty: kava_vocab::IntegerType::U8,
                lhs: p0,
                rhs: Rhs::Slot(p1),
                overflow: kava_lower::OverflowCheck::Checked,
            }],
            term: Term::Return(None),
        });
        let facts = collect_facts(&blocks, &[p0, p1]);
        assert!(facts.interference.get(&p0).is_some_and(|s| s.contains(&p1)));
        assert!(facts.interference.get(&p1).is_some_and(|s| s.contains(&p0)));
    }

    #[test]
    fn call_multi_defs_interfere_with_each_other_and_live_values() {
        let keep = FrameSlot::from_index(0);
        let d0 = FrameSlot::from_index(1);
        let d1 = FrameSlot::from_index(2);
        let mut blocks = PrimaryMap::new();
        blocks.push(Block {
            instrs: vec![
                Instr::MovImm64 { dst: keep, bits: 7 },
                Instr::CallMulti {
                    dsts: vec![Some(d0), Some(d1)],
                    func: kava_lower::FuncId::from_index(0),
                    arg_slots: vec![],
                },
            ],
            // Only `keep` and `d1` are live; `d0` is dead but must still interfere with both.
            term: Term::ReturnMulti(vec![keep, d1]),
        });
        let facts = collect_facts(&blocks, &[]);
        assert!(facts.interference.get(&d0).is_some_and(|s| s.contains(&d1)));
        assert!(facts.interference.get(&d0).is_some_and(|s| s.contains(&keep)));
        assert!(facts.interference.get(&d1).is_some_and(|s| s.contains(&keep)));
        assert!(facts.live_across_call.contains(&keep));
        assert!(!facts.live_across_call.contains(&d0));
        assert!(!facts.live_across_call.contains(&d1));
    }

    #[test]
    fn groups_multiple_continue_back_edges_per_header_without_overflow() {
        let s0 = FrameSlot::from_index(0);
        let mut blocks = PrimaryMap::new();
        let header = blocks.push(Block {
            instrs: vec![Instr::Copy { dst: s0, src: s0 }],
            term: Term::Jump(BlockId::from_index(1)),
        });
        // 25 continue-style back-edges to the same header must weight it 10x once,
        // never 10^25 (which would saturate u64::MAX and overflow slot_scores).
        for i in 1..=25 {
            blocks.push(Block {
                instrs: vec![Instr::Copy { dst: s0, src: s0 }],
                term: Term::Branch {
                    rel: Relation::Equal,
                    ty: kava_vocab::ScalarType::Int(kava_vocab::IntegerType::I64),
                    lhs: s0,
                    rhs: Rhs::Imm32(i),
                    then_block: header,
                    else_block: BlockId::from_index((i + 1) as usize),
                },
            });
        }
        blocks.push(Block {
            instrs: vec![],
            term: Term::Return(Some(s0)),
        });
        let weights = compute_loop_weights(&blocks);
        assert_eq!(weights[header.index()], 10);
        let facts = collect_facts(&blocks, &[]);
        assert!(facts.slot_scores[&s0] < 10_000);
    }
}
