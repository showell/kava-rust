use std::collections::BTreeSet;

use kava_lower::{ArrayGlobalId, ArrayRef, BoundsCheck, FuncId, GlobalId, OverflowCheck};
use kava_vocab::{BinOp, F64Op, Id, IntegerType, PrimaryMap, Relation, Rounding, ScalarType};

use crate::regs::{FrameSlot, HoistReg};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) struct BlockId(u32);

impl Id for BlockId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("block id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

/// Right-hand operand: either a frame slot or a sign-extended 32-bit immediate.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Rhs {
    Slot(FrameSlot),
    Imm32(i32),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum Instr {
    MovImm64 { bits: u64 },
    LoadSlot { slot: FrameSlot },
    StoreSlot { slot: FrameSlot },
    LoadGlobal { id: GlobalId },
    StoreGlobal { id: GlobalId },
    Binary {
        op: BinOp,
        ty: IntegerType,
        lhs: FrameSlot,
        rhs: Rhs,
        overflow: OverflowCheck,
    },
    Select {
        rel: Relation,
        ty: IntegerType,
        lhs: FrameSlot,
        rhs: Rhs,
        then_val: Rhs,
        else_val: Rhs,
    },
    F64Binary {
        op: F64Op,
        lhs: FrameSlot,
        rhs: FrameSlot,
    },
    F64Negate { val: FrameSlot },
    Sqrt { val: FrameSlot },
    ToF64 { from: IntegerType, val: FrameSlot },
    RoundToI64 { rounding: Rounding, val: FrameSlot },
    InitArray {
        id: ArrayGlobalId,
        elem_ty: ScalarType,
        elem_slots: Vec<FrameSlot>,
    },
    HoistArray {
        array: ArrayRef,
        ptr_reg: Option<HoistReg>,
        len_reg: Option<HoistReg>,
    },
    ArrayGet {
        array: ArrayRef,
        elem_ty: ScalarType,
        idx: FrameSlot,
        bounds: BoundsCheck,
        hoisted_ptr: Option<HoistReg>,
        hoisted_len: Option<HoistReg>,
    },
    ArrayLen {
        array: ArrayRef,
        hoisted_len: Option<HoistReg>,
    },
    ArrayHandle {
        array: ArrayRef,
    },
    ArraySet {
        array: ArrayRef,
        elem_ty: ScalarType,
        idx: FrameSlot,
        val: FrameSlot,
        bounds: BoundsCheck,
        hoisted_ptr: Option<HoistReg>,
        hoisted_len: Option<HoistReg>,
    },
    ArrayPush {
        array: ArrayRef,
        elem_ty: ScalarType,
        val: FrameSlot,
    },
    Expect {
        rel: Relation,
        ty: ScalarType,
        lhs: FrameSlot,
        rhs: FrameSlot,
        line: usize,
        column: usize,
    },
    Call { func: FuncId, arg_slots: Vec<FrameSlot> },
    CallPrint { ty: ScalarType, slot: FrameSlot, newline: bool },
    Line {
        x1: FrameSlot,
        y1: FrameSlot,
        x2: FrameSlot,
        y2: FrameSlot,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum Term {
    Jump(BlockId),
    Branch {
        rel: Relation,
        ty: ScalarType,
        lhs: FrameSlot,
        rhs: Rhs,
        then_block: BlockId,
        else_block: BlockId,
    },
    BranchArrayLenGe {
        other: ArrayRef,
        limit: ArrayRef,
        then_block: BlockId,
        else_block: BlockId,
    },
    BranchArrayLenGeImm {
        array: ArrayRef,
        min_len: u64,
        then_block: BlockId,
        else_block: BlockId,
    },
    Return(Option<FrameSlot>),
    Exit,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Block {
    pub(crate) instrs: Vec<Instr>,
    pub(crate) term: Term,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Func {
    pub(crate) param_slots: Vec<FrameSlot>,
    pub(crate) f64_slots: BTreeSet<FrameSlot>,
    pub(crate) arr_base_slot: FrameSlot,
    pub(crate) frame_bytes: u32,
    pub(crate) blocks: PrimaryMap<BlockId, Block>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Program {
    pub(crate) global_count: usize,
    pub(crate) array_count: usize,
    pub(crate) funcs: Vec<Func>,
    pub(crate) main_frame_bytes: u32,
    pub(crate) main_blocks: PrimaryMap<BlockId, Block>,
}
