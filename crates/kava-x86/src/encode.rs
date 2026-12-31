use crate::elf::HEADERS_SIZE;
use crate::regs::{rex, Gpr, XmmReg};

/// x86-64 condition codes (`0x0..=0xf` low nibble of `0x0f 0x8x` Jcc / `0x0f 0x4x` CMOVcc).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
#[allow(dead_code)]
pub(crate) enum Cc {
    O = 0x0,
    B = 0x2,
    Ae = 0x3,
    E = 0x4,
    Ne = 0x5,
    Be = 0x6,
    A = 0x7,
    S = 0x8,
    Ns = 0x9,
    P = 0xa,
    L = 0xc,
    Ge = 0xd,
    Le = 0xe,
    G = 0xf,
}

impl Cc {
    pub(crate) const fn jcc_op(self) -> [u8; 2] {
        [0x0f, 0x80 | (self as u8)]
    }
}

const NOPS: [&[u8]; 9] = [
    &[],
    &[0x90],
    &[0x66, 0x90],
    &[0x0f, 0x1f, 0x00],
    &[0x0f, 0x1f, 0x40, 0x00],
    &[0x0f, 0x1f, 0x44, 0x00, 0x00],
    &[0x66, 0x0f, 0x1f, 0x44, 0x00, 0x00],
    &[0x0f, 0x1f, 0x80, 0x00, 0x00, 0x00, 0x00],
    &[0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
];

fn jcc_pair_ok(abs_start: usize, abs_end: usize) -> bool {
    if abs_end - abs_start > 32 {
        return true;
    }
    (abs_start >> 5) == ((abs_end - 1) >> 5) && (abs_end & 31) != 0
}

fn make_nops(mut pad: usize) -> Vec<u8> {
    let mut nops = Vec::with_capacity(pad);
    while pad > 0 {
        let step = pad.min(8);
        nops.extend_from_slice(NOPS[step]);
        pad -= step;
    }
    nops
}

pub(crate) struct CodeBuf {
    bytes: Vec<u8>,
    patches: Vec<(usize, usize)>, // (rel32 offset in bytes, label id)
    labels: Vec<Option<usize>>,
    pending_jccs: Option<Vec<(usize, usize)>>,
}

impl CodeBuf {
    pub(crate) fn new() -> Self {
        Self {
            bytes: Vec::new(),
            patches: Vec::new(),
            labels: Vec::new(),
            pending_jccs: None,
        }
    }

    pub(crate) fn pos(&self) -> usize {
        self.bytes.len()
    }

    pub(crate) fn new_label(&mut self) -> usize {
        let id = self.labels.len();
        self.labels.push(None);
        id
    }

    pub(crate) fn bind_label(&mut self, id: usize) {
        self.labels[id] = Some(self.bytes.len());
    }

    pub(crate) fn emit_bytes(&mut self, bs: &[u8]) {
        self.bytes.extend_from_slice(bs);
    }

    pub(crate) fn emit_u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn emit_i64(&mut self, value: i64) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    /// Emits `movabs dst, imm64`.
    pub(crate) fn mov_ri64(&mut self, dst: Gpr, value: u64) {
        let p = rex(true, false, false, dst.is_ext());
        self.emit_bytes(&[p, 0xb8 | dst.low_bits()]);
        self.emit_i64(value as i64);
    }

    /// Emits 64-bit `mov dst, [sign_ext(addr)]` (SIB disp32 absolute address).
    pub(crate) fn mov_r_mabs32(&mut self, dst: Gpr, addr: i32) {
        let p = rex(true, dst.is_ext(), false, false);
        self.emit_bytes(&[p, 0x8b, 0x04 | (dst.low_bits() << 3), 0x25]);
        self.emit_bytes(&addr.to_le_bytes());
    }

    /// Emits unconditional `jmp rel32`.
    pub(crate) fn jmp(&mut self, target: usize) {
        self.emit_rel32(&[0xe9], target);
    }

    /// Emits `call rel32`.
    pub(crate) fn call(&mut self, target: usize) {
        self.emit_rel32(&[0xe8], target);
    }

    /// Emits conditional `j<cc> rel32`.
    pub(crate) fn jcc(&mut self, cc: Cc, target: usize) {
        let op = cc.jcc_op();
        self.emit_rel32(&op, target);
    }

    /// Emits conditional `j<cc> rel32` guarded against the 32B JCC erratum.
    pub(crate) fn jcc_within_32b(&mut self, pair_start: usize, cc: Cc, target: usize) {
        let op = cc.jcc_op();
        self.emit_jcc_within_32b(pair_start, &op, target);
    }

    /// Emits 64-bit `mov dst, src`.
    pub(crate) fn mov_rr(&mut self, dst: Gpr, src: Gpr) {
        if dst == src {
            return;
        }
        let p = rex(true, src.is_ext(), false, dst.is_ext());
        self.emit_bytes(&[p, 0x89, 0xc0 | (src.low_bits() << 3) | dst.low_bits()]);
    }

    /// Emits 64-bit `cmp lhs, rhs`.
    pub(crate) fn cmp_rr(&mut self, lhs: Gpr, rhs: Gpr) {
        let p = rex(true, rhs.is_ext(), false, lhs.is_ext());
        self.emit_bytes(&[p, 0x39, 0xc0 | (rhs.low_bits() << 3) | lhs.low_bits()]);
    }

    /// Emits 64-bit `mov dst, [base + disp]` (for non-RSP/R12 base registers).
    pub(crate) fn mov_r_mbase(&mut self, dst: Gpr, base: Gpr, disp: i32) {
        assert!(!matches!(base, Gpr::Rsp | Gpr::R12));
        let p = rex(true, dst.is_ext(), false, base.is_ext());
        if disp == 0 && !matches!(base, Gpr::Rbp | Gpr::R13) {
            self.emit_bytes(&[p, 0x8b, (dst.low_bits() << 3) | base.low_bits()]);
        } else if (-128..=127).contains(&disp) {
            self.emit_bytes(&[
                p,
                0x8b,
                0x40 | (dst.low_bits() << 3) | base.low_bits(),
                disp as u8,
            ]);
        } else {
            self.emit_bytes(&[p, 0x8b, 0x80 | (dst.low_bits() << 3) | base.low_bits()]);
            self.emit_bytes(&disp.to_le_bytes());
        }
    }

    /// Emits 64-bit `mov [base + disp], src` (for non-RSP/R12 base registers).
    pub(crate) fn mov_mbase_r(&mut self, base: Gpr, disp: i32, src: Gpr) {
        assert!(!matches!(base, Gpr::Rsp | Gpr::R12));
        let p = rex(true, src.is_ext(), false, base.is_ext());
        if disp == 0 && !matches!(base, Gpr::Rbp | Gpr::R13) {
            self.emit_bytes(&[p, 0x89, (src.low_bits() << 3) | base.low_bits()]);
        } else if (-128..=127).contains(&disp) {
            self.emit_bytes(&[
                p,
                0x89,
                0x40 | (src.low_bits() << 3) | base.low_bits(),
                disp as u8,
            ]);
        } else {
            self.emit_bytes(&[p, 0x89, 0x80 | (src.low_bits() << 3) | base.low_bits()]);
            self.emit_bytes(&disp.to_le_bytes());
        }
    }

    /// Emits `movq dst, src` (64-bit transfer from XMM to GPR).
    pub(crate) fn movq_r_xmm(&mut self, dst: Gpr, src: XmmReg) {
        let p = rex(true, src.is_ext(), false, dst.is_ext());
        self.emit_bytes(&[0x66, p, 0x0f, 0x7e, 0xc0 | (src.low_bits() << 3) | dst.low_bits()]);
    }

    /// Emits `movq dst, src` (64-bit transfer from GPR to XMM).
    pub(crate) fn movq_xmm_r(&mut self, dst: XmmReg, src: Gpr) {
        let p = rex(true, dst.is_ext(), false, src.is_ext());
        self.emit_bytes(&[0x66, p, 0x0f, 0x6e, 0xc0 | (dst.low_bits() << 3) | src.low_bits()]);
    }

    /// Emits `push reg`.
    pub(crate) fn push_r(&mut self, reg: Gpr) {
        if reg.is_ext() {
            self.emit_bytes(&[0x41, 0x50 | reg.low_bits()]);
        } else {
            self.emit_bytes(&[0x50 | reg.low_bits()]);
        }
    }

    /// Emits `pop reg`.
    pub(crate) fn pop_r(&mut self, reg: Gpr) {
        if reg.is_ext() {
            self.emit_bytes(&[0x41, 0x58 | reg.low_bits()]);
        } else {
            self.emit_bytes(&[0x58 | reg.low_bits()]);
        }
    }

    /// Emits 64-bit `lea dst, [rbp + disp]`.
    pub(crate) fn lea_r_rbp(&mut self, dst: Gpr, disp: i32) {
        let p = rex(true, dst.is_ext(), false, false);
        if (-128..=127).contains(&disp) {
            self.emit_bytes(&[p, 0x8d, 0x45 | (dst.low_bits() << 3), disp as u8]);
        } else {
            self.emit_bytes(&[p, 0x8d, 0x85 | (dst.low_bits() << 3)]);
            self.emit_bytes(&disp.to_le_bytes());
        }
    }

    /// Emits `lea dst, [base + index * (1 << scale_bits)]` (non-RBP/R13 base, non-RSP index).
    pub(crate) fn lea_sib(&mut self, dst: Gpr, base: Gpr, index: Gpr, scale_bits: u8) {
        assert!(!matches!(base, Gpr::Rbp | Gpr::R13));
        assert!(index != Gpr::Rsp);
        assert!(scale_bits <= 3);
        let p = rex(true, dst.is_ext(), index.is_ext(), base.is_ext());
        let modrm = 0x04 | (dst.low_bits() << 3);
        let sib = (scale_bits << 6) | (index.low_bits() << 3) | base.low_bits();
        self.emit_bytes(&[p, 0x8d, modrm, sib]);
    }

    pub(crate) fn emit_rel32(&mut self, op: &[u8], target: usize) {
        self.emit_bytes(op);
        let at = self.bytes.len();
        self.emit_u32(0);
        self.patches.push((at, target));
    }

    fn insert_nops_at(&mut self, pos: usize, pad: usize) {
        if pad == 0 {
            return;
        }
        self.bytes.splice(pos..pos, make_nops(pad));
        for slot in &mut self.labels {
            if let Some(l) = slot {
                if *l >= pos {
                    *l += pad;
                }
            }
        }
        for (at, _) in &mut self.patches {
            if *at >= pos {
                *at += pad;
            }
        }
    }

    /// Defers 32-byte JCC alignment for a loop region so a single preheader
    /// shift before `region_start` can satisfy every branch with zero executed
    /// NOPs inside the loop body.
    pub(crate) fn begin_jcc_region(&mut self) {
        debug_assert!(self.pending_jccs.is_none());
        self.pending_jccs = Some(Vec::new());
    }

    pub(crate) fn end_jcc_region(&mut self, region_start: usize) {
        let Some(pairs) = self.pending_jccs.take() else {
            return;
        };
        if pairs.is_empty() {
            return;
        }
        if let Some(pad) = (0..32).find(|&p| {
            pairs.iter().all(|&(s, e)| {
                jcc_pair_ok(HEADERS_SIZE + s + p, HEADERS_SIZE + e + p)
            })
        }) {
            self.insert_nops_at(region_start, pad);
            return;
        }
        // Fallback for very dense loops: pad offending pairs individually.
        let mut shift = 0usize;
        for &(s, e) in &pairs {
            let as_ = HEADERS_SIZE + s + shift;
            let ae = HEADERS_SIZE + e + shift;
            if !jcc_pair_ok(as_, ae) {
                let pad = 32 - (as_ & 31);
                self.insert_nops_at(s + shift, pad);
                shift += pad;
            }
        }
    }

    /// Emits a conditional jump `op` (with rel32 target) while keeping the
    /// macro-fused `[pair_start..end)` sequence strictly inside a single
    /// 32-byte window (avoiding Intel Skylake/Cascade Lake JCC erratum
    /// micro-op cache eviction when a branch crosses or ends on a 32B edge).
    pub(crate) fn emit_jcc_within_32b(&mut self, pair_start: usize, op: &[u8], target: usize) {
        let end = self.bytes.len() + op.len() + 4;
        if let Some(pairs) = &mut self.pending_jccs {
            pairs.push((pair_start, end));
            self.emit_rel32(op, target);
            return;
        }
        let abs_start = HEADERS_SIZE + pair_start;
        let abs_end = HEADERS_SIZE + end;
        if !jcc_pair_ok(abs_start, abs_end) {
            let pad = 32 - (abs_start & 31);
            self.insert_nops_at(pair_start, pad);
        }
        self.emit_rel32(op, target);
    }

    pub(crate) fn finish(mut self) -> Vec<u8> {
        for (at, label) in self.patches {
            let target = self.labels[label].expect("all labels bound before finish");
            let next_ip = at + 4;
            let disp = isize::try_from(target).expect("target fits isize")
                - isize::try_from(next_ip).expect("next_ip fits isize");
            let disp32 = i32::try_from(disp).expect("jump displacement fits i32");
            self.bytes[at..at + 4].copy_from_slice(&disp32.to_le_bytes());
        }
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_jcc_pair_off_32_byte_boundary_and_advances_label() {
        let mut buf = CodeBuf::new();
        // HEADERS_SIZE is 176 (mod 32 == 16). Emit 10 bytes -> pos 186 (mod 32 == 26).
        buf.emit_bytes(&[0x90; 10]);
        let pair_label = buf.new_label();
        buf.bind_label(pair_label);
        let pair_start = buf.pos();
        buf.emit_bytes(&[0x4d, 0x39, 0xf0]); // 3-byte cmp
        let target = buf.new_label();
        // Without padding, 3 + 6 = 9 bytes -> ends at 195 (crosses 192!).
        buf.emit_jcc_within_32b(pair_start, &[0x0f, 0x8d], target);
        buf.bind_label(target);
        // Should have padded 6 bytes to reach 192 (32-byte boundary).
        let bytes = buf.finish();
        assert_eq!(bytes.len(), 10 + 6 + 3 + 6);
        assert_eq!((HEADERS_SIZE + 16) % 32, 0);
        // Verify patch points to target right after the 9-byte pair: disp == 0.
        assert_eq!(&bytes[21..25], &0i32.to_le_bytes());
    }

    #[test]
    fn encodes_mov_rr_and_cmp_rr_for_all_home_and_hoist_regs() {
        use crate::regs::{HoistReg, HomeReg};

        // Regression for the ArrayPush HomeReg::Rsi REX bug (`0x49 0x89 0xf2`, NOT `0x4c`).
        let expected_mov_r10: [(HomeReg, [u8; 3]); 5] = [
            (HomeReg::R12, [0x4d, 0x89, 0xe2]), // mov r10, r12
            (HomeReg::R13, [0x4d, 0x89, 0xea]), // mov r10, r13
            (HomeReg::R14, [0x4d, 0x89, 0xf2]), // mov r10, r14
            (HomeReg::R8, [0x4d, 0x89, 0xc2]),  // mov r10, r8
            (HomeReg::Rsi, [0x49, 0x89, 0xf2]), // mov r10, rsi
        ];
        for (hr, want) in expected_mov_r10 {
            let mut buf = CodeBuf::new();
            buf.mov_rr(Gpr::R10, hr.gpr());
            assert_eq!(buf.finish(), want, "mov r10, {hr:?}");
        }

        let expected_cmp_rax: [(HoistReg, [u8; 3]); 4] = [
            (HoistReg::R9, [0x4c, 0x39, 0xc8]),  // cmp rax, r9
            (HoistReg::R10, [0x4c, 0x39, 0xd0]), // cmp rax, r10
            (HoistReg::R11, [0x4c, 0x39, 0xd8]), // cmp rax, r11
            (HoistReg::Rsi, [0x48, 0x39, 0xf0]), // cmp rax, rsi
        ];
        for (hr, want) in expected_cmp_rax {
            let mut buf = CodeBuf::new();
            buf.cmp_rr(Gpr::Rax, hr.gpr());
            assert_eq!(buf.finish(), want, "cmp rax, {hr:?}");
        }

        let expected_lea_rdi: [(HoistReg, [u8; 4]); 4] = [
            (HoistReg::R9, [0x49, 0x8d, 0x3c, 0xc1]),  // lea rdi, [r9 + rax*8]
            (HoistReg::R10, [0x49, 0x8d, 0x3c, 0xc2]), // lea rdi, [r10 + rax*8]
            (HoistReg::R11, [0x49, 0x8d, 0x3c, 0xc3]), // lea rdi, [r11 + rax*8]
            (HoistReg::Rsi, [0x48, 0x8d, 0x3c, 0xc6]), // lea rdi, [rsi + rax*8]
        ];
        for (hr, want) in expected_lea_rdi {
            let mut buf = CodeBuf::new();
            buf.lea_sib(Gpr::Rdi, hr.gpr(), Gpr::Rax, 3);
            assert_eq!(buf.finish(), want, "lea rdi, [{hr:?} + rax*8]");
        }

        let mut buf = CodeBuf::new();
        buf.mov_ri64(Gpr::R8, 0x1122_3344_5566_7788);
        assert_eq!(
            buf.finish(),
            [0x49, 0xb8, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11]
        );
        assert_eq!(Cc::B.jcc_op(), [0x0f, 0x82]);
        assert_eq!(Cc::Ae.jcc_op(), [0x0f, 0x83]);
        assert_eq!(Cc::A.jcc_op(), [0x0f, 0x87]);

        let mut buf = CodeBuf::new();
        buf.lea_r_rbp(Gpr::Rax, -24);
        assert_eq!(buf.finish(), [0x48, 0x8d, 0x45, 0xe8]);
        let mut buf = CodeBuf::new();
        buf.lea_r_rbp(Gpr::Rax, -256);
        assert_eq!(buf.finish(), [0x48, 0x8d, 0x85, 0x00, 0xff, 0xff, 0xff]);

        let mut buf = CodeBuf::new();
        buf.mov_r_mabs32(Gpr::Rdi, 0x1000_1260);
        assert_eq!(
            buf.finish(),
            [0x48, 0x8b, 0x3c, 0x25, 0x60, 0x12, 0x00, 0x10]
        );
        let mut buf = CodeBuf::new();
        buf.mov_r_mabs32(Gpr::R11, 0x1000_1000);
        assert_eq!(
            buf.finish(),
            [0x4c, 0x8b, 0x1c, 0x25, 0x00, 0x10, 0x00, 0x10]
        );
    }
}
