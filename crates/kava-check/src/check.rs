use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;
use kava_vocab::PrimaryMap;

use crate::env::{scalar_type_of, ArrayInfo, Frame, FuncSig, Mutability, ParamType, VarInfo};
use crate::ir::{
    ArrayGlobalId, ArrayParamId, ArrayRef, CheckedProgram, FuncDef, FuncId, GlobalId, LocalId,
    ParamSlot, Var,
};
use crate::refusal::Refusal;
use crate::stmt::{always_returns, check_stmts};

pub(crate) fn run(program: &parse::Program) -> Result<CheckedProgram, Refusal> {
    if program.items.is_empty() {
        return Err(Refusal::EmptyProgram);
    }
    let linked = crate::library::link_if_used(program);
    let program = linked.as_ref().unwrap_or(program);

    let mut func_table: PrimaryMap<FuncId, ()> = PrimaryMap::new();
    let mut func_names: BTreeMap<String, FuncSig> = BTreeMap::new();
    let mut global_table: PrimaryMap<GlobalId, ()> = PrimaryMap::new();
    let mut array_table: PrimaryMap<ArrayGlobalId, ()> = PrimaryMap::new();
    let mut global_vars: BTreeMap<String, VarInfo> = BTreeMap::new();
    let mut global_arrays: BTreeMap<String, ArrayInfo> = BTreeMap::new();
    let empty_proven = BTreeMap::new();
    let mut checked_funcs = Vec::new();
    let mut stmts = Vec::new();

    for item in &program.items {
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
                let mut locals: PrimaryMap<LocalId, ()> = PrimaryMap::new();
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
                    match p.ty {
                        parse::TypeSpec::Scalar(t) => {
                            let id = locals.push(());
                            param_slots.push(ParamSlot::Scalar(id));
                            local_vars.insert(
                                p.name.clone(),
                                VarInfo {
                                    var: Var::Local(id),
                                    ty: scalar_type_of(t),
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
                let body = check_stmts(
                    &f.body,
                    &func_names,
                    &mut frame,
                    &mut local_vars,
                    &mut array_table,
                    &mut func_arrays,
                    &empty_proven,
                    Some(ret_ty),
                )?;
                if ret_ty.is_some() && !always_returns(&body) {
                    return Err(Refusal::MissingReturn {
                        name: f.name.clone(),
                        at: f.end_at,
                    });
                }
                checked_funcs.push(FuncDef {
                    params: param_slots,
                    local_count: locals.len(),
                    array_param_count: array_params_map.len(),
                    ret_ty,
                    body,
                });
            }
        }
    }

    Ok(CheckedProgram {
        global_count: global_table.len(),
        array_count: array_table.len(),
        funcs: checked_funcs,
        stmts,
    })
}
