use kava_check::{ArrayParamId, LocalId};
use kava_vocab::Id;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct SlotGlobalId(u32);

impl Id for SlotGlobalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("slot global id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct SlotLocalId(u32);

impl Id for SlotLocalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("slot local id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct SlotParamId(u32);

impl Id for SlotParamId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("slot param id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

/// Abstract word-indexed storage location for a `Slot(N)` aggregate (`> 16` leaves).
/// `Param` is strictly read-only; `Ret` (`sret`) is strictly write-only.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum SlotRef {
    Global(SlotGlobalId),
    Local(SlotLocalId),
    Param(SlotParamId),
    Ret,
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct SlotArrayGlobalId(u32);

impl Id for SlotArrayGlobalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("slot array global id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct SlotArrayParamId(u32);

impl Id for SlotArrayParamId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("slot array param id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum SlotArrayRef {
    Global(SlotArrayGlobalId),
    Param(SlotArrayParamId),
}

/// Static stride and logical `HEAP_BUDGET` accounting for a packed AoS `SlotArray`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct SlotArrayLayout {
    /// Physical 64-bit word stride per element (`>= 1`).
    pub elem_words: u32,
    /// Exact logical byte size per element charged/refunded against `HEAP_BUDGET` (`>= 1`).
    pub elem_byte_size: u32,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum LowerParam {
    Scalar(LocalId),
    Array(ArrayParamId),
    Slot(SlotParamId),
    SlotArray(SlotArrayParamId),
}
