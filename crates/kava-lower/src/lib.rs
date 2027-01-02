#![deny(dead_code, unused, unreachable_patterns)]

mod array_analysis;
mod arrays;
mod cond;
mod const_eval;
mod const_eval_ops;
mod facts;
mod fold;
mod fold_select;
mod inline;
mod inline_main;
mod inline_remap;
mod ir;
mod layout;
mod lower_expr;
mod prune;
mod range;
mod verify;

#[cfg(test)]
mod arrays_tests;
#[cfg(test)]
mod const_eval_tests;
#[cfg(test)]
mod fold_tests;
#[cfg(test)]
mod inline_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod verify_tests;

pub use const_eval_ops::Refusal;
pub use facts::{LoopArrayUse, LoopBoundGuard, LoopConstGuard, LoopFacts, LoopGuard};
pub use ir::{
    visit_stmts, BoundsCheck, Cond, LowerArg, LowerFunc, LowerProgram, Op, OverflowCheck, Stmt,
    ToStringFmt, ValueFmt, ValueId,
};
pub use verify::verify;
pub use kava_check::{
    ArrayGlobalId, ArrayParamId, ArrayRef, FuncId, GlobalId, LocalId, ParamSlot, Var,
};
use std::collections::BTreeMap;

use kava_check::{
    CheckedProgram, EnumDef, EnumId, MatchBindId, PrintableType, RecordDef, Stmt as CheckedStmt,
};
use kava_vocab::{BinOp, FailKind, Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::cond::lower_cond;
use crate::layout::{build_layouts, leaf_scalar_types, EnumLayout, RecordLayout};
use crate::lower_expr::lower_args;
pub(crate) use crate::lower_expr::{lower_expr, lower_val};

#[derive(Default)]
pub(crate) struct StringPool {
    strings: Vec<String>,
    intern: BTreeMap<String, u32>,
}

impl StringPool {
    pub(crate) fn intern(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.intern.get(s) {
            return id;
        }
        let id = u32::try_from(self.strings.len()).expect("string count fits u32");
        self.strings.push(s.to_owned());
        self.intern.insert(s.to_owned(), id);
        id
    }
}

fn lower_value_fmt(ty: PrintableType, ctx: &mut LowerCtx<'_, '_>) -> ValueFmt {
    match ty {
        PrintableType::Scalar(s) => ValueFmt::Scalar(s),
        PrintableType::Bool => ValueFmt::Enum(ctx.bool_enum_table()),
        PrintableType::Enum(id) => {
            ValueFmt::Enum(u32::try_from(id.index()).expect("enum id fits u32"))
        }
        PrintableType::String => ValueFmt::String,
    }
}

pub(crate) struct LowerTables<'a> {
    pub(crate) records: &'a [RecordDef],
    pub(crate) enums: &'a [EnumDef],
    pub(crate) layouts: &'a [RecordLayout],
    pub(crate) enum_layouts: &'a [EnumLayout],
    global_slots: &'a [Vec<GlobalId>],
    local_slots: &'a [Vec<LocalId>],
    array_global_slots: &'a [Vec<ArrayGlobalId>],
    array_param_slots: &'a [Vec<ArrayParamId>],
}

impl LowerTables<'_> {
    pub(crate) fn var_slots(&self, var: Var) -> Vec<Var> {
        match var {
            Var::Global(g) => self.global_slots[g.index()]
                .iter()
                .map(|&id| Var::Global(id))
                .collect(),
            Var::Local(l) => self.local_slots[l.index()]
                .iter()
                .map(|&id| Var::Local(id))
                .collect(),
        }
    }

    pub(crate) fn array_slots(&self, array: ArrayRef) -> Vec<ArrayRef> {
        match array {
            ArrayRef::Global(g) => self.array_global_slots[g.index()]
                .iter()
                .map(|&id| ArrayRef::Global(id))
                .collect(),
            ArrayRef::Param(p) => self.array_param_slots[p.index()]
                .iter()
                .map(|&id| ArrayRef::Param(id))
                .collect(),
        }
    }
}

pub(crate) enum VarFrame<'a> {
    Global(&'a mut Vec<ScalarType>),
    Local(&'a mut Vec<ScalarType>),
}

pub(crate) struct EqHelpers {
    pub(crate) base_func_id: usize,
    pub(crate) map: BTreeMap<EnumId, FuncId>,
    pub(crate) funcs: Vec<LowerFunc>,
}

impl VarFrame<'_> {
    pub(crate) fn global_count(&self) -> usize {
        match self {
            VarFrame::Global(v) => v.len(),
            VarFrame::Local(_) => 0,
        }
    }

    pub(crate) fn mint(&mut self, ty: ScalarType) -> Var {
        match self {
            VarFrame::Global(v) => {
                let id = GlobalId::from_index(v.len());
                v.push(ty);
                Var::Global(id)
            }
            VarFrame::Local(v) => {
                let id = LocalId::from_index(v.len());
                v.push(ty);
                Var::Local(id)
            }
        }
    }
}

pub(crate) struct LowerCtx<'a, 'b> {
    pub(crate) tables: &'a LowerTables<'a>,
    pub(crate) strings: &'b mut StringPool,
    pub(crate) enum_tables: &'b mut Vec<Vec<String>>,
    pub(crate) bool_fmt_idx: &'b mut Option<u32>,
    pub(crate) eq_helpers: &'b mut EqHelpers,
    pub(crate) frame: VarFrame<'b>,
    pub(crate) values: &'b mut PrimaryMap<ValueId, ScalarType>,
    pub(crate) for_step: Option<(Var, IntegerType)>,
    pub(crate) local_array_clears: &'a [(ArrayGlobalId, ScalarType)],
    pub(crate) match_binds: BTreeMap<MatchBindId, Vec<ValueId>>,
}

impl LowerCtx<'_, '_> {
    pub(crate) fn bool_enum_table(&mut self) -> u32 {
        if let Some(idx) = *self.bool_fmt_idx {
            return idx;
        }
        let idx = u32::try_from(self.enum_tables.len()).expect("enum table count fits u32");
        self.enum_tables
            .push(vec!["false".to_owned(), "true".to_owned()]);
        *self.bool_fmt_idx = Some(idx);
        idx
    }
}

fn emit_for_step(idx_var: Var, ty: IntegerType, ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) {
    let scalar_ty = ScalarType::Int(ty);
    let cur_step = ctx.values.push(scalar_ty);
    out.push(Stmt::Def(cur_step, Op::LoadVar(idx_var)));
    let one_step = ctx.values.push(scalar_ty);
    out.push(Stmt::Def(one_step, Op::ConstBits(1)));
    let next_step = ctx.values.push(scalar_ty);
    out.push(Stmt::Def(
        next_step,
        Op::Binary {
            op: BinOp::Add,
            ty,
            left: cur_step,
            right: one_step,
            // Guard `index < end` guarantees `index + 1 <= end <= ty::MAX`.
            overflow: OverflowCheck::Proven,
        },
    ));
    out.push(Stmt::StoreVar(idx_var, next_step));
}

/// Lowers large exhaustive `match` statements (`> 8` variants) as a balanced
/// binary decision tree on `scrut_tag < pivot`, keeping nesting depth at
/// `ceil(log2(N)) <= 8` for 256-variant enums while staying 100% exhaustive.
fn lower_match_tree(
    scrut_tag: ValueId,
    base_tag: usize,
    mut arms: Vec<Vec<Stmt>>,
    values: &mut PrimaryMap<ValueId, ScalarType>,
) -> Vec<Stmt> {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    if arms.len() <= 1 {
        return arms.pop().unwrap_or_default();
    }
    if arms.len() == 2 {
        let else_stmts = arms.pop().unwrap_or_default();
        let then_stmts = arms.pop().unwrap_or_default();
        let tag_val = values.push(u8_ty);
        return vec![
            Stmt::Def(tag_val, Op::ConstBits(base_tag as u64)),
            Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: scrut_tag,
                    right: tag_val,
                },
                then_stmts,
                else_stmts,
            },
        ];
    }
    let mid = arms.len() / 2;
    let right_arms = arms.split_off(mid);
    let pivot = base_tag + mid;
    let pivot_val = values.push(u8_ty);
    let then_stmts = lower_match_tree(scrut_tag, base_tag, arms, values);
    let else_stmts = lower_match_tree(scrut_tag, pivot, right_arms, values);
    vec![
        Stmt::Def(pivot_val, Op::ConstBits(pivot as u64)),
        Stmt::IfStmt {
            cond: Cond::Compare {
                rel: Relation::Less,
                ty: u8_ty,
                left: scrut_tag,
                right: pivot_val,
            },
            then_stmts,
            else_stmts,
        },
    ]
}

pub(crate) fn emit_match_dispatch(
    scrut_tag: ValueId,
    mut lowered_arms: Vec<Vec<Stmt>>,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    if lowered_arms.len() > 8 {
        out.extend(lower_match_tree(scrut_tag, 0, lowered_arms, values));
    } else if let Some(mut cur_else) = lowered_arms.pop() {
        for (tag, arm_body) in lowered_arms.into_iter().enumerate().rev() {
            let tag_val = values.push(u8_ty);
            let check_stmt = Stmt::Def(tag_val, Op::ConstBits(tag as u64));
            let if_stmt = Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: scrut_tag,
                    right: tag_val,
                },
                then_stmts: arm_body,
                else_stmts: cur_else,
            };
            cur_else = vec![check_stmt, if_stmt];
        }
        out.extend(cur_else);
    }
}

fn lower_stmts(stmts_in: &[CheckedStmt], ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) {
    for stmt in stmts_in {
        match stmt {
            CheckedStmt::Bind(var, expr) | CheckedStmt::Assign(var, expr) => {
                let vals = lower_expr(expr, ctx, out);
                let slots = ctx.tables.var_slots(*var);
                assert_eq!(vals.len(), slots.len());
                for (slot, val) in slots.into_iter().zip(vals) {
                    out.push(Stmt::StoreVar(slot, val));
                }
            }
            CheckedStmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                let slots = ctx.tables.array_slots(ArrayRef::Global(*id));
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(slots.len(), leaf_tys.len());
                let mut columns: Vec<Vec<ValueId>> = (0..leaf_tys.len())
                    .map(|_| Vec::with_capacity(elements.len()))
                    .collect();
                for e in elements {
                    let vals = lower_expr(e, ctx, out);
                    assert_eq!(vals.len(), leaf_tys.len());
                    for (col, val) in columns.iter_mut().zip(vals) {
                        col.push(val);
                    }
                }
                if matches!(ctx.frame, VarFrame::Local(_)) {
                    for (&slot, &sty) in slots.iter().zip(&leaf_tys) {
                        out.push(Stmt::ArrayClear {
                            array: slot,
                            elem_ty: sty,
                        });
                    }
                    for elem_i in 0..elements.len() {
                        for ((&slot, &sty), col) in
                            slots.iter().zip(&leaf_tys).zip(&columns)
                        {
                            out.push(Stmt::ArrayPush {
                                array: slot,
                                elem_ty: sty,
                                value: col[elem_i],
                            });
                        }
                    }
                } else {
                    for ((slot, sty), col_elems) in slots.into_iter().zip(leaf_tys).zip(columns) {
                        let ArrayRef::Global(gid) = slot else {
                            unreachable!("InitArray only targets global arrays");
                        };
                        out.push(Stmt::InitArray {
                            id: gid,
                            elem_ty: sty,
                            elements: col_elems,
                        });
                    }
                }
            }
            CheckedStmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
            } => {
                let idx = lower_val(index, ctx, out);
                let vals = lower_expr(value, ctx, out);
                let slots = ctx.tables.array_slots(*array);
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(vals.len(), slots.len());
                assert_eq!(vals.len(), leaf_tys.len());
                for (col_i, ((slot, sty), val)) in
                    slots.into_iter().zip(leaf_tys).zip(vals).enumerate()
                {
                    out.push(Stmt::ArraySet {
                        array: slot,
                        elem_ty: sty,
                        index: idx,
                        value: val,
                        bounds: if col_i == 0 {
                            BoundsCheck::Checked
                        } else {
                            BoundsCheck::Proven
                        },
                    });
                }
            }
            CheckedStmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                let vals = lower_expr(value, ctx, out);
                let slots = ctx.tables.array_slots(*array);
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(vals.len(), slots.len());
                assert_eq!(vals.len(), leaf_tys.len());
                for ((slot, sty), val) in slots.into_iter().zip(leaf_tys).zip(vals) {
                    out.push(Stmt::ArrayPush {
                        array: slot,
                        elem_ty: sty,
                        value: val,
                    });
                }
            }
            CheckedStmt::ArrayPop { array, elem_ty } => {
                let slots = ctx.tables.array_slots(*array);
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(slots.len(), leaf_tys.len());
                for (col_i, (slot, sty)) in slots.into_iter().zip(leaf_tys).enumerate() {
                    out.push(Stmt::ArrayPop {
                        array: slot,
                        elem_ty: sty,
                        bounds: if col_i == 0 {
                            BoundsCheck::Checked
                        } else {
                            BoundsCheck::Proven
                        },
                    });
                }
            }
            CheckedStmt::ArrayClear { array, elem_ty } => {
                let slots = ctx.tables.array_slots(*array);
                let leaf_tys =
                    leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
                assert_eq!(slots.len(), leaf_tys.len());
                for (slot, sty) in slots.into_iter().zip(leaf_tys) {
                    out.push(Stmt::ArrayClear {
                        array: slot,
                        elem_ty: sty,
                    });
                }
            }
            CheckedStmt::While { cond, body } => {
                let mut cond_stmts = Vec::new();
                let lowered_cond = lower_cond(cond, ctx, &mut cond_stmts);
                let mut lowered_body = Vec::new();
                let prev_step = ctx.for_step.take();
                lower_stmts(body, ctx, &mut lowered_body);
                ctx.for_step = prev_step;
                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    facts: LoopFacts::empty(),
                });
            }
            CheckedStmt::ForRange {
                index,
                ty,
                lo,
                hi,
                body,
            } => {
                let scalar_ty = ScalarType::Int(*ty);
                let idx_var = ctx.tables.var_slots(*index)[0];
                let end = ctx.frame.mint(scalar_ty);
                let lo_val = lower_val(lo, ctx, out);
                out.push(Stmt::StoreVar(idx_var, lo_val));
                let hi_val = lower_val(hi, ctx, out);
                out.push(Stmt::StoreVar(end, hi_val));

                let mut cond_stmts = Vec::new();
                let cur_cond = ctx.values.push(scalar_ty);
                cond_stmts.push(Stmt::Def(cur_cond, Op::LoadVar(idx_var)));
                let end_cond = ctx.values.push(scalar_ty);
                cond_stmts.push(Stmt::Def(end_cond, Op::LoadVar(end)));
                let lowered_cond = Cond::Compare {
                    rel: Relation::Less,
                    ty: scalar_ty,
                    left: cur_cond,
                    right: end_cond,
                };

                let mut lowered_body = Vec::new();
                let prev_step = ctx.for_step.replace((idx_var, *ty));
                lower_stmts(body, ctx, &mut lowered_body);
                ctx.for_step = prev_step;
                emit_for_step(idx_var, *ty, ctx, &mut lowered_body);

                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    facts: LoopFacts::empty(),
                });
            }
            CheckedStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let lowered_cond = lower_cond(cond, ctx, out);
                let mut then_stmts = Vec::new();
                lower_stmts(then_body, ctx, &mut then_stmts);
                let mut else_stmts = Vec::new();
                lower_stmts(else_body, ctx, &mut else_stmts);
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
                });
            }
            CheckedStmt::Match {
                enum_id,
                scrutinee,
                arms,
            } => {
                let scrut_vals = lower_expr(scrutinee, ctx, out);
                let scrut_tag = scrut_vals[0];
                let enum_layout = &ctx.tables.enum_layouts[enum_id.index()];
                let mut lowered_arms: Vec<Vec<Stmt>> = Vec::with_capacity(arms.len());
                for (tag, arm) in arms.iter().enumerate() {
                    let mut body = Vec::new();
                    let field_slots = &enum_layout.variant_field_slots[tag];
                    assert_eq!(arm.bindings.len(), field_slots.len());
                    for (&binding_opt, slots) in arm.bindings.iter().zip(field_slots) {
                        if let Some(binding_var) = binding_opt {
                            let var_slots = ctx.tables.var_slots(binding_var);
                            assert_eq!(var_slots.len(), slots.len());
                            for (vslot, &enum_slot) in var_slots.into_iter().zip(slots) {
                                body.push(Stmt::StoreVar(vslot, scrut_vals[enum_slot]));
                            }
                        }
                    }
                    lower_stmts(&arm.body, ctx, &mut body);
                    lowered_arms.push(body);
                }
                emit_match_dispatch(scrut_tag, lowered_arms, ctx.values, out);
            }
            CheckedStmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                let l = lower_val(left, ctx, out);
                let r = lower_val(right, ctx, out);
                let fmt = lower_value_fmt(*ty, ctx);
                out.push(Stmt::Expect {
                    rel: *rel,
                    fmt,
                    left: l,
                    right: r,
                    line: *line,
                    column: *column,
                });
            }
            CheckedStmt::Ensure {
                cond,
                msg,
                line,
                column,
            } => {
                let lowered_cond = lower_cond(cond, ctx, out);
                let mut fail_stmts = Vec::new();
                let m = lower_val(msg, ctx, &mut fail_stmts);
                fail_stmts.push(Stmt::Fail {
                    kind: FailKind::Ensure,
                    msg: m,
                    line: *line,
                    column: *column,
                });
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts: Vec::new(),
                    else_stmts: fail_stmts,
                });
            }
            CheckedStmt::Fail { msg, line, column } => {
                let m = lower_val(msg, ctx, out);
                out.push(Stmt::Fail {
                    kind: FailKind::Fail,
                    msg: m,
                    line: *line,
                    column: *column,
                });
            }
            CheckedStmt::Return(expr) => {
                let vals = match expr {
                    Some(e) => lower_expr(e, ctx, out),
                    None => Vec::new(),
                };
                for &(gid, sty) in ctx.local_array_clears {
                    out.push(Stmt::ArrayClear {
                        array: ArrayRef::Global(gid),
                        elem_ty: sty,
                    });
                }
                out.push(Stmt::Return(vals));
            }
            CheckedStmt::Break => out.push(Stmt::Break),
            CheckedStmt::Continue => {
                if let Some((idx_var, ty)) = ctx.for_step {
                    emit_for_step(idx_var, ty, ctx, out);
                }
                out.push(Stmt::Continue);
            }
            CheckedStmt::CallVoid { func, args } => {
                let lowered_args = lower_args(args, ctx, out);
                out.push(Stmt::CallVoid {
                    func: *func,
                    args: lowered_args,
                });
            }
            CheckedStmt::Print { ty, value, newline } => {
                let fmt = lower_value_fmt(*ty, ctx);
                let lowered_val = lower_val(value, ctx, out);
                out.push(Stmt::Print {
                    fmt,
                    value: lowered_val,
                    newline: *newline,
                });
            }
            CheckedStmt::Line { x1, y1, x2, y2 } => {
                let x1 = lower_val(x1, ctx, out);
                let y1 = lower_val(y1, ctx, out);
                let x2 = lower_val(x2, ctx, out);
                let y2 = lower_val(y2, ctx, out);
                out.push(Stmt::Line { x1, y1, x2, y2 });
            }
            CheckedStmt::WriteBin { kind, value } => {
                let value = lower_val(value, ctx, out);
                out.push(Stmt::WriteBin { kind: *kind, value });
            }
            CheckedStmt::WriteFlush => out.push(Stmt::WriteFlush),
        }
    }
}

pub fn run(program: &CheckedProgram) -> Result<LowerProgram, Refusal> {
    let mut enum_tables: Vec<Vec<String>> = program
        .enums
        .iter()
        .map(|def| {
            def.variants
                .iter()
                .map(|v| format!("{}.{}", def.name, v.name))
                .collect()
        })
        .collect();
    let mut bool_fmt_idx: Option<u32> = None;
    let (layouts, enum_layouts) = build_layouts(&program.records, &program.enums);

    let mut global_types: Vec<ScalarType> = Vec::new();
    let mut global_slots: Vec<Vec<GlobalId>> = Vec::with_capacity(program.global_types.len());
    for &ty in &program.global_types {
        let leaf_tys = leaf_scalar_types(ty, &layouts, &enum_layouts);
        let mut slots = Vec::with_capacity(leaf_tys.len());
        for sty in leaf_tys {
            let id = GlobalId::from_index(global_types.len());
            global_types.push(sty);
            slots.push(id);
        }
        global_slots.push(slots);
    }

    let mut array_count: usize = 0;
    let mut array_global_slots: Vec<Vec<ArrayGlobalId>> =
        Vec::with_capacity(program.array_elem_types.len());
    for &ty in &program.array_elem_types {
        let leaf_count = leaf_scalar_types(ty, &layouts, &enum_layouts).len();
        let mut slots = Vec::with_capacity(leaf_count);
        for _ in 0..leaf_count {
            slots.push(ArrayGlobalId::from_index(array_count));
            array_count += 1;
        }
        array_global_slots.push(slots);
    }

    let mut strings = StringPool::default();
    let mut eq_helpers = EqHelpers {
        base_func_id: program.funcs.len(),
        map: BTreeMap::new(),
        funcs: Vec::new(),
    };
    let mut funcs = Vec::with_capacity(program.funcs.len());
    let mut func_array_param_slots: Vec<Vec<Vec<ArrayParamId>>> =
        Vec::with_capacity(program.funcs.len());
    let mut all_func_local_inits: Vec<(ArrayGlobalId, ScalarType)> = Vec::new();
    for func in &program.funcs {
        let mut local_types: Vec<ScalarType> = Vec::new();
        let mut local_slots: Vec<Vec<LocalId>> = Vec::with_capacity(func.local_types.len());
        for &ty in &func.local_types {
            let leaf_tys = leaf_scalar_types(ty, &layouts, &enum_layouts);
            let mut slots = Vec::with_capacity(leaf_tys.len());
            for sty in leaf_tys {
                let id = LocalId::from_index(local_types.len());
                local_types.push(sty);
                slots.push(id);
            }
            local_slots.push(slots);
        }
        let mut array_param_count: usize = 0;
        let mut array_param_slots: Vec<Vec<ArrayParamId>> =
            Vec::with_capacity(func.array_param_types.len());
        for &ty in &func.array_param_types {
            let leaf_count = leaf_scalar_types(ty, &layouts, &enum_layouts).len();
            let mut slots = Vec::with_capacity(leaf_count);
            for _ in 0..leaf_count {
                slots.push(ArrayParamId::from_index(array_param_count));
                array_param_count += 1;
            }
            array_param_slots.push(slots);
        }
        let mut params = Vec::new();
        for &p in &func.params {
            match p {
                ParamSlot::Scalar(lid) => {
                    for &slot in &local_slots[lid.index()] {
                        params.push(ParamSlot::Scalar(slot));
                    }
                }
                ParamSlot::Array(aid) => {
                    for &slot in &array_param_slots[aid.index()] {
                        params.push(ParamSlot::Array(slot));
                    }
                }
            }
        }
        let ret_tys = match func.ret_ty {
            Some(ty) => leaf_scalar_types(ty, &layouts, &enum_layouts),
            None => Vec::new(),
        };
        let tables = LowerTables {
            records: &program.records,
            enums: &program.enums,
            layouts: &layouts,
            enum_layouts: &enum_layouts,
            global_slots: &global_slots,
            local_slots: &local_slots,
            array_global_slots: &array_global_slots,
            array_param_slots: &array_param_slots,
        };
        let mut func_local_clears: Vec<(ArrayGlobalId, ScalarType)> = Vec::new();
        for &(aid, elem_ty) in &func.local_arrays {
            let slots = &array_global_slots[aid.index()];
            let leaf_tys = leaf_scalar_types(elem_ty, &layouts, &enum_layouts);
            assert_eq!(slots.len(), leaf_tys.len());
            for (&gid, sty) in slots.iter().zip(leaf_tys) {
                func_local_clears.push((gid, sty));
            }
        }
        all_func_local_inits.extend_from_slice(&func_local_clears);
        let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
        let mut body = Vec::new();
        {
            let mut ctx = LowerCtx {
                tables: &tables,
                strings: &mut strings,
                enum_tables: &mut enum_tables,
                bool_fmt_idx: &mut bool_fmt_idx,
                eq_helpers: &mut eq_helpers,
                frame: VarFrame::Local(&mut local_types),
                values: &mut values,
                for_step: None,
                local_array_clears: &func_local_clears,
                match_binds: BTreeMap::new(),
            };
            lower_stmts(&func.body, &mut ctx, &mut body);
        }
        if func.ret_ty.is_none()
            && !func_local_clears.is_empty()
            && !matches!(body.last(), Some(Stmt::Return(_) | Stmt::Fail { .. }))
        {
            for &(gid, sty) in &func_local_clears {
                body.push(Stmt::ArrayClear {
                    array: ArrayRef::Global(gid),
                    elem_ty: sty,
                });
            }
        }
        funcs.push(LowerFunc {
            params,
            local_types,
            array_param_count,
            ret_tys,
            value_types: values.iter().map(|(_, &ty)| ty).collect(),
            body,
        });
        func_array_param_slots.push(array_param_slots);
    }

    let main_tables = LowerTables {
        records: &program.records,
        enums: &program.enums,
        layouts: &layouts,
        enum_layouts: &enum_layouts,
        global_slots: &global_slots,
        local_slots: &[],
        array_global_slots: &array_global_slots,
        array_param_slots: &[],
    };
    let mut main_values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
    let mut stmts = Vec::new();
    let mut is_func_local_array = vec![false; array_count];
    for &(gid, sty) in &all_func_local_inits {
        is_func_local_array[gid.index()] = true;
        stmts.push(Stmt::InitArray {
            id: gid,
            elem_ty: sty,
            elements: Vec::new(),
        });
    }
    let prefix_inits_end = stmts.len();
    let mut top_spans: Vec<const_eval::TopStmtSpan> = Vec::with_capacity(program.stmts.len());
    {
        let mut ctx = LowerCtx {
            tables: &main_tables,
            strings: &mut strings,
            enum_tables: &mut enum_tables,
            bool_fmt_idx: &mut bool_fmt_idx,
            eq_helpers: &mut eq_helpers,
            frame: VarFrame::Global(&mut global_types),
            values: &mut main_values,
            for_step: None,
            local_array_clears: &[],
            match_binds: BTreeMap::new(),
        };
        for (idx, stmt) in program.stmts.iter().enumerate() {
            let start = stmts.len();
            let temp_start = ctx.frame.global_count();
            let kind = match stmt {
                CheckedStmt::Bind(Var::Global(g), _) => {
                    const_eval::TopStmtKind::Bind(global_slots[g.index()].clone())
                }
                CheckedStmt::InitArray { id, elem_ty, .. } => {
                    let slots = &array_global_slots[id.index()];
                    let leaf_tys = leaf_scalar_types(*elem_ty, &layouts, &enum_layouts);
                    let cols = slots.iter().copied().zip(leaf_tys).collect();
                    const_eval::TopStmtKind::InitArray(cols)
                }
                CheckedStmt::Bind(Var::Local(_), _)
                | CheckedStmt::Assign(_, _)
                | CheckedStmt::ArraySet { .. }
                | CheckedStmt::ArrayPush { .. }
                | CheckedStmt::ArrayPop { .. }
                | CheckedStmt::ArrayClear { .. }
                | CheckedStmt::While { .. }
                | CheckedStmt::ForRange { .. }
                | CheckedStmt::If { .. }
                | CheckedStmt::Match { .. }
                | CheckedStmt::Expect { .. }
                | CheckedStmt::Ensure { .. }
                | CheckedStmt::Fail { .. }
                | CheckedStmt::Return(_)
                | CheckedStmt::Break
                | CheckedStmt::Continue
                | CheckedStmt::CallVoid { .. }
                | CheckedStmt::Print { .. }
                | CheckedStmt::Line { .. }
                | CheckedStmt::WriteBin { .. }
                | CheckedStmt::WriteFlush => const_eval::TopStmtKind::Other,
            };
            lower_stmts(std::slice::from_ref(stmt), &mut ctx, &mut stmts);
            let end = stmts.len();
            let temp_end = ctx.frame.global_count();
            let temp_globals = (temp_start..temp_end).map(GlobalId::from_index).collect();
            let module_idx = if idx < program.module_consts.len() {
                Some(idx)
            } else {
                None
            };
            top_spans.push(const_eval::TopStmtSpan {
                start,
                end,
                kind,
                temp_globals,
                module_idx,
            });
        }
    }
    funcs.extend(eq_helpers.funcs);
    func_array_param_slots.resize_with(funcs.len(), Vec::new);

    let mut lowered = LowerProgram {
        enum_tables,
        strings: strings.strings,
        global_types,
        array_count,
        funcs,
        exports: program.exports.clone(),
        main_value_types: main_values.iter().map(|(_, &ty)| ty).collect(),
        stmts,
    };
    const_eval::eval_const_prefix(
        &mut lowered,
        prefix_inits_end,
        &top_spans,
        &program.module_consts,
        &is_func_local_array,
    )?;
    fold::fold_const_globals(&mut lowered);
    inline::inline_small_funcs(&mut lowered);
    fold::fold_constants_fixpoint(&mut lowered);
    prune::prune_dead(&mut lowered, &mut func_array_param_slots);
    arrays::optimize_fixed_arrays(&mut lowered);
    facts::analyze_program(&mut lowered);
    range::prove_ranges(&mut lowered);
    fold_select::fold_select_arith(&mut lowered);
    verify::verify(&lowered).unwrap_or_else(|e| panic!("kava-lower IR verification failed: {e}"));
    verify::verify_soa_lockstep(&lowered, &array_global_slots, &func_array_param_slots)
        .unwrap_or_else(|e| panic!("kava-lower SoA lockstep verification failed: {e}"));
    Ok(lowered)
}
