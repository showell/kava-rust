use kava_lower::{ArrayParamId, LocalId, SlotArrayParamId, SlotParamId, ValueId};
use kava_vocab::Id;

/// Byte offset below `rbp` for an 8-byte stack slot (always a positive multiple of 8).
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) struct FrameSlot(u32);

impl FrameSlot {
    pub(crate) fn from_index(index: usize) -> Self {
        let bytes = u32::try_from((index + 1) * 8).expect("stack slot fits in u32");
        Self(bytes)
    }

    pub(crate) fn slot_index(self) -> usize {
        (self.0 as usize) / 8 - 1
    }

    pub(crate) fn offset_bytes(self) -> u32 {
        self.0
    }
}

/// General-purpose x86-64 architectural registers, ordered by hardware
/// encoding (`0..=15`).
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
#[repr(u8)]
#[allow(dead_code)]
pub(crate) enum Gpr {
    Rax = 0,
    Rcx = 1,
    Rdx = 2,
    Rbx = 3,
    Rsp = 4,
    Rbp = 5,
    Rsi = 6,
    Rdi = 7,
    R8 = 8,
    R9 = 9,
    R10 = 10,
    R11 = 11,
    R12 = 12,
    R13 = 13,
    R14 = 14,
    R15 = 15,
}

impl Gpr {
    pub(crate) const fn code(self) -> u8 {
        self as u8
    }

    pub(crate) const fn is_ext(self) -> bool {
        self.code() >= 8
    }

    pub(crate) const fn low_bits(self) -> u8 {
        self.code() & 7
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

    pub(crate) const fn gpr(self) -> Gpr {
        match self {
            HomeReg::R8 => Gpr::R8,
            HomeReg::R12 => Gpr::R12,
            HomeReg::R13 => Gpr::R13,
            HomeReg::R14 => Gpr::R14,
            HomeReg::Rsi => Gpr::Rsi,
        }
    }

    pub(crate) const fn is_ext(self) -> bool {
        self.gpr().is_ext()
    }

    pub(crate) const fn low_bits(self) -> u8 {
        self.gpr().low_bits()
    }

    pub(crate) const fn bit(self) -> u32 {
        match self {
            HomeReg::R12 => 1 << 0,
            HomeReg::R13 => 1 << 1,
            HomeReg::R14 => 1 << 2,
            HomeReg::R8 => 1 << 3,
            HomeReg::Rsi => 1 << 4,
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

    pub(crate) const fn gpr(self) -> Gpr {
        match self {
            HoistReg::R9 => Gpr::R9,
            HoistReg::R10 => Gpr::R10,
            HoistReg::R11 => Gpr::R11,
            HoistReg::Rsi => Gpr::Rsi,
        }
    }
}

/// Allocatable SSE2 scalar float registers (`xmm2`..`xmm15`, plus `xmm1` when
/// not live across `RoundToI64`); `xmm0` stays scratch for spilled operands.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) struct XmmReg(u8);

impl XmmReg {
    pub(crate) const XMM0: XmmReg = XmmReg(0);
    pub(crate) const XMM1: XmmReg = XmmReg(1);

    pub(crate) const ALL: [XmmReg; 15] = [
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
        XmmReg(1),
    ];

    pub(crate) const fn is_ext(self) -> bool {
        self.0 >= 8
    }

    pub(crate) const fn low_bits(self) -> u8 {
        self.0 & 7
    }

    pub(crate) const fn bit(self) -> u32 {
        1u32 << self.0
    }
}

/// Maps integer `FrameSlot`s to GPRs (`r12`..`r14`, `r8`, `rsi`) and `f64`
/// `FrameSlot`s to XMM registers (`xmm1`..`xmm15`), indexed by dense `slot_index`.
#[derive(Clone, Default, Debug)]
pub(crate) struct RegAlloc {
    homes: Vec<Option<HomeReg>>,
    xmm_homes: Vec<Option<XmmReg>>,
    saved: Vec<HomeReg>,
}

impl RegAlloc {
    pub(crate) fn empty() -> Self {
        Self::default()
    }

    pub(crate) fn from_homes_and_xmm(
        homes: Vec<Option<HomeReg>>,
        xmm_homes: Vec<Option<XmmReg>>,
    ) -> Self {
        let mut saved = Vec::new();
        for reg in HomeReg::CALLEE_SAVED {
            if homes.contains(&Some(reg)) {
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
        self.homes.get(slot.slot_index()).copied().flatten()
    }

    pub(crate) fn xmm_of(&self, slot: FrameSlot) -> Option<XmmReg> {
        self.xmm_homes.get(slot.slot_index()).copied().flatten()
    }

    pub(crate) fn used_regs(&self) -> &[HomeReg] {
        &self.saved
    }
}

pub(crate) struct FuncFrameSpec {
    pub(crate) local_count: usize,
    pub(crate) array_param_count: usize,
    pub(crate) slot_param_count: usize,
    pub(crate) slot_array_param_count: usize,
    pub(crate) has_slot_frame: bool,
    pub(crate) has_ret_slot: bool,
    pub(crate) value_count: usize,
    pub(crate) max_multi_ret: usize,
}

/// Typed stack-frame layout separating locals, array/slot parameter pointers,
/// shadow frame pointer, hidden `sret` pointer, SSA temporaries, and a
/// contiguous multi-return scratch buffer.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct FrameLayout {
    arr_base: usize,
    slot_param_base: usize,
    slot_arr_param_base: usize,
    slot_fp_idx: Option<usize>,
    ret_slot_ptr_idx: Option<usize>,
    val_base: usize,
    ret_base: usize,
    max_multi_ret: usize,
    total_slots: usize,
}

impl FrameLayout {
    #[cfg(test)]
    pub(crate) fn for_func(
        local_count: usize,
        array_param_count: usize,
        value_count: usize,
        max_multi_ret: usize,
    ) -> Self {
        Self::for_func_with_slots(&FuncFrameSpec {
            local_count,
            array_param_count,
            slot_param_count: 0,
            slot_array_param_count: 0,
            has_slot_frame: false,
            has_ret_slot: false,
            value_count,
            max_multi_ret,
        })
    }

    pub(crate) fn for_func_with_slots(spec: &FuncFrameSpec) -> Self {
        let mut cursor = spec.local_count;
        let arr_base = cursor;
        cursor += spec.array_param_count;
        let slot_param_base = cursor;
        cursor += spec.slot_param_count;
        let slot_arr_param_base = cursor;
        cursor += spec.slot_array_param_count;
        let slot_fp_idx = if spec.has_slot_frame {
            let idx = cursor;
            cursor += 1;
            Some(idx)
        } else {
            None
        };
        let ret_slot_ptr_idx = if spec.has_ret_slot {
            let idx = cursor;
            cursor += 1;
            Some(idx)
        } else {
            None
        };
        let val_base = cursor;
        let ret_base = val_base + spec.value_count;
        Self {
            arr_base,
            slot_param_base,
            slot_arr_param_base,
            slot_fp_idx,
            ret_slot_ptr_idx,
            val_base,
            ret_base,
            max_multi_ret: spec.max_multi_ret,
            total_slots: ret_base + spec.max_multi_ret,
        }
    }

    pub(crate) fn for_main(value_count: usize, max_multi_ret: usize) -> Self {
        Self {
            arr_base: 0,
            slot_param_base: 0,
            slot_arr_param_base: 0,
            slot_fp_idx: None,
            ret_slot_ptr_idx: None,
            val_base: 0,
            ret_base: value_count,
            max_multi_ret,
            total_slots: value_count + max_multi_ret,
        }
    }

    pub(crate) fn local(self, id: LocalId) -> FrameSlot {
        FrameSlot::from_index(id.index())
    }

    pub(crate) fn array_param(self, id: ArrayParamId) -> FrameSlot {
        FrameSlot::from_index(self.arr_base + id.index())
    }

    pub(crate) fn slot_param(self, id: SlotParamId) -> FrameSlot {
        FrameSlot::from_index(self.slot_param_base + id.index())
    }

    pub(crate) fn slot_array_param(self, id: SlotArrayParamId) -> FrameSlot {
        FrameSlot::from_index(self.slot_arr_param_base + id.index())
    }

    pub(crate) fn slot_fp(self) -> Option<FrameSlot> {
        self.slot_fp_idx.map(FrameSlot::from_index)
    }

    pub(crate) fn ret_slot_ptr(self) -> Option<FrameSlot> {
        self.ret_slot_ptr_idx.map(FrameSlot::from_index)
    }

    pub(crate) fn value(self, id: ValueId) -> FrameSlot {
        FrameSlot::from_index(self.val_base + id.index())
    }

    pub(crate) fn arr_base_slot(self) -> FrameSlot {
        FrameSlot::from_index(self.arr_base)
    }

    /// Signed displacement from `rbp` to element 0 of the multi-return scratch
    /// buffer. Because the stack grows downward, element `0..max_multi_ret`
    /// spans `[rbp + ret_buf_disp .. rbp - ret_base * 8)`, staying strictly
    /// inside the reserved scratch slots.
    pub(crate) fn ret_buf_disp(self) -> i32 {
        debug_assert!(self.max_multi_ret >= 2);
        let bottom_bytes = i32::try_from((self.ret_base + self.max_multi_ret) * 8)
            .expect("ret buffer fits i32");
        -bottom_bytes
    }

    pub(crate) fn frame_bytes(self) -> u32 {
        let raw = self.total_slots * 8;
        u32::try_from((raw + 15) & !15).expect("frame fits in u32")
    }
}
