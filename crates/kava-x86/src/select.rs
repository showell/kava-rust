use std::collections::{BTreeMap, BTreeSet};

use kava_lower::{
    ArrayRef, BoundsCheck, Cond, IntValue, LocalId, LoopBoundGuard, LoopConstGuard, LowerArg,
    LowerProgram, Op, OverflowCheck, ParamSlot, Stmt, Var,
};
use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::ir::{Block, BlockId, Func, Instr, Program, Rhs, Term};
use crate::regs::{FrameLayout, FrameSlot, HoistReg};

struct HoistState {
    active: BTreeMap<ArrayRef, (HoistReg, Option<HoistReg>)>,
    used: [bool; 4],
}

impl HoistState {
    fn new() -> Self {
        Self {
            active: BTreeMap::new(),
            used: [false; 4],
        }
    }

    fn alloc_reg(&mut self) -> Option<HoistReg> {
        for reg in HoistReg::ALL {
            if !self.used[reg.index()] {
                self.used[reg.index()] = true;
                return Some(reg);
            }
        }
        None
    }

    fn free_reg(&mut self, reg: HoistReg) {
        self.used[reg.index()] = false;
    }

    fn get(&self, array: ArrayRef) -> (Option<HoistReg>, Option<HoistReg>) {
        match self.active.get(&array).copied() {
            Some((p, l)) => (Some(p), l),
            None => (None, None),
        }
    }
}

struct CfgBuilder {
    blocks: PrimaryMap<BlockId, Block>,
    current: BlockId,
    layout: FrameLayout,
}

impl CfgBuilder {
    fn new(layout: FrameLayout, default_term: Term) -> Self {
        let mut blocks = PrimaryMap::new();
        let entry = blocks.push(Block {
            instrs: Vec::new(),
            term: default_term,
        });
        Self {
            blocks,
            current: entry,
            layout,
        }
    }

    fn new_block(&mut self, default_term: Term) -> BlockId {
        self.blocks.push(Block {
            instrs: Vec::new(),
            term: default_term,
        })
    }

    fn push(&mut self, instr: Instr) {
        self.blocks.get_mut(self.current).instrs.push(instr);
    }

    fn set_term(&mut self, term: Term) {
        self.blocks.get_mut(self.current).term = term;
    }

    fn switch_to(&mut self, block: BlockId) {
        self.current = block;
    }

    fn finish(self) -> PrimaryMap<BlockId, Block> {
        self.blocks
    }
}

fn select_cond(cond: &Cond, layout: FrameLayout) -> (Relation, ScalarType, FrameSlot, FrameSlot) {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => (*rel, *ty, layout.value(*left), layout.value(*right)),
    }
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

#[derive(Copy, Clone)]
enum LoopGuard<'a> {
    ArrayLen(&'a LoopBoundGuard),
    ConstLens(&'a [LoopConstGuard]),
}

fn effective_bounds(
    array: ArrayRef,
    index: IntValue,
    bounds: BoundsCheck,
    guard: Option<LoopGuard<'_>>,
    index_vars: &BTreeMap<IntValue, Var>,
) -> BoundsCheck {
    if bounds == BoundsCheck::Proven {
        return BoundsCheck::Proven;
    }
    match guard {
        Some(LoopGuard::ArrayLen(g)) => {
            if index_vars.get(&index) == Some(&g.index) && g.guarded_arrays.contains(&array) {
                return BoundsCheck::Proven;
            }
        }
        Some(LoopGuard::ConstLens(gs)) => {
            if gs.iter().any(|g| g.array == array) {
                return BoundsCheck::Proven;
            }
        }
        None => {}
    }
    BoundsCheck::Checked
}

#[allow(clippy::too_many_arguments)]
fn select_stmts(
    stmts: &[Stmt],
    b: &mut CfgBuilder,
    hoist: &mut HoistState,
    index_vars: &mut BTreeMap<IntValue, Var>,
    guard: Option<LoopGuard<'_>>,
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
                        b.push(Instr::MovImm64 { bits: *bits });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::LoadVar(Var::Global(g)) => {
                        index_vars.insert(*val, Var::Global(*g));
                        b.push(Instr::LoadGlobal { id: *g });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::LoadVar(Var::Local(l)) => {
                        index_vars.insert(*val, Var::Local(*l));
                        b.push(Instr::LoadSlot {
                            slot: layout.local(*l),
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::Binary {
                        op,
                        ty,
                        left,
                        right,
                        overflow,
                    } => {
                        b.push(Instr::Binary {
                            op: *op,
                            ty: *ty,
                            lhs: layout.value(*left),
                            rhs: Rhs::Slot(layout.value(*right)),
                            overflow: *overflow,
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::F64Binary { op, left, right } => {
                        b.push(Instr::F64Binary {
                            op: *op,
                            lhs: layout.value(*left),
                            rhs: layout.value(*right),
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::F64Negate(v) => {
                        b.push(Instr::F64Negate {
                            val: layout.value(*v),
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::Sqrt(v) => {
                        b.push(Instr::Sqrt {
                            val: layout.value(*v),
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::ToF64 { from, value } => {
                        b.push(Instr::ToF64 {
                            from: *from,
                            val: layout.value(*value),
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::RoundToI64 { rounding, value } => {
                        b.push(Instr::RoundToI64 {
                            rounding: *rounding,
                            val: layout.value(*value),
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::ArrayGet {
                        array,
                        elem_ty,
                        index,
                        bounds,
                    } => {
                        let (hoisted_ptr, hoisted_len) = hoist.get(*array);
                        b.push(Instr::ArrayGet {
                            array: *array,
                            elem_ty: *elem_ty,
                            idx: layout.value(*index),
                            bounds: effective_bounds(*array, *index, *bounds, guard, index_vars),
                            hoisted_ptr,
                            hoisted_len,
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::ArrayLen(array) => {
                        let (_, hoisted_len) = hoist.get(*array);
                        b.push(Instr::ArrayLen {
                            array: *array,
                            hoisted_len,
                        });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::ArrayHandle(array) => {
                        b.push(Instr::ArrayHandle { array: *array });
                        b.push(Instr::StoreSlot { slot: dst });
                    }
                    Op::Call { func, args } => {
                        b.push(Instr::Call {
                            func: *func,
                            arg_slots: select_args(args, layout),
                        });
                        b.push(Instr::StoreSlot { slot: dst });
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
                    bounds: effective_bounds(*array, *index, *bounds, guard, index_vars),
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
                let (rel, ty, lhs, rhs) = select_cond(cond, layout);
                if let ScalarType::Int(it) = ty {
                    if is_pure_select_arm(then_stmts) && is_pure_select_arm(else_stmts) {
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
                            rel,
                            ty: it,
                            lhs,
                            rhs: Rhs::Slot(rhs),
                            then_val: Rhs::Slot(layout.value(*then_result)),
                            else_val: Rhs::Slot(layout.value(*else_result)),
                        });
                        b.push(Instr::StoreSlot {
                            slot: layout.value(*dst),
                        });
                        continue;
                    }
                }
                let then_bb = b.new_block(fallthrough_term.clone());
                let else_bb = b.new_block(fallthrough_term.clone());
                let join_bb = b.new_block(fallthrough_term.clone());
                b.set_term(Term::Branch {
                    rel,
                    ty,
                    lhs,
                    rhs: Rhs::Slot(rhs),
                    then_block: then_bb,
                    else_block: else_bb,
                });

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
                b.push(Instr::LoadSlot {
                    slot: layout.value(*then_result),
                });
                b.push(Instr::StoreSlot {
                    slot: layout.value(*dst),
                });
                b.set_term(Term::Jump(join_bb));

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
                b.push(Instr::LoadSlot {
                    slot: layout.value(*else_result),
                });
                b.push(Instr::StoreSlot {
                    slot: layout.value(*dst),
                });
                b.set_term(Term::Jump(join_bb));

                b.switch_to(join_bb);
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                let (rel, ty, lhs, rhs) = select_cond(cond, layout);
                let then_bb = b.new_block(fallthrough_term.clone());
                let join_bb = b.new_block(fallthrough_term.clone());
                if else_stmts.is_empty() {
                    b.set_term(Term::Branch {
                        rel,
                        ty,
                        lhs,
                        rhs: Rhs::Slot(rhs),
                        then_block: then_bb,
                        else_block: join_bb,
                    });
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
                    b.set_term(Term::Jump(join_bb));
                } else {
                    let else_bb = b.new_block(fallthrough_term.clone());
                    b.set_term(Term::Branch {
                        rel,
                        ty,
                        lhs,
                        rhs: Rhs::Slot(rhs),
                        then_block: then_bb,
                        else_block: else_bb,
                    });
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
                    b.set_term(Term::Jump(join_bb));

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
                    b.set_term(Term::Jump(join_bb));
                }
                b.switch_to(join_bb);
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts,
            } => {
                if allow_versioning && facts.bound_guard.is_none() && !facts.const_guards.is_empty()
                {
                    let fast_pre_bb = b.new_block(fallthrough_term.clone());
                    let fast_cond_bb = b.new_block(fallthrough_term.clone());
                    let fast_body_bb = b.new_block(fallthrough_term.clone());
                    let slow_cond_bb = b.new_block(fallthrough_term.clone());
                    let slow_body_bb = b.new_block(fallthrough_term.clone());
                    let after_bb = b.new_block(fallthrough_term.clone());

                    for (idx, cg) in facts.const_guards.iter().enumerate() {
                        let next_check = if idx + 1 < facts.const_guards.len() {
                            b.new_block(fallthrough_term.clone())
                        } else {
                            fast_pre_bb
                        };
                        b.set_term(Term::BranchArrayLenGeImm {
                            array: cg.array,
                            min_len: cg.min_len,
                            then_block: next_check,
                            else_block: slow_cond_bb,
                        });
                        if next_check != fast_pre_bb {
                            b.switch_to(next_check);
                        }
                    }

                    b.switch_to(fast_pre_bb);
                    let mut fast_saved: Vec<(
                        ArrayRef,
                        Option<(HoistReg, Option<HoistReg>)>,
                        Vec<HoistReg>,
                    )> = Vec::new();
                    if facts.pure_body {
                        for u in &facts.stable_arrays {
                            let guarded = facts.const_guards.iter().any(|g| g.array == u.array);
                            let needs_len = u.needs_len && !guarded;
                            let prev = hoist.active.get(&u.array).copied();
                            let already_ok =
                                matches!(prev, Some((_, len)) if !needs_len || len.is_some());
                            if already_ok {
                                continue;
                            }
                            let mut claimed = Vec::new();
                            let (ptr_reg, load_ptr) = match prev {
                                Some((p, _)) => (p, None),
                                None => match hoist.alloc_reg() {
                                    Some(p) => {
                                        claimed.push(p);
                                        (p, Some(p))
                                    }
                                    None => break,
                                },
                            };
                            let (len_reg, load_len) = if needs_len {
                                match prev.and_then(|(_, l)| l) {
                                    Some(l) => (Some(l), None),
                                    None => match hoist.alloc_reg() {
                                        Some(l) => {
                                            claimed.push(l);
                                            (Some(l), Some(l))
                                        }
                                        None => (None, None),
                                    },
                                }
                            } else {
                                (prev.and_then(|(_, l)| l), None)
                            };
                            if load_ptr.is_some() || load_len.is_some() {
                                b.push(Instr::HoistArray {
                                    array: u.array,
                                    ptr_reg: load_ptr,
                                    len_reg: load_len,
                                });
                                fast_saved.push((u.array, prev, claimed));
                                hoist.active.insert(u.array, (ptr_reg, len_reg));
                            }
                        }
                    }
                    b.set_term(Term::Jump(fast_cond_bb));

                    let const_guard = Some(LoopGuard::ConstLens(&facts.const_guards));
                    b.switch_to(fast_cond_bb);
                    select_stmts(
                        cond_stmts,
                        b,
                        hoist,
                        index_vars,
                        const_guard,
                        false,
                        fallthrough_term.clone(),
                    );
                    let (rel, ty, lhs, rhs) = select_cond(cond, layout);
                    b.set_term(Term::Branch {
                        rel,
                        ty,
                        lhs,
                        rhs: Rhs::Slot(rhs),
                        then_block: fast_body_bb,
                        else_block: after_bb,
                    });

                    b.switch_to(fast_body_bb);
                    select_stmts(
                        body,
                        b,
                        hoist,
                        index_vars,
                        const_guard,
                        false,
                        fallthrough_term.clone(),
                    );
                    b.set_term(Term::Jump(fast_cond_bb));

                    for (arr, prev, claimed) in fast_saved.into_iter().rev() {
                        for r in claimed {
                            hoist.free_reg(r);
                        }
                        match prev {
                            Some(p) => {
                                hoist.active.insert(arr, p);
                            }
                            None => {
                                hoist.active.remove(&arr);
                            }
                        }
                    }

                    b.switch_to(slow_cond_bb);
                    select_stmts(
                        cond_stmts,
                        b,
                        hoist,
                        index_vars,
                        guard,
                        false,
                        fallthrough_term.clone(),
                    );
                    let (rel, ty, lhs, rhs) = select_cond(cond, layout);
                    b.set_term(Term::Branch {
                        rel,
                        ty,
                        lhs,
                        rhs: Rhs::Slot(rhs),
                        then_block: slow_body_bb,
                        else_block: after_bb,
                    });

                    b.switch_to(slow_body_bb);
                    select_stmts(
                        body,
                        b,
                        hoist,
                        index_vars,
                        guard,
                        false,
                        fallthrough_term.clone(),
                    );
                    b.set_term(Term::Jump(slow_cond_bb));

                    b.switch_to(after_bb);
                    continue;
                }
                let mut saved: Vec<(ArrayRef, Option<(HoistReg, Option<HoistReg>)>, Vec<HoistReg>)> =
                    Vec::new();
                if facts.pure_body {
                    for u in &facts.stable_arrays {
                        let prev = hoist.active.get(&u.array).copied();
                        let already_ok =
                            matches!(prev, Some((_, len)) if !u.needs_len || len.is_some());
                        if already_ok {
                            continue;
                        }
                        let mut claimed = Vec::new();
                        let (ptr_reg, load_ptr) = match prev {
                            Some((p, _)) => (p, None),
                            None => match hoist.alloc_reg() {
                                Some(p) => {
                                    claimed.push(p);
                                    (p, Some(p))
                                }
                                None => break,
                            },
                        };
                        let (len_reg, load_len) = if u.needs_len {
                            match prev.and_then(|(_, l)| l) {
                                Some(l) => (Some(l), None),
                                None => match hoist.alloc_reg() {
                                    Some(l) => {
                                        claimed.push(l);
                                        (Some(l), Some(l))
                                    }
                                    None => {
                                        // Still hoist `ptr_reg` if we got one, leaving `len` on header.
                                        (None, None)
                                    }
                                },
                            }
                        } else {
                            (prev.and_then(|(_, l)| l), None)
                        };
                        if load_ptr.is_some() || load_len.is_some() {
                            b.push(Instr::HoistArray {
                                array: u.array,
                                ptr_reg: load_ptr,
                                len_reg: load_len,
                            });
                            saved.push((u.array, prev, claimed));
                            hoist.active.insert(u.array, (ptr_reg, len_reg));
                        }
                    }
                }
                if allow_versioning {
                    if let Some(bg) = &facts.bound_guard {
                        let fast_cond_bb = b.new_block(fallthrough_term.clone());
                        let fast_body_bb = b.new_block(fallthrough_term.clone());
                        let slow_cond_bb = b.new_block(fallthrough_term.clone());
                        let slow_body_bb = b.new_block(fallthrough_term.clone());
                        let after_bb = b.new_block(fallthrough_term.clone());

                        for (idx, &other) in bg.guarded_arrays.iter().enumerate() {
                            let next_check = if idx + 1 < bg.guarded_arrays.len() {
                                b.new_block(fallthrough_term.clone())
                            } else {
                                fast_cond_bb
                            };
                            b.set_term(Term::BranchArrayLenGe {
                                other,
                                limit: bg.limit,
                                then_block: next_check,
                                else_block: slow_cond_bb,
                            });
                            if next_check != fast_cond_bb {
                                b.switch_to(next_check);
                            }
                        }

                        b.switch_to(fast_cond_bb);
                        select_stmts(
                            cond_stmts,
                            b,
                            hoist,
                            index_vars,
                            Some(LoopGuard::ArrayLen(bg)),
                            false,
                            fallthrough_term.clone(),
                        );
                        let (rel, ty, lhs, rhs) = select_cond(cond, layout);
                        b.set_term(Term::Branch {
                            rel,
                            ty,
                            lhs,
                            rhs: Rhs::Slot(rhs),
                            then_block: fast_body_bb,
                            else_block: after_bb,
                        });

                        b.switch_to(fast_body_bb);
                        select_stmts(
                            body,
                            b,
                            hoist,
                            index_vars,
                            Some(LoopGuard::ArrayLen(bg)),
                            false,
                            fallthrough_term.clone(),
                        );
                        b.set_term(Term::Jump(fast_cond_bb));

                        b.switch_to(slow_cond_bb);
                        select_stmts(
                            cond_stmts,
                            b,
                            hoist,
                            index_vars,
                            guard,
                            false,
                            fallthrough_term.clone(),
                        );
                        let (rel, ty, lhs, rhs) = select_cond(cond, layout);
                        b.set_term(Term::Branch {
                            rel,
                            ty,
                            lhs,
                            rhs: Rhs::Slot(rhs),
                            then_block: slow_body_bb,
                            else_block: after_bb,
                        });

                        b.switch_to(slow_body_bb);
                        select_stmts(
                            body,
                            b,
                            hoist,
                            index_vars,
                            guard,
                            false,
                            fallthrough_term.clone(),
                        );
                        b.set_term(Term::Jump(slow_cond_bb));

                        for (arr, prev, claimed) in saved.into_iter().rev() {
                            for r in claimed {
                                hoist.free_reg(r);
                            }
                            match prev {
                                Some(p) => {
                                    hoist.active.insert(arr, p);
                                }
                                None => {
                                    hoist.active.remove(&arr);
                                }
                            }
                        }
                        b.switch_to(after_bb);
                        continue;
                    }
                }
                let cond_bb = b.new_block(fallthrough_term.clone());
                let body_bb = b.new_block(fallthrough_term.clone());
                let after_bb = b.new_block(fallthrough_term.clone());
                b.set_term(Term::Jump(cond_bb));

                b.switch_to(cond_bb);
                select_stmts(
                    cond_stmts,
                    b,
                    hoist,
                    index_vars,
                    guard,
                    allow_versioning,
                    fallthrough_term.clone(),
                );
                let (rel, ty, lhs, rhs) = select_cond(cond, layout);
                b.set_term(Term::Branch {
                    rel,
                    ty,
                    lhs,
                    rhs: Rhs::Slot(rhs),
                    then_block: body_bb,
                    else_block: after_bb,
                });

                b.switch_to(body_bb);
                select_stmts(
                    body,
                    b,
                    hoist,
                    index_vars,
                    guard,
                    allow_versioning,
                    fallthrough_term.clone(),
                );
                b.set_term(Term::Jump(cond_bb));

                for (arr, prev, claimed) in saved.into_iter().rev() {
                    for r in claimed {
                        hoist.free_reg(r);
                    }
                    match prev {
                        Some(p) => {
                            hoist.active.insert(arr, p);
                        }
                        None => {
                            hoist.active.remove(&arr);
                        }
                    }
                }
                b.switch_to(after_bb);
            }
            Stmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                b.push(Instr::Expect {
                    rel: *rel,
                    ty: *ty,
                    lhs: layout.value(*left),
                    rhs: layout.value(*right),
                    line: *line,
                    column: *column,
                });
            }
            Stmt::StoreVar(Var::Global(g), val) => {
                index_vars.retain(|_, var| *var != Var::Global(*g));
                b.push(Instr::LoadSlot {
                    slot: layout.value(*val),
                });
                b.push(Instr::StoreGlobal { id: *g });
            }
            Stmt::StoreVar(Var::Local(l), val) => {
                index_vars.retain(|_, var| *var != Var::Local(*l));
                b.push(Instr::LoadSlot {
                    slot: layout.value(*val),
                });
                b.push(Instr::StoreSlot {
                    slot: layout.local(*l),
                });
            }
            Stmt::Return(val) => {
                b.set_term(Term::Return(val.map(|v| layout.value(v))));
                // Any subsequent unreachable statements land in a detached block.
                let dead = b.new_block(fallthrough_term.clone());
                b.switch_to(dead);
            }
            Stmt::CallVoid { func, args } => {
                b.push(Instr::Call {
                    func: *func,
                    arg_slots: select_args(args, layout),
                });
            }
            Stmt::Print { ty, value, newline } => {
                b.push(Instr::CallPrint {
                    ty: *ty,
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
        );
        let param_slots = func
            .params
            .iter()
            .map(|p| match p {
                ParamSlot::Scalar(id) => layout.local(*id),
                ParamSlot::Array(id) => layout.array_param(*id),
            })
            .collect();
        let mut builder = CfgBuilder::new(layout, Term::Return(None));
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
        let mut f64_slots = BTreeSet::new();
        for (i, ty) in func.local_types.iter().enumerate() {
            if ty.is_f64() {
                f64_slots.insert(layout.local(LocalId::from_index(i)));
            }
        }
        for (i, ty) in func.value_types.iter().enumerate() {
            if ty.is_f64() {
                f64_slots.insert(layout.value(IntValue::from_index(i)));
            }
        }
        let mut blocks = builder.finish();
        crate::opt::optimize_blocks(&mut blocks);
        funcs.push(Func {
            param_slots,
            f64_slots,
            arr_base_slot: layout.arr_base_slot(),
            frame_bytes: layout.frame_bytes(),
            blocks,
        });
    }

    let main_layout = FrameLayout::for_main(program.main_value_count());
    let mut main_builder = CfgBuilder::new(main_layout, Term::Exit);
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
        global_count: program.global_count(),
        array_count: program.array_count,
        funcs,
        main_frame_bytes: main_layout.frame_bytes(),
        main_blocks,
    }
}
