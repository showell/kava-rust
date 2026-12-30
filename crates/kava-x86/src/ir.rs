use kava_lower::FuncId;
use kava_vocab::{BinOp, IntegerType, Relation};

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum Instr {
    MovImm64 { bits: u64 },
    LoadSlot { slot: u32 },
    StoreSlot { slot: u32 },
    Binary {
        op: BinOp,
        ty: IntegerType,
        lhs_slot: u32,
        rhs_slot: u32,
    },
    IfElse {
        rel: Relation,
        ty: IntegerType,
        lhs_slot: u32,
        rhs_slot: u32,
        then_body: Vec<Instr>,
        then_result_slot: u32,
        else_body: Vec<Instr>,
        else_result_slot: u32,
        dst_slot: u32,
    },
    IfStmt {
        rel: Relation,
        ty: IntegerType,
        lhs_slot: u32,
        rhs_slot: u32,
        then_body: Vec<Instr>,
        else_body: Vec<Instr>,
    },
    While {
        cond_body: Vec<Instr>,
        rel: Relation,
        ty: IntegerType,
        lhs_slot: u32,
        rhs_slot: u32,
        body: Vec<Instr>,
    },
    Expect {
        rel: Relation,
        ty: IntegerType,
        lhs_slot: u32,
        rhs_slot: u32,
        line: usize,
        column: usize,
    },
    Return { slot: Option<u32> },
    Call { func: FuncId, arg_slots: Vec<u32> },
    CallPrint { ty: IntegerType, slot: u32 },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Func {
    pub(crate) param_count: usize,
    pub(crate) frame_bytes: u32,
    pub(crate) body: Vec<Instr>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Program {
    pub(crate) funcs: Vec<Func>,
    pub(crate) main_frame_bytes: u32,
    pub(crate) main_body: Vec<Instr>,
}
