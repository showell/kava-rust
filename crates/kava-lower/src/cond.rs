use kava_check::{BoolExpr, EnumId, ScalarExpr, ValueType};
use kava_vocab::{Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::{
    lower_expr, lower_val, Cond, FuncId, LocalId, LowerArg, LowerCtx, LowerFunc, Op, ParamSlot,
    Stmt, ValueId, Var, VarFrame,
};

fn is_compound_eq(ty: ValueType, ctx: &LowerCtx<'_, '_>) -> bool {
    match ty {
        ValueType::Record(_) => true,
        ValueType::Enum(id) => ctx.tables.enums[id.index()].has_payload(),
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => false,
    }
}

fn emit_cond_as_u8(cond: Cond, ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) -> ValueId {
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

fn emit_u8_nonzero_cond(val: ValueId, ctx: &mut LowerCtx<'_, '_>, out: &mut Vec<Stmt>) -> Cond {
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

fn lower_value_eq_cond(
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
                let val = lower_value_eq_val(ty, equal, lvals, rvals, ctx, out);
                emit_u8_nonzero_cond(val, ctx, out)
            }
        }
        ValueType::Record(id) => {
            if ctx.tables.records[id.index()].fields.len() == 1 {
                let fty = ctx.tables.records[id.index()].fields[0].ty;
                lower_value_eq_cond(fty, equal, lvals, rvals, ctx, out)
            } else {
                let val = lower_value_eq_val(ty, equal, lvals, rvals, ctx, out);
                emit_u8_nonzero_cond(val, ctx, out)
            }
        }
    }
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

fn enum_needs_eq_helper(enum_id: EnumId, ctx: &LowerCtx<'_, '_>) -> bool {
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

fn lower_fields_eq_val(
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
        return lower_value_eq_val(*fty, equal, fl, fr, ctx, out);
    }
    // Flat sequential short-circuit via a single temp u8 var: O(1) nesting depth
    // regardless of how many fields a record or enum variant contains.
    let res_var = ctx.frame.mint(u8_ty);

    let stop_val = u64::from(!equal);
    for (i, (fty, fl, fr)) in fields.iter().enumerate() {
        if i == 0 {
            let v = lower_value_eq_val(*fty, equal, fl, fr, ctx, out);
            out.push(Stmt::StoreVar(res_var, v));
        } else {
            let cur = ctx.values.push(u8_ty);
            let stop_c = ctx.values.push(u8_ty);
            out.push(Stmt::Def(cur, Op::LoadVar(res_var)));
            out.push(Stmt::Def(stop_c, Op::ConstBits(stop_val)));
            let mut step = Vec::new();
            let v = lower_value_eq_val(*fty, equal, fl, fr, ctx, &mut step);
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

/// Lowers `==`/`!=` on a payload enum with O(1) statement nesting depth using
/// a single temp `u8` variable and flat per-variant checks.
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
    let layout = &ctx.tables.enum_layouts[enum_id.index()];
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
        let field_slots = &layout.variant_field_slots[tag];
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
        let v_val = lower_fields_eq_val(equal, &fields, ctx, &mut arm_stmts);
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

/// Synthesizes (and caches) a dedicated `LowerFunc` implementing `==` for a
/// large or nested payload enum so nested enum equality stays O(N + M) instead
/// of multiplying variant counts across nesting levels.
fn ensure_eq_enum_helper(enum_id: EnumId, ctx: &mut LowerCtx<'_, '_>) -> FuncId {
    if let Some(&fid) = ctx.eq_helpers.map.get(&enum_id) {
        return fid;
    }
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let slot_tys = ctx.tables.enum_layouts[enum_id.index()].leaves.clone();
    let n = slot_tys.len();
    let mut local_types: Vec<ScalarType> = Vec::with_capacity(2 * n + 1);
    let mut params: Vec<ParamSlot> = Vec::with_capacity(2 * n);
    for &ty in &slot_tys {
        let lid = LocalId::from_index(local_types.len());
        local_types.push(ty);
        params.push(ParamSlot::Scalar(lid));
    }
    for &ty in &slot_tys {
        let lid = LocalId::from_index(local_types.len());
        local_types.push(ty);
        params.push(ParamSlot::Scalar(lid));
    }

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
            frame: VarFrame::Local(&mut local_types),
            values: &mut values,
            for_step: None,
            local_array_clears: &[],
            match_binds: std::collections::BTreeMap::new(),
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
        body,
    });
    ctx.eq_helpers.map.insert(enum_id, fid);
    fid
}

fn lower_value_eq_val(
    ty: ValueType,
    equal: bool,
    lvals: &[ValueId],
    rvals: &[ValueId],
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    match ty {
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => {
            let cond = lower_value_eq_cond(ty, equal, lvals, rvals, ctx, out);
            emit_cond_as_u8(cond, ctx, out)
        }
        ValueType::Record(record_id) => {
            let def = &ctx.tables.records[record_id.index()];
            let layout = &ctx.tables.layouts[record_id.index()];
            let fields: Vec<(ValueType, Vec<ValueId>, Vec<ValueId>)> = def
                .fields
                .iter()
                .zip(&layout.field_ranges)
                .map(|(f, &(start, end))| (f.ty, lvals[start..end].to_vec(), rvals[start..end].to_vec()))
                .collect();
            lower_fields_eq_val(equal, &fields, ctx, out)
        }
        ValueType::Enum(enum_id) => {
            let def = &ctx.tables.enums[enum_id.index()];
            if !def.has_payload() {
                let cond = lower_value_eq_cond(ty, equal, lvals, rvals, ctx, out);
                return emit_cond_as_u8(cond, ctx, out);
            }
            if enum_needs_eq_helper(enum_id, ctx) {
                let fid = ensure_eq_enum_helper(enum_id, ctx);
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
                if equal {
                    eq_res
                } else {
                    let zero = ctx.values.push(u8_ty);
                    out.push(Stmt::Def(zero, Op::ConstBits(0)));
                    emit_cond_as_u8(
                        Cond::Compare {
                            rel: Relation::Equal,
                            ty: u8_ty,
                            left: eq_res,
                            right: zero,
                        },
                        ctx,
                        out,
                    )
                }
            } else {
                lower_payload_enum_eq_flat(enum_id, equal, lvals, rvals, ctx, out)
            }
        }
    }
}

fn lower_compound_eq_val(
    ty: ValueType,
    equal: bool,
    left: &ScalarExpr,
    right: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let lvals = lower_expr(left, ctx, out);
    let rvals = lower_expr(right, ctx, out);
    lower_value_eq_val(ty, equal, &lvals, &rvals, ctx, out)
}

fn lower_compound_cond(
    ty: ValueType,
    equal: bool,
    left: &ScalarExpr,
    right: &ScalarExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    let lvals = lower_expr(left, ctx, out);
    let rvals = lower_expr(right, ctx, out);
    lower_value_eq_cond(ty, equal, &lvals, &rvals, ctx, out)
}

pub(crate) fn lower_bool_val(
    cond: &BoolExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    match cond {
        BoolExpr::Literal(b) => {
            let val = ctx.values.push(u8_ty);
            out.push(Stmt::Def(val, Op::ConstBits(u64::from(*b))));
            val
        }
        BoolExpr::Value(expr) => lower_val(expr, ctx, out),
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            if is_compound_eq(*ty, ctx) {
                lower_compound_eq_val(*ty, *rel == Relation::Equal, left, right, ctx, out)
            } else {
                let c = lower_cond(cond, ctx, out);
                emit_cond_as_u8(c, ctx, out)
            }
        }
        BoolExpr::Not(inner) => {
            if let BoolExpr::Compare {
                rel,
                ty,
                left,
                right,
            } = inner.as_ref()
            {
                if is_compound_eq(*ty, ctx) {
                    return lower_compound_eq_val(
                        *ty,
                        *rel == Relation::NotEqual,
                        left,
                        right,
                        ctx,
                        out,
                    );
                }
            }
            let c = lower_cond(inner, ctx, out);
            let zero = ctx.values.push(u8_ty);
            let one = ctx.values.push(u8_ty);
            let dst = ctx.values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                then_result: zero,
                else_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                else_result: one,
                dst,
            });
            dst
        }
        BoolExpr::And(_, _) => {
            let mut terms = Vec::new();
            collect_and_terms(cond, &mut terms);
            if terms.len() == 2 {
                let c = lower_cond(terms[0], ctx, out);
                let mut then_stmts = Vec::new();
                let then_result = lower_bool_val(terms[1], ctx, &mut then_stmts);
                let zero = ctx.values.push(u8_ty);
                let dst = ctx.values.push(u8_ty);
                out.push(Stmt::IfElse {
                    cond: c,
                    then_stmts,
                    then_result,
                    else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                    else_result: zero,
                    dst,
                });
                dst
            } else {
                lower_bool_chain_flat(&terms, true, ctx, out)
            }
        }
        BoolExpr::Or(_, _) => {
            let mut terms = Vec::new();
            collect_or_terms(cond, &mut terms);
            if terms.len() == 2 {
                let c = lower_cond(terms[0], ctx, out);
                let one = ctx.values.push(u8_ty);
                let mut else_stmts = Vec::new();
                let else_result = lower_bool_val(terms[1], ctx, &mut else_stmts);
                let dst = ctx.values.push(u8_ty);
                out.push(Stmt::IfElse {
                    cond: c,
                    then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                    then_result: one,
                    else_stmts,
                    else_result,
                    dst,
                });
                dst
            } else {
                lower_bool_chain_flat(&terms, false, ctx, out)
            }
        }
    }
}

fn collect_and_terms<'a>(expr: &'a BoolExpr, out: &mut Vec<&'a BoolExpr>) {
    if let BoolExpr::And(l, r) = expr {
        collect_and_terms(l, out);
        collect_and_terms(r, out);
    } else {
        out.push(expr);
    }
}

fn collect_or_terms<'a>(expr: &'a BoolExpr, out: &mut Vec<&'a BoolExpr>) {
    if let BoolExpr::Or(l, r) = expr {
        collect_or_terms(l, out);
        collect_or_terms(r, out);
    } else {
        out.push(expr);
    }
}

/// Lowers a 3+-term `and`/`or` chain into flat sequential short-circuit
/// `IfStmt`s via a single temp `u8` var (O(1) nesting depth regardless of
/// chain length, preserving strict left-to-right short-circuit semantics).
fn lower_bool_chain_flat(
    terms: &[&BoolExpr],
    is_and: bool,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let res_var = ctx.frame.mint(u8_ty);
    // For `and`, short-circuit once `res_var == 0`; for `or`, once `res_var == 1`.
    let stop_val = u64::from(!is_and);
    for (i, term) in terms.iter().enumerate() {
        if i == 0 {
            let v = lower_bool_val(term, ctx, out);
            out.push(Stmt::StoreVar(res_var, v));
        } else {
            let cur = ctx.values.push(u8_ty);
            let stop_c = ctx.values.push(u8_ty);
            out.push(Stmt::Def(cur, Op::LoadVar(res_var)));
            out.push(Stmt::Def(stop_c, Op::ConstBits(stop_val)));
            let mut step = Vec::new();
            let v = lower_bool_val(term, ctx, &mut step);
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

pub(crate) fn lower_cond(
    cond: &BoolExpr,
    ctx: &mut LowerCtx<'_, '_>,
    out: &mut Vec<Stmt>,
) -> Cond {
    match cond {
        BoolExpr::Literal(b) => {
            let u8_ty = ScalarType::Int(IntegerType::U8);
            let lhs = ctx.values.push(u8_ty);
            let rhs = ctx.values.push(u8_ty);
            out.push(Stmt::Def(lhs, Op::ConstBits(u64::from(*b))));
            out.push(Stmt::Def(rhs, Op::ConstBits(1)));
            Cond::Compare {
                rel: Relation::Equal,
                ty: u8_ty,
                left: lhs,
                right: rhs,
            }
        }
        BoolExpr::Value(expr) => {
            let val = lower_val(expr, ctx, out);
            emit_u8_nonzero_cond(val, ctx, out)
        }
        BoolExpr::Compare {
            rel,
            ty: ValueType::Bool,
            left,
            right,
        } => Cond::Compare {
            rel: *rel,
            ty: ScalarType::Int(IntegerType::U8),
            left: lower_val(left, ctx, out),
            right: lower_val(right, ctx, out),
        },
        BoolExpr::Compare {
            rel,
            ty: ValueType::Record(record_id),
            left,
            right,
        } => lower_compound_cond(
            ValueType::Record(*record_id),
            *rel == Relation::Equal,
            left,
            right,
            ctx,
            out,
        ),
        BoolExpr::Compare {
            rel,
            ty: ValueType::String,
            left,
            right,
        } => Cond::StringEq {
            equal: *rel == Relation::Equal,
            left: lower_val(left, ctx, out),
            right: lower_val(right, ctx, out),
        },
        BoolExpr::Compare {
            rel,
            ty: ValueType::Scalar(ty),
            left,
            right,
        } => Cond::Compare {
            rel: *rel,
            ty: *ty,
            left: lower_val(left, ctx, out),
            right: lower_val(right, ctx, out),
        },
        BoolExpr::Compare {
            rel,
            ty: ValueType::Enum(id),
            left,
            right,
        } => {
            if ctx.tables.enums[id.index()].has_payload() {
                lower_compound_cond(
                    ValueType::Enum(*id),
                    *rel == Relation::Equal,
                    left,
                    right,
                    ctx,
                    out,
                )
            } else {
                Cond::Compare {
                    rel: *rel,
                    ty: ScalarType::Int(IntegerType::U8),
                    left: lower_val(left, ctx, out),
                    right: lower_val(right, ctx, out),
                }
            }
        }
        BoolExpr::Not(inner) => match inner.as_ref() {
            BoolExpr::Literal(b) => {
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let lhs = ctx.values.push(u8_ty);
                let rhs = ctx.values.push(u8_ty);
                out.push(Stmt::Def(lhs, Op::ConstBits(u64::from(!*b))));
                out.push(Stmt::Def(rhs, Op::ConstBits(1)));
                Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: lhs,
                    right: rhs,
                }
            }
            BoolExpr::Value(expr) => {
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let val = lower_val(expr, ctx, out);
                let zero = ctx.values.push(u8_ty);
                out.push(Stmt::Def(zero, Op::ConstBits(0)));
                Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: val,
                    right: zero,
                }
            }
            BoolExpr::Compare {
                rel,
                ty: ValueType::Bool,
                left,
                right,
            } => Cond::Compare {
                rel: rel.invert(),
                ty: ScalarType::Int(IntegerType::U8),
                left: lower_val(left, ctx, out),
                right: lower_val(right, ctx, out),
            },
            BoolExpr::Compare {
                rel,
                ty: ValueType::Record(record_id),
                left,
                right,
            } => lower_compound_cond(
                ValueType::Record(*record_id),
                *rel == Relation::NotEqual,
                left,
                right,
                ctx,
                out,
            ),
            BoolExpr::Compare {
                rel,
                ty: ValueType::String,
                left,
                right,
            } => Cond::StringEq {
                equal: *rel == Relation::NotEqual,
                left: lower_val(left, ctx, out),
                right: lower_val(right, ctx, out),
            },
            BoolExpr::Compare {
                rel,
                ty: ValueType::Scalar(ScalarType::Int(it)),
                left,
                right,
            } => Cond::Compare {
                rel: rel.invert(),
                ty: ScalarType::Int(*it),
                left: lower_val(left, ctx, out),
                right: lower_val(right, ctx, out),
            },
            BoolExpr::Compare {
                rel,
                ty: ValueType::Enum(id),
                left,
                right,
            } => {
                if ctx.tables.enums[id.index()].has_payload() {
                    lower_compound_cond(
                        ValueType::Enum(*id),
                        *rel == Relation::NotEqual,
                        left,
                        right,
                        ctx,
                        out,
                    )
                } else {
                    Cond::Compare {
                        rel: rel.invert(),
                        ty: ScalarType::Int(IntegerType::U8),
                        left: lower_val(left, ctx, out),
                        right: lower_val(right, ctx, out),
                    }
                }
            }
            BoolExpr::Compare {
                ty: ValueType::Scalar(ScalarType::F64),
                ..
            }
            | BoolExpr::Not(_)
            | BoolExpr::And(_, _)
            | BoolExpr::Or(_, _) => {
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let val = lower_bool_val(inner, ctx, out);
                let zero = ctx.values.push(u8_ty);
                out.push(Stmt::Def(zero, Op::ConstBits(0)));
                Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: val,
                    right: zero,
                }
            }
        },
        BoolExpr::And(_, _) | BoolExpr::Or(_, _) => {
            let val = lower_bool_val(cond, ctx, out);
            emit_u8_nonzero_cond(val, ctx, out)
        }
    }
}
