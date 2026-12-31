use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;
use kava_vocab::{IntegerType, PrimaryMap, ScalarType};

use crate::env::{
    ensure_fresh_name, ArrayInfo, ExprEnv, Frame, FuncSig, Mutability, ParamType, VarInfo,
};
use crate::ir::{
    ArrayGlobalId, ArrayParamId, ArrayRef, CheckedProgram, EnumDef, EnumId, EnumVariant, FuncDef,
    FuncId, GlobalId, LocalId, ParamSlot, RecordDef, RecordField, RecordId, ValueType, Var,
};
use crate::refusal::Refusal;
use crate::stmt::{always_returns, CheckCtx, LetTracker};

const MAX_AGGREGATE_LEAVES: usize = 64;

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

fn value_scalar_counts(
    ty: ValueType,
    record_counts: &PrimaryMap<RecordId, [usize; 6]>,
    enum_counts: &PrimaryMap<EnumId, [usize; 6]>,
) -> [usize; 6] {
    let mut out = [0usize; 6];
    match ty {
        ValueType::Scalar(s) => out[scalar_bucket(s)] = 1,
        ValueType::String => out[scalar_bucket(ScalarType::Int(IntegerType::U64))] = 1,
        ValueType::Record(id) => out = *record_counts.get(id),
        ValueType::Enum(id) => out = *enum_counts.get(id),
    }
    out
}

fn sum_counts(counts: [usize; 6]) -> usize {
    counts
        .into_iter()
        .fold(0usize, |acc, n| acc.saturating_add(n))
}

pub(crate) fn run(program: &parse::Program) -> Result<CheckedProgram, Refusal> {
    if program.items.is_empty() {
        return Err(Refusal::EmptyProgram);
    }
    let user_has_stmt = program
        .items
        .iter()
        .any(|i| matches!(i, parse::TopItem::Stmt(_)));
    let linked = crate::library::link_if_used(program);
    let (program, lib_count) = match &linked {
        Some((p, n)) => (p, *n),
        None => (program, 0),
    };

    let mut enum_defs: PrimaryMap<EnumId, EnumDef> = PrimaryMap::new();
    let mut enum_counts: PrimaryMap<EnumId, [usize; 6]> = PrimaryMap::new();
    let mut enum_names: BTreeMap<String, EnumId> = BTreeMap::new();
    let mut record_defs: PrimaryMap<RecordId, RecordDef> = PrimaryMap::new();
    let mut record_counts: PrimaryMap<RecordId, [usize; 6]> = PrimaryMap::new();
    let mut record_names: BTreeMap<String, RecordId> = BTreeMap::new();
    let mut func_table: PrimaryMap<FuncId, ()> = PrimaryMap::new();
    let mut func_names: BTreeMap<String, FuncSig> = BTreeMap::new();
    let mut global_table: PrimaryMap<GlobalId, ValueType> = PrimaryMap::new();
    let mut array_table: PrimaryMap<ArrayGlobalId, ValueType> = PrimaryMap::new();
    let mut global_vars: BTreeMap<String, VarInfo> = BTreeMap::new();
    let mut global_arrays: BTreeMap<String, ArrayInfo> = BTreeMap::new();
    let mut global_tracker = LetTracker::new();
    let mut checked_funcs = Vec::new();
    let mut stmts = Vec::new();

    for (item_idx, item) in program.items.iter().enumerate() {
        let is_lib = item_idx < lib_count;
        match item {
            parse::TopItem::Enum(e) => {
                if enum_names.contains_key(&e.name) {
                    return Err(Refusal::DuplicateEnum {
                        name: e.name.clone(),
                        at: e.name_at,
                    });
                }
                let env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &enum_defs,
                    records: &record_names,
                    record_defs: &record_defs,
                    vars: &global_vars,
                    arrays: &global_arrays,
                };
                ensure_fresh_name(&e.name, e.name_at, env, is_lib)?;
                if e.variants.len() > 256 {
                    return Err(Refusal::TooManyVariants {
                        enum_name: e.name.clone(),
                        at: e.name_at,
                    });
                }
                let mut seen = BTreeSet::new();
                let mut variants = Vec::with_capacity(e.variants.len());
                let mut max_payload = [0usize; 6];
                for v in &e.variants {
                    if !seen.insert(v.name.as_str()) {
                        return Err(Refusal::DuplicateVariant {
                            enum_name: e.name.clone(),
                            variant: v.name.clone(),
                            at: v.name_at,
                        });
                    }
                    let mut v_fields = Vec::with_capacity(v.fields.len());
                    let mut v_counts = [0usize; 6];
                    for fty in &v.fields {
                        if let parse::TypeName::Named(tname, tat) = fty {
                            if tname == &e.name {
                                return Err(Refusal::CyclicEnum {
                                    name: e.name.clone(),
                                    at: *tat,
                                });
                            }
                        }
                        let ty = env.resolve_type(fty)?;
                        let fc = value_scalar_counts(ty, &record_counts, &enum_counts);
                        for (dst, src) in v_counts.iter_mut().zip(fc) {
                            *dst = dst.saturating_add(src);
                        }
                        v_fields.push(ty);
                    }
                    for (dst, src) in max_payload.iter_mut().zip(v_counts) {
                        *dst = (*dst).max(src);
                    }
                    variants.push(EnumVariant {
                        name: v.name.clone(),
                        fields: v_fields,
                    });
                }
                let mut total_counts = max_payload;
                total_counts[scalar_bucket(ScalarType::Int(IntegerType::U8))] =
                    total_counts[scalar_bucket(ScalarType::Int(IntegerType::U8))].saturating_add(1);
                let leaves = sum_counts(total_counts);
                if leaves > MAX_AGGREGATE_LEAVES {
                    return Err(Refusal::EnumTooLarge {
                        name: e.name.clone(),
                        leaves,
                        limit: MAX_AGGREGATE_LEAVES,
                        at: e.name_at,
                    });
                }
                let id = enum_defs.push(EnumDef {
                    name: e.name.clone(),
                    variants,
                });
                let count_id = enum_counts.push(total_counts);
                debug_assert_eq!(id, count_id);
                enum_names.insert(e.name.clone(), id);
            }
            parse::TopItem::Record(r) => {
                if record_names.contains_key(&r.name) {
                    return Err(Refusal::DuplicateRecord {
                        name: r.name.clone(),
                        at: r.name_at,
                    });
                }
                let resolve_env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &enum_defs,
                    records: &record_names,
                    record_defs: &record_defs,
                    vars: &global_vars,
                    arrays: &global_arrays,
                };
                ensure_fresh_name(&r.name, r.name_at, resolve_env, is_lib)?;
                let mut seen = BTreeSet::new();
                let mut fields = Vec::with_capacity(r.fields.len());
                let mut total_counts = [0usize; 6];
                for f in &r.fields {
                    if !seen.insert(f.name.as_str()) {
                        return Err(Refusal::DuplicateField {
                            record_name: r.name.clone(),
                            field: f.name.clone(),
                            at: f.name_at,
                        });
                    }
                    if let parse::TypeName::Named(tname, tat) = &f.ty {
                        if tname == &r.name {
                            return Err(Refusal::CyclicRecord {
                                name: r.name.clone(),
                                at: *tat,
                            });
                        }
                    }
                    let ty = resolve_env.resolve_type(&f.ty)?;
                    let fc = value_scalar_counts(ty, &record_counts, &enum_counts);
                    for (dst, src) in total_counts.iter_mut().zip(fc) {
                        *dst = dst.saturating_add(src);
                    }
                    fields.push(RecordField {
                        name: f.name.clone(),
                        ty,
                    });
                }
                let leaves = sum_counts(total_counts);
                if leaves > MAX_AGGREGATE_LEAVES {
                    return Err(Refusal::RecordTooLarge {
                        name: r.name.clone(),
                        leaves,
                        limit: MAX_AGGREGATE_LEAVES,
                        at: r.name_at,
                    });
                }
                let id = record_defs.push(RecordDef {
                    name: r.name.clone(),
                    fields,
                });
                let count_id = record_counts.push(total_counts);
                debug_assert_eq!(id, count_id);
                record_names.insert(r.name.clone(), id);
            }
            parse::TopItem::Stmt(stmt) => {
                let mut ctx = CheckCtx {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &enum_defs,
                    records: &record_names,
                    record_defs: &record_defs,
                    frame: Frame::Global(&mut global_table),
                    vars: &mut global_vars,
                    array_table: &mut array_table,
                    arrays: &mut global_arrays,
                    in_func: None,
                    in_loop: false,
                    at_top_level: true,
                    allow_lib_public: is_lib,
                    tracker: &mut global_tracker,
                };
                let mut one = ctx.check_stmts(std::slice::from_ref(stmt))?;
                stmts.append(&mut one);
            }
            parse::TopItem::Func(f) => {
                if func_names.contains_key(&f.name) {
                    return Err(Refusal::DuplicateFunction {
                        name: f.name.clone(),
                        at: f.name_at,
                    });
                }
                let resolve_env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &enum_defs,
                    records: &record_names,
                    record_defs: &record_defs,
                    vars: &global_vars,
                    arrays: &global_arrays,
                };
                ensure_fresh_name(&f.name, f.name_at, resolve_env, is_lib)?;
                let ret_ty = match &f.ret_ty {
                    parse::ReturnType::Value(t) => Some(resolve_env.resolve_type(t)?),
                    parse::ReturnType::Void => None,
                };
                let mut params = Vec::with_capacity(f.params.len());
                for p in &f.params {
                    match &p.ty {
                        parse::TypeSpec::Single(t) => {
                            params.push(ParamType::Scalar(resolve_env.resolve_type(t)?));
                        }
                        parse::TypeSpec::Array(t) => {
                            let elem_ty = resolve_env.resolve_type(t)?;
                            params.push(ParamType::Array(elem_ty));
                        }
                    }
                }
                let id = func_table.push(());
                func_names.insert(
                    f.name.clone(),
                    FuncSig {
                        id,
                        params: params.clone(),
                        ret_ty,
                    },
                );

                let global_consts: BTreeMap<String, VarInfo> = global_vars
                    .iter()
                    .filter(|(_, info)| info.mutability == Mutability::Const)
                    .map(|(k, v)| (k.clone(), *v))
                    .collect();
                let mut locals: PrimaryMap<LocalId, ValueType> = PrimaryMap::new();
                let mut array_params_map: PrimaryMap<ArrayParamId, ValueType> = PrimaryMap::new();
                let mut local_vars: BTreeMap<String, VarInfo> = global_consts;
                let mut func_arrays = global_arrays.clone();
                let mut param_slots = Vec::with_capacity(f.params.len());
                for (p, &param_ty) in f.params.iter().zip(&params) {
                    let param_env = ExprEnv {
                        funcs: &func_names,
                        enums: &enum_names,
                        enum_defs: &enum_defs,
                        records: &record_names,
                        record_defs: &record_defs,
                        vars: &local_vars,
                        arrays: &func_arrays,
                    };
                    ensure_fresh_name(&p.name, p.at, param_env, is_lib)?;
                    match param_ty {
                        ParamType::Scalar(ty) => {
                            let id = locals.push(ty);
                            param_slots.push(ParamSlot::Scalar(id));
                            local_vars.insert(
                                p.name.clone(),
                                VarInfo {
                                    var: Var::Local(id),
                                    ty,
                                    mutability: Mutability::Const,
                                },
                            );
                        }
                        ParamType::Array(elem_ty) => {
                            let id = array_params_map.push(elem_ty);
                            param_slots.push(ParamSlot::Array(id));
                            func_arrays.insert(
                                p.name.clone(),
                                ArrayInfo {
                                    reference: ArrayRef::Param(id),
                                    elem_ty,
                                },
                            );
                        }
                    }
                }
                let mut func_tracker = LetTracker::new();
                let mut ctx = CheckCtx {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &enum_defs,
                    records: &record_names,
                    record_defs: &record_defs,
                    frame: Frame::Local(&mut locals),
                    vars: &mut local_vars,
                    array_table: &mut array_table,
                    arrays: &mut func_arrays,
                    in_func: Some(ret_ty),
                    in_loop: false,
                    at_top_level: false,
                    allow_lib_public: is_lib,
                    tracker: &mut func_tracker,
                };
                let body = ctx.check_stmts(&f.body)?;
                if ret_ty.is_some() && !always_returns(&body) {
                    return Err(Refusal::MissingReturn {
                        name: f.name.clone(),
                        at: f.end_at,
                    });
                }
                func_tracker.verify()?;
                checked_funcs.push(FuncDef {
                    params: param_slots,
                    local_types: locals.iter().map(|(_, &ty)| ty).collect(),
                    array_param_types: array_params_map.iter().map(|(_, &ty)| ty).collect(),
                    ret_ty,
                    body,
                });
            }
        }
    }
    if !user_has_stmt {
        return Err(Refusal::NothingRuns);
    }
    global_tracker.verify()?;

    Ok(CheckedProgram {
        enums: enum_defs.iter().map(|(_, d)| d.clone()).collect(),
        records: record_defs.iter().map(|(_, d)| d.clone()).collect(),
        global_types: global_table.iter().map(|(_, &ty)| ty).collect(),
        array_elem_types: array_table.iter().map(|(_, &ty)| ty).collect(),
        funcs: checked_funcs,
        stmts,
    })
}
