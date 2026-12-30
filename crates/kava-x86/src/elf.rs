const BASE_VADDR: u64 = 0x40_0000;
const EHDR_SIZE: u64 = 64;
const PHDR_SIZE: u64 = 56;
const HEADERS_SIZE: u64 = EHDR_SIZE + PHDR_SIZE; // 120 bytes

pub(crate) fn wrap_executable(code: &[u8]) -> Vec<u8> {
    let total_size = HEADERS_SIZE + u64::try_from(code.len()).expect("code len fits u64");
    let entry = BASE_VADDR + HEADERS_SIZE;

    let mut out = Vec::with_capacity(usize::try_from(total_size).expect("size fits usize"));

    // ELF64 Header (64 bytes)
    out.extend_from_slice(&[
        0x7f, b'E', b'L', b'F', // magic
        2,    // EI_CLASS: ELFCLASS64
        1,    // EI_DATA: ELFDATA2LSB
        1,    // EI_VERSION: EV_CURRENT
        0,    // EI_OSABI: ELFOSABI_NONE
        0, 0, 0, 0, 0, 0, 0, 0, // padding
    ]);
    out.extend_from_slice(&2u16.to_le_bytes()); // e_type: ET_EXEC
    out.extend_from_slice(&62u16.to_le_bytes()); // e_machine: EM_X86_64
    out.extend_from_slice(&1u32.to_le_bytes()); // e_version: EV_CURRENT
    out.extend_from_slice(&entry.to_le_bytes()); // e_entry
    out.extend_from_slice(&EHDR_SIZE.to_le_bytes()); // e_phoff
    out.extend_from_slice(&0u64.to_le_bytes()); // e_shoff
    out.extend_from_slice(&0u32.to_le_bytes()); // e_flags
    out.extend_from_slice(&64u16.to_le_bytes()); // e_ehsize
    out.extend_from_slice(&56u16.to_le_bytes()); // e_phentsize
    out.extend_from_slice(&1u16.to_le_bytes()); // e_phnum
    out.extend_from_slice(&0u16.to_le_bytes()); // e_shentsize
    out.extend_from_slice(&0u16.to_le_bytes()); // e_shnum
    out.extend_from_slice(&0u16.to_le_bytes()); // e_shstrndx

    // Program Header: single PT_LOAD (PF_R | PF_X) covering headers + code
    out.extend_from_slice(&1u32.to_le_bytes()); // p_type: PT_LOAD
    out.extend_from_slice(&5u32.to_le_bytes()); // p_flags: PF_R | PF_X
    out.extend_from_slice(&0u64.to_le_bytes()); // p_offset
    out.extend_from_slice(&BASE_VADDR.to_le_bytes()); // p_vaddr
    out.extend_from_slice(&BASE_VADDR.to_le_bytes()); // p_paddr
    out.extend_from_slice(&total_size.to_le_bytes()); // p_filesz
    out.extend_from_slice(&total_size.to_le_bytes()); // p_memsz
    out.extend_from_slice(&0x1000u64.to_le_bytes()); // p_align

    debug_assert_eq!(out.len() as u64, HEADERS_SIZE);
    out.extend_from_slice(code);
    out
}
