use kava_lower::{ArrayGlobalId, ArrayRef, FuncId, GlobalId};
use kava_vocab::{BinOp, F64Op, IntegerType, Relation, Rounding, ScalarType};

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum Instr {
    MovImm64 { bits: u64 },
    LoadSlot { slot: u32 },
    StoreSlot { slot: u32 },
    LoadGlobal { id: GlobalId },
    StoreGlobal { id: GlobalId },
    Binary {
        op: BinOp,
        ty: IntegerType,
        lhs_slot: u32,
        rhs_slot: u32,
    },
    F64Binary {
        op: F64Op,
        lhs_slot: u32,
        rhs_slot: u32,
    },
    F64Negate { val_slot: u32 },
    Sqrt { val_slot: u32 },
    ToF64 { from: IntegerType, val_slot: u32 },
    RoundToI64 { rounding: Rounding, val_slot: u32 },
    InitArray {
        id: ArrayGlobalId,
        elem_ty: ScalarType,
        elem_slots: Vec<u32>,
    },
    ArrayGet {
        array: ArrayRef,
        elem_ty: ScalarType,
        idx_slot: u32,
    },
    ArrayLen {
        array: ArrayRef,
    },
    ArrayHandle {
        array: ArrayRef,
    },
    ArraySet {
        array: ArrayRef,
        elem_ty: ScalarType,
        idx_slot: u32,
        val_slot: u32,
    },
    ArrayPush {
        array: ArrayRef,
        elem_ty: ScalarType,
        val_slot: u32,
    },
    IfElse {
        rel: Relation,
        ty: ScalarType,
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
        ty: ScalarType,
        lhs_slot: u32,
        rhs_slot: u32,
        then_body: Vec<Instr>,
        else_body: Vec<Instr>,
    },
    While {
        cond_body: Vec<Instr>,
        rel: Relation,
        ty: ScalarType,
        lhs_slot: u32,
        rhs_slot: u32,
        body: Vec<Instr>,
    },
    Expect {
        rel: Relation,
        ty: ScalarType,
        lhs_slot: u32,
        rhs_slot: u32,
        line: usize,
        column: usize,
    },
    Return { slot: Option<u32> },
    Call { func: FuncId, arg_slots: Vec<u32> },
    CallPrint { ty: ScalarType, slot: u32, newline: bool },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Func {
    pub(crate) param_slots: Vec<u32>,
    pub(crate) arr_base_slot: u32,
    pub(crate) frame_bytes: u32,
    pub(crate) body: Vec<Instr>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Program {
    pub(crate) global_count: usize,
    pub(crate) array_count: usize,
    pub(crate) funcs: Vec<Func>,
    pub(crate) main_frame_bytes: u32,
    pub(crate) main_body: Vec<Instr>,
}
