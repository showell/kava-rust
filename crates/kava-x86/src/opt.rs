use std::collections::BTreeMap;

use kava_vocab::{Id, PrimaryMap};

use crate::facts::{collect_facts, compute_liveness, visit_instr_slots, visit_term_uses, SlotSet};
use crate::ir::{Block, BlockId, Func, Instr, Rhs};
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

/// Runs local slot copy propagation, `Imm32` constant folding, dead-def
/// elimination, and single-use `Op { dst: tmp }; Copy { dst, src: tmp }`
/// destination fusion across a function's CFG using `facts::compute_liveness`.
pub(crate) fn optimize_blocks(blocks: &mut PrimaryMap<BlockId, Block>) {
    // Pass 1: local copy propagation and Imm32 folding within each basic block.
    for idx in 0..blocks.len() {
        let block = blocks.get_mut(BlockId::from_index(idx));
        let old = std::mem::take(&mut block.instrs);
        let mut out = Vec::with_capacity(old.len());
        let mut copies: BTreeMap<FrameSlot, FrameSlot> = BTreeMap::new();
        let mut imms: BTreeMap<FrameSlot, i32> = BTreeMap::new();
        for mut instr in old {
            match instr {
                Instr::Copy { dst, src } => {
                    let root = resolve_copy(&copies, src);
                    if root == dst {
                        continue;
                    }
                    let imm = imms.get(&root).copied();
                    invalidate_slot(&mut copies, dst);
                    imms.remove(&dst);
                    out.push(Instr::Copy { dst, src: root });
                    copies.insert(dst, root);
                    if let Some(v) = imm {
                        imms.insert(dst, v);
                    }
                }
                Instr::MovImm64 { dst, bits } => {
                    invalidate_slot(&mut copies, dst);
                    imms.remove(&dst);
                    let signed = bits as i64;
                    if signed >= i64::from(i32::MIN) && signed <= i64::from(i32::MAX) {
                        imms.insert(dst, signed as i32);
                    }
                    out.push(Instr::MovImm64 { dst, bits });
                }
                Instr::ConstString { .. }
                | Instr::StringConcat { .. }
                | Instr::StringLen { .. }
                | Instr::ToString { .. }
                | Instr::LoadGlobal { .. }
                | Instr::StoreGlobal { .. }
                | Instr::Binary { .. }
                | Instr::Select { .. }
                | Instr::F64Binary { .. }
                | Instr::F64Negate { .. }
                | Instr::Sqrt { .. }
                | Instr::ToF64 { .. }
                | Instr::RoundToI64 { .. }
                | Instr::RoundToU8 { .. }
                | Instr::InitArray { .. }
                | Instr::HoistArray { .. }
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
                | Instr::CallSlot { .. } => {
                    instr.rewrite_uses(
                        |s| *s = resolve_copy(&copies, *s),
                        |r| *r = resolve_rhs(&copies, &imms, *r, true),
                    );
                    instr.visit_defs(|dst| {
                        invalidate_slot(&mut copies, dst);
                        imms.remove(&dst);
                    });
                    out.push(instr);
                }
            }
        }
        block.term.rewrite_uses(
            |s| *s = resolve_copy(&copies, *s),
            |r, allow_imm| *r = resolve_rhs(&copies, &imms, *r, allow_imm),
        );
        block.instrs = out;
    }

    // Pass 2: backward dead-def elimination and single-use destination fusion.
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
            let instr = &old[i - 1];
            if let Instr::Copy { dst, src } = *instr {
                if !live.contains(dst) {
                    i -= 1;
                    continue;
                }
                // Fuse `Producer { dst: tmp }; Copy { dst, src: tmp }` when `tmp`
                // is dead after the copy -> `Producer { dst }`.
                if i >= 2 && old[i - 2].dst() == Some(src) && !live.contains(src) {
                    let mut fused = old[i - 2].clone();
                    if fused.set_dst(dst) {
                        live.remove(dst);
                        visit_instr_slots(&fused, |s, is_def| {
                            if !is_def {
                                live.insert(s);
                            }
                        });
                        rev.push(fused);
                        i -= 2;
                        continue;
                    }
                }
            }
            if let Instr::CallMulti {
                dsts,
                func,
                arg_slots,
            } = instr
            {
                let mut new_dsts = Vec::with_capacity(dsts.len());
                for &d_opt in dsts {
                    if let Some(d) = d_opt {
                        if live.remove(d) {
                            new_dsts.push(Some(d));
                        } else {
                            new_dsts.push(None);
                        }
                    } else {
                        new_dsts.push(None);
                    }
                }
                for arg in arg_slots {
                    if let crate::ir::CallArg::Value(s) = *arg {
                        live.insert(s);
                    }
                }
                rev.push(Instr::CallMulti {
                    dsts: new_dsts,
                    func: *func,
                    arg_slots: arg_slots.clone(),
                });
                i -= 1;
                continue;
            }
            if let Some(dst) = instr.dst() {
                if !live.contains(dst) {
                    if instr.is_pure() {
                        i -= 1;
                        continue;
                    }
                    let mut cleared = instr.clone();
                    if cleared.clear_dst() {
                        visit_instr_slots(&cleared, |s, is_def| {
                            if !is_def {
                                live.insert(s);
                            }
                        });
                        rev.push(cleared);
                        i -= 1;
                        continue;
                    }
                }
            }
            if let Some(dst) = instr.dst() {
                live.remove(dst);
            }
            visit_instr_slots(instr, |s, is_def| {
                if !is_def {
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

fn pick_best_reg<R: Copy + Eq>(
    candidates: &[R],
    reg_bit: impl Fn(R) -> u32,
    neighbors: &SlotSet,
    assigned: &[Option<R>],
    prefs: &[(FrameSlot, u64)],
    avoids: &[(FrameSlot, u64)],
) -> Option<R> {
    let mut used_mask: u32 = 0;
    neighbors.for_each(|n| {
        if let Some(r) = assigned[n.slot_index()] {
            used_mask |= reg_bit(r);
        }
    });
    let mut best: Option<(i128, R)> = None;
    for &reg in candidates {
        if (used_mask & reg_bit(reg)) != 0 {
            continue;
        }
        let mut score: i128 = 0;
        for &(other, w) in prefs {
            if assigned[other.slot_index()] == Some(reg) {
                score += i128::from(w);
            }
        }
        for &(other, w) in avoids {
            if assigned[other.slot_index()] == Some(reg) {
                score -= 2 * i128::from(w);
            }
        }
        if best.is_none_or(|(best_score, _)| score > best_score) {
            best = Some((score, reg));
        }
    }
    best.map(|(_, reg)| reg)
}

/// Allocates scalar slots to home registers using greedy interference-graph
/// coloring over `facts::collect_facts`, guided by 2-address coalescing and
/// non-commutative anti-coalescing preferences. Callee-saved `r12`..`r14` are
/// open to every slot; caller-saved `r8` (and `rsi` when not used by `HoistReg`)
/// are open to slots that never cross a call/push/print/expect/init/signed-div.
pub(crate) fn allocate_func(func: &Func) -> RegAlloc {
    let facts = collect_facts(&func.blocks, &func.param_slots);

    let mut ranked: Vec<(FrameSlot, u64)> = facts
        .slot_scores
        .iter()
        .enumerate()
        .filter_map(|(i, &score)| {
            if score == 0 {
                return None;
            }
            let s = FrameSlot::from_index(i);
            (!func.array_param_slots.contains(&s)).then_some((s, score))
        })
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut caller_pool = vec![HomeReg::R8];
    if !facts.hoisted_regs.contains(&HoistReg::Rsi) {
        caller_pool.push(HomeReg::Rsi);
    }

    // Explicit filter so `XMM1` exclusion does not depend on `XmmReg::ALL` order.
    // Note: `RoundToI64` and `RoundToU8` are the non-call instructions that clobber `XMM1`
    // (runtime helpers in `routines.rs` and `f64_print.rs` are pure GPR code).
    let xmm_without_xmm1: Vec<XmmReg> = XmmReg::ALL
        .iter()
        .copied()
        .filter(|&r| r != XmmReg::XMM1)
        .collect();

    let mut homes: Vec<Option<HomeReg>> = vec![None; facts.slot_count];
    let mut xmm_homes: Vec<Option<XmmReg>> = vec![None; facts.slot_count];
    for (slot, _) in ranked {
        let s_idx = slot.slot_index();
        let neighbors = &facts.interference[s_idx];
        let prefs = &facts.prefer_same[s_idx];
        let avoids = &facts.avoid_same[s_idx];
        if func.f64_slots.contains(&slot) {
            if facts.live_across_call.contains(slot) {
                continue;
            }
            let xmm_candidates: &[XmmReg] = if facts.live_across_xmm1.contains(slot) {
                &xmm_without_xmm1
            } else {
                &XmmReg::ALL
            };
            if let Some(reg) = pick_best_reg(
                xmm_candidates,
                XmmReg::bit,
                neighbors,
                &xmm_homes,
                prefs,
                avoids,
            ) {
                xmm_homes[s_idx] = Some(reg);
            }
            continue;
        }
        let crosses = facts.live_across_clobber.contains(slot);
        // Prefer caller-saved regs for short-lived non-crossing temps so
        // callee-saved r12..r14 stay available for values that cross calls.
        let candidates: Vec<HomeReg> = if crosses {
            HomeReg::CALLEE_SAVED.to_vec()
        } else {
            let mut v = caller_pool.clone();
            v.extend_from_slice(&HomeReg::CALLEE_SAVED);
            v
        };
        if let Some(reg) = pick_best_reg(
            &candidates,
            HomeReg::bit,
            neighbors,
            &homes,
            prefs,
            avoids,
        ) {
            homes[s_idx] = Some(reg);
        }
    }
    RegAlloc::from_homes_and_xmm(homes, xmm_homes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::Term;
    use crate::regs::FrameLayout;
    use std::collections::BTreeSet;

    #[test]
    fn propagates_copies_and_fuses_dead_temp_stores() {
        let i_slot = FrameSlot::from_index(0);
        let t1 = FrameSlot::from_index(1);
        let t2 = FrameSlot::from_index(2);
        let t3 = FrameSlot::from_index(3);
        let mut blocks = PrimaryMap::new();
        let b0 = blocks.push(Block {
            instrs: vec![
                Instr::Copy { dst: t1, src: i_slot },
                Instr::MovImm64 { dst: t2, bits: 1 },
                Instr::Binary {
                    dst: Some(t3),
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: t1,
                    rhs: Rhs::Slot(t2),
                    overflow: kava_lower::OverflowCheck::Checked,
                },
                Instr::Copy { dst: i_slot, src: t3 },
            ],
            term: Term::Return(Some(i_slot)),
        });
        optimize_blocks(&mut blocks);
        assert_eq!(
            blocks.get(b0).instrs,
            vec![Instr::Binary {
                dst: Some(t3),
                op: kava_vocab::BinOp::Add,
                ty: kava_vocab::IntegerType::I64,
                lhs: i_slot,
                rhs: Rhs::Imm32(1),
                overflow: kava_lower::OverflowCheck::Checked,
            }]
        );
        assert_eq!(blocks.get(b0).term, Term::Return(Some(t3)));

        let mut cfg = PrimaryMap::new();
        let c0 = cfg.push(Block {
            instrs: vec![
                Instr::MovImm64 { dst: t2, bits: 1 },
                Instr::Binary {
                    dst: Some(t3),
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: i_slot,
                    rhs: Rhs::Slot(t2),
                    overflow: kava_lower::OverflowCheck::Checked,
                },
                Instr::Copy { dst: i_slot, src: t3 },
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
            vec![Instr::Binary {
                dst: Some(i_slot),
                op: kava_vocab::BinOp::Add,
                ty: kava_vocab::IntegerType::I64,
                lhs: i_slot,
                rhs: Rhs::Imm32(1),
                overflow: kava_lower::OverflowCheck::Checked,
            }]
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
                    dst: f_tmp,
                    op: kava_vocab::F64Op::Add,
                    lhs: f_keep,
                    rhs: f_tmp,
                },
                Instr::Call {
                    dst: None,
                    func: kava_lower::FuncId::from_index(0),
                    arg_slots: vec![],
                },
                Instr::Binary {
                    dst: Some(i_slot),
                    op: kava_vocab::BinOp::Add,
                    ty: kava_vocab::IntegerType::I64,
                    lhs: i_slot,
                    rhs: Rhs::Imm32(1),
                    overflow: kava_lower::OverflowCheck::Proven,
                },
            ],
            term: Term::Return(Some(f_keep)),
        });
        let func = Func {
            param_slots: vec![f_keep, f_tmp, i_slot],
            array_param_slots: BTreeSet::new(),
            f64_slots: [f_keep, f_tmp].into_iter().collect(),
            slot_local_offsets: PrimaryMap::new(),
            slot_frame_bytes: 0,
            has_ret_slot: false,
            layout: FrameLayout::for_func(3, 0, 0, 0),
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

    #[test]
    fn coalesces_f64_sub_dst_with_lhs_and_avoids_rhs() {
        let a = FrameSlot::from_index(0);
        let b = FrameSlot::from_index(1);
        let out = FrameSlot::from_index(2);
        let mut blocks = PrimaryMap::new();
        // `b` is scored higher than `a` (extra self-add) so `b` gets colored first
        // with `xmm2` and `a` gets `xmm3`; `out = a - b` (both dead after) should
        // still pick `a`'s register (`xmm3`) rather than `b`'s (`xmm2`).
        blocks.push(Block {
            instrs: vec![
                Instr::F64Binary {
                    dst: b,
                    op: kava_vocab::F64Op::Add,
                    lhs: b,
                    rhs: b,
                },
                Instr::F64Binary {
                    dst: out,
                    op: kava_vocab::F64Op::Sub,
                    lhs: a,
                    rhs: b,
                },
            ],
            term: Term::Return(Some(out)),
        });
        let func = Func {
            param_slots: vec![a, b],
            array_param_slots: BTreeSet::new(),
            f64_slots: [a, b, out].into_iter().collect(),
            slot_local_offsets: PrimaryMap::new(),
            slot_frame_bytes: 0,
            has_ret_slot: false,
            layout: FrameLayout::for_func(3, 0, 0, 0),
            blocks,
        };
        let alloc = allocate_func(&func);
        assert_eq!(alloc.xmm_of(out), alloc.xmm_of(a));
        assert_ne!(alloc.xmm_of(out), alloc.xmm_of(b));
    }

    #[test]
    fn allocates_across_more_than_64_interfering_slots() {
        // 70 simultaneously live f64 slots span 2 SlotSet words; the top 15
        // highest-scored slots should receive distinct XMM registers and the rest spill.
        let mut blocks = PrimaryMap::new();
        let mut instrs = Vec::new();
        let mut rets = Vec::new();
        let mut f64_slots = BTreeSet::new();
        for i in 0..70 {
            let s = FrameSlot::from_index(i);
            f64_slots.insert(s);
            instrs.push(Instr::MovImm64 {
                dst: s,
                bits: (i as f64).to_bits(),
            });
            rets.push(s);
        }
        blocks.push(Block {
            instrs,
            term: Term::ReturnMulti(rets),
        });
        let func = Func {
            param_slots: vec![],
            array_param_slots: BTreeSet::new(),
            f64_slots,
            slot_local_offsets: PrimaryMap::new(),
            slot_frame_bytes: 0,
            has_ret_slot: false,
            layout: FrameLayout::for_func(0, 0, 70, 70),
            blocks,
        };
        let alloc = allocate_func(&func);
        let mut assigned_regs = BTreeSet::new();
        for i in 0..70 {
            if let Some(reg) = alloc.xmm_of(FrameSlot::from_index(i)) {
                assert!(
                    assigned_regs.insert(reg),
                    "interfering slots must not share {reg:?}"
                );
            }
        }
        assert_eq!(assigned_regs.len(), XmmReg::ALL.len());
    }

    #[test]
    fn excludes_xmm1_for_slots_live_across_round_to_i64() {
        // 15 f64 slots all live across RoundToI64: at most 14 get XMM registers
        // and none of them may receive XMM1.
        let mut blocks = PrimaryMap::new();
        let mut instrs = Vec::new();
        let mut f64_slots = BTreeSet::new();
        let mut rets = Vec::new();
        for i in 0..15 {
            let s = FrameSlot::from_index(i);
            f64_slots.insert(s);
            instrs.push(Instr::MovImm64 {
                dst: s,
                bits: (i as f64).to_bits(),
            });
            rets.push(s);
        }
        let rounded = FrameSlot::from_index(15);
        instrs.push(Instr::RoundToI64 {
            dst: Some(rounded),
            val: FrameSlot::from_index(0),
            rounding: kava_vocab::Rounding::TiesToEven,
        });
        rets.push(rounded);
        blocks.push(Block {
            instrs,
            term: Term::ReturnMulti(rets),
        });
        let func = Func {
            param_slots: vec![],
            array_param_slots: BTreeSet::new(),
            f64_slots,
            slot_local_offsets: PrimaryMap::new(),
            slot_frame_bytes: 0,
            has_ret_slot: false,
            layout: FrameLayout::for_func(0, 0, 16, 16),
            blocks,
        };
        let alloc = allocate_func(&func);
        let mut assigned = BTreeSet::new();
        for i in 0..15 {
            if let Some(reg) = alloc.xmm_of(FrameSlot::from_index(i)) {
                assert_ne!(reg, XmmReg::XMM1, "slot {i} live across RoundToI64 got XMM1");
                assigned.insert(reg);
            }
        }
        assert_eq!(assigned.len(), XmmReg::ALL.len() - 1);
    }

    #[test]
    fn excludes_xmm1_for_slots_live_across_round_to_u8() {
        let mut blocks = PrimaryMap::new();
        let mut instrs = Vec::new();
        let mut f64_slots = BTreeSet::new();
        let mut rets = Vec::new();
        for i in 0..15 {
            let s = FrameSlot::from_index(i);
            f64_slots.insert(s);
            instrs.push(Instr::MovImm64 {
                dst: s,
                bits: (i as f64).to_bits(),
            });
            rets.push(s);
        }
        let rounded = FrameSlot::from_index(15);
        instrs.push(Instr::RoundToU8 {
            dst: Some(rounded),
            val: FrameSlot::from_index(0),
        });
        rets.push(rounded);
        blocks.push(Block {
            instrs,
            term: Term::ReturnMulti(rets),
        });
        let func = Func {
            param_slots: vec![],
            array_param_slots: BTreeSet::new(),
            f64_slots,
            slot_local_offsets: PrimaryMap::new(),
            slot_frame_bytes: 0,
            has_ret_slot: false,
            layout: FrameLayout::for_func(0, 0, 16, 16),
            blocks,
        };
        let alloc = allocate_func(&func);
        let mut assigned = BTreeSet::new();
        for i in 0..15 {
            if let Some(reg) = alloc.xmm_of(FrameSlot::from_index(i)) {
                assert_ne!(reg, XmmReg::XMM1, "slot {i} live across RoundToU8 got XMM1");
                assigned.insert(reg);
            }
        }
        assert_eq!(assigned.len(), XmmReg::ALL.len() - 1);
    }
}
