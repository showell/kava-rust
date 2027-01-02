use kava_lower::{
    SlotArrayGlobalId, SlotArrayLayout, SlotArrayRef, SlotRef, ValueId,
};
use kava_vocab::{Id, Trap, SLOT_STACK_BYTES};

use crate::exec::{charge_heap, Frame, State, Stop};

pub(crate) const MAX_SLOT_STACK_WORDS: usize = (SLOT_STACK_BYTES as usize) / 8;

#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) enum SlotOrigin {
    Global,
    Stack,
}

#[derive(Copy, Clone)]
pub(crate) struct SlotAddr {
    pub(crate) origin: SlotOrigin,
    pub(crate) word_base: usize,
}

pub(crate) struct SlotArrayData {
    pub(crate) layout: SlotArrayLayout,
    pub(crate) words: Vec<u64>,
}

pub(crate) fn resolve_slot_array(
    r: SlotArrayRef,
    slot_array_params: &[SlotArrayGlobalId],
) -> SlotArrayGlobalId {
    match r {
        SlotArrayRef::Global(id) => id,
        SlotArrayRef::Param(id) => slot_array_params[id.index()],
    }
}

pub(crate) fn resolve_slot(
    slot: SlotRef,
    frame: &Frame<'_>,
    st: &State<'_>,
) -> Result<SlotAddr, Stop> {
    match slot {
        SlotRef::Global(sg) => Ok(SlotAddr {
            origin: SlotOrigin::Global,
            word_base: *st.slot_global_offsets.get(sg),
        }),
        SlotRef::Local(sl) => {
            let offsets = frame
                .slot_local_offsets
                .ok_or_else(|| Stop::Broken("SlotRef::Local in main".to_owned()))?;
            Ok(SlotAddr {
                origin: SlotOrigin::Stack,
                word_base: frame.slot_frame_base + *offsets.get(sl),
            })
        }
        SlotRef::Param(sp) => Ok(frame.slot_params[sp.index()]),
        SlotRef::Ret => frame
            .ret_slot
            .ok_or_else(|| Stop::Broken("SlotRef::Ret without ret_slot".to_owned())),
    }
}

pub(crate) fn read_slot_word(st: &State<'_>, addr: SlotAddr, off: u32) -> u64 {
    let idx = addr.word_base + (off as usize);
    match addr.origin {
        SlotOrigin::Global => st.slot_globals[idx],
        SlotOrigin::Stack => st.slot_stack[idx],
    }
}

pub(crate) fn write_slot_word(st: &mut State<'_>, addr: SlotAddr, off: u32, bits: u64) {
    let idx = addr.word_base + (off as usize);
    match addr.origin {
        SlotOrigin::Global => st.slot_globals[idx] = bits,
        SlotOrigin::Stack => st.slot_stack[idx] = bits,
    }
}

pub(crate) fn copy_slot_words(
    st: &mut State<'_>,
    dst: SlotAddr,
    dst_off: u32,
    src: SlotAddr,
    src_off: u32,
    len: u32,
) {
    let n = len as usize;
    let d0 = dst.word_base + (dst_off as usize);
    let s0 = src.word_base + (src_off as usize);
    match (dst.origin, src.origin) {
        (SlotOrigin::Global, SlotOrigin::Global) => st.slot_globals.copy_within(s0..s0 + n, d0),
        (SlotOrigin::Stack, SlotOrigin::Stack) => st.slot_stack.copy_within(s0..s0 + n, d0),
        (SlotOrigin::Global, SlotOrigin::Stack) => {
            st.slot_globals[d0..d0 + n].copy_from_slice(&st.slot_stack[s0..s0 + n]);
        }
        (SlotOrigin::Stack, SlotOrigin::Global) => {
            st.slot_stack[d0..d0 + n].copy_from_slice(&st.slot_globals[s0..s0 + n]);
        }
    }
}

pub(crate) fn zero_slot_words(st: &mut State<'_>, dst: SlotAddr, off: u32, len: u32) {
    let d0 = dst.word_base + (off as usize);
    let d1 = d0 + (len as usize);
    match dst.origin {
        SlotOrigin::Global => st.slot_globals[d0..d1].fill(0),
        SlotOrigin::Stack => st.slot_stack[d0..d1].fill(0),
    }
}

pub(crate) fn exec_slot_array_get_word(
    st: &State<'_>,
    frame: &Frame<'_>,
    array: SlotArrayRef,
    layout: SlotArrayLayout,
    index: ValueId,
    word_offset: u32,
) -> Result<u64, Stop> {
    let idx = frame.values[index.index()] as i64;
    let sid = resolve_slot_array(array, frame.slot_array_params);
    let arr = &st.slot_arrays[sid.index()];
    let ew = layout.elem_words as usize;
    let len = arr.words.len() / ew;
    let Ok(i) = usize::try_from(idx) else {
        return Err(Stop::Trap(Trap::IndexOutOfBounds));
    };
    if i >= len {
        return Err(Stop::Trap(Trap::IndexOutOfBounds));
    }
    Ok(arr.words[i * ew + (word_offset as usize)])
}

pub(crate) fn exec_init_slot_array(
    st: &mut State<'_>,
    id: SlotArrayGlobalId,
    layout: SlotArrayLayout,
) {
    let arr = &mut st.slot_arrays[id.index()];
    let prev_len = (arr.words.len() / (arr.layout.elem_words as usize)) as u64;
    let refund = prev_len.saturating_mul(u64::from(arr.layout.elem_byte_size));
    arr.words.clear();
    arr.layout = layout;
    st.heap_used = st.heap_used.saturating_sub(refund);
}

pub(crate) struct SlotArrayGetOp {
    pub(crate) array: SlotArrayRef,
    pub(crate) layout: SlotArrayLayout,
    pub(crate) index: ValueId,
    pub(crate) src_off: u32,
    pub(crate) dst: SlotRef,
    pub(crate) dst_off: u32,
    pub(crate) len: u32,
}

pub(crate) struct SlotArraySetOp {
    pub(crate) array: SlotArrayRef,
    pub(crate) layout: SlotArrayLayout,
    pub(crate) index: ValueId,
    pub(crate) src: SlotRef,
    pub(crate) src_off: u32,
}

pub(crate) fn exec_slot_array_get(
    st: &mut State<'_>,
    frame: &Frame<'_>,
    op: SlotArrayGetOp,
) -> Result<(), Stop> {
    let idx = frame.values[op.index.index()] as i64;
    let sid = resolve_slot_array(op.array, frame.slot_array_params);
    let ew = op.layout.elem_words as usize;
    let arr_len = st.slot_arrays[sid.index()].words.len() / ew;
    let Ok(i) = usize::try_from(idx) else {
        return Err(Stop::Trap(Trap::IndexOutOfBounds));
    };
    if i >= arr_len {
        return Err(Stop::Trap(Trap::IndexOutOfBounds));
    }
    let d_addr = resolve_slot(op.dst, frame, st)?;
    let s0 = i * ew + (op.src_off as usize);
    let n = op.len as usize;
    let d0 = d_addr.word_base + (op.dst_off as usize);
    let slice = &st.slot_arrays[sid.index()].words[s0..s0 + n];
    match d_addr.origin {
        SlotOrigin::Global => st.slot_globals[d0..d0 + n].copy_from_slice(slice),
        SlotOrigin::Stack => st.slot_stack[d0..d0 + n].copy_from_slice(slice),
    }
    Ok(())
}

pub(crate) fn exec_slot_array_set(
    st: &mut State<'_>,
    frame: &Frame<'_>,
    op: SlotArraySetOp,
) -> Result<(), Stop> {
    let idx = frame.values[op.index.index()] as i64;
    let sid = resolve_slot_array(op.array, frame.slot_array_params);
    let ew = op.layout.elem_words as usize;
    let arr_len = st.slot_arrays[sid.index()].words.len() / ew;
    let Ok(i) = usize::try_from(idx) else {
        return Err(Stop::Trap(Trap::IndexOutOfBounds));
    };
    if i >= arr_len {
        return Err(Stop::Trap(Trap::IndexOutOfBounds));
    }
    let s_addr = resolve_slot(op.src, frame, st)?;
    let s0 = s_addr.word_base + (op.src_off as usize);
    let d0 = i * ew;
    let src_slice = match s_addr.origin {
        SlotOrigin::Global => &st.slot_globals[s0..s0 + ew],
        SlotOrigin::Stack => &st.slot_stack[s0..s0 + ew],
    };
    st.slot_arrays[sid.index()].words[d0..d0 + ew].copy_from_slice(src_slice);
    Ok(())
}

pub(crate) fn exec_slot_array_push(
    st: &mut State<'_>,
    frame: &Frame<'_>,
    array: SlotArrayRef,
    layout: SlotArrayLayout,
    src: SlotRef,
    src_off: u32,
) -> Result<(), Stop> {
    charge_heap(st, u64::from(layout.elem_byte_size)).map_err(Stop::Trap)?;
    let sid = resolve_slot_array(array, frame.slot_array_params);
    let s_addr = resolve_slot(src, frame, st)?;
    let ew = layout.elem_words as usize;
    let s0 = s_addr.word_base + (src_off as usize);
    let src_slice = match s_addr.origin {
        SlotOrigin::Global => &st.slot_globals[s0..s0 + ew],
        SlotOrigin::Stack => &st.slot_stack[s0..s0 + ew],
    };
    st.slot_arrays[sid.index()].words.extend_from_slice(src_slice);
    Ok(())
}

pub(crate) fn exec_slot_array_pop(
    st: &mut State<'_>,
    frame: &Frame<'_>,
    array: SlotArrayRef,
    layout: SlotArrayLayout,
) -> Result<(), Stop> {
    let sid = resolve_slot_array(array, frame.slot_array_params);
    let ew = layout.elem_words as usize;
    let arr = &mut st.slot_arrays[sid.index()];
    if arr.words.len() < ew {
        return Err(Stop::Trap(Trap::IndexOutOfBounds));
    }
    arr.words.truncate(arr.words.len() - ew);
    st.heap_used = st.heap_used.saturating_sub(u64::from(layout.elem_byte_size));
    Ok(())
}

pub(crate) fn exec_slot_array_clear(
    st: &mut State<'_>,
    frame: &Frame<'_>,
    array: SlotArrayRef,
    layout: SlotArrayLayout,
) {
    let sid = resolve_slot_array(array, frame.slot_array_params);
    let ew = layout.elem_words as usize;
    let arr = &mut st.slot_arrays[sid.index()];
    let prev_len = (arr.words.len() / ew) as u64;
    let refund = prev_len.saturating_mul(u64::from(layout.elem_byte_size));
    arr.words.clear();
    st.heap_used = st.heap_used.saturating_sub(refund);
}
