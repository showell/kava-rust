use kava_vocab::Id;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct BlockId(u32);

impl Id for BlockId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("block id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Instr {
    Prologue { frame_bytes: u32 },
    MovImm64 { imm: i64 },
    LoadGlobal { slot: u32 },
    StoreGlobal { slot: u32 },
    LoadValue { slot: u32 },
    StoreValue { slot: u32 },
    AddChecked { lhs_slot: u32, rhs_slot: u32, overflow: BlockId },
    CallPrintI64 { slot: u32 },
    TrapOverflow,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Term {
    ExitSuccess,
    Unreachable,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Block {
    pub(crate) body: Vec<Instr>,
    pub(crate) term: Term,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Program {
    pub(crate) blocks: Vec<Block>,
}
