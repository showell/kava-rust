pub(crate) struct CodeBuf {
    bytes: Vec<u8>,
    patches: Vec<(usize, usize)>, // (rel32 offset in bytes, label id)
    labels: Vec<Option<usize>>,
}

impl CodeBuf {
    pub(crate) fn new() -> Self {
        Self {
            bytes: Vec::new(),
            patches: Vec::new(),
            labels: Vec::new(),
        }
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
