#![deny(dead_code, unused, unreachable_patterns)]

mod arrays;
mod cond;
mod facts;
mod fold;
mod inline;
mod ir;
mod range;
mod verify;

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
    ArgExpr, ArrayExpr, CheckedProgram, EnumDef, RecordDef, ScalarExpr, Stmt as CheckedStmt,
    ToStringType, ValueType,
};
use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::cond::lower_cond;

#[derive(Default)]
pub(crate) struct StringPool {
    strings: Vec<String>,
    intern: BTreeMap<String, u32>,
}

impl StringPool {
    fn intern(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.intern.get(s) {
            return id;
        }
        let id = u32::try_from(self.strings.len()).expect("string count fits u32");
        self.strings.push(s.to_owned());
        self.intern.insert(s.to_owned(), id);
        id
    }
}

const SCALAR_BUCKETS: [ScalarType; 6] = [
    ScalarType::Int(IntegerType::U8),
    ScalarType::Int(IntegerType::U32),
    ScalarType::Int(IntegerType::I32),
    ScalarType::Int(IntegerType::U64),
    ScalarType::Int(IntegerType::I64),
    ScalarType::F64,
];

fn scalar_bucket(sty: ScalarType) -> usize {
    match sty {
        ScalarType::Int(IntegerType::U8) => 0,
        ScalarType::Int(IntegerType::U32) => 1,
        ScalarType::Int(IntegerType::I32) => 2,
        ScalarType::Int(IntegerType::U64) => 3,
        ScalarType::Int(IntegerType::I64) => 4,
        ScalarType::F64 => 5,
    }
}

pub(crate) struct RecordLayout {
    pub(crate) leaves: Vec<ScalarType>,
    pub(crate) field_ranges: Vec<(usize, usize)>,
}

pub(crate) struct EnumLayout {
    pub(crate) leaves: Vec<ScalarType>,
    /// For each variant tag `v`, for each payload field `f`, the leaf slot indices (`>= 1`) in `leaves`.
    pub(crate) variant_field_slots: Vec<Vec<Vec<usize>>>,
}

fn ensure_record_layout(
    idx: usize,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
) {
    if rec_layouts[idx].is_some() {
        return;
    }
    let mut leaves = Vec::new();
    let mut field_ranges = Vec::with_capacity(records[idx].fields.len());
    for field in &records[idx].fields {
        let start = leaves.len();
        push_scalar_types(field.ty, records, enums, rec_layouts, enum_layouts, &mut leaves);
        field_ranges.push((start, leaves.len()));
    }
    rec_layouts[idx] = Some(RecordLayout {
        leaves,
        field_ranges,
    });
}

fn ensure_enum_layout(
    idx: usize,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
) {
    if enum_layouts[idx].is_some() {
        return;
    }
    let def = &enums[idx];
    let mut variant_field_leaves: Vec<Vec<Vec<ScalarType>>> = Vec::with_capacity(def.variants.len());
    let mut max_counts = [0usize; 6];
    for v in &def.variants {
        let mut counts = [0usize; 6];
        let mut f_leaves = Vec::with_capacity(v.fields.len());
        for &fty in &v.fields {
            let mut fl = Vec::new();
            push_scalar_types(fty, records, enums, rec_layouts, enum_layouts, &mut fl);
            for &sty in &fl {
                counts[scalar_bucket(sty)] += 1;
            }
            f_leaves.push(fl);
        }
        for (dst, src) in max_counts.iter_mut().zip(counts) {
            *dst = (*dst).max(src);
        }
        variant_field_leaves.push(f_leaves);
    }

    let mut leaves = vec![ScalarType::Int(IntegerType::U8)];
    let mut bucket_base = [0usize; 6];
    for b in 0..6 {
        bucket_base[b] = leaves.len();
        for _ in 0..max_counts[b] {
            leaves.push(SCALAR_BUCKETS[b]);
        }
    }

    let mut variant_field_slots = Vec::with_capacity(def.variants.len());
    for f_leaves in variant_field_leaves {
        let mut cursor = bucket_base;
        let mut v_slots = Vec::with_capacity(f_leaves.len());
        for fl in f_leaves {
            let mut slots = Vec::with_capacity(fl.len());
            for sty in fl {
                let b = scalar_bucket(sty);
                let slot = cursor[b];
                cursor[b] += 1;
                debug_assert_eq!(leaves[slot], sty);
                slots.push(slot);
            }
            v_slots.push(slots);
        }
        variant_field_slots.push(v_slots);
    }

    enum_layouts[idx] = Some(EnumLayout {
        leaves,
        variant_field_slots,
    });
}

fn push_scalar_types(
    ty: ValueType,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
    out: &mut Vec<ScalarType>,
) {
    match ty {
        ValueType::Scalar(s) => out.push(s),
        ValueType::String => out.push(ScalarType::Int(IntegerType::U64)),
        ValueType::Record(id) => {
            let idx = id.index();
            ensure_record_layout(idx, records, enums, rec_layouts, enum_layouts);
            if let Some(layout) = &rec_layouts[idx] {
                out.extend_from_slice(&layout.leaves);
            }
        }
        ValueType::Enum(id) => {
            let idx = id.index();
            ensure_enum_layout(idx, records, enums, rec_layouts, enum_layouts);
            if let Some(layout) = &enum_layouts[idx] {
                out.extend_from_slice(&layout.leaves);
            }
        }
    }
}

fn build_layouts(records: &[RecordDef], enums: &[EnumDef]) -> (Vec<RecordLayout>, Vec<EnumLayout>) {
    let mut rec_layouts: Vec<Option<RecordLayout>> = (0..records.len()).map(|_| None).collect();
    let mut enum_layouts: Vec<Option<EnumLayout>> = (0..enums.len()).map(|_| None).collect();
    for i in 0..records.len() {
        ensure_record_layout(i, records, enums, &mut rec_layouts, &mut enum_layouts);
    }
    for i in 0..enums.len() {
        ensure_enum_layout(i, records, enums, &mut rec_layouts, &mut enum_layouts);
    }
    let resolved_records: Vec<RecordLayout> = rec_layouts.into_iter().flatten().collect();
    let resolved_enums: Vec<EnumLayout> = enum_layouts.into_iter().flatten().collect();
    debug_assert_eq!(resolved_records.len(), records.len());
    debug_assert_eq!(resolved_enums.len(), enums.len());
    (resolved_records, resolved_enums)
}

fn leaf_scalar_types(
    ty: ValueType,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> Vec<ScalarType> {
    match ty {
        ValueType::Scalar(s) => vec![s],
        ValueType::String => vec![ScalarType::Int(IntegerType::U64)],
        ValueType::Record(id) => layouts[id.index()].leaves.clone(),
        ValueType::Enum(id) => enum_layouts[id.index()].leaves.clone(),
    }
}

fn lower_value_fmt(ty: ValueType) -> ValueFmt {
    match ty {
        ValueType::Scalar(s) => ValueFmt::Scalar(s),
        ValueType::Enum(id) => ValueFmt::Enum(u32::try_from(id.index()).expect("enum id fits u32")),
        ValueType::String => ValueFmt::String,
        ValueType::Record(_) => unreachable!("records cannot be formatted directly"),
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
    fn var_slots(&self, var: Var) -> Vec<Var> {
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

    fn array_slots(&self, array: ArrayRef) -> Vec<ArrayRef> {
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

fn pure_var_field_range(
    expr: &ScalarExpr,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> Option<(Var, usize, Vec<ScalarType>)> {
    match expr {
        ScalarExpr::Var { var, ty } => Some((*var, 0, leaf_scalar_types(*ty, layouts, enum_layouts))),
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            field_ty,
        } => {
            let (var, base_offset, _) = pure_var_field_range(base, layouts, enum_layouts)?;
            let (start, _) = layouts[record_id.index()].field_ranges[*field_index];
            Some((
                var,
                base_offset + start,
                leaf_scalar_types(*field_ty, layouts, enum_layouts),
            ))
        }
        _ => None,
    }
}

fn pure_array_field_range<'a>(
    expr: &'a ScalarExpr,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> Option<(ArrayRef, &'a ScalarExpr, usize, Vec<ScalarType>)> {
    match expr {
        ScalarExpr::ArrayGet {
            array,
            elem_ty,
            index,
        } => Some((
            *array,
            index.as_ref(),
            0,
            leaf_scalar_types(*elem_ty, layouts, enum_layouts),
        )),
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            field_ty,
        } => {
            let (array, index, base_offset, _) =
                pure_array_field_range(base, layouts, enum_layouts)?;
            let (start, _) = layouts[record_id.index()].field_ranges[*field_index];
            Some((
                array,
                index,
                base_offset + start,
                leaf_scalar_types(*field_ty, layouts, enum_layouts),
            ))
        }
        _ => None,
    }
}

fn emit_array_gets(
    slots: &[ArrayRef],
    leaf_tys: Vec<ScalarType>,
    idx: ValueId,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    debug_assert_eq!(slots.len(), leaf_tys.len());
    slots
        .iter()
        .copied()
        .zip(leaf_tys)
        .enumerate()
        .map(|(col_i, (slot, sty))| {
            let id = ctx.values.push(sty);
            out.push(Stmt::Def(
                id,
                Op::ArrayGet {
                    array: slot,
                    elem_ty: sty,
                    index: idx,
                    bounds: if col_i == 0 {
                        BoundsCheck::Checked
                    } else {
                        BoundsCheck::Proven
                    },
                },
            ));
            id
        })
        .collect()
}

pub(crate) enum VarFrame<'a> {
    Global(&'a mut Vec<ScalarType>),
    Local(&'a mut Vec<ScalarType>),
}

impl VarFrame<'_> {
    fn mint(&mut self, ty: ScalarType) -> Var {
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
    pub(crate) frame: VarFrame<'b>,
    pub(crate) values: &'b mut PrimaryMap<ValueId, ScalarType>,
    pub(crate) for_step: Option<(Var, IntegerType)>,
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

fn lower_array_expr(
    expr: &ArrayExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    let ptr_ty = ScalarType::Int(IntegerType::U64);
    match expr {
        ArrayExpr::Ref(r) => ctx
            .tables
            .array_slots(*r)
            .into_iter()
            .map(|slot| {
                let id = ctx.values.push(ptr_ty);
                out.push(Stmt::Def(id, Op::ArrayHandle(slot)));
                id
            })
            .collect(),
        ArrayExpr::If {
            cond,
            then_arr,
            else_arr,
        } => {
            let lowered_cond = lower_cond(cond, ctx, out);
            let mut then_stmts = Vec::new();
            let then_vals = lower_array_expr(then_arr, ctx, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_vals = lower_array_expr(else_arr, ctx, &mut else_stmts);
            debug_assert_eq!(then_vals.len(), else_vals.len());
            if then_vals.len() == 1 {
                let dst = ctx.values.push(ptr_ty);
                out.push(Stmt::IfElse {
                    cond: lowered_cond,
                    then_stmts,
                    then_result: then_vals[0],
                    else_stmts,
                    else_result: else_vals[0],
                    dst,
                });
                vec![dst]
            } else {
                let tmp_vars: Vec<Var> = (0..then_vals.len())
                    .map(|_| ctx.frame.mint(ptr_ty))
                    .collect();
                for (&tv, val) in tmp_vars.iter().zip(then_vals) {
                    then_stmts.push(Stmt::StoreVar(tv, val));
                }
                for (&tv, val) in tmp_vars.iter().zip(else_vals) {
                    else_stmts.push(Stmt::StoreVar(tv, val));
                }
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
                });
                tmp_vars
                    .into_iter()
                    .map(|tv| {
                        let id = ctx.values.push(ptr_ty);
                        out.push(Stmt::Def(id, Op::LoadVar(tv)));
                        id
                    })
                    .collect()
            }
        }
    }
}

fn lower_args(args: &[ArgExpr], ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) -> Vec<LowerArg> {
    let mut lowered = Vec::new();
    for arg in args {
        match arg {
            ArgExpr::Scalar(expr) => {
                for v in lower_expr(expr, ctx, out) {
                    lowered.push(LowerArg::Scalar(v));
                }
            }
            ArgExpr::Array(arr_expr) => {
                for v in lower_array_expr(arr_expr, ctx, out) {
                    lowered.push(LowerArg::ArrayHandle(v));
                }
            }
        }
    }
    lowered
}

pub(crate) fn lower_val(
    expr: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let vals = lower_expr(expr, ctx, out);
    debug_assert_eq!(vals.len(), 1, "expected 1-leaf scalar expression");
    vals[0]
}

pub(crate) fn lower_expr(
    expr: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Vec<ValueId> {
    match expr {
        ScalarExpr::Literal { ty, bits } => {
            let id = ctx.values.push(*ty);
            out.push(Stmt::Def(id, Op::ConstBits(*bits)));
            vec![id]
        }
        ScalarExpr::EnumVariant {
            enum_id,
            tag,
            payload,
        } => {
            let layout = &ctx.tables.enum_layouts[enum_id.index()];
            let tag_val = ctx.values.push(ScalarType::Int(IntegerType::U8));
            out.push(Stmt::Def(tag_val, Op::ConstBits(u64::from(*tag))));
            if layout.leaves.len() == 1 {
                return vec![tag_val];
            }
            let mut result: Vec<Option<ValueId>> = vec![None; layout.leaves.len()];
            result[0] = Some(tag_val);
            let field_slots = &layout.variant_field_slots[usize::from(*tag)];
            debug_assert_eq!(payload.len(), field_slots.len());
            for (fexpr, slots) in payload.iter().zip(field_slots) {
                let vals = lower_expr(fexpr, ctx, out);
                debug_assert_eq!(vals.len(), slots.len());
                for (&slot_idx, val) in slots.iter().zip(vals) {
                    result[slot_idx] = Some(val);
                }
            }
            result
                .into_iter()
                .enumerate()
                .map(|(i, v)| match v {
                    Some(id) => id,
                    None => {
                        let z = ctx.values.push(layout.leaves[i]);
                        out.push(Stmt::Def(z, Op::ConstBits(0)));
                        z
                    }
                })
                .collect()
        }
        ScalarExpr::StringLiteral(s) => {
            let idx = ctx.strings.intern(s);
            let id = ctx.values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(id, Op::ConstString(idx)));
            vec![id]
        }
        ScalarExpr::Var { var, ty } => {
            let slots = ctx.tables.var_slots(*var);
            let leaf_tys = leaf_scalar_types(*ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            debug_assert_eq!(slots.len(), leaf_tys.len());
            slots
                .into_iter()
                .zip(leaf_tys)
                .map(|(slot, sty)| {
                    let id = ctx.values.push(sty);
                    out.push(Stmt::Def(id, Op::LoadVar(slot)));
                    id
                })
                .collect()
        }
        ScalarExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            let l = lower_val(left, ctx, out);
            let r = lower_val(right, ctx, out);
            let id = ctx.values.push(ScalarType::Int(*ty));
            out.push(Stmt::Def(
                id,
                Op::Binary {
                    op: *op,
                    ty: *ty,
                    left: l,
                    right: r,
                    overflow: OverflowCheck::Checked,
                },
            ));
            vec![id]
        }
        ScalarExpr::F64Binary { op, left, right } => {
            let l = lower_val(left, ctx, out);
            let r = lower_val(right, ctx, out);
            let id = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(
                id,
                Op::F64Binary {
                    op: *op,
                    left: l,
                    right: r,
                },
            ));
            vec![id]
        }
        ScalarExpr::F64Negate(inner) => {
            let v = lower_val(inner, ctx, out);
            let id = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::F64Negate(v)));
            vec![id]
        }
        ScalarExpr::Sqrt(inner) => {
            let v = lower_val(inner, ctx, out);
            let id = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::Sqrt(v)));
            vec![id]
        }
        ScalarExpr::ToF64 { from, value } => {
            let v = lower_val(value, ctx, out);
            let id = ctx.values.push(ScalarType::F64);
            out.push(Stmt::Def(
                id,
                Op::ToF64 {
                    from: *from,
                    value: v,
                },
            ));
            vec![id]
        }
        ScalarExpr::RoundToI64 { rounding, value } => {
            let v = lower_val(value, ctx, out);
            let id = ctx.values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(
                id,
                Op::RoundToI64 {
                    rounding: *rounding,
                    value: v,
                },
            ));
            vec![id]
        }
        ScalarExpr::Widen { to: _, value } => {
            vec![lower_val(value, ctx, out)]
        }
        ScalarExpr::ArrayGet {
            array,
            elem_ty,
            index,
        } => {
            let idx = lower_val(index, ctx, out);
            let slots = ctx.tables.array_slots(*array);
            let leaf_tys = leaf_scalar_types(*elem_ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            emit_array_gets(&slots, leaf_tys, idx, ctx, out)
        }
        ScalarExpr::ArrayLen { array } => {
            let slot = ctx.tables.array_slots(*array)[0];
            let id = ctx.values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(id, Op::ArrayLen(slot)));
            vec![id]
        }
        ScalarExpr::StringConcat { left, right } => {
            let l = lower_val(left, ctx, out);
            let r = lower_val(right, ctx, out);
            let id = ctx.values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(id, Op::StringConcat { left: l, right: r }));
            vec![id]
        }
        ScalarExpr::StringLen(inner) => {
            let s = lower_val(inner, ctx, out);
            let id = ctx.values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(id, Op::StringLen(s)));
            vec![id]
        }
        ScalarExpr::ToString { ty, value } => {
            let v = lower_val(value, ctx, out);
            let fmt = match *ty {
                ToStringType::Scalar(s) => ToStringFmt::Scalar(s),
                ToStringType::Enum(id) => {
                    ToStringFmt::Enum(u32::try_from(id.index()).expect("enum id fits u32"))
                }
            };
            let id = ctx.values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(id, Op::ToString { fmt, value: v }));
            vec![id]
        }
        ScalarExpr::RecordLit { record_id, fields } => {
            let layout = &ctx.tables.layouts[record_id.index()];
            let mut result: Vec<Option<ValueId>> = vec![None; layout.leaves.len()];
            for (field_idx, fexpr) in fields {
                let vals = lower_expr(fexpr, ctx, out);
                let (start, end) = layout.field_ranges[*field_idx];
                debug_assert_eq!(vals.len(), end - start);
                for (slot, val) in result[start..end].iter_mut().zip(vals) {
                    *slot = Some(val);
                }
            }
            result
                .into_iter()
                .map(|v| v.expect("all record fields initialized"))
                .collect()
        }
        ScalarExpr::RecordUpdate {
            record_id,
            base,
            updates,
        } => {
            let mut result = lower_expr(base, ctx, out);
            let layout = &ctx.tables.layouts[record_id.index()];
            for (field_idx, fexpr) in updates {
                let vals = lower_expr(fexpr, ctx, out);
                let (start, end) = layout.field_ranges[*field_idx];
                debug_assert_eq!(vals.len(), end - start);
                result[start..end].copy_from_slice(&vals);
            }
            result
        }
        ScalarExpr::FieldGet {
            base,
            record_id,
            field_index,
            ..
        } => {
            if let Some((var, offset, leaf_tys)) =
                pure_var_field_range(expr, ctx.tables.layouts, ctx.tables.enum_layouts)
            {
                let slots = ctx.tables.var_slots(var);
                return slots[offset..offset + leaf_tys.len()]
                    .iter()
                    .copied()
                    .zip(leaf_tys)
                    .map(|(slot, sty)| {
                        let id = ctx.values.push(sty);
                        out.push(Stmt::Def(id, Op::LoadVar(slot)));
                        id
                    })
                    .collect();
            }
            if let Some((array, index, offset, leaf_tys)) =
                pure_array_field_range(expr, ctx.tables.layouts, ctx.tables.enum_layouts)
            {
                let idx = lower_val(index, ctx, out);
                let slots = ctx.tables.array_slots(array);
                return emit_array_gets(&slots[offset..offset + leaf_tys.len()], leaf_tys, idx, ctx, out);
            }
            let base_vals = lower_expr(base, ctx, out);
            let (start, end) = ctx.tables.layouts[record_id.index()].field_ranges[*field_index];
            base_vals[start..end].to_vec()
        }
        ScalarExpr::If {
            ty,
            cond,
            then_expr,
            else_expr,
        } => {
            let leaf_tys = leaf_scalar_types(*ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            let lowered_cond = lower_cond(cond, ctx, out);
            if leaf_tys.len() == 1 {
                let mut then_stmts = Vec::new();
                let then_result = lower_val(then_expr, ctx, &mut then_stmts);
                let mut else_stmts = Vec::new();
                let else_result = lower_val(else_expr, ctx, &mut else_stmts);
                let dst = ctx.values.push(leaf_tys[0]);
                out.push(Stmt::IfElse {
                    cond: lowered_cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                });
                vec![dst]
            } else {
                let tmp_vars: Vec<Var> = leaf_tys.iter().map(|&sty| ctx.frame.mint(sty)).collect();
                let mut then_stmts = Vec::new();
                let then_vals = lower_expr(then_expr, ctx, &mut then_stmts);
                for (&tv, val) in tmp_vars.iter().zip(then_vals) {
                    then_stmts.push(Stmt::StoreVar(tv, val));
                }
                let mut else_stmts = Vec::new();
                let else_vals = lower_expr(else_expr, ctx, &mut else_stmts);
                for (&tv, val) in tmp_vars.iter().zip(else_vals) {
                    else_stmts.push(Stmt::StoreVar(tv, val));
                }
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
                });
                tmp_vars
                    .into_iter()
                    .zip(leaf_tys)
                    .map(|(tv, sty)| {
                        let id = ctx.values.push(sty);
                        out.push(Stmt::Def(id, Op::LoadVar(tv)));
                        id
                    })
                    .collect()
            }
        }
        ScalarExpr::Call { func, ty, args } => {
            let lowered_args = lower_args(args, ctx, out);
            let leaf_tys = leaf_scalar_types(*ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            if leaf_tys.len() == 1 {
                let id = ctx.values.push(leaf_tys[0]);
                out.push(Stmt::Def(
                    id,
                    Op::Call {
                        func: *func,
                        args: lowered_args,
                    },
                ));
                vec![id]
            } else {
                let dsts: Vec<ValueId> = leaf_tys.iter().map(|&sty| ctx.values.push(sty)).collect();
                out.push(Stmt::CallMulti {
                    dsts: dsts.clone(),
                    func: *func,
                    args: lowered_args,
                });
                dsts
            }
        }
    }
}

fn lower_stmts(stmts_in: &[CheckedStmt], ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) {
    for stmt in stmts_in {
        match stmt {
            CheckedStmt::Bind(var, expr) | CheckedStmt::Assign(var, expr) => {
                let vals = lower_expr(expr, ctx, out);
                let slots = ctx.tables.var_slots(*var);
                debug_assert_eq!(vals.len(), slots.len());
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
                debug_assert_eq!(slots.len(), leaf_tys.len());
                let mut columns: Vec<Vec<ValueId>> = (0..leaf_tys.len())
                    .map(|_| Vec::with_capacity(elements.len()))
                    .collect();
                for e in elements {
                    let vals = lower_expr(e, ctx, out);
                    debug_assert_eq!(vals.len(), leaf_tys.len());
                    for (col, val) in columns.iter_mut().zip(vals) {
                        col.push(val);
                    }
                }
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
                debug_assert_eq!(vals.len(), slots.len());
                debug_assert_eq!(vals.len(), leaf_tys.len());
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
                debug_assert_eq!(vals.len(), slots.len());
                debug_assert_eq!(vals.len(), leaf_tys.len());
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
                debug_assert_eq!(slots.len(), leaf_tys.len());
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
                debug_assert_eq!(slots.len(), leaf_tys.len());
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
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let mut lowered_arms: Vec<Vec<Stmt>> = Vec::with_capacity(arms.len());
                for (tag, arm) in arms.iter().enumerate() {
                    let mut body = Vec::new();
                    let field_slots = &enum_layout.variant_field_slots[tag];
                    debug_assert_eq!(arm.bindings.len(), field_slots.len());
                    for (&binding_var, slots) in arm.bindings.iter().zip(field_slots) {
                        let var_slots = ctx.tables.var_slots(binding_var);
                        debug_assert_eq!(var_slots.len(), slots.len());
                        for (vslot, &enum_slot) in var_slots.into_iter().zip(slots) {
                            body.push(Stmt::StoreVar(vslot, scrut_vals[enum_slot]));
                        }
                    }
                    lower_stmts(&arm.body, ctx, &mut body);
                    lowered_arms.push(body);
                }
                if let Some(mut cur_else) = lowered_arms.pop() {
                    for (tag, arm_body) in lowered_arms.into_iter().enumerate().rev() {
                        let tag_val = ctx.values.push(u8_ty);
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
                out.push(Stmt::Expect {
                    rel: *rel,
                    fmt: lower_value_fmt(*ty),
                    left: l,
                    right: r,
                    line: *line,
                    column: *column,
                });
            }
            CheckedStmt::Return(expr) => {
                let vals = match expr {
                    Some(e) => lower_expr(e, ctx, out),
                    None => Vec::new(),
                };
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
            CheckedStmt::Print { value, newline } => {
                let fmt = lower_value_fmt(value.ty());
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
            CheckedStmt::Background { color } => {
                let color = lower_val(color, ctx, out);
                out.push(Stmt::Background { color });
            }
            CheckedStmt::Stroke { color, width } => {
                let color = lower_val(color, ctx, out);
                let width = lower_val(width, ctx, out);
                out.push(Stmt::Stroke { color, width });
            }
        }
    }
}

pub fn run(program: &CheckedProgram) -> LowerProgram {
    let enum_tables: Vec<Vec<String>> = program
        .enums
        .iter()
        .map(|def| {
            def.variants
                .iter()
                .map(|v| format!("{}.{}", def.name, v.name))
                .collect()
        })
        .collect();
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
    let mut funcs = Vec::with_capacity(program.funcs.len());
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
        let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
        let mut body = Vec::new();
        {
            let mut ctx = LowerCtx {
                tables: &tables,
                strings: &mut strings,
                frame: VarFrame::Local(&mut local_types),
                values: &mut values,
                for_step: None,
            };
            lower_stmts(&func.body, &mut ctx, &mut body);
        }
        funcs.push(LowerFunc {
            params,
            local_types,
            array_param_count,
            ret_tys,
            value_types: values.iter().map(|(_, &ty)| ty).collect(),
            body,
        });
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
    {
        let mut ctx = LowerCtx {
            tables: &main_tables,
            strings: &mut strings,
            frame: VarFrame::Global(&mut global_types),
            values: &mut main_values,
            for_step: None,
        };
        lower_stmts(&program.stmts, &mut ctx, &mut stmts);
    }

    let mut lowered = LowerProgram {
        enum_tables,
        strings: strings.strings,
        global_types,
        array_count,
        funcs,
        main_value_types: main_values.iter().map(|(_, &ty)| ty).collect(),
        stmts,
    };
    fold::fold_const_globals(&mut lowered);
    inline::inline_small_funcs(&mut lowered);
    arrays::optimize_fixed_arrays(&mut lowered);
    facts::analyze_program(&mut lowered);
    range::prove_ranges(&mut lowered);
    fold::fold_select_arith(&mut lowered);
    verify::verify(&lowered).unwrap_or_else(|e| panic!("kava-lower IR verification failed: {e}"));
    lowered
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_vocab::Id;

    #[test]
    fn lowers_void_return_and_statement_call() {
        let checked = CheckedProgram {
            enums: vec![],
            records: vec![],
            global_types: vec![],
            array_elem_types: vec![],
            funcs: vec![kava_check::FuncDef {
                params: vec![],
                local_types: vec![],
                array_param_types: vec![],
                ret_ty: None,
                body: vec![CheckedStmt::Return(None)],
            }],
            stmts: vec![CheckedStmt::CallVoid {
                func: FuncId::from_index(0),
                args: vec![],
            }],
        };
        let lowered = run(&checked);
        assert!(lowered.funcs[0].ret_tys.is_empty());
        assert!(matches!(lowered.stmts[0], Stmt::CallVoid { .. }));
    }

    #[test]
    fn preserves_scalar_types_on_locals_values_and_globals() {
        let f = kava_check::FuncDef {
            params: vec![ParamSlot::Scalar(LocalId::from_index(0))],
            local_types: vec![ValueType::Scalar(ScalarType::F64)],
            array_param_types: vec![],
            ret_ty: Some(ValueType::Scalar(ScalarType::F64)),
            body: vec![CheckedStmt::Return(Some(ScalarExpr::F64Binary {
                op: kava_vocab::F64Op::Add,
                left: Box::new(ScalarExpr::Var {
                    var: Var::Local(LocalId::from_index(0)),
                    ty: ValueType::Scalar(ScalarType::F64),
                }),
                right: Box::new(ScalarExpr::Literal {
                    ty: ScalarType::F64,
                    bits: 1.0f64.to_bits(),
                }),
            }))],
        };
        let checked = CheckedProgram {
            enums: vec![],
            records: vec![],
            global_types: vec![ValueType::Scalar(ScalarType::Int(IntegerType::I64))],
            array_elem_types: vec![],
            funcs: vec![f],
            stmts: vec![],
        };
        let lowered = run(&checked);
        assert_eq!(lowered.global_types, vec![ScalarType::Int(IntegerType::I64)]);
        assert_eq!(lowered.funcs[0].local_types, vec![ScalarType::F64]);
        assert_eq!(lowered.funcs[0].value_types, vec![ScalarType::F64; 3]);
    }

    #[test]
    fn proves_range_loop_bounds_and_step_overflow_in_lower() {
        let a = ArrayRef::Param(ArrayParamId::from_index(0));
        let b = ArrayRef::Param(ArrayParamId::from_index(1));
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u32_ty = ScalarType::Int(IntegerType::U32);
        let i64_vt = ValueType::Scalar(i64_ty);
        let u32_vt = ValueType::Scalar(u32_ty);
        let i_var = Var::Local(LocalId::from_index(0));
        let j_var = Var::Local(LocalId::from_index(1));
        let k_var = Var::Local(LocalId::from_index(2));

        let func = kava_check::FuncDef {
            params: vec![
                ParamSlot::Array(ArrayParamId::from_index(0)),
                ParamSlot::Array(ArrayParamId::from_index(1)),
            ],
            local_types: vec![i64_vt; 3],
            array_param_types: vec![u32_vt, u32_vt],
            ret_ty: None,
            body: vec![
                // Loop 1: for i in 0..a.length { a[i] = b[i]; }
                CheckedStmt::ForRange {
                    index: i_var,
                    ty: IntegerType::I64,
                    lo: ScalarExpr::Literal { ty: i64_ty, bits: 0 },
                    hi: ScalarExpr::ArrayLen { array: a },
                    body: vec![CheckedStmt::ArraySet {
                        array: a,
                        elem_ty: u32_vt,
                        index: ScalarExpr::Var {
                            var: i_var,
                            ty: i64_vt,
                        },
                        value: ScalarExpr::ArrayGet {
                            array: b,
                            elem_ty: u32_vt,
                            index: Box::new(ScalarExpr::Var {
                                var: i_var,
                                ty: i64_vt,
                            }),
                        },
                    }],
                },
                // Loop 2: for j in a.length..b.length { a.push(b[j]); }
                CheckedStmt::ForRange {
                    index: j_var,
                    ty: IntegerType::I64,
                    lo: ScalarExpr::ArrayLen { array: a },
                    hi: ScalarExpr::ArrayLen { array: b },
                    body: vec![CheckedStmt::ArrayPush {
                        array: a,
                        elem_ty: u32_vt,
                        value: ScalarExpr::ArrayGet {
                            array: b,
                            elem_ty: u32_vt,
                            index: Box::new(ScalarExpr::Var {
                                var: j_var,
                                ty: i64_vt,
                            }),
                        },
                    }],
                },
                // Loop 3: for k in -1..a.length { a[k] = 0; } -> must stay Checked
                CheckedStmt::ForRange {
                    index: k_var,
                    ty: IntegerType::I64,
                    lo: ScalarExpr::Literal {
                        ty: i64_ty,
                        bits: (-1i64) as u64,
                    },
                    hi: ScalarExpr::ArrayLen { array: a },
                    body: vec![CheckedStmt::ArraySet {
                        array: a,
                        elem_ty: u32_vt,
                        index: ScalarExpr::Var {
                            var: k_var,
                            ty: i64_vt,
                        },
                        value: ScalarExpr::Literal { ty: u32_ty, bits: 0 },
                    }],
                },
            ],
        };
        let checked = CheckedProgram {
            enums: vec![],
            records: vec![],
            global_types: vec![],
            array_elem_types: vec![],
            funcs: vec![func],
            stmts: vec![],
        };
        let lowered = run(&checked);
        let whiles: Vec<&Stmt> = lowered.funcs[0]
            .body
            .iter()
            .filter(|s| matches!(s, Stmt::While { .. }))
            .collect();
        assert_eq!(whiles.len(), 3);

        // Loop 1: a[i] Proven, b[i] Checked, bound_guard covers b, step Add Proven
        let Stmt::While {
            body: b1,
            facts: f1,
            ..
        } = whiles[0]
        else {
            unreachable!()
        };
        assert!(b1.iter().any(|s| matches!(
            s,
            Stmt::ArraySet {
                array,
                bounds: BoundsCheck::Proven,
                ..
            } if *array == a
        )));
        assert!(b1.iter().any(|s| matches!(
            s,
            Stmt::Def(_, Op::ArrayGet { array, bounds: BoundsCheck::Checked, .. }) if *array == b
        )));
        assert_eq!(
            f1.guard,
            Some(LoopGuard::ArrayLen(LoopBoundGuard {
                index: i_var,
                limit: a,
                guarded_arrays: vec![b],
            }))
        );
        assert!(b1.iter().any(|s| matches!(
            s,
            Stmt::Def(_, Op::Binary { op: BinOp::Add, overflow: OverflowCheck::Proven, .. })
        )));

        // Loop 2: b[j] Proven
        let Stmt::While { body: b2, .. } = whiles[1] else {
            unreachable!()
        };
        assert!(b2.iter().any(|s| matches!(
            s,
            Stmt::Def(_, Op::ArrayGet { array, bounds: BoundsCheck::Proven, .. }) if *array == b
        )));

        // Loop 3: negative lo keeps a[k] Checked
        let Stmt::While { body: b3, .. } = whiles[2] else {
            unreachable!()
        };
        assert!(b3.iter().any(|s| matches!(
            s,
            Stmt::ArraySet {
                array,
                bounds: BoundsCheck::Checked,
                ..
            } if *array == a
        )));
    }

    #[test]
    fn proves_bounds_after_const_global_folding_and_inlining() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u32_ty = ScalarType::Int(IntegerType::U32);
        let i64_vt = ValueType::Scalar(i64_ty);
        let u32_vt = ValueType::Scalar(u32_ty);
        let start_global = Var::Global(GlobalId::from_index(0));
        let arr_param = ArrayRef::Param(ArrayParamId::from_index(0));
        let helper_idx = Var::Local(LocalId::from_index(0));
        let loop_i = Var::Local(LocalId::from_index(0));

        // function read_elem(xs: u32[], idx: i64): u32 { return xs[idx]; }
        let helper = kava_check::FuncDef {
            params: vec![
                ParamSlot::Array(ArrayParamId::from_index(0)),
                ParamSlot::Scalar(LocalId::from_index(0)),
            ],
            local_types: vec![i64_vt],
            array_param_types: vec![u32_vt],
            ret_ty: Some(u32_vt),
            body: vec![CheckedStmt::Return(Some(ScalarExpr::ArrayGet {
                array: arr_param,
                elem_ty: u32_vt,
                index: Box::new(ScalarExpr::Var {
                    var: helper_idx,
                    ty: i64_vt,
                }),
            }))],
        };

        // const START: i64 = 0;
        // function copy_self(xs: u32[]): void {
        //   for (const i of range(START, xs.length)) { xs[i] = read_elem(xs, i); }
        // }
        let caller = kava_check::FuncDef {
            params: vec![ParamSlot::Array(ArrayParamId::from_index(0))],
            local_types: vec![i64_vt],
            array_param_types: vec![u32_vt],
            ret_ty: None,
            body: vec![CheckedStmt::ForRange {
                index: loop_i,
                ty: IntegerType::I64,
                lo: ScalarExpr::Var {
                    var: start_global,
                    ty: i64_vt,
                },
                hi: ScalarExpr::ArrayLen { array: arr_param },
                body: vec![CheckedStmt::ArraySet {
                    array: arr_param,
                    elem_ty: u32_vt,
                    index: ScalarExpr::Var {
                        var: loop_i,
                        ty: i64_vt,
                    },
                    value: ScalarExpr::Call {
                        func: FuncId::from_index(0),
                        ty: u32_vt,
                        args: vec![
                            ArgExpr::Array(ArrayExpr::Ref(arr_param)),
                            ArgExpr::Scalar(ScalarExpr::Var {
                                var: loop_i,
                                ty: i64_vt,
                            }),
                        ],
                    },
                }],
            }],
        };

        let checked = CheckedProgram {
            enums: vec![],
            records: vec![],
            global_types: vec![i64_vt],
            array_elem_types: vec![],
            funcs: vec![helper, caller],
            stmts: vec![CheckedStmt::Bind(
                start_global,
                ScalarExpr::Literal { ty: i64_ty, bits: 0 },
            )],
        };

        let lowered = run(&checked);
        let while_stmt = lowered.funcs[1]
            .body
            .iter()
            .find(|s| matches!(s, Stmt::While { .. }))
            .expect("expected lowered While");
        let Stmt::While { body, facts, .. } = while_stmt else {
            unreachable!()
        };
        assert!(facts.pure_body);
        assert!(body.iter().any(|s| matches!(
            s,
            Stmt::Def(_, Op::ArrayGet { array, bounds: BoundsCheck::Proven, .. })
                if *array == arr_param
        )));
        assert!(body.iter().any(|s| matches!(
            s,
            Stmt::ArraySet { array, bounds: BoundsCheck::Proven, .. }
                if *array == arr_param
        )));
    }

    #[test]
    fn lowers_record_arrays_via_soa_with_field_projection_and_if_expr() {
        let vec2_id = kava_check::RecordId::from_index(0);
        let f64_ty = ScalarType::F64;
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let f64_vt = ValueType::Scalar(f64_ty);
        let i64_vt = ValueType::Scalar(i64_ty);
        let vec2_vt = ValueType::Record(vec2_id);

        let rec = RecordDef {
            name: "Vec2".to_owned(),
            fields: vec![
                kava_check::RecordField {
                    name: "x".to_owned(),
                    ty: f64_vt,
                },
                kava_check::RecordField {
                    name: "y".to_owned(),
                    ty: f64_vt,
                },
            ],
        };

        // function get_y(pts: Vec2[], i: i64): f64 { return pts[i].y; }
        let get_y = kava_check::FuncDef {
            params: vec![
                ParamSlot::Array(ArrayParamId::from_index(0)),
                ParamSlot::Scalar(LocalId::from_index(0)),
            ],
            local_types: vec![i64_vt],
            array_param_types: vec![vec2_vt],
            ret_ty: Some(f64_vt),
            body: vec![CheckedStmt::Return(Some(ScalarExpr::FieldGet {
                base: Box::new(ScalarExpr::ArrayGet {
                    array: ArrayRef::Param(ArrayParamId::from_index(0)),
                    elem_ty: vec2_vt,
                    index: Box::new(ScalarExpr::Var {
                        var: Var::Local(LocalId::from_index(0)),
                        ty: i64_vt,
                    }),
                }),
                record_id: vec2_id,
                field_index: 1,
                field_ty: f64_vt,
            }))],
        };

        // const a: Vec2[] = [Vec2 { x: 1.0, y: 2.0 }];
        // const b: Vec2[] = [Vec2 { x: 3.0, y: 4.0 }];
        // print_line(get_y(0 == 0 ? a : b, 0));
        let make_pt = |x: f64, y: f64| ScalarExpr::RecordLit {
            record_id: vec2_id,
            fields: vec![
                (
                    0,
                    ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: x.to_bits(),
                    },
                ),
                (
                    1,
                    ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: y.to_bits(),
                    },
                ),
            ],
        };
        let checked = CheckedProgram {
            enums: vec![],
            records: vec![rec],
            global_types: vec![],
            array_elem_types: vec![vec2_vt, vec2_vt],
            funcs: vec![get_y],
            stmts: vec![
                CheckedStmt::InitArray {
                    id: ArrayGlobalId::from_index(0),
                    elem_ty: vec2_vt,
                    elements: vec![make_pt(1.0, 2.0)],
                },
                CheckedStmt::InitArray {
                    id: ArrayGlobalId::from_index(1),
                    elem_ty: vec2_vt,
                    elements: vec![make_pt(3.0, 4.0)],
                },
                CheckedStmt::Print {
                    value: ScalarExpr::Call {
                        func: FuncId::from_index(0),
                        ty: f64_vt,
                        args: vec![
                            ArgExpr::Array(ArrayExpr::If {
                                cond: kava_check::BoolExpr::Compare {
                                    rel: Relation::Equal,
                                    ty: i64_vt,
                                    left: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 0 }),
                                    right: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 0 }),
                                },
                                then_arr: Box::new(ArrayExpr::Ref(ArrayRef::Global(
                                    ArrayGlobalId::from_index(0),
                                ))),
                                else_arr: Box::new(ArrayExpr::Ref(ArrayRef::Global(
                                    ArrayGlobalId::from_index(1),
                                ))),
                            }),
                            ArgExpr::Scalar(ScalarExpr::Literal { ty: i64_ty, bits: 0 }),
                        ],
                    },
                    newline: true,
                },
            ],
        };

        let lowered = run(&checked);
        assert_eq!(lowered.array_count, 4);
        assert_eq!(lowered.funcs[0].array_param_count, 2);
        assert_eq!(lowered.funcs[0].params.len(), 3);
        let mut array_gets = Vec::new();
        visit_stmts(&lowered.funcs[0].body, &mut |s| {
            if let Stmt::Def(_, Op::ArrayGet { array, bounds, .. }) = s {
                array_gets.push((*array, *bounds));
            }
        });
        assert_eq!(
            array_gets,
            vec![(
                ArrayRef::Param(ArrayParamId::from_index(1)),
                BoundsCheck::Checked
            )]
        );
        // Multi-column ArrayExpr::If lowers via IfStmt storing handles into temp vars
        assert!(lowered
            .stmts
            .iter()
            .any(|s| matches!(s, Stmt::IfStmt { .. })));
    }

    #[test]
    fn lowers_payload_enum_with_slot_sharing_and_soa_array() {
        // enum Item { Empty, Num(u64), Text(string), Pair(f64, f64) }
        // Tag (u8) + 1 shared u64 slot (Num & Text share it!) + 2 f64 slots = 4 leaves total!
        let enum_id = kava_check::EnumId::from_index(0);
        let enum_vt = ValueType::Enum(enum_id);
        let u64_ty = ScalarType::Int(IntegerType::U64);
        let f64_ty = ScalarType::F64;
        let def = EnumDef {
            name: "Item".to_owned(),
            variants: vec![
                kava_check::EnumVariant {
                    name: "Empty".to_owned(),
                    fields: vec![],
                },
                kava_check::EnumVariant {
                    name: "Num".to_owned(),
                    fields: vec![ValueType::Scalar(u64_ty)],
                },
                kava_check::EnumVariant {
                    name: "Text".to_owned(),
                    fields: vec![ValueType::String],
                },
                kava_check::EnumVariant {
                    name: "Pair".to_owned(),
                    fields: vec![ValueType::Scalar(f64_ty), ValueType::Scalar(f64_ty)],
                },
            ],
        };
        let checked = CheckedProgram {
            enums: vec![def],
            records: vec![],
            global_types: vec![enum_vt],
            array_elem_types: vec![enum_vt],
            funcs: vec![],
            stmts: vec![
                CheckedStmt::Bind(
                    Var::Global(GlobalId::from_index(0)),
                    ScalarExpr::EnumVariant {
                        enum_id,
                        tag: 2,
                        payload: vec![ScalarExpr::StringLiteral("ok".to_owned())],
                    },
                ),
                CheckedStmt::InitArray {
                    id: ArrayGlobalId::from_index(0),
                    elem_ty: enum_vt,
                    elements: vec![ScalarExpr::EnumVariant {
                        enum_id,
                        tag: 1,
                        payload: vec![ScalarExpr::Literal {
                            ty: u64_ty,
                            bits: 42,
                        }],
                    }],
                },
            ],
        };
        let lowered = run(&checked);
        assert_eq!(
            lowered.global_types,
            vec![
                ScalarType::Int(IntegerType::U8),
                u64_ty,
                f64_ty,
                f64_ty,
            ]
        );
        assert_eq!(lowered.array_count, 4);
    }
}
