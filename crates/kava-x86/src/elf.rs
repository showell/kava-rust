use kava_lower::{ArrayGlobalId, GlobalId, SlotArrayGlobalId};
use kava_vocab::{Id, LIMBS_OF_ANY_F64};

const BASE_VADDR: u64 = 0x40_0000;
pub(crate) const DATA_VADDR: u64 = 0x1000_0000;
pub(crate) const HEAP_BYTES: u64 = 512 * 1024 * 1024;
const EHDR_SIZE: u64 = 64;
const PHDR_SIZE: u64 = 56;
pub(crate) const HEADERS_SIZE: usize = (EHDR_SIZE + PHDR_SIZE * 2) as usize; // 176 bytes

// Unified BSS layout at `DATA_VADDR`:
//   +0..+8:        heap bump pointer (u64)
//   +8..+808:      f64 printer limbs (LIMBS_OF_ANY_F64 * u32)
//   +1024..+1824:  f64 printer digits buffer (4 * LIMBS_OF_ANY_F64 bytes, 1 B/digit)
//   +3072..+3104:  f64 printer kept[0..17]
//   +3104..+3168:  f64 printer formatted output buffer
//   +4072..+4080:  slot shadow stack pointer (u64)
//   +4080..+4088:  buffered stdout write cursor (u64)
//   +4088..+4096:  logical heap_used byte counter (u64)
//   +4096..+12288: buffered stdout staging buffer (8 KiB)
//   +12288..:      scalar globals, array headers, slot array headers, slot globals, shadow stack, heap
pub(crate) const F64_LIMBS_OFFSET: u64 = 8;
pub(crate) const F64_DIGITS_OFFSET: u64 = 1024;
pub(crate) const F64_KEPT_OFFSET: u64 = 3072;
pub(crate) const F64_OUT_OFFSET: u64 = 3104;
pub(crate) const SLOT_SP_OFFSET: u64 = 4072;
pub(crate) const STDOUT_POS_OFFSET: u64 = 4080;
pub(crate) const HEAP_USED_OFFSET: u64 = 4088;
pub(crate) const STDOUT_BUF_OFFSET: u64 = 4096;
pub(crate) const STDOUT_BUF_CAP: u64 = 8192;
pub(crate) const ARRAY_HEADERS_OFFSET: u64 = STDOUT_BUF_OFFSET + STDOUT_BUF_CAP;
pub(crate) const ARRAY_HEADER_BYTES: u64 = 24; // [ptr: u64, len: u64, cap: u64]

const _: () = {
    let limbs_bytes = (LIMBS_OF_ANY_F64 as u64) * 4;
    let digits_bytes = (LIMBS_OF_ANY_F64 as u64) * 4 * 2;
    assert!(F64_LIMBS_OFFSET + limbs_bytes <= F64_DIGITS_OFFSET);
    assert!(F64_DIGITS_OFFSET + digits_bytes <= F64_KEPT_OFFSET);
    assert!(F64_KEPT_OFFSET + 32 <= F64_OUT_OFFSET);
    assert!(F64_OUT_OFFSET + 64 <= SLOT_SP_OFFSET);
    assert!(SLOT_SP_OFFSET + 8 == STDOUT_POS_OFFSET);
    assert!(STDOUT_POS_OFFSET + 8 == HEAP_USED_OFFSET);
    assert!(HEAP_USED_OFFSET + 8 == STDOUT_BUF_OFFSET);
    assert!(STDOUT_BUF_OFFSET + STDOUT_BUF_CAP == ARRAY_HEADERS_OFFSET);
};

pub(crate) const F64_LIMBS_VADDR: u64 = DATA_VADDR + F64_LIMBS_OFFSET;
pub(crate) const F64_DIGITS_VADDR: u64 = DATA_VADDR + F64_DIGITS_OFFSET;
pub(crate) const F64_KEPT_VADDR: u64 = DATA_VADDR + F64_KEPT_OFFSET;
pub(crate) const F64_OUT_VADDR: u64 = DATA_VADDR + F64_OUT_OFFSET;
pub(crate) const SLOT_SP_VADDR: u64 = DATA_VADDR + SLOT_SP_OFFSET;
pub(crate) const STDOUT_POS_VADDR: u64 = DATA_VADDR + STDOUT_POS_OFFSET;
pub(crate) const HEAP_USED_VADDR: u64 = DATA_VADDR + HEAP_USED_OFFSET;
pub(crate) const STDOUT_BUF_VADDR: u64 = DATA_VADDR + STDOUT_BUF_OFFSET;

pub(crate) fn global_vaddr(id: GlobalId) -> u64 {
    DATA_VADDR + ARRAY_HEADERS_OFFSET + (id.index() as u64) * 8
}

pub(crate) fn array_header_vaddr(global_count: usize, id: ArrayGlobalId) -> u64 {
    DATA_VADDR
        + ARRAY_HEADERS_OFFSET
        + (global_count as u64) * 8
        + (id.index() as u64) * ARRAY_HEADER_BYTES
}

pub(crate) fn slot_array_header_vaddr(
    global_count: usize,
    array_count: usize,
    id: SlotArrayGlobalId,
) -> u64 {
    DATA_VADDR
        + ARRAY_HEADERS_OFFSET
        + (global_count as u64) * 8
        + (array_count as u64) * ARRAY_HEADER_BYTES
        + (id.index() as u64) * ARRAY_HEADER_BYTES
}

pub(crate) fn slot_globals_base_vaddr(
    global_count: usize,
    array_count: usize,
    slot_array_count: usize,
) -> u64 {
    DATA_VADDR
        + ARRAY_HEADERS_OFFSET
        + (global_count as u64) * 8
        + (array_count as u64) * ARRAY_HEADER_BYTES
        + (slot_array_count as u64) * ARRAY_HEADER_BYTES
}

pub(crate) fn wrap_executable(code: &[u8]) -> Vec<u8> {
    let total_size =
        (HEADERS_SIZE as u64) + u64::try_from(code.len()).expect("code len fits u64");
    let entry = BASE_VADDR + (HEADERS_SIZE as u64);

    let mut out = Vec::with_capacity(usize::try_from(total_size).expect("size fits usize"));

    // ELF64 Header (64 bytes)
    out.extend_from_slice(&[
        0x7f, b'E', b'L', b'F',
        2, 1, 1, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
    ]);
    out.extend_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    out.extend_from_slice(&62u16.to_le_bytes()); // EM_X86_64
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&entry.to_le_bytes());
    out.extend_from_slice(&EHDR_SIZE.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&64u16.to_le_bytes());
    out.extend_from_slice(&56u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // 2 program headers (RX code + RW heap)
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    // PT_LOAD 1: PF_R | PF_X covering headers + code
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&5u32.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend_from_slice(&BASE_VADDR.to_le_bytes());
    out.extend_from_slice(&BASE_VADDR.to_le_bytes());
    out.extend_from_slice(&total_size.to_le_bytes());
    out.extend_from_slice(&total_size.to_le_bytes());
    out.extend_from_slice(&0x1000u64.to_le_bytes());

    // PT_LOAD 2: PF_R | PF_W zero-filled BSS/heap (0 bytes on disk)
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&6u32.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend_from_slice(&DATA_VADDR.to_le_bytes());
    out.extend_from_slice(&DATA_VADDR.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend_from_slice(&HEAP_BYTES.to_le_bytes());
    out.extend_from_slice(&0x1000u64.to_le_bytes());

    debug_assert_eq!(out.len(), HEADERS_SIZE);
    out.extend_from_slice(code);
    out
}
