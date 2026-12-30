use crate::elf::HEADERS_SIZE;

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
}
