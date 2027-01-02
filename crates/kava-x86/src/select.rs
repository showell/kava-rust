use std::collections::{BTreeMap, BTreeSet};

use kava_lower::{
    visit_stmts, Cond, LocalId, LoopGuard, LowerArg, LowerParam, LowerProgram, Op, OverflowCheck,
    SlotLocalId, Stmt, ValueId, Var,
};
use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::ir::{Block, BlockId, CallArg, Func, Instr, Program, Rhs, Term};
use crate::loops::{select_while, HoistState};
use crate::regs::{FrameLayout, FrameSlot};

pub(crate) struct CfgBuilder {
    blocks: PrimaryMap<BlockId, Block>,
    current: BlockId,
    layout: FrameLayout,
    f64_slots: BTreeSet<FrameSlot>,
}

impl CfgBuilder {
    fn new(layout: FrameLayout, f64_slots: BTreeSet<FrameSlot>, default_term: Term) -> Self {
        let mut blocks = PrimaryMap::new();
        let entry = blocks.push(Block {
            instrs: Vec::new(),
            term: default_term,
        });
        Self {
            blocks,
            current: entry,
            layout,
            f64_slots,
        }
    }

    pub(crate) fn current(&self) -> BlockId {
        self.current
    }

    pub(crate) fn layout(&self) -> FrameLayout {
        self.layout
    }

    pub(crate) fn new_block(&mut self, default_term: Term) -> BlockId {
        self.blocks.push(Block {
            instrs: Vec::new(),
            term: default_term,
        })
    }

    pub(crate) fn push(&mut self, instr: Instr) {
        self.blocks.get_mut(self.current).instrs.push(instr);
    }

    pub(crate) fn set_term(&mut self, term: Term) {
        self.blocks.get_mut(self.current).term = term;
    }

    pub(crate) fn set_block_term(&mut self, block: BlockId, term: Term) {
        self.blocks.get_mut(block).term = term;
    }

    pub(crate) fn switch_to(&mut self, block: BlockId) {
        self.current = block;
    }

    fn finish(self) -> PrimaryMap<BlockId, Block> {
        self.blocks
    }
}

#[derive(Copy, Clone)]
pub(crate) enum SelectedCond {
    Compare {
        rel: Relation,
        ty: ScalarType,
        lhs: FrameSlot,
        rhs: FrameSlot,
    },
    StringEq {
        equal: bool,
        lhs: FrameSlot,
        rhs: FrameSlot,
    },
}

impl SelectedCond {
    pub(crate) fn into_term(self, then_block: BlockId, else_block: BlockId) -> Term {
        match self {
            SelectedCond::Compare { rel, ty, lhs, rhs } => Term::Branch {
                rel,
                ty,
                lhs,
                rhs: Rhs::Slot(rhs),
                then_block,
                else_block,
            },
            SelectedCond::StringEq { equal, lhs, rhs } => Term::BranchStringEq {
                equal,
                lhs,
                rhs,
                then_block,
                else_block,
            },
        }
    }
}

pub(crate) fn select_cond(cond: &Cond, layout: FrameLayout) -> SelectedCond {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => SelectedCond::Compare {
            rel: *rel,
            ty: *ty,
            lhs: layout.value(*left),
            rhs: layout.value(*right),
        },
        Cond::StringEq { equal, left, right } => SelectedCond::StringEq {
            equal: *equal,
            lhs: layout.value(*left),
            rhs: layout.value(*right),
        },
    }
}

fn max_multi_ret_in_stmts(stmts: &[Stmt]) -> usize {
    let mut best = 0;
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::CallMulti { dsts, .. } = stmt {
            best = best.max(dsts.len());
        }
    });
    best
}

fn select_args(args: &[LowerArg], layout: FrameLayout) -> Vec<CallArg> {
    args.iter()
        .map(|arg| match *arg {
            LowerArg::Scalar(v)
            | LowerArg::ArrayHandle(v)
            | LowerArg::SlotArrayHandle(v) => CallArg::Value(layout.value(v)),
            LowerArg::Slot { slot, offset } => CallArg::SlotPtr { slot, offset },
        })
        .collect()
}

fn is_pure_select_arm(stmts: &[Stmt]) -> bool {
    stmts.iter().all(|s| {
        matches!(
            s,
            Stmt::Def(
                _,
                Op::ConstBits(_)
                    | Op::ConstString(_)
                    | Op::StringLen(_)
                    | Op::LoadVar(_)
                    | Op::ArrayHandle(_)
                    | Op::Binary {
                        op: BinOp::Add | BinOp::Sub,
                        ty: IntegerType::U32 | IntegerType::I64,
                        overflow: OverflowCheck::Proven,
                        ..
                    }
            )
        )
    })
}

pub(crate) struct SelectCtx<'a> {
    pub(crate) b: &'a mut CfgBuilder,
    pub(crate) hoist: &'a mut HoistState,
    pub(crate) index_vars: &'a mut BTreeMap<ValueId, Var>,
    pub(crate) loop_stack: &'a mut Vec<(BlockId, Vec<BlockId>)>,
}

#[derive(Copy, Clone)]
pub(crate) struct SelectScope<'a> {
    pub(crate) guard: Option<&'a LoopGuard>,
    pub(crate) allow_versioning: bool,
    pub(crate) fallthrough_term: &'a Term,
}

pub(crate) fn select_stmts(stmts: &[Stmt], ctx: &mut SelectCtx<'_>, scope: SelectScope<'_>) {
    let layout = ctx.b.layout;
    for stmt in stmts {
        match stmt {
            Stmt::Def(val, op) => {
                let dst = layout.value(*val);
                match op {
                    Op::ConstBits(bits) => {
                        ctx.b.push(Instr::MovImm64 { dst, bits: *bits });
                    }
                    Op::ConstString(idx) => {
                        ctx.b.push(Instr::ConstString { dst, idx: *idx });
                    }
                    Op::StringConcat { left, right } => {
                        ctx.b.push(Instr::StringConcat {
                            dst,
                            lhs: layout.value(*left),
                            rhs: layout.value(*right),
                        });
                    }
                    Op::StringLen(s) => {
                        ctx.b.push(Instr::StringLen {
                            dst,
                            src: layout.value(*s),
                        });
                    }
                    Op::ToString { fmt, value } => {
                        ctx.b.push(Instr::ToString {
                            dst,
                            fmt: *fmt,
                            src: layout.value(*value),
                        });
                    }
                    Op::LoadVar(Var::Global(g)) => {
                        ctx.index_vars.insert(*val, Var::Global(*g));
                        ctx.b.push(Instr::LoadGlobal { dst, id: *g });
                    }
                    Op::LoadVar(Var::Local(l)) => {
                        ctx.index_vars.insert(*val, Var::Local(*l));
                        ctx.b.push(Instr::Copy {
                            dst,
                            src: layout.local(*l),
                        });
                    }
                    Op::Binary {
                        op,
                        ty,
                        left,
                        right,
                        overflow,
                    } => {
                        ctx.b.push(Instr::Binary {
                            dst: Some(dst),
                            op: *op,
                            ty: *ty,
                            lhs: layout.value(*left),
                            rhs: Rhs::Slot(layout.value(*right)),
                            overflow: *overflow,
                        });
                    }
                    Op::F64Binary { op, left, right } => {
                        ctx.b.push(Instr::F64Binary {
                            dst,
                            op: *op,
                            lhs: layout.value(*left),
                            rhs: layout.value(*right),
                        });
                    }
                    Op::F64Negate(v) => {
                        ctx.b.push(Instr::F64Negate {
                            dst,
                            val: layout.value(*v),
                        });
                    }
                    Op::Sqrt(v) => {
                        ctx.b.push(Instr::Sqrt {
                            dst,
                            val: layout.value(*v),
                        });
                    }
                    Op::ToF64 { from, value } => {
                        ctx.b.push(Instr::ToF64 {
                            dst,
                            from: *from,
                            val: layout.value(*value),
                        });
                    }
                    Op::RoundToI64 { rounding, value } => {
                        ctx.b.push(Instr::RoundToI64 {
                            dst: Some(dst),
                            rounding: *rounding,
                            val: layout.value(*value),
                        });
                    }
                    Op::RoundToU8 { value } => {
                        ctx.b.push(Instr::RoundToU8 {
                            dst: Some(dst),
                            val: layout.value(*value),
                        });
                    }
                    Op::ArrayGet {
                        array,
                        elem_ty,
                        index,
                        bounds,
                    } => {
                        let (hoisted_ptr, hoisted_len) = ctx.hoist.get(*array);
                        ctx.b.push(Instr::ArrayGet {
                            dst: Some(dst),
                            array: *array,
                            elem_ty: *elem_ty,
                            idx: layout.value(*index),
                            bounds: LoopGuard::resolve_bounds(
                                scope.guard,
                                *array,
                                *index,
                                *bounds,
                                ctx.index_vars,
                            ),
                            hoisted_ptr,
                            hoisted_len,
                        });
                    }
                    Op::ArrayLen(array) => {
                        let (_, hoisted_len) = ctx.hoist.get(*array);
                        ctx.b.push(Instr::ArrayLen {
                            dst,
                            array: *array,
                            hoisted_len,
                        });
                    }
                    Op::ArrayHandle(array) => {
                        ctx.b.push(Instr::ArrayHandle { dst, array: *array });
                    }
                    Op::SlotGetWord { src, offset, .. } => {
                        ctx.b.push(Instr::SlotGetWord {
                            dst,
                            src: *src,
                            offset: *offset,
                        });
                    }
                    Op::SlotArrayGetWord {
                        array,
                        layout: sl_layout,
                        index,
                        word_offset,
                        bounds,
                        ..
                    } => {
                        ctx.b.push(Instr::SlotArrayGetWord {
                            dst: Some(dst),
                            array: *array,
                            layout: *sl_layout,
                            idx: layout.value(*index),
                            word_offset: *word_offset,
                            bounds: *bounds,
                        });
                    }
                    Op::SlotArrayLen(array) => {
                        ctx.b.push(Instr::SlotArrayLen { dst, array: *array });
                    }
                    Op::SlotArrayHandle(array) => {
                        ctx.b.push(Instr::SlotArrayHandle { dst, array: *array });
                    }
                    Op::Call { func, args } => {
                        ctx.b.push(Instr::Call {
                            dst: Some(dst),
                            func: *func,
                            arg_slots: select_args(args, layout),
                        });
                    }
                }
            }
            Stmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                ctx.b.push(Instr::InitArray {
                    id: *id,
                    elem_ty: *elem_ty,
                    elem_slots: elements.iter().map(|e| layout.value(*e)).collect(),
                });
            }
            Stmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
                bounds,
            } => {
                let (hoisted_ptr, hoisted_len) = ctx.hoist.get(*array);
                ctx.b.push(Instr::ArraySet {
                    array: *array,
                    elem_ty: *elem_ty,
                    idx: layout.value(*index),
                    val: layout.value(*value),
                    bounds: LoopGuard::resolve_bounds(
                        scope.guard,
                        *array,
                        *index,
                        *bounds,
                        ctx.index_vars,
                    ),
                    hoisted_ptr,
                    hoisted_len,
                });
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                ctx.b.push(Instr::ArrayPush {
                    array: *array,
                    elem_ty: *elem_ty,
                    val: layout.value(*value),
                });
            }
            Stmt::ArrayPop {
                array,
                elem_ty,
                bounds,
            } => {
                ctx.b.push(Instr::ArrayPop {
                    array: *array,
                    elem_ty: *elem_ty,
                    bounds: *bounds,
                });
            }
            Stmt::ArrayClear { array, elem_ty } => {
                ctx.b.push(Instr::ArrayClear {
                    array: *array,
                    elem_ty: *elem_ty,
                });
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                let scond = select_cond(cond, layout);
                let dst_slot = layout.value(*dst);
                if let SelectedCond::Compare {
                    rel,
                    ty: ScalarType::Int(it),
                    lhs,
                    rhs,
                } = scond
                {
                    if !ctx.b.f64_slots.contains(&dst_slot)
                        && is_pure_select_arm(then_stmts)
                        && is_pure_select_arm(else_stmts)
                    {
                        select_stmts(then_stmts, ctx, scope);
                        select_stmts(else_stmts, ctx, scope);
                        ctx.b.push(Instr::Select {
                            dst: dst_slot,
                            rel,
                            ty: it,
                            lhs,
                            rhs: Rhs::Slot(rhs),
                            then_val: Rhs::Slot(layout.value(*then_result)),
                            else_val: Rhs::Slot(layout.value(*else_result)),
                        });
                        continue;
                    }
                }
                let cond_bb = ctx.b.current();
                let then_bb = ctx.b.new_block(scope.fallthrough_term.clone());
                ctx.b.switch_to(then_bb);
                select_stmts(then_stmts, ctx, scope);
                ctx.b.push(Instr::Copy {
                    dst: dst_slot,
                    src: layout.value(*then_result),
                });
                let then_end = ctx.b.current();

                let else_bb = ctx.b.new_block(scope.fallthrough_term.clone());
                ctx.b.switch_to(else_bb);
                select_stmts(else_stmts, ctx, scope);
                ctx.b.push(Instr::Copy {
                    dst: dst_slot,
                    src: layout.value(*else_result),
                });
                let else_end = ctx.b.current();

                let join_bb = ctx.b.new_block(scope.fallthrough_term.clone());
                ctx.b.set_block_term(cond_bb, scond.into_term(then_bb, else_bb));
                ctx.b.set_block_term(then_end, Term::Jump(join_bb));
                ctx.b.set_block_term(else_end, Term::Jump(join_bb));
                ctx.b.switch_to(join_bb);
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                let scond = select_cond(cond, layout);
                let cond_bb = ctx.b.current();
                let then_bb = ctx.b.new_block(scope.fallthrough_term.clone());
                ctx.b.switch_to(then_bb);
                select_stmts(then_stmts, ctx, scope);
                let then_end = ctx.b.current();
                if else_stmts.is_empty() {
                    let join_bb = ctx.b.new_block(scope.fallthrough_term.clone());
                    ctx.b.set_block_term(cond_bb, scond.into_term(then_bb, join_bb));
                    ctx.b.set_block_term(then_end, Term::Jump(join_bb));
                    ctx.b.switch_to(join_bb);
                } else {
                    let else_bb = ctx.b.new_block(scope.fallthrough_term.clone());
                    ctx.b.switch_to(else_bb);
                    select_stmts(else_stmts, ctx, scope);
                    let else_end = ctx.b.current();
                    let join_bb = ctx.b.new_block(scope.fallthrough_term.clone());
                    ctx.b.set_block_term(cond_bb, scond.into_term(then_bb, else_bb));
                    ctx.b.set_block_term(then_end, Term::Jump(join_bb));
                    ctx.b.set_block_term(else_end, Term::Jump(join_bb));
                    ctx.b.switch_to(join_bb);
                }
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts,
            } => {
                select_while(cond_stmts, cond, body, facts, ctx, scope);
            }
            Stmt::Expect {
                rel,
                fmt,
                left,
                right,
                line,
                column,
            } => {
                ctx.b.push(Instr::Expect {
                    rel: *rel,
                    fmt: *fmt,
                    lhs: layout.value(*left),
                    rhs: layout.value(*right),
                    line: *line,
                    column: *column,
                });
            }
            Stmt::Fail {
                kind,
                msg,
                line,
                column,
            } => {
                ctx.b.set_term(Term::Fail {
                    kind: *kind,
                    msg: layout.value(*msg),
                    line: *line,
                    column: *column,
                });
                let dead = ctx.b.new_block(scope.fallthrough_term.clone());
                ctx.b.switch_to(dead);
            }
            Stmt::StoreVar(Var::Global(g), val) => {
                ctx.index_vars.retain(|_, var| *var != Var::Global(*g));
                ctx.b.push(Instr::StoreGlobal {
                    id: *g,
                    src: layout.value(*val),
                });
            }
            Stmt::StoreVar(Var::Local(l), val) => {
                ctx.index_vars.retain(|_, var| *var != Var::Local(*l));
                ctx.b.push(Instr::Copy {
                    dst: layout.local(*l),
                    src: layout.value(*val),
                });
            }
            Stmt::Return(vals) => {
                let term = match vals.as_slice() {
                    [] => Term::Return(None),
                    [v] => Term::Return(Some(layout.value(*v))),
                    many => Term::ReturnMulti(many.iter().map(|v| layout.value(*v)).collect()),
                };
                ctx.b.set_term(term);
                // Any subsequent unreachable statements land in a detached block.
                let dead = ctx.b.new_block(scope.fallthrough_term.clone());
                ctx.b.switch_to(dead);
            }
            Stmt::Break => {
                let cur = ctx.b.current();
                ctx.loop_stack
                    .last_mut()
                    .expect("Break verified inside loop")
                    .1
                    .push(cur);
                // Placeholder overwritten with `Term::Jump(after_bb)` once `after_bb` is allocated.
                ctx.b.set_term(Term::Exit);
                let dead = ctx.b.new_block(scope.fallthrough_term.clone());
                ctx.b.switch_to(dead);
            }
            Stmt::Continue => {
                let cond_bb = ctx
                    .loop_stack
                    .last()
                    .expect("Continue verified inside loop")
                    .0;
                ctx.b.set_term(Term::Jump(cond_bb));
                let dead = ctx.b.new_block(scope.fallthrough_term.clone());
                ctx.b.switch_to(dead);
            }
            Stmt::CallVoid { func, args } => {
                ctx.b.push(Instr::Call {
                    dst: None,
                    func: *func,
                    arg_slots: select_args(args, layout),
                });
            }
            Stmt::CallMulti { dsts, func, args } => {
                ctx.b.push(Instr::CallMulti {
                    dsts: dsts.iter().map(|v| Some(layout.value(*v))).collect(),
                    func: *func,
                    arg_slots: select_args(args, layout),
                });
            }
            Stmt::Print {
                fmt,
                value,
                newline,
            } => {
                ctx.b.push(Instr::CallPrint {
                    fmt: *fmt,
                    slot: layout.value(*value),
                    newline: *newline,
                });
            }
            Stmt::Line { x1, y1, x2, y2 } => {
                ctx.b.push(Instr::Line {
                    x1: layout.value(*x1),
                    y1: layout.value(*y1),
                    x2: layout.value(*x2),
                    y2: layout.value(*y2),
                });
            }
            Stmt::WriteBin { kind, value } => {
                ctx.b.push(Instr::WriteBin {
                    kind: *kind,
                    val: layout.value(*value),
                });
            }
            Stmt::WriteFlush => {
                ctx.b.push(Instr::WriteFlush);
            }
            Stmt::SlotCopy { dst, dst_off, src, src_off, len } => {
                ctx.b.push(Instr::SlotCopy { dst: *dst, dst_off: *dst_off, src: *src, src_off: *src_off, len: *len });
            }
            Stmt::SlotSetWord { dst, offset, value } => {
                ctx.b.push(Instr::SlotSetWord { dst: *dst, offset: *offset, val: layout.value(*value) });
            }
            Stmt::SlotZero { dst, offset, len } => {
                ctx.b.push(Instr::SlotZero { dst: *dst, offset: *offset, len: *len });
            }
            Stmt::InitSlotArray { id, layout: sl_layout } => {
                ctx.b.push(Instr::InitSlotArray { id: *id, layout: *sl_layout });
            }
            Stmt::SlotArrayGet { array, layout: sl_layout, index, src_off, dst, dst_off, len, bounds } => {
                ctx.b.push(Instr::SlotArrayGet {
                    array: *array, layout: *sl_layout, idx: layout.value(*index),
                    src_off: *src_off, dst: *dst, dst_off: *dst_off, len: *len, bounds: *bounds,
                });
            }
            Stmt::SlotArraySet { array, layout: sl_layout, index, src, src_off, bounds } => {
                ctx.b.push(Instr::SlotArraySet {
                    array: *array, layout: *sl_layout, idx: layout.value(*index),
                    src: *src, src_off: *src_off, bounds: *bounds,
                });
            }
            Stmt::SlotArrayPush { array, layout: sl_layout, src, src_off } => {
                ctx.b.push(Instr::SlotArrayPush { array: *array, layout: *sl_layout, src: *src, src_off: *src_off });
            }
            Stmt::SlotArrayPop { array, layout: sl_layout, bounds } => {
                ctx.b.push(Instr::SlotArrayPop { array: *array, layout: *sl_layout, bounds: *bounds });
            }
            Stmt::SlotArrayClear { array, layout: sl_layout } => {
                ctx.b.push(Instr::SlotArrayClear { array: *array, layout: *sl_layout });
            }
            Stmt::CallSlot { func, args, ret_dst, ret_dst_off } => {
                ctx.b.push(Instr::CallSlot {
                    func: *func, args: select_args(args, layout),
                    ret_dst: *ret_dst, ret_dst_off: *ret_dst_off,
                });
            }
        }
    }
}

pub(crate) fn select(program: &LowerProgram) -> Program {
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let mut slot_local_offsets: PrimaryMap<SlotLocalId, u32> = PrimaryMap::new();
        let mut slot_frame_bytes = 0u64;
        for (_, &words) in func.slot_local_words.iter() {
            slot_local_offsets.push(u32::try_from(slot_frame_bytes).expect("slot offset fits u32"));
            slot_frame_bytes += u64::from(words) * 8;
        }
        let has_slot_frame = slot_frame_bytes > 0;
        let has_ret_slot = func.ret_slot_words.is_some();
        let layout = FrameLayout::for_func_with_slots(&crate::regs::FuncFrameSpec {
            local_count: func.local_count(),
            array_param_count: func.array_param_count,
            slot_param_count: func.slot_param_words.len(),
            slot_array_param_count: func.slot_array_param_layouts.len(),
            has_slot_frame,
            has_ret_slot,
            value_count: func.value_count(),
            max_multi_ret: max_multi_ret_in_stmts(&func.body),
        });
        let mut array_param_slots = BTreeSet::new();
        if let Some(fp) = layout.slot_fp() {
            array_param_slots.insert(fp);
        }
        if let Some(rp) = layout.ret_slot_ptr() {
            array_param_slots.insert(rp);
        }
        let param_slots = func
            .params
            .iter()
            .map(|p| match *p {
                LowerParam::Scalar(id) => layout.local(id),
                LowerParam::Array(id) => {
                    let s = layout.array_param(id);
                    array_param_slots.insert(s);
                    s
                }
                LowerParam::Slot(id) => {
                    let s = layout.slot_param(id);
                    array_param_slots.insert(s);
                    s
                }
                LowerParam::SlotArray(id) => {
                    let s = layout.slot_array_param(id);
                    array_param_slots.insert(s);
                    s
                }
            })
            .collect();
        let mut f64_slots = BTreeSet::new();
        for (i, ty) in func.local_types.iter().enumerate() {
            if ty.is_f64() {
                f64_slots.insert(layout.local(LocalId::from_index(i)));
            }
        }
        for (i, ty) in func.value_types.iter().enumerate() {
            if ty.is_f64() {
                f64_slots.insert(layout.value(ValueId::from_index(i)));
            }
        }
        let mut builder = CfgBuilder::new(layout, f64_slots.clone(), Term::Return(None));
        let mut hoist = HoistState::new();
        let mut index_vars = BTreeMap::new();
        let mut loop_stack = Vec::new();
        let fallthrough = Term::Return(None);
        select_stmts(
            &func.body,
            &mut SelectCtx {
                b: &mut builder,
                hoist: &mut hoist,
                index_vars: &mut index_vars,
                loop_stack: &mut loop_stack,
            },
            SelectScope {
                guard: None,
                allow_versioning: true,
                fallthrough_term: &fallthrough,
            },
        );
        let mut blocks = builder.finish();
        crate::opt::optimize_blocks(&mut blocks);
        funcs.push(Func {
            param_slots,
            array_param_slots,
            f64_slots,
            slot_local_offsets,
            slot_frame_bytes,
            has_ret_slot,
            layout,
            blocks,
        });
    }

    let main_layout = FrameLayout::for_main(
        program.main_value_count(),
        max_multi_ret_in_stmts(&program.stmts),
    );
    let mut main_f64_slots = BTreeSet::new();
    for (i, ty) in program.main_value_types.iter().enumerate() {
        if ty.is_f64() {
            main_f64_slots.insert(main_layout.value(ValueId::from_index(i)));
        }
    }
    let mut main_builder = CfgBuilder::new(main_layout, main_f64_slots, Term::Exit);
    let mut main_hoist = HoistState::new();
    let mut main_index_vars = BTreeMap::new();
    let mut main_loop_stack = Vec::new();
    let main_fallthrough = Term::Exit;
    select_stmts(
        &program.stmts,
        &mut SelectCtx {
            b: &mut main_builder,
            hoist: &mut main_hoist,
            index_vars: &mut main_index_vars,
            loop_stack: &mut main_loop_stack,
        },
        SelectScope {
            guard: None,
            allow_versioning: true,
            fallthrough_term: &main_fallthrough,
        },
    );
    let mut main_blocks = main_builder.finish();
    crate::opt::optimize_blocks(&mut main_blocks);

    Program {
        enum_tables: program.enum_tables.clone(),
        strings: program.strings.clone(),
        global_count: program.global_count(),
        array_count: program.array_count,
        slot_array_count: program.slot_array_layouts.len(),
        slot_global_words: program.slot_global_words.clone(),
        uses_slot_stack: program.uses_slot_stack(),
        funcs,
        main_layout,
        main_blocks,
    }
}
