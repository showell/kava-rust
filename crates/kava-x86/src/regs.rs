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

/// Callee-saved general-purpose registers preserved by every x86 runtime helper
/// (arith, arrays, f64, print). R15 is permanently reserved for call depth.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) enum HomeReg {
    R12,
    R13,
    R14,
}

impl HomeReg {
    pub(crate) const ALL: [HomeReg; 3] = [HomeReg::R12, HomeReg::R13, HomeReg::R14];

    pub(crate) const fn low_bits(self) -> u8 {
        match self {
            HomeReg::R12 => 4,
            HomeReg::R13 => 5,
            HomeReg::R14 => 6,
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
}

/// Maps hot scalar `FrameSlot`s to callee-saved home registers (`r12`..`r14`).
#[derive(Clone, Default, Debug)]
pub(crate) struct RegAlloc {
    homes: BTreeMap<FrameSlot, HomeReg>,
    used: Vec<HomeReg>,
}

impl RegAlloc {
    pub(crate) fn empty() -> Self {
        Self::default()
    }

    pub(crate) fn from_homes(homes: BTreeMap<FrameSlot, HomeReg>) -> Self {
        let mut used = Vec::new();
        for reg in HomeReg::ALL {
            if homes.values().any(|&r| r == reg) {
                used.push(reg);
            }
        }
        Self { homes, used }
    }

    pub(crate) fn home_of(&self, slot: FrameSlot) -> Option<HomeReg> {
        self.homes.get(&slot).copied()
    }

    pub(crate) fn used_regs(&self) -> &[HomeReg] {
        &self.used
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
