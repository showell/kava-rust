use kava_lower::FuncId;

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum Instr {
    MovImm64 { imm: i64 },
    LoadGlobal { slot: u32 },
    StoreGlobal { slot: u32 },
    LoadLocal { slot: u32 },
    LoadValue { slot: u32 },
    StoreValue { slot: u32 },
    AddChecked { lhs_slot: u32, rhs_slot: u32 },
    SubChecked { lhs_slot: u32, rhs_slot: u32 },
    IfElse {
        lhs_slot: u32,
        rhs_slot: u32,
        then_body: Vec<Instr>,
        then_result_slot: u32,
        else_body: Vec<Instr>,
        else_result_slot: u32,
        dst_slot: u32,
    },
    While {
        cond_body: Vec<Instr>,
        lhs_slot: u32,
        rhs_slot: u32,
        body: Vec<Instr>,
    },
    Call { func: FuncId, arg_slot: u32 },
    CallPrintI64 { slot: u32 },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Func {
    pub(crate) frame_bytes: u32,
    pub(crate) param_slot: u32,
    pub(crate) body: Vec<Instr>,
    pub(crate) ret_slot: u32,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Program {
    pub(crate) funcs: Vec<Func>,
    pub(crate) main_frame_bytes: u32,
    pub(crate) main_body: Vec<Instr>,
}
