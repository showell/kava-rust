use std::collections::{BTreeMap, BTreeSet};

use kava_vocab::{Id, PrimaryMap};

use crate::facts::{collect_facts, visit_instr_slots, visit_term_uses};
use crate::ir::{Block, BlockId, Func, Instr, Rhs, Term};
use crate::regs::{FrameSlot, HoistReg, HomeReg, RegAlloc, XmmReg};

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
        Instr::Line { x1, y1, x2, y2 } => {
            *x1 = resolve_copy(copies, *x1);
            *y1 = resolve_copy(copies, *y1);
            *x2 = resolve_copy(copies, *x2);
            *y2 = resolve_copy(copies, *y2);
        }
    }
}

fn rewrite_term_uses(
    term: &mut Term,
    copies: &BTreeMap<FrameSlot, FrameSlot>,
    imms: &BTreeMap<FrameSlot, i32>,
) {
    match term {
        Term::Jump(_)
        | Term::Exit
        | Term::Return(None)
        | Term::BranchArrayLenGe { .. }
        | Term::BranchArrayLenGeImm { .. } => {}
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
/// using facts from `facts::collect_facts`.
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
    let facts = collect_facts(blocks, &[]);
    for idx in 0..blocks.len() {
        let mut live = facts.live_out[idx].clone();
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
                    if i >= 2
                        && matches!(
                            old[i - 2],
                            Instr::LoadSlot { .. }
                                | Instr::MovImm64 { .. }
                                | Instr::Select { .. }
                                | Instr::ArrayHandle { .. }
                        )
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

/// Allocates scalar slots to home registers using greedy interference-graph
/// coloring over `facts::collect_facts`. Callee-saved `r12`..`r14` are open to
/// every slot; caller-saved `r8` (and `rsi` when not used by `HoistReg`) are
/// open to slots that never cross a call/push/print/expect/init/signed-div.
pub(crate) fn allocate_func(func: &Func) -> RegAlloc {
    let arr_base_off = func.arr_base_slot.offset_bytes();
    let facts = collect_facts(&func.blocks, &func.param_slots);
    let excluded: BTreeSet<FrameSlot> = func
        .param_slots
        .iter()
        .copied()
        .filter(|s| s.offset_bytes() >= arr_base_off)
        .collect();

    let mut ranked: Vec<(FrameSlot, u64)> = facts
        .slot_scores
        .into_iter()
        .filter(|(s, score)| *score > 0 && !excluded.contains(s))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut caller_pool = vec![HomeReg::R8];
    if !facts.hoisted_regs.contains(&HoistReg::Rsi) {
        caller_pool.push(HomeReg::Rsi);
    }

    let mut homes: BTreeMap<FrameSlot, HomeReg> = BTreeMap::new();
    let mut xmm_homes: BTreeMap<FrameSlot, XmmReg> = BTreeMap::new();
    for (slot, _) in ranked {
        let neighbors = facts.interference.get(&slot);
        if func.f64_slots.contains(&slot) {
            if facts.live_across_call.contains(&slot) {
                continue;
            }
            for reg in XmmReg::ALL {
                let conflict = neighbors.is_some_and(|ns| {
                    ns.iter().any(|n| xmm_homes.get(n) == Some(&reg))
                });
                if !conflict {
                    xmm_homes.insert(slot, reg);
                    break;
                }
            }
            continue;
        }
        let crosses = facts.live_across_clobber.contains(&slot);
        // Prefer caller-saved regs for short-lived non-crossing temps so
        // callee-saved r12..r14 stay available for values that cross calls.
        let candidates: Vec<HomeReg> = if crosses {
            HomeReg::CALLEE_SAVED.to_vec()
        } else {
            let mut v = caller_pool.clone();
            v.extend_from_slice(&HomeReg::CALLEE_SAVED);
            v
        };
        for reg in candidates {
            let conflict = neighbors.is_some_and(|ns| {
                ns.iter().any(|n| homes.get(n) == Some(&reg))
            });
            if !conflict {
                homes.insert(slot, reg);
                break;
            }
        }
    }
    RegAlloc::from_homes_and_xmm(homes, xmm_homes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn propagates_copies_and_fuses_dead_temp_stores() {
        let i_slot = FrameSlot::from_index(0);
        let t1 = FrameSlot::from_index(1);
        let t2 = FrameSlot::from_index(2);
        let t3 = FrameSlot::from_index(3);
        let mut blocks = PrimaryMap::new();
        let b0 = blocks.push(Block {
            instrs: vec![
                Instr::LoadSlot { slot: i_slot },
                Instr::StoreSlot { slot: t1 },
                Instr::MovImm64 { bits: 1 },
                Instr::StoreSlot { slot: t2 },
                Instr::Binary {
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: t1,
                    rhs: Rhs::Slot(t2),
                    overflow: kava_lower::OverflowCheck::Checked,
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
                    overflow: kava_lower::OverflowCheck::Checked,
                },
                Instr::StoreSlot { slot: t3 },
            ]
        );
        assert_eq!(blocks.get(b0).term, Term::Return(Some(t3)));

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
                    overflow: kava_lower::OverflowCheck::Checked,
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
                    overflow: kava_lower::OverflowCheck::Checked,
                },
                Instr::StoreSlot { slot: i_slot },
            ]
        );
    }

    #[test]
    fn allocates_f64_slots_to_xmm_and_spills_across_calls() {
        let f_keep = FrameSlot::from_index(0);
        let f_tmp = FrameSlot::from_index(1);
        let i_slot = FrameSlot::from_index(2);
        let mut blocks = PrimaryMap::new();
        blocks.push(Block {
            instrs: vec![
                Instr::F64Binary {
                    op: kava_vocab::F64Op::Add,
                    lhs: f_keep,
                    rhs: f_tmp,
                },
                Instr::StoreSlot { slot: f_tmp },
                Instr::Call {
                    func: kava_lower::FuncId::from_index(0),
                    arg_slots: vec![],
                },
                Instr::Binary {
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: i_slot,
                    rhs: Rhs::Imm32(1),
                    overflow: kava_lower::OverflowCheck::Proven,
                },
                Instr::StoreSlot { slot: i_slot },
            ],
            term: Term::Return(Some(f_keep)),
        });
        let func = Func {
            param_slots: vec![f_keep, f_tmp, i_slot],
            f64_slots: [f_keep, f_tmp].into_iter().collect(),
            arr_base_slot: FrameSlot::from_index(3),
            frame_bytes: 32,
            blocks,
        };
        let alloc = allocate_func(&func);
        assert!(alloc.xmm_of(f_tmp).is_some());
        assert!(alloc.home_of(f_tmp).is_none());
        assert!(alloc.xmm_of(f_keep).is_none());
        assert!(alloc.home_of(f_keep).is_none());
        assert!(alloc.home_of(i_slot).is_some());
        assert!(alloc.xmm_of(i_slot).is_none());
    }
}
