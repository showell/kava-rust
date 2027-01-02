use std::collections::{BTreeMap, BTreeSet};

use kava_lex::Position;
use kava_parse as parse;

use crate::check::{check_func_body, FuncBodySpec, SharedTables};
use crate::env::{ArrayInfo, ExprEnv, FuncSig, ModuleExports, ParamType, VarInfo};
use crate::expr::{check_array_expr, check_val};
use crate::generics::{
    instantiate_generic_func, validate_generic_func_def, validate_space_params, GenericFuncDef,
    GenericFuncId, GenericRecordId, GenericScope,
};
use crate::infer::infer_value_type;
use crate::ir::{ArgExpr, EnumId, RecordId, ScalarExpr, SpaceId, Stmt, ValueType};
use crate::refusal::Refusal;

#[derive(Clone)]
pub(crate) struct MethodEntry {
    pub(crate) sig: FuncSig,
    pub(crate) module: Option<String>,
}

#[derive(Clone)]
pub(crate) struct GenericMethodEntry {
    pub(crate) gen_func_id: GenericFuncId,
    pub(crate) module: Option<String>,
}

pub(crate) struct MethodsBlockScope<'a> {
    pub(crate) funcs: &'a BTreeMap<String, FuncSig>,
    pub(crate) generic_funcs: &'a BTreeMap<String, GenericFuncId>,
    pub(crate) enums: &'a BTreeMap<String, EnumId>,
    pub(crate) records: &'a BTreeMap<String, RecordId>,
    pub(crate) generic_records: &'a BTreeMap<String, GenericRecordId>,
    pub(crate) spaces: &'a BTreeMap<String, SpaceId>,
    pub(crate) global_consts: BTreeMap<String, VarInfo>,
    pub(crate) global_arrays: BTreeMap<String, ArrayInfo>,
    pub(crate) modules: &'a BTreeMap<String, ModuleExports>,
    pub(crate) current_module: Option<&'a str>,
    pub(crate) allow_lib_public: bool,
}

fn synth_method_func(
    record_name: &str,
    space_params: &[(String, Position)],
    self_ty: parse::TypeName,
    md: &parse::MethodDef,
) -> parse::FuncDef {
    let mut params = Vec::with_capacity(md.params.len() + 1);
    params.push(parse::Param {
        name: "self".to_owned(),
        at: md.self_at,
        ty: parse::TypeSpec::Single(self_ty),
    });
    params.extend(md.params.iter().cloned());
    parse::FuncDef {
        name: format!("{record_name}.{}", md.name),
        name_at: md.name_at,
        exported: None,
        space_params: space_params.to_vec(),
        params,
        ret_ty: md.ret_ty.clone(),
        body: md.body.clone(),
        end_at: md.end_at,
    }
}

pub(crate) fn check_methods_block(
    m: &parse::MethodsDef,
    scope: MethodsBlockScope<'_>,
    tables: &mut SharedTables,
) -> Result<(), Refusal> {
    if let Some(&record_id) = scope.records.get(&m.record_name) {
        if !m.space_params.is_empty() {
            return Err(Refusal::NotGeneric {
                name: m.record_name.clone(),
                at: m.record_at,
            });
        }
        if tables.record_modules.get(record_id).as_deref() != scope.current_module {
            return Err(Refusal::ForeignMethods {
                record_name: m.record_name.clone(),
                at: m.record_at,
            });
        }
        let field_names: BTreeSet<String> = tables
            .record_defs
            .get(record_id)
            .fields
            .iter()
            .map(|f| f.name.clone())
            .collect();
        let self_ty = parse::TypeName::Named {
            module: None,
            name: m.record_name.clone(),
            space_args: Vec::new(),
            at: m.record_at,
        };
        for md in &m.methods {
            if field_names.contains(&md.name) {
                return Err(Refusal::MethodCollidesWithField {
                    record_name: m.record_name.clone(),
                    name: md.name.clone(),
                    at: md.name_at,
                });
            }
            if tables
                .record_methods
                .get(&record_id)
                .is_some_and(|map| map.contains_key(&md.name))
            {
                return Err(Refusal::DuplicateMethod {
                    record_name: m.record_name.clone(),
                    method: md.name.clone(),
                    at: md.name_at,
                });
            }
            let (ret_ty, params) = {
                let mut resolve_env = ExprEnv {
                    funcs: scope.funcs,
                    generic_funcs: scope.generic_funcs,
                    enums: scope.enums,
                    records: scope.records,
                    generic_records: scope.generic_records,
                    spaces: scope.spaces,
                    vars: &scope.global_consts,
                    arrays: &scope.global_arrays,
                    modules: scope.modules,
                    current_module: scope.current_module,
                    match_binds: None,
                    next_match_bind: 0,
                    allow_lib_public: scope.allow_lib_public,
                    tables,
                };
                let ret_ty = match &md.ret_ty {
                    parse::ReturnType::Value(t) => Some(resolve_env.resolve_type(t)?),
                    parse::ReturnType::Void => None,
                };
                let mut params = Vec::with_capacity(md.params.len() + 1);
                params.push(ParamType::Scalar(ValueType::Record(record_id)));
                for p in &md.params {
                    match &p.ty {
                        parse::TypeSpec::Single(t) => {
                            params.push(ParamType::Scalar(resolve_env.resolve_type(t)?));
                        }
                        parse::TypeSpec::Array { elem, readonly } => {
                            params.push(ParamType::Array {
                                elem_ty: resolve_env.resolve_type(elem)?,
                                readonly: *readonly,
                            });
                        }
                    }
                }
                (ret_ty, params)
            };
            let synth = synth_method_func(&m.record_name, &[], self_ty.clone(), md);
            let id = tables.reserve_func(synth.name.clone());
            let sig = FuncSig {
                id,
                params: params.clone(),
                ret_ty,
            };
            tables.record_methods.entry(record_id).or_default().insert(
                md.name.clone(),
                MethodEntry {
                    sig,
                    module: scope.current_module.map(str::to_owned),
                },
            );
            let checked = check_func_body(
                FuncBodySpec {
                    func_id: id,
                    ast: &synth,
                    params: &params,
                    ret_ty,
                    funcs: scope.funcs,
                    generic_funcs: scope.generic_funcs,
                    enums: scope.enums,
                    records: scope.records,
                    generic_records: scope.generic_records,
                    spaces: scope.spaces,
                    global_consts: scope.global_consts.clone(),
                    global_arrays: scope.global_arrays.clone(),
                    modules: scope.modules,
                    current_module: scope.current_module,
                    allow_lib_public: scope.allow_lib_public,
                },
                tables,
            )?;
            tables.finish_func(id, checked);
        }
        return Ok(());
    }

    if let Some(&gen_rec_id) = scope.generic_records.get(&m.record_name) {
        let gen_def = tables.generic_records.get(gen_rec_id).clone();
        if gen_def.scope.current_module.as_deref() != scope.current_module {
            return Err(Refusal::ForeignMethods {
                record_name: m.record_name.clone(),
                at: m.record_at,
            });
        }
        let expected_sp = gen_def.ast.space_params.len();
        if m.space_params.len() != expected_sp {
            return Err(Refusal::WrongSpaceArgCount {
                name: m.record_name.clone(),
                expected: expected_sp,
                found: m.space_params.len(),
                at: m.record_at,
            });
        }
        {
            let resolve_env = ExprEnv {
                funcs: scope.funcs,
                generic_funcs: scope.generic_funcs,
                enums: scope.enums,
                records: scope.records,
                generic_records: scope.generic_records,
                spaces: scope.spaces,
                vars: &scope.global_consts,
                arrays: &scope.global_arrays,
                modules: scope.modules,
                current_module: scope.current_module,
                match_binds: None,
                next_match_bind: 0,
                allow_lib_public: scope.allow_lib_public,
                tables,
            };
            validate_space_params(&m.record_name, &m.space_params, &resolve_env)?;
        }
        let field_names: BTreeSet<String> = gen_def
            .ast
            .fields
            .iter()
            .map(|f| f.name.clone())
            .collect();
        let self_ty = parse::TypeName::Named {
            module: None,
            name: m.record_name.clone(),
            space_args: m
                .space_params
                .iter()
                .map(|(s, at)| parse::SpaceRef {
                    module: None,
                    name: s.clone(),
                    at: *at,
                })
                .collect(),
            at: m.record_at,
        };
        let gen_scope = GenericScope {
            funcs: scope.funcs.clone(),
            generic_funcs: scope.generic_funcs.clone(),
            enums: scope.enums.clone(),
            records: scope.records.clone(),
            generic_records: scope.generic_records.clone(),
            spaces: scope.spaces.clone(),
            vars: scope.global_consts,
            arrays: scope.global_arrays,
            modules: scope.modules.clone(),
            current_module: scope.current_module.map(str::to_owned),
            allow_lib_public: scope.allow_lib_public,
        };
        for md in &m.methods {
            if field_names.contains(&md.name) {
                return Err(Refusal::MethodCollidesWithField {
                    record_name: m.record_name.clone(),
                    name: md.name.clone(),
                    at: md.name_at,
                });
            }
            if tables
                .generic_record_methods
                .get(&gen_rec_id)
                .is_some_and(|map| map.contains_key(&md.name))
            {
                return Err(Refusal::DuplicateMethod {
                    record_name: m.record_name.clone(),
                    method: md.name.clone(),
                    at: md.name_at,
                });
            }
            let synth = synth_method_func(&m.record_name, &m.space_params, self_ty.clone(), md);
            {
                let resolve_env = ExprEnv {
                    funcs: &gen_scope.funcs,
                    generic_funcs: &gen_scope.generic_funcs,
                    enums: &gen_scope.enums,
                    records: &gen_scope.records,
                    generic_records: &gen_scope.generic_records,
                    spaces: &gen_scope.spaces,
                    vars: &gen_scope.vars,
                    arrays: &gen_scope.arrays,
                    modules: &gen_scope.modules,
                    current_module: gen_scope.current_module.as_deref(),
                    match_binds: None,
                    next_match_bind: 0,
                    allow_lib_public: gen_scope.allow_lib_public,
                    tables,
                };
                validate_generic_func_def(&synth, &resolve_env)?;
            }
            let gen_func_id = tables.generic_funcs.push(GenericFuncDef {
                ast: synth,
                scope: gen_scope.clone(),
            });
            tables
                .generic_record_methods
                .entry(gen_rec_id)
                .or_default()
                .insert(
                    md.name.clone(),
                    GenericMethodEntry {
                        gen_func_id,
                        module: scope.current_module.map(str::to_owned),
                    },
                );
        }
        return Ok(());
    }

    Err(Refusal::NotARecord {
        name: m.record_name.clone(),
        at: m.record_at,
    })
}

pub(crate) fn resolve_record_method(
    record_id: RecordId,
    method: &str,
    method_at: Position,
    env: &mut ExprEnv<'_>,
) -> Result<FuncSig, Refusal> {
    if let Some(entry) = env
        .tables
        .record_methods
        .get(&record_id)
        .and_then(|map| map.get(method))
        .cloned()
    {
        if method.starts_with('_') && entry.module.as_deref() != env.current_module {
            return Err(Refusal::PrivateMethod {
                record_name: env.record_display_name(record_id),
                method: method.to_owned(),
                module: entry.module.unwrap_or_default(),
                at: method_at,
            });
        }
        return Ok(entry.sig);
    }
    if let Some((gen_rec_id, space_ids)) = env
        .tables
        .generic_origin_of_record
        .get(&record_id)
        .cloned()
    {
        if let Some(entry) = env
            .tables
            .generic_record_methods
            .get(&gen_rec_id)
            .and_then(|map| map.get(method))
            .cloned()
        {
            if method.starts_with('_') && entry.module.as_deref() != env.current_module {
                return Err(Refusal::PrivateMethod {
                    record_name: env.record_display_name(record_id),
                    method: method.to_owned(),
                    module: entry.module.unwrap_or_default(),
                    at: method_at,
                });
            }
            let caller_mod = env.current_module;
            return instantiate_generic_func(
                env.tables,
                entry.gen_func_id,
                &space_ids,
                caller_mod,
                method_at,
            );
        }
    }
    Err(Refusal::UnknownMethod {
        record_name: env.record_display_name(record_id),
        method: method.to_owned(),
        at: method_at,
    })
}

fn infer_receiver_record(
    receiver: &parse::Expr,
    method: &str,
    method_at: Position,
    env: &mut ExprEnv<'_>,
) -> Result<RecordId, Refusal> {
    match infer_value_type(receiver, env)? {
        Some(ValueType::Record(record_id)) => Ok(record_id),
        Some(other) => Err(Refusal::MethodOnNonRecord {
            ty: env.type_name(other),
            method: method.to_owned(),
            at: method_at,
        }),
        None => Err(Refusal::MethodOnNonRecord {
            ty: "integer".to_owned(),
            method: method.to_owned(),
            at: method_at,
        }),
    }
}

pub(crate) fn infer_method_call_type(
    receiver: &parse::Expr,
    method: &str,
    method_at: Position,
    env: &mut ExprEnv<'_>,
) -> Result<ValueType, Refusal> {
    let record_id = infer_receiver_record(receiver, method, method_at, env)?;
    let sig = resolve_record_method(record_id, method, method_at, env)?;
    let display = format!("{}.{method}", env.record_display_name(record_id));
    sig.ret_ty.ok_or(Refusal::VoidAsValue {
        name: display,
        at: method_at,
    })
}

struct MethodCallCheck<'a> {
    display_name: &'a str,
    method_at: Position,
    record_id: RecordId,
    receiver: &'a parse::Expr,
    sig: &'a FuncSig,
    args: &'a [parse::Expr],
}

fn check_method_args(
    call: MethodCallCheck<'_>,
    env: &mut ExprEnv<'_>,
) -> Result<Vec<ArgExpr>, Refusal> {
    let expected_args = call.sig.params.len().saturating_sub(1);
    if call.args.len() != expected_args {
        return Err(Refusal::WrongArgumentCount {
            name: call.display_name.to_owned(),
            expected: expected_args,
            found: call.args.len(),
            at: call.method_at,
        });
    }
    let mut checked = Vec::with_capacity(call.args.len() + 1);
    checked.push(ArgExpr::Scalar(check_val(
        call.receiver,
        ValueType::Record(call.record_id),
        env,
    )?));
    for (arg, &param_ty) in call.args.iter().zip(&call.sig.params[1..]) {
        match param_ty {
            ParamType::Scalar(ty) => {
                checked.push(ArgExpr::Scalar(check_val(arg, ty, env)?));
            }
            ParamType::Array { elem_ty, readonly } => {
                checked.push(ArgExpr::Array(check_array_expr(
                    arg, elem_ty, readonly, env,
                )?));
            }
        }
    }
    Ok(checked)
}

pub(crate) fn check_method_call_expr(
    receiver: &parse::Expr,
    method: &str,
    method_at: Position,
    args: &[parse::Expr],
    expected: ValueType,
    env: &mut ExprEnv<'_>,
) -> Result<ScalarExpr, Refusal> {
    let record_id = infer_receiver_record(receiver, method, method_at, env)?;
    let sig = resolve_record_method(record_id, method, method_at, env)?;
    let display = format!("{}.{method}", env.record_display_name(record_id));
    let ret_ty = sig.ret_ty.ok_or_else(|| Refusal::VoidAsValue {
        name: display.clone(),
        at: method_at,
    })?;
    if ret_ty != expected {
        return Err(Refusal::TypeMismatch {
            expected: env.type_name(expected),
            found: env.type_name(ret_ty),
            at: method_at,
        });
    }
    let checked_args = check_method_args(
        MethodCallCheck {
            display_name: &display,
            method_at,
            record_id,
            receiver,
            sig: &sig,
            args,
        },
        env,
    )?;
    Ok(ScalarExpr::Call {
        func: sig.id,
        ty: ret_ty,
        args: checked_args,
    })
}

pub(crate) fn check_method_call_void(
    receiver: &parse::Expr,
    method: &str,
    method_at: Position,
    args: &[parse::Expr],
    env: &mut ExprEnv<'_>,
) -> Result<Stmt, Refusal> {
    let record_id = infer_receiver_record(receiver, method, method_at, env)?;
    let sig = resolve_record_method(record_id, method, method_at, env)?;
    let display = format!("{}.{method}", env.record_display_name(record_id));
    if sig.ret_ty.is_some() {
        return Err(Refusal::NonVoidAsStatement {
            name: display,
            at: method_at,
        });
    }
    let checked_args = check_method_args(
        MethodCallCheck {
            display_name: &display,
            method_at,
            record_id,
            receiver,
            sig: &sig,
            args,
        },
        env,
    )?;
    Ok(Stmt::CallVoid {
        func: sig.id,
        args: checked_args,
    })
}
