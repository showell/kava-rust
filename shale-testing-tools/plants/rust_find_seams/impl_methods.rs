// Plant for rust_find_seams.shale self_test=1 (impl=Worker mode):
// Inside `impl Worker<'a>`, `bump` is a fan-in hub (used by all 4 helpers),
// `dispatch` is a fan-out hub, and `lex_*` vs `parse_*` have a 0-crossing cut.

pub struct Worker<'a> {
    pub src: &'a str,
    pub pos: usize,
}

impl<'a> Worker<'a> {
    pub fn dispatch(&mut self) -> usize {
        let a = self.lex_entry();
        let b = self.parse_entry();
        a + b + self.bump()
    }

    fn bump(&mut self) -> usize {
        self.pos += 1;
        self.pos
    }

    fn lex_entry(&mut self) -> usize {
        let a = self.bump();
        let b = self.lex_leaf();
        a + b
    }

    fn lex_leaf(&mut self) -> usize {
        let a = self.bump();
        a + self.src.len()
    }

    fn parse_entry(&mut self) -> usize {
        let a = self.bump();
        let b = self.parse_leaf();
        a + b
    }

    fn parse_leaf(&mut self) -> usize {
        let a = self.bump();
        a * 2
    }
}
