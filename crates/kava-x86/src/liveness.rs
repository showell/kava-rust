use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{Id, PrimaryMap};

use crate::ir::{Block, BlockId, Func, Instr, Rhs, Term};
use crate::regs::{FrameSlot, HomeReg, RegAlloc};

/// Computes block successors from a terminator.
fn successors(term: &Term) -> Vec<BlockId> {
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

/// Identifies blocks inside natural back-edge loops (where an edge targets a
/// block with index <= source index) so hot loop slots dominate scoring.
fn loop_weights(blocks: &PrimaryMap<BlockId, Block>) -> Vec<u64> {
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
                // Reverse-DFS from back-edge source back to header.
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

fn visit_instr_slots(instr: &Instr, mut f: impl FnMut(FrameSlot, bool)) {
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

fn visit_term_uses(term: &Term, mut on_use: impl FnMut(FrameSlot)) {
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

fn resolve_copy(copies: &BTreeMap<FrameSlot, FrameSlot>, mut slot: FrameSlot) -> FrameSlot {
    while let Some(&next) = copies.get(&slot) {
        if next == slot {
            break;
        }
        slot = next;
    }
    slot
}

fn invalidate_slot(copies: &mut BTreeMap<FrameSlot, FrameSlot>, slot: FrameSlot) {
    copies.remove(&slot);
    copies.retain(|_, v| *v != slot);
}

fn resolve_rhs(
    copies: &BTreeMap<FrameSlot, FrameSlot>,
    imms: &BTreeMap<FrameSlot, i32>,
    rhs: Rhs,
    allow_imm: bool,
) -> Rhs {
    match rhs {
        Rhs::Imm32(v) => Rhs::Imm32(v),
        Rhs::Slot(s) => {
            let r = resolve_copy(copies, s);
            if allow_imm {
                if let Some(&v) = imms.get(&r) {
                    return Rhs::Imm32(v);
                }
            }
            Rhs::Slot(r)
        }
    }
}

fn rewrite_instr_uses(
    instr: &mut Instr,
    copies: &BTreeMap<FrameSlot, FrameSlot>,
    imms: &BTreeMap<FrameSlot, i32>,
) {
    match instr {
        Instr::MovImm64 { .. }
        | Instr::StoreSlot { .. }
        | Instr::LoadGlobal { .. }
        | Instr::StoreGlobal { .. }
        | Instr::ArrayLen { .. }
        | Instr::ArrayHandle { .. }
        | Instr::HoistArray { .. } => {}
        Instr::LoadSlot { slot } => *slot = resolve_copy(copies, *slot),
        Instr::Binary { lhs, rhs, .. } => {
            *lhs = resolve_copy(copies, *lhs);
            *rhs = resolve_rhs(copies, imms, *rhs, true);
        }
        Instr::F64Binary { lhs, rhs, .. } | Instr::Expect { lhs, rhs, .. } => {
            *lhs = resolve_copy(copies, *lhs);
            *rhs = resolve_copy(copies, *rhs);
        }
        Instr::Select {
            lhs,
            rhs,
            then_val,
            else_val,
            ..
        } => {
            *lhs = resolve_copy(copies, *lhs);
            *rhs = resolve_rhs(copies, imms, *rhs, true);
            *then_val = resolve_rhs(copies, imms, *then_val, true);
            *else_val = resolve_rhs(copies, imms, *else_val, true);
        }
        Instr::F64Negate { val }
        | Instr::Sqrt { val }
        | Instr::ToF64 { val, .. }
        | Instr::RoundToI64 { val, .. }
        | Instr::ArrayPush { val, .. } => *val = resolve_copy(copies, *val),
        Instr::InitArray { elem_slots, .. } => {
            for s in elem_slots {
                *s = resolve_copy(copies, *s);
            }
        }
        Instr::ArrayGet { idx, .. } => *idx = resolve_copy(copies, *idx),
        Instr::ArraySet { idx, val, .. } => {
            *idx = resolve_copy(copies, *idx);
            *val = resolve_copy(copies, *val);
        }
        Instr::Call { arg_slots, .. } => {
            for s in arg_slots {
                *s = resolve_copy(copies, *s);
            }
        }
        Instr::CallPrint { slot, .. } => *slot = resolve_copy(copies, *slot),
    }
}

fn rewrite_term_uses(
    term: &mut Term,
    copies: &BTreeMap<FrameSlot, FrameSlot>,
    imms: &BTreeMap<FrameSlot, i32>,
) {
    match term {
        Term::Jump(_) | Term::Exit | Term::Return(None) => {}
        Term::Branch { ty, lhs, rhs, .. } => {
            *lhs = resolve_copy(copies, *lhs);
            *rhs = resolve_rhs(copies, imms, *rhs, !ty.is_f64());
        }
        Term::Return(Some(s)) => *s = resolve_copy(copies, *s),
    }
}

/// Runs local slot copy propagation, `Imm32` constant folding, dead `StoreSlot`
/// elimination (dropping pure `LoadSlot`/`MovImm64` producers too), and
/// `StoreSlot tmp; LoadSlot tmp; StoreSlot dst` fusion across a function's CFG
/// using backward liveness.
pub(crate) fn optimize_blocks(blocks: &mut PrimaryMap<BlockId, Block>) {
    // Pass 1: local copy propagation and Imm32 folding within each basic block.
    for idx in 0..blocks.len() {
        let block = blocks.get_mut(BlockId::from_index(idx));
        let old = std::mem::take(&mut block.instrs);
        let mut out = Vec::with_capacity(old.len());
        let mut copies: BTreeMap<FrameSlot, FrameSlot> = BTreeMap::new();
        let mut imms: BTreeMap<FrameSlot, i32> = BTreeMap::new();
        let mut i = 0;
        while i < old.len() {
            if i + 1 < old.len() {
                if let (Instr::LoadSlot { slot: src }, Instr::StoreSlot { slot: dst }) =
                    (&old[i], &old[i + 1])
                {
                    let root = resolve_copy(&copies, *src);
                    let imm = imms.get(&root).copied();
                    invalidate_slot(&mut copies, *dst);
                    imms.remove(dst);
                    if root != *dst {
                        out.push(Instr::LoadSlot { slot: root });
                        out.push(Instr::StoreSlot { slot: *dst });
                        copies.insert(*dst, root);
                        if let Some(v) = imm {
                            imms.insert(*dst, v);
                        }
                    }
                    i += 2;
                    continue;
                }
                if let (Instr::MovImm64 { bits }, Instr::StoreSlot { slot: dst }) =
                    (&old[i], &old[i + 1])
                {
                    invalidate_slot(&mut copies, *dst);
                    imms.remove(dst);
                    let signed = *bits as i64;
                    if signed >= i64::from(i32::MIN) && signed <= i64::from(i32::MAX) {
                        imms.insert(*dst, signed as i32);
                    }
                    out.push(old[i].clone());
                    out.push(old[i + 1].clone());
                    i += 2;
                    continue;
                }
            }
            let mut instr = old[i].clone();
            rewrite_instr_uses(&mut instr, &copies, &imms);
            if let Instr::StoreSlot { slot } = instr {
                invalidate_slot(&mut copies, slot);
                imms.remove(&slot);
            }
            out.push(instr);
            i += 1;
        }
        rewrite_term_uses(&mut block.term, &copies, &imms);
        block.instrs = out;
    }

    // Pass 2: backward dead-store elimination and single-use store-target fusion.
    let (_live_in, live_out) = compute_liveness(blocks);
    for idx in 0..blocks.len() {
        let mut live = live_out[idx].clone();
        let block = blocks.get_mut(BlockId::from_index(idx));
        visit_term_uses(&block.term, |s| {
            live.insert(s);
        });
        let old = std::mem::take(&mut block.instrs);
        let mut rev: Vec<Instr> = Vec::with_capacity(old.len());
        let mut i = old.len();
        while i > 0 {
            // Fuse `StoreSlot { tmp }; LoadSlot { tmp }; StoreSlot { dst }` when
            // `tmp` is dead after the pair -> `StoreSlot { dst }`.
            if i >= 3 {
                if let (
                    Instr::StoreSlot { slot: tmp1 },
                    Instr::LoadSlot { slot: tmp2 },
                    Instr::StoreSlot { slot: dst },
                ) = (&old[i - 3], &old[i - 2], &old[i - 1])
                {
                    if tmp1 == tmp2 && !live.contains(tmp1) {
                        rev.push(Instr::StoreSlot { slot: *dst });
                        live.remove(dst);
                        i -= 3;
                        continue;
                    }
                }
            }
            let instr = &old[i - 1];
            if let Instr::StoreSlot { slot } = instr {
                if !live.contains(slot) {
                    // Drop pure producers along with their dead store.
                    if i >= 2
                        && matches!(old[i - 2], Instr::LoadSlot { .. } | Instr::MovImm64 { .. })
                    {
                        i -= 2;
                        continue;
                    }
                    i -= 1;
                    continue;
                }
                live.remove(slot);
                rev.push(instr.clone());
                i -= 1;
                continue;
            }
            visit_instr_slots(instr, |s, is_def| {
                if is_def {
                    live.remove(&s);
                } else {
                    live.insert(s);
                }
            });
            rev.push(instr.clone());
            i -= 1;
        }
        rev.reverse();
        block.instrs = rev;
    }
}

/// Allocates the hottest scalar slots of a function into callee-saved home
/// registers (`r12`..`r14`). Array-parameter header slots stay on the stack so
/// `emit_load_header_rbx` remains simple.
pub(crate) fn allocate_func(func: &Func) -> RegAlloc {
    let arr_base_off = func.arr_base_slot.offset_bytes();
    let weights = loop_weights(&func.blocks);
    let mut scores: BTreeMap<FrameSlot, u64> = BTreeMap::new();

    // Identify exact array-param slots to exclude from GPR home allocation.
    let excluded: BTreeSet<FrameSlot> = func
        .param_slots
        .iter()
        .copied()
        .filter(|s| s.offset_bytes() >= arr_base_off)
        .collect();

    for (id, block) in func.blocks.iter() {
        let w = weights[id.index()];
        for instr in &block.instrs {
            visit_instr_slots(instr, |s, _is_def| {
                if !excluded.contains(&s) {
                    *scores.entry(s).or_insert(0) += w;
                }
            });
        }
        visit_term_uses(&block.term, |s| {
            if !excluded.contains(&s) {
                *scores.entry(s).or_insert(0) += w;
            }
        });
    }

    let mut ranked: Vec<(FrameSlot, u64)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut homes = BTreeMap::new();
    for ((slot, score), &reg) in ranked.into_iter().zip(&HomeReg::ALL) {
        if score == 0 {
            break;
        }
        homes.insert(slot, reg);
    }
    RegAlloc::from_homes(homes)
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
    }

    #[test]
    fn propagates_copies_and_fuses_dead_temp_stores() {
        let i_slot = FrameSlot::from_index(0);
        let t1 = FrameSlot::from_index(1);
        let t2 = FrameSlot::from_index(2);
        let t3 = FrameSlot::from_index(3);
        let mut blocks = PrimaryMap::new();
        let b0 = blocks.push(Block {
            instrs: vec![
                // t1 = i (copy should be propagated and then dropped)
                Instr::LoadSlot { slot: i_slot },
                Instr::StoreSlot { slot: t1 },
                // t2 = 1
                Instr::MovImm64 { bits: 1 },
                Instr::StoreSlot { slot: t2 },
                // t3 = t1 + t2; i = t3  ->  t3 = i + 1; return t3 (dead copy & imm slot dropped)
                Instr::Binary {
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: t1,
                    rhs: Rhs::Slot(t2),
                },
                Instr::StoreSlot { slot: t3 },
                Instr::LoadSlot { slot: t3 },
                Instr::StoreSlot { slot: i_slot },
            ],
            term: Term::Return(Some(i_slot)),
        });
        optimize_blocks(&mut blocks);
        assert_eq!(
            blocks.get(b0).instrs,
            vec![
                Instr::Binary {
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: i_slot,
                    rhs: Rhs::Imm32(1),
                },
                Instr::StoreSlot { slot: t3 },
            ]
        );
        assert_eq!(blocks.get(b0).term, Term::Return(Some(t3)));

        // Cross-block: `t3 = i + t2; i = t3; jump b1` where b1 reads `i` (not `t3`)
        // must fuse `StoreSlot t3; LoadSlot t3; StoreSlot i` into `StoreSlot i`.
        let mut cfg = PrimaryMap::new();
        let c0 = cfg.push(Block {
            instrs: vec![
                Instr::MovImm64 { bits: 1 },
                Instr::StoreSlot { slot: t2 },
                Instr::Binary {
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: i_slot,
                    rhs: Rhs::Slot(t2),
                },
                Instr::StoreSlot { slot: t3 },
                Instr::LoadSlot { slot: t3 },
                Instr::StoreSlot { slot: i_slot },
            ],
            term: Term::Jump(BlockId::from_index(1)),
        });
        cfg.push(Block {
            instrs: vec![],
            term: Term::Return(Some(i_slot)),
        });
        optimize_blocks(&mut cfg);
        assert_eq!(
            cfg.get(c0).instrs,
            vec![
                Instr::Binary {
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: i_slot,
                    rhs: Rhs::Imm32(1),
                },
                Instr::StoreSlot { slot: i_slot },
            ]
        );
    }
}
