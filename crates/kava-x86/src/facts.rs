use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{BinOp, F64Op, Id, PrimaryMap};

use crate::ir::{Block, BlockId, Instr, Rhs, Term};
use crate::regs::{FrameSlot, HoistReg};

/// Dense bitset over `FrameSlot` indices (`64` slots per `u64` word) for fast
/// CFG liveness fixpoints and interference-graph construction on large-record functions.
#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct SlotSet {
    words: Vec<u64>,
}

impl SlotSet {
    pub(crate) fn new(slot_count: usize) -> Self {
        Self {
            words: vec![0u64; slot_count.div_ceil(64)],
        }
    }

    pub(crate) fn insert(&mut self, slot: FrameSlot) -> bool {
        let idx = slot.slot_index();
        let word = &mut self.words[idx / 64];
        let mask = 1u64 << (idx % 64);
        let was_set = (*word & mask) != 0;
        *word |= mask;
        !was_set
    }

    pub(crate) fn remove(&mut self, slot: FrameSlot) -> bool {
        let idx = slot.slot_index();
        let word = &mut self.words[idx / 64];
        let mask = 1u64 << (idx % 64);
        let was_set = (*word & mask) != 0;
        *word &= !mask;
        was_set
    }

    pub(crate) fn contains(&self, slot: FrameSlot) -> bool {
        let idx = slot.slot_index();
        self.words
            .get(idx / 64)
            .is_some_and(|&w| (w & (1u64 << (idx % 64))) != 0)
    }

    pub(crate) fn union_with(&mut self, other: &SlotSet) -> bool {
        assert_eq!(self.words.len(), other.words.len());
        let mut changed = false;
        for (dst, &src) in self.words.iter_mut().zip(&other.words) {
            let next = *dst | src;
            if next != *dst {
                *dst = next;
                changed = true;
            }
        }
        changed
    }

    /// Computes `self = uses | (out & !defs)`, returning whether `self` changed.
    fn assign_live_in(&mut self, uses: &SlotSet, out: &SlotSet, defs: &SlotSet) -> bool {
        assert_eq!(self.words.len(), uses.words.len());
        assert_eq!(self.words.len(), out.words.len());
        assert_eq!(self.words.len(), defs.words.len());
        let mut changed = false;
        for (dst, ((&u, &o), &d)) in self
            .words
            .iter_mut()
            .zip(uses.words.iter().zip(&out.words).zip(&defs.words))
        {
            let next = u | (o & !d);
            if next != *dst {
                *dst = next;
                changed = true;
            }
        }
        changed
    }

    pub(crate) fn for_each(&self, mut f: impl FnMut(FrameSlot)) {
        for (wi, &word) in self.words.iter().enumerate() {
            let mut w = word;
            while w != 0 {
                let bit = w.trailing_zeros() as usize;
                f(FrameSlot::from_index(wi * 64 + bit));
                w &= w - 1;
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }
}

/// Pure analysis facts collected over a function's basic-block CFG before any
/// optimization or register-allocation algorithm runs.
pub(crate) struct CfgFacts {
    pub(crate) slot_count: usize,
    pub(crate) slot_scores: Vec<u64>,
    pub(crate) interference: Vec<SlotSet>,
    pub(crate) live_across_clobber: SlotSet,
    pub(crate) live_across_call: SlotSet,
    pub(crate) live_across_xmm1: SlotSet,
    pub(crate) prefer_same: Vec<Vec<(FrameSlot, u64)>>,
    pub(crate) avoid_same: Vec<Vec<(FrameSlot, u64)>>,
    pub(crate) hoisted_regs: BTreeSet<HoistReg>,
}

fn add_directed_weight(entries: &mut Vec<(FrameSlot, u64)>, other: FrameSlot, weight: u64) {
    for (slot, w) in entries.iter_mut() {
        if *slot == other {
            *w = w.saturating_add(weight);
            return;
        }
    }
    entries.push((other, weight));
}

fn add_pair_weight(
    table: &mut [Vec<(FrameSlot, u64)>],
    a: FrameSlot,
    b: FrameSlot,
    weight: u64,
) {
    if a == b {
        return;
    }
    add_directed_weight(&mut table[a.slot_index()], b, weight);
    add_directed_weight(&mut table[b.slot_index()], a, weight);
}

fn count_slots(blocks: &PrimaryMap<BlockId, Block>, param_slots: &[FrameSlot]) -> usize {
    let mut max_plus_one: usize = 0;
    for &p in param_slots {
        max_plus_one = max_plus_one.max(p.slot_index() + 1);
    }
    for (_, block) in blocks.iter() {
        for instr in &block.instrs {
            visit_instr_slots(instr, |s, _| {
                max_plus_one = max_plus_one.max(s.slot_index() + 1);
            });
        }
        visit_term_uses(&block.term, |s| {
            max_plus_one = max_plus_one.max(s.slot_index() + 1);
        });
    }
    max_plus_one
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
        Term::Return(_) | Term::ReturnMulti(_) | Term::Fail { .. } | Term::Exit => Vec::new(),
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
    let mut preds: Vec<Vec<BlockId>> = vec![Vec::new(); n];
    let mut latches_by_header: BTreeMap<BlockId, Vec<BlockId>> = BTreeMap::new();
    for (id, block) in blocks.iter() {
        for succ in successors(&block.term) {
            preds[succ.index()].push(id);
            if succ <= id {
                latches_by_header.entry(succ).or_default().push(id);
            }
        }
    }
    for (header, latches) in latches_by_header {
        let mut seen = BTreeSet::new();
        let mut stack = latches;
        seen.insert(header);
        while let Some(cur) = stack.pop() {
            if seen.insert(cur) {
                for &p in &preds[cur.index()] {
                    if !seen.contains(&p) {
                        stack.push(p);
                    }
                }
            }
        }
        for b in seen {
            weights[b.index()] = weights[b.index()].saturating_mul(10);
        }
    }
    weights
}

/// Computes backward liveness (`live_in[b]`, `live_out[b]`) over the CFG using
/// dense `SlotSet` bitsets.
pub(crate) fn compute_liveness(
    blocks: &PrimaryMap<BlockId, Block>,
) -> (Vec<SlotSet>, Vec<SlotSet>) {
    let slot_count = count_slots(blocks, &[]);
    compute_liveness_with_slots(blocks, slot_count)
}

fn compute_liveness_with_slots(
    blocks: &PrimaryMap<BlockId, Block>,
    slot_count: usize,
) -> (Vec<SlotSet>, Vec<SlotSet>) {
    let n = blocks.len();
    let mut uses: Vec<SlotSet> = (0..n).map(|_| SlotSet::new(slot_count)).collect();
    let mut defs: Vec<SlotSet> = (0..n).map(|_| SlotSet::new(slot_count)).collect();
    for (id, block) in blocks.iter() {
        let u = &mut uses[id.index()];
        let d = &mut defs[id.index()];
        for instr in &block.instrs {
            visit_instr_slots(instr, |s, is_def| {
                if is_def {
                    d.insert(s);
                } else if !d.contains(s) {
                    u.insert(s);
                }
            });
        }
        visit_term_uses(&block.term, |s| {
            if !d.contains(s) {
                u.insert(s);
            }
        });
    }

    let mut live_in: Vec<SlotSet> = (0..n).map(|_| SlotSet::new(slot_count)).collect();
    let mut live_out: Vec<SlotSet> = (0..n).map(|_| SlotSet::new(slot_count)).collect();
    let mut changed = true;
    while changed {
        changed = false;
        for idx in (0..n).rev() {
            let block_id = BlockId::from_index(idx);
            let block = blocks.get(block_id);
            let succs = successors(&block.term);
            let mut out_changed = false;
            for succ in succs {
                if succ == block_id {
                    // Self-loop: borrow split via clone of own live_in.
                    let own = live_in[idx].clone();
                    if live_out[idx].union_with(&own) {
                        out_changed = true;
                    }
                } else if live_out[idx].union_with(&live_in[succ.index()]) {
                    out_changed = true;
                }
            }
            let in_changed = live_in[idx].assign_live_in(&uses[idx], &live_out[idx], &defs[idx]);
            if out_changed || in_changed {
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
        | Instr::CallSlot { .. }
        | Instr::ArrayPush { .. }
        | Instr::ArrayClear { .. }
        | Instr::StringConcat { .. }
        | Instr::ToString { .. }
        | Instr::CallPrint { .. }
        | Instr::Line { .. }
        | Instr::WriteBin { .. }
        | Instr::WriteFlush
        | Instr::Expect { .. }
        | Instr::InitArray { .. }
        | Instr::SlotCopy { .. }
        | Instr::SlotZero { .. }
        | Instr::InitSlotArray { .. }
        | Instr::SlotArrayGet { .. }
        | Instr::SlotArraySet { .. }
        | Instr::SlotArrayPush { .. }
        | Instr::SlotArrayClear { .. } => true,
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
        | Instr::RoundToU8 { .. }
        | Instr::HoistArray { .. }
        | Instr::ArrayGet { .. }
        | Instr::ArrayLen { .. }
        | Instr::ArrayHandle { .. }
        | Instr::ArraySet { .. }
        | Instr::ArrayPop { .. }
        | Instr::SlotGetWord { .. }
        | Instr::SlotSetWord { .. }
        | Instr::SlotArrayGetWord { .. }
        | Instr::SlotArrayLen { .. }
        | Instr::SlotArrayHandle { .. }
        | Instr::SlotArrayPop { .. } => false,
    }
}

/// Collects loop weights, liveness, interference, clobber crossings, and
/// hoisted-register usage in one call. `param_slots` are treated as sequential
/// definitions in the function entry prologue so live-in parameters interfere.
pub(crate) fn collect_facts(
    blocks: &PrimaryMap<BlockId, Block>,
    param_slots: &[FrameSlot],
) -> CfgFacts {
    let slot_count = count_slots(blocks, param_slots);
    let loop_weights = compute_loop_weights(blocks);
    let (live_in, live_out) = compute_liveness_with_slots(blocks, slot_count);
    let mut slot_scores: Vec<u64> = vec![0u64; slot_count];
    let mut interference: Vec<SlotSet> = (0..slot_count).map(|_| SlotSet::new(slot_count)).collect();
    let mut live_across_clobber = SlotSet::new(slot_count);
    let mut live_across_call = SlotSet::new(slot_count);
    let mut live_across_xmm1 = SlotSet::new(slot_count);
    let mut prefer_same: Vec<Vec<(FrameSlot, u64)>> = vec![Vec::new(); slot_count];
    let mut avoid_same: Vec<Vec<(FrameSlot, u64)>> = vec![Vec::new(); slot_count];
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
        | Instr::RoundToU8 { .. }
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
                | Instr::WriteBin { .. }
                | Instr::WriteFlush
                | Instr::SlotGetWord { .. }
                | Instr::SlotArrayGetWord { .. }
                | Instr::SlotArrayLen { .. }
                | Instr::SlotArrayHandle { .. }
                | Instr::SlotCopy { .. }
                | Instr::SlotSetWord { .. }
                | Instr::SlotZero { .. }
                | Instr::InitSlotArray { .. }
                | Instr::SlotArrayGet { .. }
                | Instr::SlotArraySet { .. }
                | Instr::SlotArrayPush { .. }
                | Instr::SlotArrayPop { .. }
                | Instr::SlotArrayClear { .. }
                | Instr::CallSlot { .. } => {}
            }
            visit_instr_slots(instr, |s, _is_def| {
                let e = &mut slot_scores[s.slot_index()];
                *e = e.saturating_add(w);
            });
        }
        visit_term_uses(&block.term, |s| {
            let e = &mut slot_scores[s.slot_index()];
            *e = e.saturating_add(w);
        });

        let mut live = live_out[id.index()].clone();
        visit_term_uses(&block.term, |s| {
            live.insert(s);
        });
        let mut defs = Vec::new();
        let mut uses = Vec::new();
        for instr in block.instrs.iter().rev() {
            defs.clear();
            uses.clear();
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
                interference[d.slot_index()].union_with(&live);
                for &other_d in &defs[i + 1..] {
                    if other_d != d {
                        interference[d.slot_index()].insert(other_d);
                    }
                }
            }
            for &d in &defs {
                live.remove(d);
            }
            if matches!(
                instr,
                Instr::Call { .. } | Instr::CallMulti { .. } | Instr::CallSlot { .. }
            ) {
                live_across_call.union_with(&live);
            }
            if matches!(instr, Instr::RoundToI64 { .. } | Instr::RoundToU8 { .. }) {
                live_across_xmm1.union_with(&live);
            }
            if clobbers_caller_saved(instr) {
                live_across_clobber.union_with(&live);
                // `Expect`, `InitArray`, and `Line` read their
                // operands after clobbering caller-saved scratch registers.
                if matches!(
                    instr,
                    Instr::Expect { .. } | Instr::InitArray { .. } | Instr::Line { .. }
                ) {
                    for &u in &uses {
                        live_across_clobber.insert(u);
                    }
                }
            }
            for &u in &uses {
                live.insert(u);
            }
        }
    }

    if !param_slots.is_empty() && !live_in.is_empty() {
        let mut live = live_in[0].clone();
        for &p in param_slots.iter().rev() {
            interference[p.slot_index()].union_with(&live);
            live.remove(p);
        }
    }

    // Remove self-loops and symmetrize interference edges once using a single scratch buffer.
    let mut neighbors_buf = Vec::new();
    for d_idx in 0..slot_count {
        let d = FrameSlot::from_index(d_idx);
        interference[d_idx].remove(d);
        neighbors_buf.clear();
        interference[d_idx].for_each(|other| neighbors_buf.push(other));
        for &other in &neighbors_buf {
            interference[other.slot_index()].insert(d);
        }
    }

    CfgFacts {
        slot_count,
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
        assert!(live_in[b1.index()].contains(s0));
        assert!(live_in[b1.index()].contains(s1));
        assert!(live_out[b0.index()].contains(s0));
        assert!(live_out[b1.index()].contains(s1));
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
        assert!(facts.interference[p0.slot_index()].contains(p1));
        assert!(facts.interference[p1.slot_index()].contains(p0));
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
        assert!(facts.interference[d0.slot_index()].contains(d1));
        assert!(facts.interference[d0.slot_index()].contains(keep));
        assert!(facts.interference[d1.slot_index()].contains(keep));
        assert!(facts.live_across_call.contains(keep));
        assert!(!facts.live_across_call.contains(d0));
        assert!(!facts.live_across_call.contains(d1));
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
        assert!(facts.slot_scores[s0.slot_index()] < 10_000);
    }

    #[test]
    fn slot_set_handles_multi_word_boundaries_and_self_loops() {
        let s0 = FrameSlot::from_index(0);
        let s63 = FrameSlot::from_index(63);
        let s64 = FrameSlot::from_index(64);
        let s130 = FrameSlot::from_index(130);
        let mut blocks = PrimaryMap::new();
        blocks.push(Block {
            instrs: vec![
                Instr::Copy { dst: s64, src: s0 },
                Instr::Copy { dst: s130, src: s63 },
            ],
            term: Term::Branch {
                rel: Relation::Less,
                ty: kava_vocab::ScalarType::Int(kava_vocab::IntegerType::I64),
                lhs: s64,
                rhs: Rhs::Slot(s130),
                then_block: BlockId::from_index(0),
                else_block: BlockId::from_index(1),
            },
        });
        blocks.push(Block {
            instrs: vec![],
            term: Term::Return(Some(s130)),
        });
        let facts = collect_facts(&blocks, &[s0, s63]);
        assert!(facts.interference[s64.slot_index()].contains(s63));
        assert!(facts.interference[s63.slot_index()].contains(s64));
        assert!(facts.interference[s130.slot_index()].contains(s64));
        assert!(facts.interference[s64.slot_index()].contains(s130));
        assert!(!facts.interference[s64.slot_index()].contains(s64));
    }

    #[test]
    fn handles_empty_blocks_and_unused_high_index_params() {
        let empty_blocks: PrimaryMap<BlockId, Block> = PrimaryMap::new();
        let empty_facts = collect_facts(&empty_blocks, &[]);
        assert_eq!(empty_facts.slot_count, 0);
        assert!(empty_facts.slot_scores.is_empty());

        let high_param = FrameSlot::from_index(70);
        let mut blocks = PrimaryMap::new();
        blocks.push(Block {
            instrs: vec![],
            term: Term::Return(None),
        });
        let facts = collect_facts(&blocks, &[high_param]);
        assert_eq!(facts.slot_count, 71);
        assert_eq!(facts.slot_scores[high_param.slot_index()], 0);
        assert!(facts.interference[high_param.slot_index()].is_empty());
    }
}
