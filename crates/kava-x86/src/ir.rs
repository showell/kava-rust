use std::collections::BTreeSet;

use kava_lower::{
    ArrayGlobalId, ArrayRef, BoundsCheck, FuncId, GlobalId, OverflowCheck, SlotArrayGlobalId,
    SlotArrayLayout, SlotArrayRef, SlotGlobalId, SlotLocalId, SlotRef, ToStringFmt, ValueFmt,
};
use kava_vocab::{
    BinOp, F64Op, FailKind, Id, IntegerType, PrimaryMap, Relation, Rounding, ScalarType,
};

use crate::regs::{FrameLayout, FrameSlot, HoistReg};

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

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum CallArg {
    Value(FrameSlot),
    SlotPtr { slot: SlotRef, offset: u32 },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) enum Instr {
    MovImm64 { dst: FrameSlot, bits: u64 },
    ConstString { dst: FrameSlot, idx: u32 },
    StringConcat { dst: FrameSlot, lhs: FrameSlot, rhs: FrameSlot },
    StringLen { dst: FrameSlot, src: FrameSlot },
    ToString { dst: FrameSlot, fmt: ToStringFmt, src: FrameSlot },
    Copy { dst: FrameSlot, src: FrameSlot },
    LoadGlobal { dst: FrameSlot, id: GlobalId },
    StoreGlobal { id: GlobalId, src: FrameSlot },
    Binary {
        dst: Option<FrameSlot>,
        op: BinOp,
        ty: IntegerType,
        lhs: FrameSlot,
        rhs: Rhs,
        overflow: OverflowCheck,
    },
    Select {
        dst: FrameSlot,
        rel: Relation,
        ty: IntegerType,
        lhs: FrameSlot,
        rhs: Rhs,
        then_val: Rhs,
        else_val: Rhs,
    },
    F64Binary {
        dst: FrameSlot,
        op: F64Op,
        lhs: FrameSlot,
        rhs: FrameSlot,
    },
    F64Negate { dst: FrameSlot, val: FrameSlot },
    Sqrt { dst: FrameSlot, val: FrameSlot },
    ToF64 { dst: FrameSlot, from: IntegerType, val: FrameSlot },
    RoundToI64 { dst: Option<FrameSlot>, rounding: Rounding, val: FrameSlot },
    RoundToU8 { dst: Option<FrameSlot>, val: FrameSlot },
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
        dst: Option<FrameSlot>,
        array: ArrayRef,
        elem_ty: ScalarType,
        idx: FrameSlot,
        bounds: BoundsCheck,
        hoisted_ptr: Option<HoistReg>,
        hoisted_len: Option<HoistReg>,
    },
    ArrayLen {
        dst: FrameSlot,
        array: ArrayRef,
        hoisted_len: Option<HoistReg>,
    },
    ArrayHandle {
        dst: FrameSlot,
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
    ArrayPop {
        array: ArrayRef,
        elem_ty: ScalarType,
        bounds: BoundsCheck,
    },
    ArrayClear {
        array: ArrayRef,
        elem_ty: ScalarType,
    },
    Expect {
        rel: Relation,
        fmt: ValueFmt,
        lhs: FrameSlot,
        rhs: FrameSlot,
        line: usize,
        column: usize,
    },
    Call { dst: Option<FrameSlot>, func: FuncId, arg_slots: Vec<CallArg> },
    CallMulti {
        dsts: Vec<Option<FrameSlot>>,
        func: FuncId,
        arg_slots: Vec<CallArg>,
    },
    CallPrint { fmt: ValueFmt, slot: FrameSlot, newline: bool },
    Line {
        x1: FrameSlot,
        y1: FrameSlot,
        x2: FrameSlot,
        y2: FrameSlot,
    },
    WriteBin {
        kind: kava_vocab::BinWriteKind,
        val: FrameSlot,
    },
    WriteFlush,
    SlotGetWord {
        dst: FrameSlot,
        src: SlotRef,
        offset: u32,
    },
    SlotArrayGetWord {
        dst: Option<FrameSlot>,
        array: SlotArrayRef,
        layout: SlotArrayLayout,
        idx: FrameSlot,
        word_offset: u32,
        bounds: BoundsCheck,
    },
    SlotArrayLen {
        dst: FrameSlot,
        array: SlotArrayRef,
    },
    SlotArrayHandle {
        dst: FrameSlot,
        array: SlotArrayRef,
    },
    SlotCopy {
        dst: SlotRef,
        dst_off: u32,
        src: SlotRef,
        src_off: u32,
        len: u32,
    },
    SlotSetWord {
        dst: SlotRef,
        offset: u32,
        val: FrameSlot,
    },
    SlotZero {
        dst: SlotRef,
        offset: u32,
        len: u32,
    },
    InitSlotArray {
        id: SlotArrayGlobalId,
        layout: SlotArrayLayout,
    },
    SlotArrayGet {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
        idx: FrameSlot,
        src_off: u32,
        dst: SlotRef,
        dst_off: u32,
        len: u32,
        bounds: BoundsCheck,
    },
    SlotArraySet {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
        idx: FrameSlot,
        src: SlotRef,
        src_off: u32,
        bounds: BoundsCheck,
    },
    SlotArrayPush {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
        src: SlotRef,
        src_off: u32,
    },
    SlotArrayPop {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
        bounds: BoundsCheck,
    },
    SlotArrayClear {
        array: SlotArrayRef,
        layout: SlotArrayLayout,
    },
    CallSlot {
        func: FuncId,
        args: Vec<CallArg>,
        ret_dst: SlotRef,
        ret_dst_off: u32,
    },
}

impl Instr {
    pub(crate) fn dst(&self) -> Option<FrameSlot> {
        match self {
            Instr::MovImm64 { dst, .. }
            | Instr::ConstString { dst, .. }
            | Instr::StringConcat { dst, .. }
            | Instr::StringLen { dst, .. }
            | Instr::ToString { dst, .. }
            | Instr::Copy { dst, .. }
            | Instr::LoadGlobal { dst, .. }
            | Instr::Select { dst, .. }
            | Instr::F64Binary { dst, .. }
            | Instr::F64Negate { dst, .. }
            | Instr::Sqrt { dst, .. }
            | Instr::ToF64 { dst, .. }
            | Instr::ArrayLen { dst, .. }
            | Instr::ArrayHandle { dst, .. }
            | Instr::SlotGetWord { dst, .. }
            | Instr::SlotArrayLen { dst, .. }
            | Instr::SlotArrayHandle { dst, .. } => Some(*dst),
            Instr::Binary { dst, .. }
            | Instr::RoundToI64 { dst, .. }
            | Instr::RoundToU8 { dst, .. }
            | Instr::ArrayGet { dst, .. }
            | Instr::SlotArrayGetWord { dst, .. }
            | Instr::Call { dst, .. } => *dst,
            Instr::StoreGlobal { .. }
            | Instr::InitArray { .. }
            | Instr::HoistArray { .. }
            | Instr::ArraySet { .. }
            | Instr::ArrayPush { .. }
            | Instr::ArrayPop { .. }
            | Instr::ArrayClear { .. }
            | Instr::Expect { .. }
            | Instr::CallMulti { .. }
            | Instr::CallPrint { .. }
            | Instr::Line { .. }
            | Instr::WriteBin { .. }
            | Instr::WriteFlush
            | Instr::SlotCopy { .. }
            | Instr::SlotSetWord { .. }
            | Instr::SlotZero { .. }
            | Instr::InitSlotArray { .. }
            | Instr::SlotArrayGet { .. }
            | Instr::SlotArraySet { .. }
            | Instr::SlotArrayPush { .. }
            | Instr::SlotArrayPop { .. }
            | Instr::SlotArrayClear { .. }
            | Instr::CallSlot { .. } => None,
        }
    }

    pub(crate) fn set_dst(&mut self, new_dst: FrameSlot) -> bool {
        match self {
            Instr::MovImm64 { dst, .. }
            | Instr::ConstString { dst, .. }
            | Instr::StringConcat { dst, .. }
            | Instr::StringLen { dst, .. }
            | Instr::ToString { dst, .. }
            | Instr::Copy { dst, .. }
            | Instr::LoadGlobal { dst, .. }
            | Instr::Select { dst, .. }
            | Instr::F64Binary { dst, .. }
            | Instr::F64Negate { dst, .. }
            | Instr::Sqrt { dst, .. }
            | Instr::ToF64 { dst, .. }
            | Instr::ArrayLen { dst, .. }
            | Instr::ArrayHandle { dst, .. }
            | Instr::SlotGetWord { dst, .. }
            | Instr::SlotArrayLen { dst, .. }
            | Instr::SlotArrayHandle { dst, .. } => {
                *dst = new_dst;
                true
            }
            Instr::Binary { dst, .. }
            | Instr::RoundToI64 { dst, .. }
            | Instr::RoundToU8 { dst, .. }
            | Instr::ArrayGet { dst, .. }
            | Instr::SlotArrayGetWord { dst, .. }
            | Instr::Call { dst, .. } => {
                *dst = Some(new_dst);
                true
            }
            Instr::StoreGlobal { .. }
            | Instr::InitArray { .. }
            | Instr::HoistArray { .. }
            | Instr::ArraySet { .. }
            | Instr::ArrayPush { .. }
            | Instr::ArrayPop { .. }
            | Instr::ArrayClear { .. }
            | Instr::Expect { .. }
            | Instr::CallMulti { .. }
            | Instr::CallPrint { .. }
            | Instr::Line { .. }
            | Instr::WriteBin { .. }
            | Instr::WriteFlush
            | Instr::SlotCopy { .. }
            | Instr::SlotSetWord { .. }
            | Instr::SlotZero { .. }
            | Instr::InitSlotArray { .. }
            | Instr::SlotArrayGet { .. }
            | Instr::SlotArraySet { .. }
            | Instr::SlotArrayPush { .. }
            | Instr::SlotArrayPop { .. }
            | Instr::SlotArrayClear { .. }
            | Instr::CallSlot { .. } => false,
        }
    }

    /// Calls `f(slot)` for every frame slot written by `self`.
    pub(crate) fn visit_defs(&self, mut f: impl FnMut(FrameSlot)) {
        if let Instr::CallMulti { dsts, .. } = self {
            for slot in dsts.iter().flatten() {
                f(*slot);
            }
        } else if let Some(d) = self.dst() {
            f(d);
        }
    }

    pub(crate) fn clear_dst(&mut self) -> bool {
        match self {
            Instr::Binary { dst, .. }
            | Instr::RoundToI64 { dst, .. }
            | Instr::RoundToU8 { dst, .. }
            | Instr::ArrayGet { dst, .. }
            | Instr::SlotArrayGetWord { dst, .. }
            | Instr::Call { dst, .. } => {
                *dst = None;
                true
            }
            Instr::MovImm64 { .. }
            | Instr::ConstString { .. }
            | Instr::StringConcat { .. }
            | Instr::StringLen { .. }
            | Instr::ToString { .. }
            | Instr::Copy { .. }
            | Instr::LoadGlobal { .. }
            | Instr::StoreGlobal { .. }
            | Instr::Select { .. }
            | Instr::F64Binary { .. }
            | Instr::F64Negate { .. }
            | Instr::Sqrt { .. }
            | Instr::ToF64 { .. }
            | Instr::InitArray { .. }
            | Instr::HoistArray { .. }
            | Instr::ArrayLen { .. }
            | Instr::ArrayHandle { .. }
            | Instr::ArraySet { .. }
            | Instr::ArrayPush { .. }
            | Instr::ArrayPop { .. }
            | Instr::ArrayClear { .. }
            | Instr::Expect { .. }
            | Instr::CallMulti { .. }
            | Instr::CallPrint { .. }
            | Instr::Line { .. }
            | Instr::WriteBin { .. }
            | Instr::WriteFlush
            | Instr::SlotGetWord { .. }
            | Instr::SlotArrayLen { .. }
            | Instr::SlotArrayHandle { .. }
            | Instr::SlotCopy { .. }
            | Instr::SlotSetWord { .. }
            | Instr::SlotZero { .. }
            | Instr::InitSlotArray { .. }
            | Instr::SlotArrayGet { .. }
            | Instr::SlotArraySet { .. }
            | Instr::SlotArrayPush { .. }
            | Instr::SlotArrayPop { .. }
            | Instr::SlotArrayClear { .. }
            | Instr::CallSlot { .. } => false,
        }
    }

    /// True when the instruction cannot trap or produce side effects, so it
    /// can be dropped completely when its `dst` is dead.
    pub(crate) fn is_pure(&self) -> bool {
        matches!(
            self,
            Instr::MovImm64 { .. }
                | Instr::ConstString { .. }
                | Instr::StringLen { .. }
                | Instr::Copy { .. }
                | Instr::LoadGlobal { .. }
                | Instr::Select { .. }
                | Instr::F64Binary { .. }
                | Instr::F64Negate { .. }
                | Instr::Sqrt { .. }
                | Instr::ToF64 { .. }
                | Instr::ArrayLen { .. }
                | Instr::ArrayHandle { .. }
                | Instr::SlotGetWord { .. }
                | Instr::SlotArrayLen { .. }
                | Instr::SlotArrayHandle { .. }
                | Instr::Binary {
                    overflow: OverflowCheck::Proven | OverflowCheck::NonNegDiv,
                    ..
                }
                | Instr::ArrayGet {
                    bounds: BoundsCheck::Proven,
                    ..
                }
                | Instr::SlotArrayGetWord {
                    bounds: BoundsCheck::Proven,
                    ..
                }
        )
    }

    /// Calls `f(slot)` for every frame slot read by `self`.
    pub(crate) fn visit_uses(&self, mut f: impl FnMut(FrameSlot)) {
        match self {
            Instr::MovImm64 { .. }
            | Instr::ConstString { .. }
            | Instr::LoadGlobal { .. }
            | Instr::ArrayLen { .. }
            | Instr::ArrayHandle { .. }
            | Instr::HoistArray { .. }
            | Instr::ArrayPop { .. }
            | Instr::ArrayClear { .. }
            | Instr::WriteFlush
            | Instr::SlotGetWord { .. }
            | Instr::SlotArrayLen { .. }
            | Instr::SlotArrayHandle { .. }
            | Instr::SlotCopy { .. }
            | Instr::SlotZero { .. }
            | Instr::InitSlotArray { .. }
            | Instr::SlotArrayPush { .. }
            | Instr::SlotArrayPop { .. }
            | Instr::SlotArrayClear { .. } => {}
            Instr::Copy { src, .. }
            | Instr::StoreGlobal { src, .. }
            | Instr::StringLen { src, .. }
            | Instr::ToString { src, .. } => f(*src),
            Instr::StringConcat { lhs, rhs, .. } => {
                f(*lhs);
                f(*rhs);
            }
            Instr::Binary { lhs, rhs, .. } => {
                f(*lhs);
                if let Rhs::Slot(r) = *rhs {
                    f(r);
                }
            }
            Instr::F64Binary { lhs, rhs, .. } | Instr::Expect { lhs, rhs, .. } => {
                f(*lhs);
                f(*rhs);
            }
            Instr::Select {
                lhs,
                rhs,
                then_val,
                else_val,
                ..
            } => {
                f(*lhs);
                if let Rhs::Slot(r) = *rhs {
                    f(r);
                }
                if let Rhs::Slot(t) = *then_val {
                    f(t);
                }
                if let Rhs::Slot(e) = *else_val {
                    f(e);
                }
            }
            Instr::F64Negate { val, .. }
            | Instr::Sqrt { val, .. }
            | Instr::ToF64 { val, .. }
            | Instr::RoundToI64 { val, .. }
            | Instr::RoundToU8 { val, .. }
            | Instr::ArrayPush { val, .. } => f(*val),
            Instr::InitArray { elem_slots, .. } => {
                for &s in elem_slots {
                    f(s);
                }
            }
            Instr::ArrayGet { idx, .. }
            | Instr::SlotArrayGetWord { idx, .. }
            | Instr::SlotArrayGet { idx, .. }
            | Instr::SlotArraySet { idx, .. } => f(*idx),
            Instr::ArraySet { idx, val, .. } => {
                f(*idx);
                f(*val);
            }
            Instr::Call { arg_slots, .. }
            | Instr::CallMulti { arg_slots, .. }
            | Instr::CallSlot { args: arg_slots, .. } => {
                for arg in arg_slots {
                    if let CallArg::Value(s) = *arg {
                        f(s);
                    }
                }
            }
            Instr::CallPrint { slot, .. } => f(*slot),
            Instr::Line { x1, y1, x2, y2 } => {
                f(*x1);
                f(*y1);
                f(*x2);
                f(*y2);
            }
            Instr::WriteBin { val, .. } | Instr::SlotSetWord { val, .. } => f(*val),
        }
    }

    /// Rewrites every frame-slot operand and `Rhs` operand read by `self`.
    pub(crate) fn rewrite_uses(
        &mut self,
        mut on_slot: impl FnMut(&mut FrameSlot),
        mut on_rhs: impl FnMut(&mut Rhs),
    ) {
        match self {
            Instr::MovImm64 { .. }
            | Instr::ConstString { .. }
            | Instr::LoadGlobal { .. }
            | Instr::ArrayLen { .. }
            | Instr::ArrayHandle { .. }
            | Instr::HoistArray { .. }
            | Instr::ArrayPop { .. }
            | Instr::ArrayClear { .. }
            | Instr::WriteFlush
            | Instr::SlotGetWord { .. }
            | Instr::SlotArrayLen { .. }
            | Instr::SlotArrayHandle { .. }
            | Instr::SlotCopy { .. }
            | Instr::SlotZero { .. }
            | Instr::InitSlotArray { .. }
            | Instr::SlotArrayPush { .. }
            | Instr::SlotArrayPop { .. }
            | Instr::SlotArrayClear { .. } => {}
            Instr::Copy { src, .. }
            | Instr::StoreGlobal { src, .. }
            | Instr::StringLen { src, .. }
            | Instr::ToString { src, .. } => on_slot(src),
            Instr::StringConcat { lhs, rhs, .. } => {
                on_slot(lhs);
                on_slot(rhs);
            }
            Instr::Binary { lhs, rhs, .. } => {
                on_slot(lhs);
                on_rhs(rhs);
            }
            Instr::F64Binary { lhs, rhs, .. } | Instr::Expect { lhs, rhs, .. } => {
                on_slot(lhs);
                on_slot(rhs);
            }
            Instr::Select {
                lhs,
                rhs,
                then_val,
                else_val,
                ..
            } => {
                on_slot(lhs);
                on_rhs(rhs);
                on_rhs(then_val);
                on_rhs(else_val);
            }
            Instr::F64Negate { val, .. }
            | Instr::Sqrt { val, .. }
            | Instr::ToF64 { val, .. }
            | Instr::RoundToI64 { val, .. }
            | Instr::RoundToU8 { val, .. }
            | Instr::ArrayPush { val, .. } => on_slot(val),
            Instr::InitArray { elem_slots, .. } => {
                for s in elem_slots {
                    on_slot(s);
                }
            }
            Instr::ArrayGet { idx, .. }
            | Instr::SlotArrayGetWord { idx, .. }
            | Instr::SlotArrayGet { idx, .. }
            | Instr::SlotArraySet { idx, .. } => on_slot(idx),
            Instr::ArraySet { idx, val, .. } => {
                on_slot(idx);
                on_slot(val);
            }
            Instr::Call { arg_slots, .. }
            | Instr::CallMulti { arg_slots, .. }
            | Instr::CallSlot { args: arg_slots, .. } => {
                for arg in arg_slots {
                    if let CallArg::Value(s) = arg {
                        on_slot(s);
                    }
                }
            }
            Instr::CallPrint { slot, .. } => on_slot(slot),
            Instr::Line { x1, y1, x2, y2 } => {
                on_slot(x1);
                on_slot(y1);
                on_slot(x2);
                on_slot(y2);
            }
            Instr::WriteBin { val, .. } | Instr::SlotSetWord { val, .. } => on_slot(val),
        }
    }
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
    BranchStringEq {
        equal: bool,
        lhs: FrameSlot,
        rhs: FrameSlot,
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
    ReturnMulti(Vec<FrameSlot>),
    Fail {
        kind: FailKind,
        msg: FrameSlot,
        line: usize,
        column: usize,
    },
    Exit,
}

impl Term {
    pub(crate) fn visit_uses(&self, mut f: impl FnMut(FrameSlot)) {
        match self {
            Term::Jump(_)
            | Term::Exit
            | Term::BranchArrayLenGe { .. }
            | Term::BranchArrayLenGeImm { .. }
            | Term::Return(None) => {}
            Term::Branch { lhs, rhs, .. } => {
                f(*lhs);
                if let Rhs::Slot(r) = *rhs {
                    f(r);
                }
            }
            Term::BranchStringEq { lhs, rhs, .. } => {
                f(*lhs);
                f(*rhs);
            }
            Term::Return(Some(s)) | Term::Fail { msg: s, .. } => f(*s),
            Term::ReturnMulti(slots) => {
                for &s in slots {
                    f(s);
                }
            }
        }
    }

    pub(crate) fn rewrite_uses(
        &mut self,
        mut on_slot: impl FnMut(&mut FrameSlot),
        mut on_rhs: impl FnMut(&mut Rhs, bool),
    ) {
        match self {
            Term::Jump(_)
            | Term::Exit
            | Term::Return(None)
            | Term::BranchArrayLenGe { .. }
            | Term::BranchArrayLenGeImm { .. } => {}
            Term::Branch { ty, lhs, rhs, .. } => {
                on_slot(lhs);
                on_rhs(rhs, !ty.is_f64());
            }
            Term::BranchStringEq { lhs, rhs, .. } => {
                on_slot(lhs);
                on_slot(rhs);
            }
            Term::Return(Some(s)) | Term::Fail { msg: s, .. } => on_slot(s),
            Term::ReturnMulti(slots) => {
                for s in slots {
                    on_slot(s);
                }
            }
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Block {
    pub(crate) instrs: Vec<Instr>,
    pub(crate) term: Term,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Func {
    pub(crate) param_slots: Vec<FrameSlot>,
    pub(crate) array_param_slots: BTreeSet<FrameSlot>,
    pub(crate) f64_slots: BTreeSet<FrameSlot>,
    pub(crate) slot_local_offsets: PrimaryMap<SlotLocalId, u32>,
    pub(crate) slot_frame_bytes: u64,
    pub(crate) has_ret_slot: bool,
    pub(crate) layout: FrameLayout,
    pub(crate) blocks: PrimaryMap<BlockId, Block>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct Program {
    pub(crate) enum_tables: Vec<Vec<String>>,
    pub(crate) strings: Vec<String>,
    pub(crate) global_count: usize,
    pub(crate) array_count: usize,
    pub(crate) slot_array_count: usize,
    pub(crate) slot_global_words: PrimaryMap<SlotGlobalId, u32>,
    pub(crate) uses_slot_stack: bool,
    pub(crate) funcs: Vec<Func>,
    pub(crate) main_layout: FrameLayout,
    pub(crate) main_blocks: PrimaryMap<BlockId, Block>,
}
