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
