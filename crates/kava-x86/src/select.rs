use std::collections::{BTreeMap, BTreeSet};

use kava_lower::{
    Cond, LocalId, LoopGuard, LowerArg, LowerProgram, Op, OverflowCheck, ParamSlot, Stmt, ValueId,
    Var,
};
use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::ir::{Block, BlockId, Func, Instr, Program, Rhs, Term};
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
    for stmt in stmts {
        match stmt {
            Stmt::CallMulti { dsts, .. } => best = best.max(dsts.len()),
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            }
            | Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                best = best
                    .max(max_multi_ret_in_stmts(then_stmts))
                    .max(max_multi_ret_in_stmts(else_stmts));
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                best = best
                    .max(max_multi_ret_in_stmts(cond_stmts))
                    .max(max_multi_ret_in_stmts(body));
            }
            _ => {}
        }
    }
    best
}

fn select_args(args: &[LowerArg], layout: FrameLayout) -> Vec<FrameSlot> {
    args.iter()
        .map(|arg| match arg {
            LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) => layout.value(*v),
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn select_stmts(
    stmts: &[Stmt],
    b: &mut CfgBuilder,
    hoist: &mut HoistState,
    index_vars: &mut BTreeMap<ValueId, Var>,
    guard: Option<&LoopGuard>,
    allow_versioning: bool,
    fallthrough_term: Term,
) {
    let layout = b.layout;
    for stmt in stmts {
        match stmt {
            Stmt::Def(val, op) => {
                let dst = layout.value(*val);
                match op {
                    Op::ConstBits(bits) => {
                        b.push(Instr::MovImm64 { dst, bits: *bits });
                    }
                    Op::ConstString(idx) => {
                        b.push(Instr::ConstString { dst, idx: *idx });
                    }
                    Op::StringConcat { left, right } => {
                        b.push(Instr::StringConcat {
                            dst,
                            lhs: layout.value(*left),
                            rhs: layout.value(*right),
                        });
                    }
                    Op::StringLen(s) => {
                        b.push(Instr::StringLen {
                            dst,
                            src: layout.value(*s),
                        });
                    }
                    Op::ToString { fmt, value } => {
                        b.push(Instr::ToString {
                            dst,
                            fmt: *fmt,
                            src: layout.value(*value),
                        });
                    }
                    Op::LoadVar(Var::Global(g)) => {
                        index_vars.insert(*val, Var::Global(*g));
                        b.push(Instr::LoadGlobal { dst, id: *g });
                    }
                    Op::LoadVar(Var::Local(l)) => {
                        index_vars.insert(*val, Var::Local(*l));
                        b.push(Instr::Copy {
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
                        b.push(Instr::Binary {
                            dst: Some(dst),
                            op: *op,
                            ty: *ty,
                            lhs: layout.value(*left),
                            rhs: Rhs::Slot(layout.value(*right)),
                            overflow: *overflow,
                        });
                    }
                    Op::F64Binary { op, left, right } => {
                        b.push(Instr::F64Binary {
                            dst,
                            op: *op,
                            lhs: layout.value(*left),
                            rhs: layout.value(*right),
                        });
                    }
                    Op::F64Negate(v) => {
                        b.push(Instr::F64Negate {
                            dst,
                            val: layout.value(*v),
                        });
                    }
                    Op::Sqrt(v) => {
                        b.push(Instr::Sqrt {
                            dst,
                            val: layout.value(*v),
                        });
                    }
                    Op::ToF64 { from, value } => {
                        b.push(Instr::ToF64 {
                            dst,
                            from: *from,
                            val: layout.value(*value),
                        });
                    }
                    Op::RoundToI64 { rounding, value } => {
                        b.push(Instr::RoundToI64 {
                            dst: Some(dst),
                            rounding: *rounding,
                            val: layout.value(*value),
                        });
                    }
                    Op::ArrayGet {
                        array,
                        elem_ty,
                        index,
                        bounds,
                    } => {
                        let (hoisted_ptr, hoisted_len) = hoist.get(*array);
                        b.push(Instr::ArrayGet {
                            dst: Some(dst),
                            array: *array,
                            elem_ty: *elem_ty,
                            idx: layout.value(*index),
                            bounds: LoopGuard::resolve_bounds(guard, *array, *index, *bounds, index_vars),
                            hoisted_ptr,
                            hoisted_len,
                        });
                    }
                    Op::ArrayLen(array) => {
                        let (_, hoisted_len) = hoist.get(*array);
                        b.push(Instr::ArrayLen {
                            dst,
                            array: *array,
                            hoisted_len,
                        });
                    }
                    Op::ArrayHandle(array) => {
                        b.push(Instr::ArrayHandle { dst, array: *array });
                    }
                    Op::Call { func, args } => {
                        b.push(Instr::Call {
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
                b.push(Instr::InitArray {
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
                let (hoisted_ptr, hoisted_len) = hoist.get(*array);
                b.push(Instr::ArraySet {
                    array: *array,
                    elem_ty: *elem_ty,
                    idx: layout.value(*index),
                    val: layout.value(*value),
                    bounds: LoopGuard::resolve_bounds(guard, *array, *index, *bounds, index_vars),
                    hoisted_ptr,
                    hoisted_len,
                });
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                b.push(Instr::ArrayPush {
                    array: *array,
                    elem_ty: *elem_ty,
                    val: layout.value(*value),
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
                    if !b.f64_slots.contains(&dst_slot)
                        && is_pure_select_arm(then_stmts)
                        && is_pure_select_arm(else_stmts)
                    {
                        select_stmts(
                            then_stmts,
                            b,
                            hoist,
                            index_vars,
                            guard,
                            allow_versioning,
                            fallthrough_term.clone(),
                        );
                        select_stmts(
                            else_stmts,
                            b,
                            hoist,
                            index_vars,
                            guard,
                            allow_versioning,
                            fallthrough_term.clone(),
                        );
                        b.push(Instr::Select {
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
                let cond_bb = b.current();
                let then_bb = b.new_block(fallthrough_term.clone());
                b.switch_to(then_bb);
                select_stmts(
                    then_stmts,
                    b,
                    hoist,
                    index_vars,
                    guard,
                    allow_versioning,
                    fallthrough_term.clone(),
                );
                b.push(Instr::Copy {
                    dst: dst_slot,
                    src: layout.value(*then_result),
                });
                let then_end = b.current();

                let else_bb = b.new_block(fallthrough_term.clone());
                b.switch_to(else_bb);
                select_stmts(
                    else_stmts,
                    b,
                    hoist,
                    index_vars,
                    guard,
                    allow_versioning,
                    fallthrough_term.clone(),
                );
                b.push(Instr::Copy {
                    dst: dst_slot,
                    src: layout.value(*else_result),
                });
                let else_end = b.current();

                let join_bb = b.new_block(fallthrough_term.clone());
                b.set_block_term(cond_bb, scond.into_term(then_bb, else_bb));
                b.set_block_term(then_end, Term::Jump(join_bb));
                b.set_block_term(else_end, Term::Jump(join_bb));
                b.switch_to(join_bb);
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                let scond = select_cond(cond, layout);
                let cond_bb = b.current();
                let then_bb = b.new_block(fallthrough_term.clone());
                b.switch_to(then_bb);
                select_stmts(
                    then_stmts,
                    b,
                    hoist,
                    index_vars,
                    guard,
                    allow_versioning,
                    fallthrough_term.clone(),
                );
                let then_end = b.current();
                if else_stmts.is_empty() {
                    let join_bb = b.new_block(fallthrough_term.clone());
                    b.set_block_term(cond_bb, scond.into_term(then_bb, join_bb));
                    b.set_block_term(then_end, Term::Jump(join_bb));
                    b.switch_to(join_bb);
                } else {
                    let else_bb = b.new_block(fallthrough_term.clone());
                    b.switch_to(else_bb);
                    select_stmts(
                        else_stmts,
                        b,
                        hoist,
                        index_vars,
                        guard,
                        allow_versioning,
                        fallthrough_term.clone(),
                    );
                    let else_end = b.current();
                    let join_bb = b.new_block(fallthrough_term.clone());
                    b.set_block_term(cond_bb, scond.into_term(then_bb, else_bb));
                    b.set_block_term(then_end, Term::Jump(join_bb));
                    b.set_block_term(else_end, Term::Jump(join_bb));
                    b.switch_to(join_bb);
                }
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts,
            } => {
                select_while(
                    cond_stmts,
                    cond,
                    body,
                    facts,
                    b,
                    hoist,
                    index_vars,
                    guard,
                    allow_versioning,
                    fallthrough_term.clone(),
                );
            }
            Stmt::Expect {
                rel,
                fmt,
                left,
                right,
                line,
                column,
            } => {
                b.push(Instr::Expect {
                    rel: *rel,
                    fmt: *fmt,
                    lhs: layout.value(*left),
                    rhs: layout.value(*right),
                    line: *line,
                    column: *column,
                });
            }
            Stmt::StoreVar(Var::Global(g), val) => {
                index_vars.retain(|_, var| *var != Var::Global(*g));
                b.push(Instr::StoreGlobal {
                    id: *g,
                    src: layout.value(*val),
                });
            }
            Stmt::StoreVar(Var::Local(l), val) => {
                index_vars.retain(|_, var| *var != Var::Local(*l));
                b.push(Instr::Copy {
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
                b.set_term(term);
                // Any subsequent unreachable statements land in a detached block.
                let dead = b.new_block(fallthrough_term.clone());
                b.switch_to(dead);
            }
            Stmt::CallVoid { func, args } => {
                b.push(Instr::Call {
                    dst: None,
                    func: *func,
                    arg_slots: select_args(args, layout),
                });
            }
            Stmt::CallMulti { dsts, func, args } => {
                b.push(Instr::CallMulti {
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
                b.push(Instr::CallPrint {
                    fmt: *fmt,
                    slot: layout.value(*value),
                    newline: *newline,
                });
            }
            Stmt::Line { x1, y1, x2, y2 } => {
                b.push(Instr::Line {
                    x1: layout.value(*x1),
                    y1: layout.value(*y1),
                    x2: layout.value(*x2),
                    y2: layout.value(*y2),
                });
            }
            Stmt::Background { color } => {
                b.push(Instr::Background {
                    color: layout.value(*color),
                });
            }
            Stmt::Stroke { color, width } => {
                b.push(Instr::Stroke {
                    color: layout.value(*color),
                    width: layout.value(*width),
                });
            }
        }
    }
}

pub(crate) fn select(program: &LowerProgram) -> Program {
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let layout = FrameLayout::for_func(
            func.local_count(),
            func.array_param_count,
            func.value_count(),
            max_multi_ret_in_stmts(&func.body),
        );
        let mut array_param_slots = BTreeSet::new();
        let param_slots = func
            .params
            .iter()
            .map(|p| match p {
                ParamSlot::Scalar(id) => layout.local(*id),
                ParamSlot::Array(id) => {
                    let s = layout.array_param(*id);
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
        select_stmts(
            &func.body,
            &mut builder,
            &mut hoist,
            &mut index_vars,
            None,
            true,
            Term::Return(None),
        );
        let mut blocks = builder.finish();
        crate::opt::optimize_blocks(&mut blocks);
        funcs.push(Func {
            param_slots,
            array_param_slots,
            f64_slots,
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
    select_stmts(
        &program.stmts,
        &mut main_builder,
        &mut main_hoist,
        &mut main_index_vars,
        None,
        true,
        Term::Exit,
    );
    let mut main_blocks = main_builder.finish();
    crate::opt::optimize_blocks(&mut main_blocks);

    Program {
        enum_tables: program.enum_tables.clone(),
        strings: program.strings.clone(),
        global_count: program.global_count(),
        array_count: program.array_count,
        funcs,
        main_layout,
        main_blocks,
    }
}
