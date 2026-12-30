use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{Id, PrimaryMap};

use crate::ir::{Block, BlockId, Instr, Rhs, Term};
use crate::regs::FrameSlot;

/// Pure analysis facts collected over a function's basic-block CFG before any
/// optimization or register-allocation algorithm runs.
pub(crate) struct CfgFacts {
    pub(crate) live_out: Vec<BTreeSet<FrameSlot>>,
    pub(crate) slot_scores: BTreeMap<FrameSlot, u64>,
}

/// Computes block successors from a terminator.
pub(crate) fn successors(term: &Term) -> Vec<BlockId> {
    match term {
        Term::Jump(t) => vec![*t],
        Term::Branch {
            then_block,
            else_block,
            ..
        } => vec![*then_block, *else_block],
        Term::Return(_) | Term::Exit => Vec::new(),
    }
}

/// Calls `f(slot, is_def)` for every frame slot read or written by `instr`.
pub(crate) fn visit_instr_slots(instr: &Instr, mut f: impl FnMut(FrameSlot, bool)) {
    match instr {
        Instr::MovImm64 { .. } | Instr::LoadGlobal { .. } | Instr::StoreGlobal { .. } => {}
        Instr::LoadSlot { slot } => f(*slot, false),
        Instr::StoreSlot { slot } => f(*slot, true),
        Instr::Binary { lhs, rhs, .. } => {
            f(*lhs, false);
            if let Rhs::Slot(r) = *rhs {
                f(r, false);
            }
        }
        Instr::F64Binary { lhs, rhs, .. } | Instr::Expect { lhs, rhs, .. } => {
            f(*lhs, false);
            f(*rhs, false);
        }
        Instr::Select {
            lhs,
            rhs,
            then_val,
            else_val,
            ..
        } => {
            f(*lhs, false);
            if let Rhs::Slot(r) = *rhs {
                f(r, false);
            }
            if let Rhs::Slot(t) = *then_val {
                f(t, false);
            }
            if let Rhs::Slot(e) = *else_val {
                f(e, false);
            }
        }
        Instr::F64Negate { val }
        | Instr::Sqrt { val }
        | Instr::ToF64 { val, .. }
        | Instr::RoundToI64 { val, .. }
        | Instr::ArrayPush { val, .. } => f(*val, false),
        Instr::InitArray { elem_slots, .. } => {
            for &s in elem_slots {
                f(s, false);
            }
        }
        Instr::ArrayGet { idx, .. } => f(*idx, false),
        Instr::ArrayLen { .. } | Instr::ArrayHandle { .. } | Instr::HoistArray { .. } => {}
        Instr::ArraySet { idx, val, .. } => {
            f(*idx, false);
            f(*val, false);
        }
        Instr::Call { arg_slots, .. } => {
            for &s in arg_slots {
                f(s, false);
            }
        }
        Instr::CallPrint { slot, .. } => f(*slot, false),
    }
}

/// Calls `on_use(slot)` for every frame slot read by a block terminator.
pub(crate) fn visit_term_uses(term: &Term, mut on_use: impl FnMut(FrameSlot)) {
    match term {
        Term::Jump(_) | Term::Exit => {}
        Term::Branch { lhs, rhs, .. } => {
            on_use(*lhs);
            if let Rhs::Slot(r) = *rhs {
                on_use(r);
            }
        }
        Term::Return(Some(s)) => on_use(*s),
        Term::Return(None) => {}
    }
}

/// Identifies blocks inside natural back-edge loops (where an edge targets a
/// block with index <= source index) so hot loop slots dominate scoring.
fn compute_loop_weights(blocks: &PrimaryMap<BlockId, Block>) -> Vec<u64> {
    let n = blocks.len();
    let mut weights = vec![1u64; n];
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (id, block) in blocks.iter() {
        for succ in successors(&block.term) {
            preds[succ.index()].push(id.index());
        }
    }
    for (id, block) in blocks.iter() {
        for succ in successors(&block.term) {
            if succ.index() <= id.index() {
                let header = succ.index();
                let mut seen = BTreeSet::new();
                let mut stack = vec![id.index()];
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

/// Collects loop weights, liveness, and weighted slot scores in one call.
pub(crate) fn collect_facts(blocks: &PrimaryMap<BlockId, Block>) -> CfgFacts {
    let loop_weights = compute_loop_weights(blocks);
    let (_live_in, live_out) = compute_liveness(blocks);
    let mut slot_scores: BTreeMap<FrameSlot, u64> = BTreeMap::new();
    for (id, block) in blocks.iter() {
        let w = loop_weights[id.index()];
        for instr in &block.instrs {
            visit_instr_slots(instr, |s, _is_def| {
                *slot_scores.entry(s).or_insert(0) += w;
            });
        }
        visit_term_uses(&block.term, |s| {
            *slot_scores.entry(s).or_insert(0) += w;
        });
    }
    CfgFacts {
        live_out,
        slot_scores,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_vocab::Relation;

    #[test]
    fn computes_liveness_across_loop_back_edge() {
        let s0 = FrameSlot::from_index(0);
        let s1 = FrameSlot::from_index(1);
        let mut blocks = PrimaryMap::new();
        let b0 = blocks.push(Block {
            instrs: vec![Instr::StoreSlot { slot: s0 }],
            term: Term::Jump(BlockId::from_index(1)),
        });
        let b1 = blocks.push(Block {
            instrs: vec![Instr::LoadSlot { slot: s0 }],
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
}
