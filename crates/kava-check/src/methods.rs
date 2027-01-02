use std::collections::BTreeSet;
use std::rc::Rc;

use kava_lex::Position;
use kava_parse as parse;

use crate::check::{check_func_body, FuncBodySpec, SharedTables};
use crate::env::{ExprEnv, ParamType};
use crate::expr::{check_array_expr, check_val};
use crate::generics::{
    instantiate_generic_func, validate_generic_func_def, validate_space_params, GenericFuncDef,
    GenericFuncId,
};
use crate::infer::infer_value_type;
use crate::ir::{ArgExpr, FuncId, RecordId, ScalarExpr, Stmt, ValueType};
use crate::refusal::Refusal;
use crate::scope::{LocalScope, Symbol, UnitScope};

#[derive(Clone)]
pub(crate) struct MethodEntry {
    pub(crate) func_id: FuncId,
    pub(crate) module: Option<String>,
}

#[derive(Clone)]
pub(crate) struct GenericMethodEntry {
    pub(crate) gen_func_id: GenericFuncId,
    pub(crate) module: Option<String>,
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
    unit: &Rc<UnitScope>,
    tables: &mut SharedTables,
) {
    let empty_locals = LocalScope::default();
    let cur_mod = unit.current_module();
    match unit.symbols.get(&m.record_name).copied() {
        Some(Symbol::Record(record_id)) => {
            if !m.space_params.is_empty() {
                tables.diags.push(Refusal::NotGeneric {
                    name: m.record_name.clone(),
                    at: m.record_at,
                });
                return;
            }
            if tables.record_modules.get(record_id).as_deref() != cur_mod {
                tables.diags.push(Refusal::ForeignMethods {
                    record_name: m.record_name.clone(),
                    at: m.record_at,
                });
                return;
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
                if tables.diags.is_full() {
                    break;
                }
                if field_names.contains(&md.name) {
                    tables.diags.push(Refusal::MethodCollidesWithField {
                        record_name: m.record_name.clone(),
                        name: md.name.clone(),
                        at: md.name_at,
                    });
                    continue;
                }
                if tables
                    .record_methods
                    .get(&record_id)
                    .is_some_and(|map| map.contains_key(&md.name))
                {
                    tables.diags.push(Refusal::DuplicateMethod {
                        record_name: m.record_name.clone(),
                        method: md.name.clone(),
                        at: md.name_at,
                    });
                    continue;
                }
                let sig_res = (|| -> Result<(Option<ValueType>, Vec<ParamType>), Refusal> {
                    let mut resolve_env = ExprEnv::new(unit, &empty_locals, false, tables);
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
                    Ok((ret_ty, params))
                })();
                let (ret_ty, params) = match sig_res {
                    Ok(sig) => sig,
                    Err(err) => {
                        tables.diags.push(err);
                        continue;
                    }
                };
                let synth = synth_method_func(&m.record_name, &[], self_ty.clone(), md);
                let id = tables.reserve_func(synth.name.clone(), params.clone(), ret_ty);
                tables.record_methods.entry(record_id).or_default().insert(
                    md.name.clone(),
                    MethodEntry {
                        func_id: id,
                        module: unit.current_module.clone(),
                    },
                );
                if let Some(checked) = check_func_body(
                    FuncBodySpec {
                        func_id: id,
                        ast: &synth,
                        params: &params,
                        ret_ty,
                        unit,
                        space_bindings: &[],
                    },
                    tables,
                ) {
                    tables.finish_func(id, checked);
                }
            }
        }
        Some(Symbol::GenericRecord(gen_rec_id)) => {
            let gen_def = tables.generic_records.get(gen_rec_id).clone();
            if gen_def.scope.current_module() != cur_mod {
                tables.diags.push(Refusal::ForeignMethods {
                    record_name: m.record_name.clone(),
                    at: m.record_at,
                });
                return;
            }
            let expected_sp = gen_def.ast.space_params.len();
            if m.space_params.len() != expected_sp {
                tables.diags.push(Refusal::WrongSpaceArgCount {
                    name: m.record_name.clone(),
                    expected: expected_sp,
                    found: m.space_params.len(),
                    at: m.record_at,
                });
                return;
            }
            let sp_res = {
                let resolve_env = ExprEnv::new(unit, &empty_locals, false, tables);
                validate_space_params(&m.record_name, &m.space_params, &resolve_env)
            };
            if let Err(err) = sp_res {
                tables.diags.push(err);
                return;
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
            for md in &m.methods {
                if tables.diags.is_full() {
                    break;
                }
                if field_names.contains(&md.name) {
                    tables.diags.push(Refusal::MethodCollidesWithField {
                        record_name: m.record_name.clone(),
                        name: md.name.clone(),
                        at: md.name_at,
                    });
                    continue;
                }
                if tables
                    .generic_record_methods
                    .get(&gen_rec_id)
                    .is_some_and(|map| map.contains_key(&md.name))
                {
                    tables.diags.push(Refusal::DuplicateMethod {
                        record_name: m.record_name.clone(),
                        method: md.name.clone(),
                        at: md.name_at,
                    });
                    continue;
                }
                let synth = synth_method_func(&m.record_name, &m.space_params, self_ty.clone(), md);
                let val_res = {
                    let resolve_env = ExprEnv::new(unit, &empty_locals, false, tables);
                    validate_generic_func_def(&synth, &resolve_env)
                };
                if let Err(err) = val_res {
                    tables.diags.push(err);
                    continue;
                }
                let gen_func_id = tables.generic_funcs.push(GenericFuncDef {
                    ast: synth,
                    scope: Rc::clone(unit),
                });
                tables
                    .generic_record_methods
                    .entry(gen_rec_id)
                    .or_default()
                    .insert(
                        md.name.clone(),
                        GenericMethodEntry {
                            gen_func_id,
                            module: unit.current_module.clone(),
                        },
                    );
            }
        }
        Some(
            Symbol::Func(_)
            | Symbol::GenericFunc(_)
            | Symbol::Enum(_)
            | Symbol::Space(_)
            | Symbol::Var(_)
            | Symbol::Array(_)
            | Symbol::Module(_),
        )
        | None => {
            tables.diags.push(Refusal::NotARecord {
                name: m.record_name.clone(),
                at: m.record_at,
            });
        }
    }
}

pub(crate) fn resolve_record_method(
    record_id: RecordId,
    method: &str,
    method_at: Position,
    env: &mut ExprEnv<'_>,
) -> Result<FuncId, Refusal> {
    if let Some(entry) = env
        .tables
        .record_methods
        .get(&record_id)
        .and_then(|map| map.get(method))
        .cloned()
    {
        if method.starts_with('_') && entry.module.as_deref() != env.current_module() {
            return Err(Refusal::PrivateMethod {
                record_name: env.record_display_name(record_id),
                method: method.to_owned(),
                module: entry.module.unwrap_or_default(),
                at: method_at,
            });
        }
        return Ok(entry.func_id);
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
            if method.starts_with('_') && entry.module.as_deref() != env.current_module() {
                return Err(Refusal::PrivateMethod {
                    record_name: env.record_display_name(record_id),
                    method: method.to_owned(),
                    module: entry.module.unwrap_or_default(),
                    at: method_at,
                });
            }
            let caller_mod = env.unit.current_module();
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
    let func_id = resolve_record_method(record_id, method, method_at, env)?;
    let display = format!("{}.{method}", env.record_display_name(record_id));
    env.func_sig(func_id)
        .ret_ty
        .ok_or(Refusal::VoidAsValue {
            name: display,
            at: method_at,
        })
}

struct MethodCallCheck<'a> {
    display_name: &'a str,
    method_at: Position,
    record_id: RecordId,
    receiver: &'a parse::Expr,
    func_id: FuncId,
    args: &'a [parse::Expr],
}

fn check_method_args(
    call: MethodCallCheck<'_>,
    env: &mut ExprEnv<'_>,
) -> Result<Vec<ArgExpr>, Refusal> {
    let params = env.func_sig(call.func_id).params.clone();
    let expected_args = params.len().saturating_sub(1);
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
    for (arg, param_ty) in call.args.iter().zip(params.into_iter().skip(1)) {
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
    let func_id = resolve_record_method(record_id, method, method_at, env)?;
    let display = format!("{}.{method}", env.record_display_name(record_id));
    let ret_ty = env
        .func_sig(func_id)
        .ret_ty
        .ok_or_else(|| Refusal::VoidAsValue {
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
            func_id,
            args,
        },
        env,
    )?;
    Ok(ScalarExpr::Call {
        func: func_id,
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
    let func_id = resolve_record_method(record_id, method, method_at, env)?;
    let display = format!("{}.{method}", env.record_display_name(record_id));
    if env.func_sig(func_id).ret_ty.is_some() {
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
            func_id,
            args,
        },
        env,
    )?;
    Ok(Stmt::CallVoid {
        func: func_id,
        args: checked_args,
    })
}
