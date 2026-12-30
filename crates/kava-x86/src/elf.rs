const BASE_VADDR: u64 = 0x40_0000;
pub(crate) const DATA_VADDR: u64 = 0x1000_0000;
pub(crate) const HEAP_BYTES: u64 = 256 * 1024 * 1024;
const EHDR_SIZE: u64 = 64;
const PHDR_SIZE: u64 = 56;
pub(crate) const HEADERS_SIZE: usize = (EHDR_SIZE + PHDR_SIZE * 2) as usize; // 176 bytes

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
