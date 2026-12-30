use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;
use kava_vocab::{PrimaryMap, ScalarType};

use crate::env::{
    ensure_fresh_name, is_reserved_name, scalar_type_of, ArrayInfo, Frame, FuncSig, Mutability,
    ParamType, VarInfo,
};
use crate::ir::{
    ArrayGlobalId, ArrayParamId, ArrayRef, CheckedProgram, FuncDef, FuncId, GlobalId, LocalId,
    ParamSlot, Var,
};
use crate::refusal::Refusal;
use crate::stmt::{always_returns, check_stmts, LetTracker};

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

    let mut func_table: PrimaryMap<FuncId, ()> = PrimaryMap::new();
    let mut func_names: BTreeMap<String, FuncSig> = BTreeMap::new();
    let mut global_table: PrimaryMap<GlobalId, ScalarType> = PrimaryMap::new();
    let mut array_table: PrimaryMap<ArrayGlobalId, ()> = PrimaryMap::new();
    let mut global_vars: BTreeMap<String, VarInfo> = BTreeMap::new();
    let mut global_arrays: BTreeMap<String, ArrayInfo> = BTreeMap::new();
    let mut global_tracker = LetTracker::new();
    let empty_proven = BTreeMap::new();
    let mut checked_funcs = Vec::new();
    let mut stmts = Vec::new();

    for (item_idx, item) in program.items.iter().enumerate() {
        let is_lib = item_idx < lib_count;
        match item {
            parse::TopItem::Stmt(stmt) => {
                let mut global_frame = Frame::Global(&mut global_table);
                let mut one = check_stmts(
                    std::slice::from_ref(stmt),
                    &func_names,
                    &mut global_frame,
                    &mut global_vars,
                    &mut array_table,
                    &mut global_arrays,
                    &empty_proven,
                    None,
                    false,
                    is_lib,
                    &mut global_tracker,
                )?;
                stmts.append(&mut one);
            }
            parse::TopItem::Func(f) => {
                if func_names.contains_key(&f.name) {
                    return Err(Refusal::DuplicateFunction {
                        name: f.name.clone(),
                        at: f.name_at,
                    });
                }
                if global_vars.contains_key(&f.name)
                    || global_arrays.contains_key(&f.name)
                    || (!is_lib && is_reserved_name(&f.name))
                {
                    return Err(Refusal::DuplicateName {
                        name: f.name.clone(),
                        at: f.name_at,
                    });
                }
                let id = func_table.push(());
                let ret_ty = match f.ret_ty {
                    parse::ReturnType::Scalar(t) => Some(scalar_type_of(t)),
                    parse::ReturnType::Void => None,
                };
                let params = f
                    .params
                    .iter()
                    .map(|p| match p.ty {
                        parse::TypeSpec::Scalar(t) => ParamType::Scalar(scalar_type_of(t)),
                        parse::TypeSpec::Array(t) => ParamType::Array(scalar_type_of(t)),
                    })
                    .collect();
                func_names.insert(f.name.clone(), FuncSig { id, params, ret_ty });

                let global_consts: BTreeMap<String, VarInfo> = global_vars
                    .iter()
                    .filter(|(_, info)| info.mutability == Mutability::Const)
                    .map(|(k, v)| (k.clone(), *v))
                    .collect();
                let mut locals: PrimaryMap<LocalId, ScalarType> = PrimaryMap::new();
                let mut array_params_map: PrimaryMap<ArrayParamId, ()> = PrimaryMap::new();
                let mut local_vars: BTreeMap<String, VarInfo> = global_consts;
                let mut seen_params: BTreeSet<String> = BTreeSet::new();
                let mut func_arrays = global_arrays.clone();
                let mut param_slots = Vec::with_capacity(f.params.len());
                for p in &f.params {
                    if !seen_params.insert(p.name.clone()) {
                        return Err(Refusal::DuplicateName {
                            name: p.name.clone(),
                            at: p.at,
                        });
                    }
                    ensure_fresh_name(
                        &p.name,
                        p.at,
                        &local_vars,
                        &func_arrays,
                        &func_names,
                        is_lib,
                    )?;
                    match p.ty {
                        parse::TypeSpec::Scalar(t) => {
                            let ty = scalar_type_of(t);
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
                        parse::TypeSpec::Array(t) => {
                            let id = array_params_map.push(());
                            param_slots.push(ParamSlot::Array(id));
                            func_arrays.insert(
                                p.name.clone(),
                                ArrayInfo {
                                    reference: ArrayRef::Param(id),
                                    elem_ty: scalar_type_of(t),
                                },
                            );
                        }
                    }
                }
                let mut frame = Frame::Local(&mut locals);
                let mut func_tracker = LetTracker::new();
                let body = check_stmts(
                    &f.body,
                    &func_names,
                    &mut frame,
                    &mut local_vars,
                    &mut array_table,
                    &mut func_arrays,
                    &empty_proven,
                    Some(ret_ty),
                    false,
                    is_lib,
                    &mut func_tracker,
                )?;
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
        global_types: global_table.iter().map(|(_, &ty)| ty).collect(),
        array_count: array_table.len(),
        funcs: checked_funcs,
        stmts,
    })
}
