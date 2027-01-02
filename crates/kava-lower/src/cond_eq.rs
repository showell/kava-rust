use std::collections::BTreeMap;

use kava_check::{EnumId, RecordId, ScalarExpr, ValueType};
use kava_vocab::{Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::layout::{is_slot_type, type_word_count, EnumLayout};
use crate::lower_slot::{emit_slot_get_flat, expr_contains_call, lower_to_slot_ref};
use crate::{
    lower_expr, Cond, FuncId, LocalId, LowerArg, LowerCtx, LowerFunc, LowerParam, Op, SlotLocalId,
    SlotParamId, SlotRef, Stmt, ValueId, Var, VarFrame,
};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub(crate) enum EqHelperKey {
    Enum(EnumId),
    Record(RecordId),
}

pub(crate) struct EqHelpers {
    pub(crate) base_func_id: usize,
    pub(crate) map: BTreeMap<EqHelperKey, FuncId>,
    pub(crate) funcs: Vec<LowerFunc>,
    pub(crate) names: Vec<String>,
}

pub(crate) fn is_compound_eq(ty: ValueType, ctx: &LowerCtx<'_, '_>) -> bool {
    match ty {
        ValueType::Record(_) => true,
        ValueType::Enum(id) => ctx.tables.enums[id.index()].has_payload(),
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => false,
    }
}

pub(crate) fn emit_cond_as_u8(
    cond: Cond,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let one = ctx.values.push(u8_ty);
    let zero = ctx.values.push(u8_ty);
    let dst = ctx.values.push(u8_ty);
    out.push(Stmt::IfElse {
        cond,
        then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
        then_result: one,
        else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
        else_result: zero,
        dst,
    });
    dst
}

pub(crate) fn emit_u8_nonzero_cond(
    val: ValueId,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let zero = ctx.values.push(u8_ty);
    out.push(Stmt::Def(zero, Op::ConstBits(0)));
    Cond::Compare {
        rel: Relation::NotEqual,
        ty: u8_ty,
        left: val,
        right: zero,
    }
}

fn invert_u8_if_needed(
    eq_val: ValueId,
    equal: bool,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    if equal {
        return eq_val;
    }
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let zero = ctx.values.push(u8_ty);
    out.push(Stmt::Def(zero, Op::ConstBits(0)));
    emit_cond_as_u8(
        Cond::Compare {
            rel: Relation::Equal,
            ty: u8_ty,
            left: eq_val,
            right: zero,
        },
        ctx,
        out,
    )
}

fn type_contains_payload_enum(ty: ValueType, ctx: &LowerCtx<'_, '_>) -> bool {
    match ty {
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => false,
        ValueType::Enum(id) => ctx.tables.enums[id.index()].has_payload(),
        ValueType::Record(id) => ctx.tables.records[id.index()]
            .fields
            .iter()
            .any(|f| type_contains_payload_enum(f.ty, ctx)),
    }
}

fn flat_enum_needs_eq_helper(enum_id: EnumId, ctx: &LowerCtx<'_, '_>) -> bool {
    let def = &ctx.tables.enums[enum_id.index()];
    let payload_variants = def.variants.iter().filter(|v| !v.fields.is_empty()).count();
    if payload_variants > 4 {
        return true;
    }
    def.variants.iter().any(|v| {
        v.fields
            .iter()
            .any(|&fty| type_contains_payload_enum(fty, ctx))
    })
}

fn lower_flat_value_eq_cond(
    ty: ValueType,
    equal: bool,
    lvals: &[ValueId],
    rvals: &[ValueId],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    let rel = if equal {
        Relation::Equal
    } else {
        Relation::NotEqual
    };
    match ty {
        ValueType::Scalar(sty) => Cond::Compare {
            rel,
            ty: sty,
            left: lvals[0],
            right: rvals[0],
        },
        ValueType::Bool => Cond::Compare {
            rel,
            ty: ScalarType::Int(IntegerType::U8),
            left: lvals[0],
            right: rvals[0],
        },
        ValueType::String => Cond::StringEq {
            equal,
            left: lvals[0],
            right: rvals[0],
        },
        ValueType::Enum(id) => {
            if !ctx.tables.enums[id.index()].has_payload() {
                Cond::Compare {
                    rel,
                    ty: ScalarType::Int(IntegerType::U8),
                    left: lvals[0],
                    right: rvals[0],
                }
            } else {
                let val = lower_flat_value_eq_val(ty, equal, lvals, rvals, ctx, out);
                emit_u8_nonzero_cond(val, ctx, out)
            }
        }
        ValueType::Record(id) => {
            if ctx.tables.records[id.index()].fields.len() == 1 {
                let fty = ctx.tables.records[id.index()].fields[0].ty;
                lower_flat_value_eq_cond(fty, equal, lvals, rvals, ctx, out)
            } else {
                let val = lower_flat_value_eq_val(ty, equal, lvals, rvals, ctx, out);
                emit_u8_nonzero_cond(val, ctx, out)
            }
        }
    }
}

fn lower_flat_fields_eq_val(
    equal: bool,
    fields: &[(ValueType, Vec<ValueId>, Vec<ValueId>)],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    if fields.is_empty() {
        let val = ctx.values.push(u8_ty);
        out.push(Stmt::Def(val, Op::ConstBits(u64::from(equal))));
        return val;
    }
    if fields.len() == 1 {
        let (fty, fl, fr) = &fields[0];
        return lower_flat_value_eq_val(*fty, equal, fl, fr, ctx, out);
    }
    let res_var = ctx.frame.mint(u8_ty);
    let stop_val = u64::from(!equal);
    for (i, (fty, fl, fr)) in fields.iter().enumerate() {
        if i == 0 {
            let v = lower_flat_value_eq_val(*fty, equal, fl, fr, ctx, out);
            out.push(Stmt::StoreVar(res_var, v));
        } else {
            let cur = ctx.values.push(u8_ty);
            let stop_c = ctx.values.push(u8_ty);
            out.push(Stmt::Def(cur, Op::LoadVar(res_var)));
            out.push(Stmt::Def(stop_c, Op::ConstBits(stop_val)));
            let mut step = Vec::new();
            let v = lower_flat_value_eq_val(*fty, equal, fl, fr, ctx, &mut step);
            step.push(Stmt::StoreVar(res_var, v));
            out.push(Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: Relation::NotEqual,
                    ty: u8_ty,
                    left: cur,
                    right: stop_c,
                },
                then_stmts: step,
                else_stmts: Vec::new(),
            });
        }
    }
    let out_val = ctx.values.push(u8_ty);
    out.push(Stmt::Def(out_val, Op::LoadVar(res_var)));
    out_val
}

fn lower_payload_enum_eq_flat(
    enum_id: EnumId,
    equal: bool,
    lvals: &[ValueId],
    rvals: &[ValueId],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let def = &ctx.tables.enums[enum_id.index()];
    let EnumLayout::Flat {
        variant_field_slots: field_slots_all,
        ..
    } = &ctx.tables.enum_layouts[enum_id.index()]
    else {
        unreachable!("flat enum expected");
    };
    let l_tag = lvals[0];
    let r_tag = rvals[0];

    let res_var = ctx.frame.mint(u8_ty);
    let mismatch_c = ctx.values.push(u8_ty);
    out.push(Stmt::Def(mismatch_c, Op::ConstBits(u64::from(!equal))));
    out.push(Stmt::StoreVar(res_var, mismatch_c));

    let mut same_tag_stmts = Vec::new();
    let unit_match_c = ctx.values.push(u8_ty);
    same_tag_stmts.push(Stmt::Def(unit_match_c, Op::ConstBits(u64::from(equal))));
    same_tag_stmts.push(Stmt::StoreVar(res_var, unit_match_c));

    for (tag, vdef) in def.variants.iter().enumerate() {
        if vdef.fields.is_empty() {
            continue;
        }
        let field_slots = &field_slots_all[tag];
        let fields: Vec<(ValueType, Vec<ValueId>, Vec<ValueId>)> = vdef
            .fields
            .iter()
            .zip(field_slots)
            .map(|(&fty, slots)| {
                let fl: Vec<ValueId> = slots.iter().map(|&s| lvals[s]).collect();
                let fr: Vec<ValueId> = slots.iter().map(|&s| rvals[s]).collect();
                (fty, fl, fr)
            })
            .collect();
        let tag_c = ctx.values.push(u8_ty);
        same_tag_stmts.push(Stmt::Def(tag_c, Op::ConstBits(tag as u64)));
        let mut arm_stmts = Vec::new();
        let v_val = lower_flat_fields_eq_val(equal, &fields, ctx, &mut arm_stmts);
        arm_stmts.push(Stmt::StoreVar(res_var, v_val));
        same_tag_stmts.push(Stmt::IfStmt {
            cond: Cond::Compare {
                rel: Relation::Equal,
                ty: u8_ty,
                left: l_tag,
                right: tag_c,
            },
            then_stmts: arm_stmts,
            else_stmts: Vec::new(),
        });
    }

    out.push(Stmt::IfStmt {
        cond: Cond::Compare {
            rel: Relation::Equal,
            ty: u8_ty,
            left: l_tag,
            right: r_tag,
        },
        then_stmts: same_tag_stmts,
        else_stmts: Vec::new(),
    });
    let final_val = ctx.values.push(u8_ty);
    out.push(Stmt::Def(final_val, Op::LoadVar(res_var)));
    final_val
}

fn ensure_flat_eq_enum_helper(enum_id: EnumId, ctx: &mut LowerCtx<'_, '_>) -> FuncId {
    let key = EqHelperKey::Enum(enum_id);
    if let Some(&fid) = ctx.eq_helpers.map.get(&key) {
        return fid;
    }
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let slot_tys = ctx.tables.enum_layouts[enum_id.index()].flat_leaves().to_vec();
    let n = slot_tys.len();
    let mut local_types: Vec<ScalarType> = Vec::with_capacity(2 * n + 1);
    let mut params: Vec<LowerParam> = Vec::with_capacity(2 * n);
    for &ty in &slot_tys {
        let lid = LocalId::from_index(local_types.len());
        local_types.push(ty);
        params.push(LowerParam::Scalar(lid));
    }
    for &ty in &slot_tys {
        let lid = LocalId::from_index(local_types.len());
        local_types.push(ty);
        params.push(LowerParam::Scalar(lid));
    }
    let mut slot_local_words: PrimaryMap<SlotLocalId, u32> = PrimaryMap::new();
    let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
    let mut body = Vec::new();
    let mut lvals = Vec::with_capacity(n);
    let mut rvals = Vec::with_capacity(n);
    for (i, &ty) in slot_tys.iter().enumerate() {
        let lv = values.push(ty);
        body.push(Stmt::Def(lv, Op::LoadVar(Var::Local(LocalId::from_index(i)))));
        lvals.push(lv);
    }
    for (i, &ty) in slot_tys.iter().enumerate() {
        let rv = values.push(ty);
        body.push(Stmt::Def(
            rv,
            Op::LoadVar(Var::Local(LocalId::from_index(n + i))),
        ));
        rvals.push(rv);
    }

    let res_val = {
        let mut helper_ctx = LowerCtx {
            tables: ctx.tables,
            strings: ctx.strings,
            enum_tables: ctx.enum_tables,
            bool_fmt_idx: ctx.bool_fmt_idx,
            eq_helpers: ctx.eq_helpers,
            frame: VarFrame::Local(&mut local_types, &mut slot_local_words),
            values: &mut values,
            for_step: None,
            local_array_clears: &[],
            local_slot_array_clears: &[],
            match_binds: BTreeMap::new(),
            match_slot_binds: BTreeMap::new(),
        };
        lower_payload_enum_eq_flat(enum_id, true, &lvals, &rvals, &mut helper_ctx, &mut body)
    };
    body.push(Stmt::Return(vec![res_val]));

    let fid = FuncId::from_index(ctx.eq_helpers.base_func_id + ctx.eq_helpers.funcs.len());
    ctx.eq_helpers.funcs.push(LowerFunc {
        params,
        local_types,
        array_param_count: 0,
        ret_tys: vec![u8_ty],
        value_types: values.iter().map(|(_, &ty)| ty).collect(),
        slot_local_words,
        slot_param_words: PrimaryMap::new(),
        slot_array_param_layouts: PrimaryMap::new(),
        ret_slot_words: None,
        body,
    });
    ctx.eq_helpers
        .names
        .push(format!("__eq_enum_{}", ctx.tables.enums[enum_id.index()].name));
    ctx.eq_helpers.map.insert(key, fid);
    fid
}

fn lower_slot_field_eq_val(
    fty: ValueType,
    l_slot: SlotRef,
    r_slot: SlotRef,
    offset: u32,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    if is_slot_type(fty, ctx.tables.layouts, ctx.tables.enum_layouts) {
        let fid = ensure_slot_eq_helper(fty, ctx);
        let u8_ty = ScalarType::Int(IntegerType::U8);
        let res = ctx.values.push(u8_ty);
        out.push(Stmt::Def(
            res,
            Op::Call {
                func: fid,
                args: vec![
                    LowerArg::Slot {
                        slot: l_slot,
                        offset,
                    },
                    LowerArg::Slot {
                        slot: r_slot,
                        offset,
                    },
                ],
            },
        ));
        res
    } else {
        let lvals = emit_slot_get_flat(l_slot, offset, fty, ctx, out);
        let rvals = emit_slot_get_flat(r_slot, offset, fty, ctx, out);
        lower_flat_value_eq_val(fty, true, &lvals, &rvals, ctx, out)
    }
}

fn lower_slot_fields_eq_sequence(
    fields: &[(ValueType, u32)],
    l_slot: SlotRef,
    r_slot: SlotRef,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    if fields.is_empty() {
        let v = ctx.values.push(u8_ty);
        out.push(Stmt::Def(v, Op::ConstBits(1)));
        return v;
    }
    if fields.len() == 1 {
        return lower_slot_field_eq_val(fields[0].0, l_slot, r_slot, fields[0].1, ctx, out);
    }
    let res_var = ctx.frame.mint(u8_ty);
    for (i, &(fty, off)) in fields.iter().enumerate() {
        if i == 0 {
            let v = lower_slot_field_eq_val(fty, l_slot, r_slot, off, ctx, out);
            out.push(Stmt::StoreVar(res_var, v));
        } else {
            let cur = ctx.values.push(u8_ty);
            let zero = ctx.values.push(u8_ty);
            out.push(Stmt::Def(cur, Op::LoadVar(res_var)));
            out.push(Stmt::Def(zero, Op::ConstBits(0)));
            let mut step = Vec::new();
            let v = lower_slot_field_eq_val(fty, l_slot, r_slot, off, ctx, &mut step);
            step.push(Stmt::StoreVar(res_var, v));
            out.push(Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: Relation::NotEqual,
                    ty: u8_ty,
                    left: cur,
                    right: zero,
                },
                then_stmts: step,
                else_stmts: Vec::new(),
            });
        }
    }
    let out_val = ctx.values.push(u8_ty);
    out.push(Stmt::Def(out_val, Op::LoadVar(res_var)));
    out_val
}

enum SlotEqKind {
    Record(RecordId),
    Enum(EnumId),
}

fn ensure_slot_eq_helper(ty: ValueType, ctx: &mut LowerCtx<'_, '_>) -> FuncId {
    let (kind, key, helper_name) = match ty {
        ValueType::Record(id) => (
            SlotEqKind::Record(id),
            EqHelperKey::Record(id),
            format!("__eq_rec_{}", ctx.tables.records[id.index()].name),
        ),
        ValueType::Enum(id) => (
            SlotEqKind::Enum(id),
            EqHelperKey::Enum(id),
            format!("__eq_enum_{}", ctx.tables.enums[id.index()].name),
        ),
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => {
            let ValueType::Record(id) = ty else {
                unreachable!("slot eq helper called on scalar");
            };
            (SlotEqKind::Record(id), EqHelperKey::Record(id), String::new())
        }
    };
    if let Some(&fid) = ctx.eq_helpers.map.get(&key) {
        return fid;
    }

    let words = type_word_count(ty, ctx.tables.layouts, ctx.tables.enum_layouts);
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let mut slot_param_words: PrimaryMap<SlotParamId, u32> = PrimaryMap::new();
    let lp = slot_param_words.push(words);
    let rp = slot_param_words.push(words);
    let params = vec![LowerParam::Slot(lp), LowerParam::Slot(rp)];
    let mut local_types: Vec<ScalarType> = Vec::new();
    let mut slot_local_words: PrimaryMap<SlotLocalId, u32> = PrimaryMap::new();
    let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
    let mut body = Vec::new();

    let l_slot = SlotRef::Param(lp);
    let r_slot = SlotRef::Param(rp);

    let res_val = {
        let mut helper_ctx = LowerCtx {
            tables: ctx.tables,
            strings: ctx.strings,
            enum_tables: ctx.enum_tables,
            bool_fmt_idx: ctx.bool_fmt_idx,
            eq_helpers: ctx.eq_helpers,
            frame: VarFrame::Local(&mut local_types, &mut slot_local_words),
            values: &mut values,
            for_step: None,
            local_array_clears: &[],
            local_slot_array_clears: &[],
            match_binds: BTreeMap::new(),
            match_slot_binds: BTreeMap::new(),
        };
        match kind {
            SlotEqKind::Record(id) => {
                let fields: Vec<(ValueType, u32)> = helper_ctx.tables.records[id.index()]
                    .fields
                    .iter()
                    .zip(&helper_ctx.tables.layouts[id.index()].field_ranges)
                    .map(|(f, &(start, _))| (f.ty, start))
                    .collect();
                lower_slot_fields_eq_sequence(&fields, l_slot, r_slot, &mut helper_ctx, &mut body)
            }
            SlotEqKind::Enum(id) => {
                let l_tag = helper_ctx.values.push(u8_ty);
                body.push(Stmt::Def(
                    l_tag,
                    Op::SlotGetWord {
                        src: l_slot,
                        offset: 0,
                        ty: u8_ty,
                    },
                ));
                let r_tag = helper_ctx.values.push(u8_ty);
                body.push(Stmt::Def(
                    r_tag,
                    Op::SlotGetWord {
                        src: r_slot,
                        offset: 0,
                        ty: u8_ty,
                    },
                ));
                let res_var = helper_ctx.frame.mint(u8_ty);
                let false_c = helper_ctx.values.push(u8_ty);
                body.push(Stmt::Def(false_c, Op::ConstBits(0)));
                body.push(Stmt::StoreVar(res_var, false_c));

                let mut same_tag_stmts = Vec::new();
                let true_c = helper_ctx.values.push(u8_ty);
                same_tag_stmts.push(Stmt::Def(true_c, Op::ConstBits(1)));
                same_tag_stmts.push(Stmt::StoreVar(res_var, true_c));

                let EnumLayout::Slot {
                    variant_field_ranges,
                    ..
                } = &helper_ctx.tables.enum_layouts[id.index()]
                else {
                    unreachable!("slot enum expected");
                };
                let ranges_all = variant_field_ranges.clone();
                let variants = helper_ctx.tables.enums[id.index()].variants.clone();
                for (tag, (vdef, vranges)) in variants.iter().zip(ranges_all).enumerate() {
                    if vdef.fields.is_empty() {
                        continue;
                    }
                    let fields: Vec<(ValueType, u32)> = vdef
                        .fields
                        .iter()
                        .copied()
                        .zip(vranges.iter().map(|&(s, _)| s))
                        .collect();
                    let tag_c = helper_ctx.values.push(u8_ty);
                    same_tag_stmts.push(Stmt::Def(tag_c, Op::ConstBits(tag as u64)));
                    let mut arm_stmts = Vec::new();
                    let v_val = lower_slot_fields_eq_sequence(
                        &fields,
                        l_slot,
                        r_slot,
                        &mut helper_ctx,
                        &mut arm_stmts,
                    );
                    arm_stmts.push(Stmt::StoreVar(res_var, v_val));
                    same_tag_stmts.push(Stmt::IfStmt {
                        cond: Cond::Compare {
                            rel: Relation::Equal,
                            ty: u8_ty,
                            left: l_tag,
                            right: tag_c,
                        },
                        then_stmts: arm_stmts,
                        else_stmts: Vec::new(),
                    });
                }

                body.push(Stmt::IfStmt {
                    cond: Cond::Compare {
                        rel: Relation::Equal,
                        ty: u8_ty,
                        left: l_tag,
                        right: r_tag,
                    },
                    then_stmts: same_tag_stmts,
                    else_stmts: Vec::new(),
                });
                let final_val = helper_ctx.values.push(u8_ty);
                body.push(Stmt::Def(final_val, Op::LoadVar(res_var)));
                final_val
            }
        }
    };
    body.push(Stmt::Return(vec![res_val]));

    let fid = FuncId::from_index(ctx.eq_helpers.base_func_id + ctx.eq_helpers.funcs.len());
    ctx.eq_helpers.funcs.push(LowerFunc {
        params,
        local_types,
        array_param_count: 0,
        ret_tys: vec![u8_ty],
        value_types: values.iter().map(|(_, &ty)| ty).collect(),
        slot_local_words,
        slot_param_words,
        slot_array_param_layouts: PrimaryMap::new(),
        ret_slot_words: None,
        body,
    });
    ctx.eq_helpers.names.push(helper_name);
    ctx.eq_helpers.map.insert(key, fid);
    fid
}

fn lower_flat_value_eq_val(
    ty: ValueType,
    equal: bool,
    lvals: &[ValueId],
    rvals: &[ValueId],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    match ty {
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => {
            let cond = lower_flat_value_eq_cond(ty, equal, lvals, rvals, ctx, out);
            emit_cond_as_u8(cond, ctx, out)
        }
        ValueType::Record(record_id) => {
            let def = &ctx.tables.records[record_id.index()];
            let layout = &ctx.tables.layouts[record_id.index()];
            let fields: Vec<(ValueType, Vec<ValueId>, Vec<ValueId>)> = def
                .fields
                .iter()
                .zip(&layout.field_ranges)
                .map(|(f, &(start, end))| {
                    let s = start as usize;
                    let e = end as usize;
                    (f.ty, lvals[s..e].to_vec(), rvals[s..e].to_vec())
                })
                .collect();
            lower_flat_fields_eq_val(equal, &fields, ctx, out)
        }
        ValueType::Enum(enum_id) => {
            let def = &ctx.tables.enums[enum_id.index()];
            if !def.has_payload() {
                let cond = lower_flat_value_eq_cond(ty, equal, lvals, rvals, ctx, out);
                return emit_cond_as_u8(cond, ctx, out);
            }
            if flat_enum_needs_eq_helper(enum_id, ctx) {
                let fid = ensure_flat_eq_enum_helper(enum_id, ctx);
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let mut args = Vec::with_capacity(lvals.len() + rvals.len());
                for &v in lvals {
                    args.push(LowerArg::Scalar(v));
                }
                for &v in rvals {
                    args.push(LowerArg::Scalar(v));
                }
                let eq_res = ctx.values.push(u8_ty);
                out.push(Stmt::Def(eq_res, Op::Call { func: fid, args }));
                invert_u8_if_needed(eq_res, equal, ctx, out)
            } else {
                lower_payload_enum_eq_flat(enum_id, equal, lvals, rvals, ctx, out)
            }
        }
    }
}

pub(crate) fn lower_compound_eq_val(
    ty: ValueType,
    equal: bool,
    left: &ScalarExpr,
    right: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    if is_slot_type(ty, ctx.tables.layouts, ctx.tables.enum_layouts) {
        let (mut l_slot, mut l_off) = lower_to_slot_ref(left, ctx, out);
        if matches!(l_slot, SlotRef::Global(_)) && expr_contains_call(right) {
            let words = type_word_count(ty, ctx.tables.layouts, ctx.tables.enum_layouts);
            let snap = ctx.frame.mint_slot(words);
            out.push(Stmt::SlotCopy {
                dst: snap,
                dst_off: 0,
                src: l_slot,
                src_off: l_off,
                len: words,
            });
            l_slot = snap;
            l_off = 0;
        }
        let (r_slot, r_off) = lower_to_slot_ref(right, ctx, out);
        let fid = ensure_slot_eq_helper(ty, ctx);
        let u8_ty = ScalarType::Int(IntegerType::U8);
        let eq_res = ctx.values.push(u8_ty);
        out.push(Stmt::Def(
            eq_res,
            Op::Call {
                func: fid,
                args: vec![
                    LowerArg::Slot {
                        slot: l_slot,
                        offset: l_off,
                    },
                    LowerArg::Slot {
                        slot: r_slot,
                        offset: r_off,
                    },
                ],
            },
        ));
        return invert_u8_if_needed(eq_res, equal, ctx, out);
    }
    let lvals = lower_expr(left, ctx, out);
    let rvals = lower_expr(right, ctx, out);
    lower_flat_value_eq_val(ty, equal, &lvals, &rvals, ctx, out)
}

pub(crate) fn lower_compound_cond(
    ty: ValueType,
    equal: bool,
    left: &ScalarExpr,
    right: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    if is_slot_type(ty, ctx.tables.layouts, ctx.tables.enum_layouts) {
        let v = lower_compound_eq_val(ty, equal, left, right, ctx, out);
        return emit_u8_nonzero_cond(v, ctx, out);
    }
    let lvals = lower_expr(left, ctx, out);
    let rvals = lower_expr(right, ctx, out);
    lower_flat_value_eq_cond(ty, equal, &lvals, &rvals, ctx, out)
}
