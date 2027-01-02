use std::collections::{BTreeMap, BTreeSet};

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::Id;

use crate::check::{
    check_func_body, sum_counts, value_scalar_counts, FuncBodySpec, SharedTables,
    MAX_AGGREGATE_LEAVES,
};
use crate::env::{ensure_fresh_name, ArrayInfo, ExprEnv, FuncSig, ModuleExports, ParamType, VarInfo};
use crate::expr::infer_value_type;
use crate::ir::{EnumId, RecordDef, RecordField, RecordId, SpaceId, ValueType};
use crate::refusal::Refusal;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub(crate) struct GenericRecordId(u32);

impl Id for GenericRecordId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("generic record id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub(crate) struct GenericFuncId(u32);

impl Id for GenericFuncId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("generic func id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone)]
pub(crate) struct GenericScope {
    pub(crate) funcs: BTreeMap<String, FuncSig>,
    pub(crate) generic_funcs: BTreeMap<String, GenericFuncId>,
    pub(crate) enums: BTreeMap<String, EnumId>,
    pub(crate) records: BTreeMap<String, RecordId>,
    pub(crate) generic_records: BTreeMap<String, GenericRecordId>,
    pub(crate) spaces: BTreeMap<String, SpaceId>,
    pub(crate) vars: BTreeMap<String, VarInfo>,
    pub(crate) arrays: BTreeMap<String, ArrayInfo>,
    pub(crate) modules: BTreeMap<String, ModuleExports>,
    pub(crate) current_module: Option<String>,
    pub(crate) allow_lib_public: bool,
}

#[derive(Clone)]
pub(crate) struct GenericRecordDef {
    pub(crate) ast: parse::RecordDef,
    pub(crate) scope: GenericScope,
}

#[derive(Clone)]
pub(crate) struct GenericFuncDef {
    pub(crate) ast: parse::FuncDef,
    pub(crate) scope: GenericScope,
}

pub(crate) fn validate_space_params(
    owner_name: &str,
    space_params: &[(String, Position)],
    env: &ExprEnv<'_>,
) -> Result<(), Refusal> {
    let mut seen = BTreeSet::new();
    for (sname, sat) in space_params {
        if sname == owner_name || !seen.insert(sname.as_str()) {
            return Err(Refusal::DuplicateName {
                name: sname.clone(),
                at: *sat,
            });
        }
        ensure_fresh_name(sname, *sat, env, env.allow_lib_public)?;
    }
    Ok(())
}

fn validate_space_ref_in_generic(
    module: Option<&(String, Position)>,
    name: &str,
    at: Position,
    space_params: &BTreeSet<&str>,
    env: &ExprEnv<'_>,
) -> Result<(), Refusal> {
    if module.is_none() && space_params.contains(name) {
        return Ok(());
    }
    let _ = env.resolve_space(module, name, at)?;
    Ok(())
}

fn validate_type_in_generic(
    ty: &parse::TypeName,
    self_record: Option<&str>,
    space_params: &BTreeSet<&str>,
    env: &ExprEnv<'_>,
) -> Result<(), Refusal> {
    match ty {
        parse::TypeName::Scalar(_) | parse::TypeName::Bool | parse::TypeName::String => Ok(()),
        parse::TypeName::Affine {
            space_module,
            space_name,
            space_at,
            ..
        } => validate_space_ref_in_generic(
            space_module.as_ref(),
            space_name,
            *space_at,
            space_params,
            env,
        ),
        parse::TypeName::Named {
            module,
            name,
            space_args,
            at,
        } => {
            if module.is_none() && self_record == Some(name.as_str()) {
                return Err(Refusal::CyclicRecord {
                    name: name.clone(),
                    at: *at,
                });
            }
            for sref in space_args {
                validate_space_ref_in_generic(
                    sref.module.as_ref(),
                    &sref.name,
                    sref.at,
                    space_params,
                    env,
                )?;
            }
            match module {
                None => {
                    if let Some(&gen_id) = env.generic_records.get(name) {
                        let expected = env.tables.generic_records.get(gen_id).ast.space_params.len();
                        if space_args.len() != expected {
                            return Err(Refusal::WrongSpaceArgCount {
                                name: name.clone(),
                                expected,
                                found: space_args.len(),
                                at: *at,
                            });
                        }
                        Ok(())
                    } else if env.enums.contains_key(name) || env.records.contains_key(name) {
                        if !space_args.is_empty() {
                            return Err(Refusal::NotGeneric {
                                name: name.clone(),
                                at: *at,
                            });
                        }
                        Ok(())
                    } else if let Some(&sid) = env.spaces.get(name) {
                        let hint = env.tables.space_records.get(sid).type_hint(name);
                        Err(Refusal::SpaceAsType {
                            name: name.clone(),
                            hint,
                            at: *at,
                        })
                    } else if space_params.contains(name.as_str()) {
                        Err(Refusal::SpaceAsType {
                            name: name.clone(),
                            hint: format!(
                                "`Point2<{name}>`, `Vec2<{name}>`, `Point3<{name}>`, or `Vec3<{name}>`"
                            ),
                            at: *at,
                        })
                    } else {
                        Err(Refusal::UnknownType {
                            name: name.clone(),
                            at: *at,
                        })
                    }
                }
                Some((mod_name, mod_at)) => {
                    let exports = env.lookup_module(mod_name, *mod_at)?;
                    exports.check_access(name, *at)?;
                    if let Some(&gen_id) = exports.generic_records.get(name) {
                        let expected = env.tables.generic_records.get(gen_id).ast.space_params.len();
                        if space_args.len() != expected {
                            return Err(Refusal::WrongSpaceArgCount {
                                name: format!("{mod_name}.{name}"),
                                expected,
                                found: space_args.len(),
                                at: *at,
                            });
                        }
                        Ok(())
                    } else if exports.enums.contains_key(name) || exports.records.contains_key(name)
                    {
                        if !space_args.is_empty() {
                            return Err(Refusal::NotGeneric {
                                name: format!("{mod_name}.{name}"),
                                at: *at,
                            });
                        }
                        Ok(())
                    } else if let Some(&sid) = exports.spaces.get(name) {
                        let full = format!("{mod_name}.{name}");
                        let hint = env.tables.space_records.get(sid).type_hint(&full);
                        Err(Refusal::SpaceAsType {
                            name: full,
                            hint,
                            at: *at,
                        })
                    } else if exports.funcs.contains_key(name)
                        || exports.generic_funcs.contains_key(name)
                        || exports.vars.contains_key(name)
                        || exports.arrays.contains_key(name)
                    {
                        Err(Refusal::UnknownType {
                            name: format!("{mod_name}.{name}"),
                            at: *at,
                        })
                    } else {
                        Err(exports.unknown_member(name, *at))
                    }
                }
            }
        }
    }
}

pub(crate) fn validate_generic_record_def(
    r: &parse::RecordDef,
    env: &ExprEnv<'_>,
) -> Result<(), Refusal> {
    validate_space_params(&r.name, &r.space_params, env)?;
    let space_params: BTreeSet<&str> = r.space_params.iter().map(|(s, _)| s.as_str()).collect();
    let mut seen_fields = BTreeSet::new();
    for f in &r.fields {
        if !seen_fields.insert(f.name.as_str()) {
            return Err(Refusal::DuplicateField {
                record_name: r.name.clone(),
                field: f.name.clone(),
                at: f.name_at,
            });
        }
        validate_type_in_generic(&f.ty, Some(&r.name), &space_params, env)?;
    }
    Ok(())
}

pub(crate) fn validate_generic_func_def(
    f: &parse::FuncDef,
    env: &ExprEnv<'_>,
) -> Result<(), Refusal> {
    validate_space_params(&f.name, &f.space_params, env)?;
    let space_params: BTreeSet<&str> = f.space_params.iter().map(|(s, _)| s.as_str()).collect();
    if let parse::ReturnType::Value(t) = &f.ret_ty {
        validate_type_in_generic(t, None, &space_params, env)?;
    }
    let mut seen_params = BTreeSet::new();
    for p in &f.params {
        if p.name == f.name
            || space_params.contains(p.name.as_str())
            || !seen_params.insert(p.name.as_str())
        {
            return Err(Refusal::DuplicateName {
                name: p.name.clone(),
                at: p.at,
            });
        }
        ensure_fresh_name(&p.name, p.at, env, env.allow_lib_public)?;
        match &p.ty {
            parse::TypeSpec::Single(t) | parse::TypeSpec::Array { elem: t, .. } => {
                validate_type_in_generic(t, None, &space_params, env)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn resolve_space_args(
    space_args: &[parse::SpaceRef],
    env: &ExprEnv<'_>,
) -> Result<Vec<SpaceId>, Refusal> {
    let mut out = Vec::with_capacity(space_args.len());
    for sref in space_args {
        out.push(env.resolve_space(sref.module.as_ref(), &sref.name, sref.at)?);
    }
    Ok(out)
}

fn remap_inst_error(
    err: Refusal,
    def_module: Option<&str>,
    caller_module: Option<&str>,
    inst_at: Position,
) -> Refusal {
    match err {
        Refusal::SpaceDimUnavailable {
            ty,
            space,
            space_dim,
            ..
        } => Refusal::SpaceDimUnavailable {
            ty,
            space,
            space_dim,
            at: inst_at,
        },
        Refusal::InModule { .. } => err,
        other => match def_module {
            Some(m) if caller_module != Some(m) => Refusal::in_module(m, other.text()),
            _ => other,
        },
    }
}

pub(crate) fn instantiate_generic_record(
    tables: &mut SharedTables,
    gen_id: GenericRecordId,
    space_ids: &[SpaceId],
    caller_module: Option<&str>,
    inst_at: Position,
) -> Result<RecordId, Refusal> {
    const MAX_RECORD_INSTANTIATIONS: usize = 256;
    let key = (gen_id, space_ids.to_vec());
    if let Some(&rid) = tables.record_insts.get(&key) {
        return Ok(rid);
    }
    let def = tables.generic_records.get(gen_id).clone();
    if tables.record_insts.len() >= MAX_RECORD_INSTANTIATIONS {
        return Err(Refusal::GenericInstantiationLimit {
            name: def.ast.name,
            limit: MAX_RECORD_INSTANTIATIONS,
            at: inst_at,
        });
    }
    if space_ids.len() != def.ast.space_params.len() {
        return Err(Refusal::WrongSpaceArgCount {
            name: def.ast.name,
            expected: def.ast.space_params.len(),
            found: space_ids.len(),
            at: inst_at,
        });
    }
    if !tables.instantiating_records.insert(key.clone()) {
        return Err(Refusal::CyclicRecord {
            name: def.ast.name,
            at: inst_at,
        });
    }

    let mut spaces = def.scope.spaces.clone();
    for ((pname, _), &sid) in def.ast.space_params.iter().zip(space_ids) {
        spaces.insert(pname.clone(), sid);
    }
    let mut fields = Vec::with_capacity(def.ast.fields.len());
    let mut total_counts = [0usize; 6];
    let res = (|| -> Result<(), Refusal> {
        for f in &def.ast.fields {
            let ty = {
                let mut resolve_env = ExprEnv {
                    funcs: &def.scope.funcs,
                    generic_funcs: &def.scope.generic_funcs,
                    enums: &def.scope.enums,
                    records: &def.scope.records,
                    generic_records: &def.scope.generic_records,
                    spaces: &spaces,
                    vars: &def.scope.vars,
                    arrays: &def.scope.arrays,
                    modules: &def.scope.modules,
                    current_module: def.scope.current_module.as_deref(),
                    match_binds: None,
                    next_match_bind: 0,
                    allow_lib_public: def.scope.allow_lib_public,
                    tables,
                };
                resolve_env.resolve_type(&f.ty).map_err(|e| {
                    remap_inst_error(
                        e,
                        def.scope.current_module.as_deref(),
                        caller_module,
                        inst_at,
                    )
                })?
            };
            let fc = value_scalar_counts(ty, &tables.record_counts, &tables.enum_counts);
            for (dst, src) in total_counts.iter_mut().zip(fc) {
                *dst = dst.saturating_add(src);
            }
            fields.push(RecordField {
                name: f.name.clone(),
                ty,
            });
        }
        Ok(())
    })();
    tables.instantiating_records.remove(&key);
    res?;

    let leaves = sum_counts(total_counts);
    if leaves > MAX_AGGREGATE_LEAVES {
        return Err(Refusal::RecordTooLarge {
            name: def.ast.name,
            leaves,
            limit: MAX_AGGREGATE_LEAVES,
            at: inst_at,
        });
    }

    let space_names: Vec<&str> = space_ids
        .iter()
        .map(|&sid| tables.space_names.get(sid).as_str())
        .collect();
    let concrete_name = format!("{}<{}>", def.ast.name, space_names.join(", "));
    let rid = tables.record_defs.push(RecordDef {
        name: concrete_name,
        fields,
    });
    let cid = tables.record_counts.push(total_counts);
    let mid = tables
        .record_modules
        .push(def.scope.current_module.clone());
    debug_assert_eq!(rid, cid);
    debug_assert_eq!(rid, mid);
    tables
        .generic_origin_of_record
        .insert(rid, (gen_id, space_ids.to_vec()));
    tables.record_insts.insert(key, rid);
    Ok(rid)
}

fn type_mentions_space_param(ty: &parse::TypeName, param_idx: &BTreeMap<&str, usize>) -> bool {
    match ty {
        parse::TypeName::Scalar(_) | parse::TypeName::Bool | parse::TypeName::String => false,
        parse::TypeName::Affine {
            space_module,
            space_name,
            ..
        } => space_module.is_none() && param_idx.contains_key(space_name.as_str()),
        parse::TypeName::Named { space_args, .. } => space_args
            .iter()
            .any(|s| s.module.is_none() && param_idx.contains_key(s.name.as_str())),
    }
}

fn unify_param_type(
    param_ty: &parse::TypeName,
    arg_ty: ValueType,
    def_scope: &GenericScope,
    param_idx: &BTreeMap<&str, usize>,
    inferred: &mut [Option<SpaceId>],
    tables: &SharedTables,
) {
    let ValueType::Record(arg_rec_id) = arg_ty else {
        return;
    };
    match param_ty {
        parse::TypeName::Scalar(_) | parse::TypeName::Bool | parse::TypeName::String => {}
        parse::TypeName::Affine {
            kind,
            space_module,
            space_name,
            ..
        } => {
            if space_module.is_none() {
                if let Some(&idx) = param_idx.get(space_name.as_str()) {
                    if let Some(&(arg_kind, arg_space)) = tables.affine_of_record.get(&arg_rec_id) {
                        if arg_kind == *kind && inferred[idx].is_none() {
                            inferred[idx] = Some(arg_space);
                        }
                    }
                }
            }
        }
        parse::TypeName::Named {
            module,
            name,
            space_args,
            ..
        } => {
            if space_args.is_empty() {
                return;
            }
            let expected_gen = match module {
                None => def_scope.generic_records.get(name).copied(),
                Some((m, _)) => def_scope
                    .modules
                    .get(m)
                    .and_then(|ex| ex.generic_records.get(name).copied()),
            };
            if let Some(exp_id) = expected_gen {
                if let Some((arg_gen_id, arg_spaces)) =
                    tables.generic_origin_of_record.get(&arg_rec_id)
                {
                    if *arg_gen_id == exp_id && arg_spaces.len() == space_args.len() {
                        for (sref, &sid) in space_args.iter().zip(arg_spaces) {
                            if sref.module.is_none() {
                                if let Some(&idx) = param_idx.get(sref.name.as_str()) {
                                    if inferred[idx].is_none() {
                                        inferred[idx] = Some(sid);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn infer_array_elem_type(arg: &parse::Expr, env: &ExprEnv<'_>) -> Result<Option<ValueType>, Refusal> {
    if let parse::Expr::Name(aname, at) = arg {
        let info = env.lookup_array(aname, *at)?;
        return Ok(Some(info.elem_ty));
    }
    if let parse::Expr::Field {
        base,
        member,
        member_at,
        ..
    } = arg
    {
        if let parse::Expr::Name(mod_name, mod_at) = base.as_ref() {
            if env.modules.contains_key(mod_name) {
                let info = env.lookup_module_array(mod_name, *mod_at, member, *member_at)?;
                return Ok(Some(info.elem_ty));
            }
        }
        return Ok(None);
    }
    if let parse::Expr::Ternary {
        then_expr,
        else_expr,
        ..
    } = arg
    {
        if let Some(ty) = infer_array_elem_type(then_expr, env)? {
            return Ok(Some(ty));
        }
        return infer_array_elem_type(else_expr, env);
    }
    if let parse::Expr::If {
        then_branch,
        else_branch,
        ..
    } = arg
    {
        if then_branch.binds.is_empty() && else_branch.binds.is_empty() {
            if let Some(ty) = infer_array_elem_type(&then_branch.tail, env)? {
                return Ok(Some(ty));
            }
            return infer_array_elem_type(&else_branch.tail, env);
        }
    }
    Ok(None)
}

pub(crate) fn resolve_generic_call(
    gen_id: GenericFuncId,
    display_name: &str,
    space_args: &[parse::SpaceRef],
    args: &[parse::Expr],
    call_at: Position,
    env: &mut ExprEnv<'_>,
) -> Result<FuncSig, Refusal> {
    let def = env.tables.generic_funcs.get(gen_id).clone();
    if args.len() != def.ast.params.len() {
        return Err(Refusal::WrongArgumentCount {
            name: display_name.to_owned(),
            expected: def.ast.params.len(),
            found: args.len(),
            at: call_at,
        });
    }
    let space_ids = if !space_args.is_empty() {
        if space_args.len() != def.ast.space_params.len() {
            return Err(Refusal::WrongSpaceArgCount {
                name: display_name.to_owned(),
                expected: def.ast.space_params.len(),
                found: space_args.len(),
                at: call_at,
            });
        }
        resolve_space_args(space_args, env)?
    } else {
        let param_idx: BTreeMap<&str, usize> = def
            .ast
            .space_params
            .iter()
            .enumerate()
            .map(|(i, (name, _))| (name.as_str(), i))
            .collect();
        let mut inferred: Vec<Option<SpaceId>> = vec![None; def.ast.space_params.len()];
        for (param, arg) in def.ast.params.iter().zip(args) {
            match &param.ty {
                parse::TypeSpec::Single(pty) => {
                    if !type_mentions_space_param(pty, &param_idx) {
                        continue;
                    }
                    if let Some(arg_ty) = infer_value_type(arg, env)? {
                        unify_param_type(
                            pty,
                            arg_ty,
                            &def.scope,
                            &param_idx,
                            &mut inferred,
                            env.tables,
                        );
                    }
                }
                parse::TypeSpec::Array { elem: pty, .. } => {
                    if !type_mentions_space_param(pty, &param_idx) {
                        continue;
                    }
                    if let Some(elem_ty) = infer_array_elem_type(arg, env)? {
                        unify_param_type(
                            pty,
                            elem_ty,
                            &def.scope,
                            &param_idx,
                            &mut inferred,
                            env.tables,
                        );
                    }
                }
            }
        }
        let mut resolved = Vec::with_capacity(inferred.len());
        for (slot, (sp_name, _)) in inferred.into_iter().zip(&def.ast.space_params) {
            match slot {
                Some(sid) => resolved.push(sid),
                None => {
                    return Err(Refusal::CannotInferSpace {
                        name: display_name.to_owned(),
                        space_param: sp_name.clone(),
                        at: call_at,
                    });
                }
            }
        }
        resolved
    };
    let caller_module = env.current_module;
    instantiate_generic_func(env.tables, gen_id, &space_ids, caller_module, call_at)
}

pub(crate) fn instantiate_generic_func(
    tables: &mut SharedTables,
    gen_id: GenericFuncId,
    space_ids: &[SpaceId],
    caller_module: Option<&str>,
    inst_at: Position,
) -> Result<FuncSig, Refusal> {
    const MAX_FUNC_INSTANTIATIONS: usize = 256;
    let key = (gen_id, space_ids.to_vec());
    if let Some(sig) = tables.func_insts.get(&key) {
        return Ok(sig.clone());
    }
    let def = tables.generic_funcs.get(gen_id).clone();
    if tables.func_insts.len() >= MAX_FUNC_INSTANTIATIONS {
        return Err(Refusal::GenericInstantiationLimit {
            name: def.ast.name,
            limit: MAX_FUNC_INSTANTIATIONS,
            at: inst_at,
        });
    }
    let mut spaces = def.scope.spaces.clone();
    for ((pname, _), &sid) in def.ast.space_params.iter().zip(space_ids) {
        spaces.insert(pname.clone(), sid);
    }

    let def_mod = def.scope.current_module.as_deref();
    let (ret_ty, params) = {
        let mut resolve_env = ExprEnv {
            funcs: &def.scope.funcs,
            generic_funcs: &def.scope.generic_funcs,
            enums: &def.scope.enums,
            records: &def.scope.records,
            generic_records: &def.scope.generic_records,
            spaces: &spaces,
            vars: &def.scope.vars,
            arrays: &def.scope.arrays,
            modules: &def.scope.modules,
            current_module: def_mod,
            match_binds: None,
            next_match_bind: 0,
            allow_lib_public: def.scope.allow_lib_public,
            tables,
        };
        let ret_ty = match &def.ast.ret_ty {
            parse::ReturnType::Value(t) => Some(
                resolve_env
                    .resolve_type(t)
                    .map_err(|e| remap_inst_error(e, def_mod, caller_module, inst_at))?,
            ),
            parse::ReturnType::Void => None,
        };
        let mut params = Vec::with_capacity(def.ast.params.len());
        for p in &def.ast.params {
            match &p.ty {
                parse::TypeSpec::Single(t) => {
                    params.push(ParamType::Scalar(
                        resolve_env
                            .resolve_type(t)
                            .map_err(|e| remap_inst_error(e, def_mod, caller_module, inst_at))?,
                    ));
                }
                parse::TypeSpec::Array { elem, readonly } => {
                    let elem_ty = resolve_env
                        .resolve_type(elem)
                        .map_err(|e| remap_inst_error(e, def_mod, caller_module, inst_at))?;
                    params.push(ParamType::Array {
                        elem_ty,
                        readonly: *readonly,
                    });
                }
            }
        }
        (ret_ty, params)
    };

    let space_names: Vec<&str> = space_ids
        .iter()
        .map(|&sid| tables.space_names.get(sid).as_str())
        .collect();
    let mangled_name = format!("{}<{}>", def.ast.name, space_names.join(", "));
    let id = tables.reserve_func(mangled_name);
    let sig = FuncSig {
        id,
        params: params.clone(),
        ret_ty,
    };
    tables.func_insts.insert(key, sig.clone());

    let checked = check_func_body(
        FuncBodySpec {
            func_id: id,
            ast: &def.ast,
            params: &params,
            ret_ty,
            funcs: &def.scope.funcs,
            generic_funcs: &def.scope.generic_funcs,
            enums: &def.scope.enums,
            records: &def.scope.records,
            generic_records: &def.scope.generic_records,
            spaces: &spaces,
            global_consts: def.scope.vars.clone(),
            global_arrays: def.scope.arrays.clone(),
            modules: &def.scope.modules,
            current_module: def_mod,
            allow_lib_public: def.scope.allow_lib_public,
        },
        tables,
    )
    .map_err(|e| remap_inst_error(e, def_mod, caller_module, inst_at))?;

    tables.finish_func(id, checked);
    Ok(sig)
}
