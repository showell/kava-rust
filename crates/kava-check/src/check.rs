use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;
use kava_vocab::PrimaryMap;

use crate::env::{
    ensure_fresh_name, ArrayInfo, ExprEnv, Frame, FuncSig, Mutability, ParamType, VarInfo,
};
use crate::ir::{
    ArrayGlobalId, ArrayParamId, ArrayRef, CheckedProgram, EnumDef, EnumId, FuncDef, FuncId,
    GlobalId, LocalId, ParamSlot, RecordDef, RecordField, RecordId, ValueType, Var,
};
use crate::refusal::Refusal;
use crate::stmt::{always_returns, CheckCtx, LetTracker};

const MAX_RECORD_LEAVES: usize = 64;

fn value_leaf_count(ty: ValueType, record_leaves: &PrimaryMap<RecordId, usize>) -> usize {
    match ty {
        ValueType::Scalar(_) | ValueType::Enum(_) | ValueType::String => 1,
        ValueType::Record(id) => *record_leaves.get(id),
    }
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
    let mut enum_names: BTreeMap<String, EnumId> = BTreeMap::new();
    let mut record_defs: PrimaryMap<RecordId, RecordDef> = PrimaryMap::new();
    let mut record_leaves: PrimaryMap<RecordId, usize> = PrimaryMap::new();
    let mut record_names: BTreeMap<String, RecordId> = BTreeMap::new();
    let mut func_table: PrimaryMap<FuncId, ()> = PrimaryMap::new();
    let mut func_names: BTreeMap<String, FuncSig> = BTreeMap::new();
    let mut global_table: PrimaryMap<GlobalId, ValueType> = PrimaryMap::new();
    let mut array_table: PrimaryMap<ArrayGlobalId, ()> = PrimaryMap::new();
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
                ensure_fresh_name(
                    &e.name,
                    e.name_at,
                    &global_vars,
                    &global_arrays,
                    &func_names,
                    &enum_names,
                    &record_names,
                    is_lib,
                )?;
                if e.variants.len() > 256 {
                    return Err(Refusal::TooManyVariants {
                        enum_name: e.name.clone(),
                        at: e.name_at,
                    });
                }
                let mut seen = BTreeSet::new();
                let mut variants = Vec::with_capacity(e.variants.len());
                for (vname, vat) in &e.variants {
                    if !seen.insert(vname.as_str()) {
                        return Err(Refusal::DuplicateVariant {
                            enum_name: e.name.clone(),
                            variant: vname.clone(),
                            at: *vat,
                        });
                    }
                    variants.push(vname.clone());
                }
                let id = enum_defs.push(EnumDef {
                    name: e.name.clone(),
                    variants,
                });
                enum_names.insert(e.name.clone(), id);
            }
            parse::TopItem::Record(r) => {
                if record_names.contains_key(&r.name) {
                    return Err(Refusal::DuplicateRecord {
                        name: r.name.clone(),
                        at: r.name_at,
                    });
                }
                ensure_fresh_name(
                    &r.name,
                    r.name_at,
                    &global_vars,
                    &global_arrays,
                    &func_names,
                    &enum_names,
                    &record_names,
                    is_lib,
                )?;
                let resolve_env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &enum_defs,
                    records: &record_names,
                    record_defs: &record_defs,
                    vars: &global_vars,
                    arrays: &global_arrays,
                };
                let mut seen = BTreeSet::new();
                let mut fields = Vec::with_capacity(r.fields.len());
                let mut leaves: usize = 0;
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
                    leaves = leaves.saturating_add(value_leaf_count(ty, &record_leaves));
                    fields.push(RecordField {
                        name: f.name.clone(),
                        ty,
                    });
                }
                if leaves > MAX_RECORD_LEAVES {
                    return Err(Refusal::RecordTooLarge {
                        name: r.name.clone(),
                        leaves,
                        limit: MAX_RECORD_LEAVES,
                        at: r.name_at,
                    });
                }
                let id = record_defs.push(RecordDef {
                    name: r.name.clone(),
                    fields,
                });
                let leaf_id = record_leaves.push(leaves);
                debug_assert_eq!(id, leaf_id);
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
                ensure_fresh_name(
                    &f.name,
                    f.name_at,
                    &global_vars,
                    &global_arrays,
                    &func_names,
                    &enum_names,
                    &record_names,
                    is_lib,
                )?;
                let resolve_env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &enum_defs,
                    records: &record_names,
                    record_defs: &record_defs,
                    vars: &global_vars,
                    arrays: &global_arrays,
                };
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
                            if let ValueType::Record(id) = elem_ty {
                                return Err(Refusal::RecordArrayNotSupported {
                                    record_name: record_defs.get(id).name.clone(),
                                    at: p.at,
                                });
                            }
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
                let mut array_params_map: PrimaryMap<ArrayParamId, ()> = PrimaryMap::new();
                let mut local_vars: BTreeMap<String, VarInfo> = global_consts;
                let mut func_arrays = global_arrays.clone();
                let mut param_slots = Vec::with_capacity(f.params.len());
                for (p, &param_ty) in f.params.iter().zip(&params) {
                    ensure_fresh_name(
                        &p.name,
                        p.at,
                        &local_vars,
                        &func_arrays,
                        &func_names,
                        &enum_names,
                        &record_names,
                        is_lib,
                    )?;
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
                            let id = array_params_map.push(());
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
                    array_param_count: array_params_map.len(),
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
        array_count: array_table.len(),
        funcs: checked_funcs,
        stmts,
    })
}
