use std::collections::BTreeMap;

use kava_lower::{ArrayParamId, IntValue, LocalId};
use kava_vocab::Id;

/// Byte offset below `rbp` for an 8-byte stack slot (always a positive multiple of 8).
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) struct FrameSlot(u32);

impl FrameSlot {
    pub(crate) fn from_index(index: usize) -> Self {
        let bytes = u32::try_from((index + 1) * 8).expect("stack slot fits in u32");
        Self(bytes)
    }

    pub(crate) fn offset_bytes(self) -> u32 {
        self.0
    }
}

/// General-purpose home registers allocated by interference-graph coloring.
/// - `R12..R14` are callee-saved and preserved by every x86 runtime helper.
/// - `R8`, `Rsi` are caller-saved scratch registers used only for slots that
///   never cross a call/push/print/expect/init-array/signed-div (and `Rsi`
///   only when not already claimed by `HoistReg`).
/// `R15` is permanently reserved for call recursion depth.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) enum HomeReg {
    R12,
    R13,
    R14,
    R8,
    Rsi,
}

impl HomeReg {
    pub(crate) const CALLEE_SAVED: [HomeReg; 3] = [HomeReg::R12, HomeReg::R13, HomeReg::R14];

    pub(crate) const fn is_ext(self) -> bool {
        !matches!(self, HomeReg::Rsi)
    }

    pub(crate) const fn low_bits(self) -> u8 {
        match self {
            HomeReg::R8 => 0,
            HomeReg::R12 => 4,
            HomeReg::R13 => 5,
            HomeReg::R14 => 6,
            HomeReg::Rsi => 6,
        }
    }
}

/// Scratch registers untouched by arithmetic, f64 ops, and element indexing,
/// used to hold loop-invariant array `ptr` / `len` inside `no_io` stable loops.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) enum HoistReg {
    R9,
    R10,
    R11,
    Rsi,
}

/// Builds an x86-64 REX prefix byte from `(W, R, X, B)`.
pub(crate) const fn rex(w: bool, r: bool, x: bool, b: bool) -> u8 {
    0x40 | (if w { 8 } else { 0 })
        | (if r { 4 } else { 0 })
        | (if x { 2 } else { 0 })
        | (if b { 1 } else { 0 })
}

impl HoistReg {
    pub(crate) const ALL: [HoistReg; 4] =
        [HoistReg::R9, HoistReg::R10, HoistReg::R11, HoistReg::Rsi];

    pub(crate) const fn index(self) -> usize {
        match self {
            HoistReg::R9 => 0,
            HoistReg::R10 => 1,
            HoistReg::R11 => 2,
            HoistReg::Rsi => 3,
        }
    }

    pub(crate) const fn is_ext(self) -> bool {
        !matches!(self, HoistReg::Rsi)
    }

    pub(crate) const fn low_bits(self) -> u8 {
        match self {
            HoistReg::R9 => 1,
            HoistReg::R10 => 2,
            HoistReg::R11 => 3,
            HoistReg::Rsi => 6,
        }
    }
}

/// Allocatable SSE2 scalar float registers (`xmm2`..`xmm15`); `xmm0`/`xmm1`
/// stay scratch for spilled operands and conversions.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) struct XmmReg(u8);

impl XmmReg {
    pub(crate) const ALL: [XmmReg; 14] = [
        XmmReg(2),
        XmmReg(3),
        XmmReg(4),
        XmmReg(5),
        XmmReg(6),
        XmmReg(7),
        XmmReg(8),
        XmmReg(9),
        XmmReg(10),
        XmmReg(11),
        XmmReg(12),
        XmmReg(13),
        XmmReg(14),
        XmmReg(15),
    ];

    pub(crate) const fn num(self) -> u8 {
        self.0
    }

    pub(crate) const fn is_ext(self) -> bool {
        self.0 >= 8
    }

    pub(crate) const fn low_bits(self) -> u8 {
        self.0 & 7
    }
}

/// Maps integer `FrameSlot`s to GPRs (`r12`..`r14`, `r8`, `rsi`) and `f64`
/// `FrameSlot`s to XMM registers (`xmm2`..`xmm15`).
#[derive(Clone, Default, Debug)]
pub(crate) struct RegAlloc {
    homes: BTreeMap<FrameSlot, HomeReg>,
    xmm_homes: BTreeMap<FrameSlot, XmmReg>,
    saved: Vec<HomeReg>,
}

impl RegAlloc {
    pub(crate) fn empty() -> Self {
        Self::default()
    }

    pub(crate) fn from_homes_and_xmm(
        homes: BTreeMap<FrameSlot, HomeReg>,
        xmm_homes: BTreeMap<FrameSlot, XmmReg>,
    ) -> Self {
        let mut saved = Vec::new();
        for reg in HomeReg::CALLEE_SAVED {
            if homes.values().any(|&r| r == reg) {
                saved.push(reg);
            }
        }
        Self {
            homes,
            xmm_homes,
            saved,
        }
    }

    pub(crate) fn home_of(&self, slot: FrameSlot) -> Option<HomeReg> {
        self.homes.get(&slot).copied()
    }

    pub(crate) fn xmm_of(&self, slot: FrameSlot) -> Option<XmmReg> {
        self.xmm_homes.get(&slot).copied()
    }

    pub(crate) fn used_regs(&self) -> &[HomeReg] {
        &self.saved
    }
}

/// Typed stack-frame layout separating locals, array-param header pointers,
/// and SSA temporaries.
#[derive(Copy, Clone, Debug)]
pub(crate) struct FrameLayout {
    arr_base: usize,
    val_base: usize,
    total_slots: usize,
}

impl FrameLayout {
    pub(crate) fn for_func(local_count: usize, array_param_count: usize, value_count: usize) -> Self {
        let arr_base = local_count;
        let val_base = local_count + array_param_count;
        Self {
            arr_base,
            val_base,
            total_slots: val_base + value_count,
        }
    }

    pub(crate) fn for_main(value_count: usize) -> Self {
        Self {
            arr_base: 0,
            val_base: 0,
            total_slots: value_count,
        }
    }

    pub(crate) fn local(self, id: LocalId) -> FrameSlot {
        FrameSlot::from_index(id.index())
    }

    pub(crate) fn array_param(self, id: ArrayParamId) -> FrameSlot {
        FrameSlot::from_index(self.arr_base + id.index())
    }

    pub(crate) fn value(self, id: IntValue) -> FrameSlot {
        FrameSlot::from_index(self.val_base + id.index())
    }

    pub(crate) fn arr_base_slot(self) -> FrameSlot {
        FrameSlot::from_index(self.arr_base)
    }

    pub(crate) fn frame_bytes(self) -> u32 {
        let raw = self.total_slots * 8;
        u32::try_from((raw + 15) & !15).expect("frame fits in u32")
    }
}
