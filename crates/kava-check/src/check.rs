use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;
use kava_vocab::{IntegerType, PrimaryMap, ScalarType};

use crate::call_scan::check_local_array_cycles;
use crate::env::{
    ensure_fresh_name, ArrayInfo, ExprEnv, FuncSig, ModuleExports, Mutability, ParamType,
    SpaceRecords, VarInfo,
};
use crate::generics::{
    validate_generic_func_def, validate_generic_record_def, GenericFuncDef, GenericFuncId,
    GenericRecordDef, GenericRecordId, GenericScope,
};
use crate::ir::{
    ArrayGlobalId, ArrayParamId, ArrayRef, CheckedProgram, EnumDef, EnumId, EnumVariant, FuncDef,
    FuncId, GlobalId, LocalId, ModuleConstOrigin, ParamSlot, RecordDef, RecordField, RecordId,
    SpaceId, Stmt, ValueType, Var,
};
use crate::methods::{check_methods_block, GenericMethodEntry, MethodEntry, MethodsBlockScope};
use crate::refusal::{ReadonlyOrigin, Refusal};
use crate::stmt::{always_returns, CheckCtx, LetTracker};

pub(crate) const MAX_AGGREGATE_LEAVES: usize = 256;

pub(crate) fn value_scalar_counts(
    ty: ValueType,
    record_counts: &PrimaryMap<RecordId, [usize; 6]>,
    enum_counts: &PrimaryMap<EnumId, [usize; 6]>,
) -> [usize; 6] {
    let mut out = [0usize; 6];
    match ty {
        ValueType::Scalar(s) => out[s.bucket_index()] = 1,
        ValueType::Bool => out[ScalarType::Int(IntegerType::U8).bucket_index()] = 1,
        ValueType::String => out[ScalarType::Int(IntegerType::U64).bucket_index()] = 1,
        ValueType::Record(id) => out = *record_counts.get(id),
        ValueType::Enum(id) => out = *enum_counts.get(id),
    }
    out
}

pub(crate) fn sum_counts(counts: [usize; 6]) -> usize {
    counts
        .into_iter()
        .fold(0usize, |acc, n| acc.saturating_add(n))
}

pub(crate) struct SharedTables {
    pub(crate) enum_defs: PrimaryMap<EnumId, EnumDef>,
    pub(crate) enum_counts: PrimaryMap<EnumId, [usize; 6]>,
    pub(crate) enum_modules: PrimaryMap<EnumId, Option<String>>,
    pub(crate) record_defs: PrimaryMap<RecordId, RecordDef>,
    pub(crate) record_counts: PrimaryMap<RecordId, [usize; 6]>,
    pub(crate) record_modules: PrimaryMap<RecordId, Option<String>>,
    pub(crate) space_names: PrimaryMap<SpaceId, String>,
    pub(crate) space_modules: PrimaryMap<SpaceId, Option<String>>,
    pub(crate) space_records: PrimaryMap<SpaceId, SpaceRecords>,
    pub(crate) affine_of_record: BTreeMap<RecordId, (parse::AffineKind, SpaceId)>,
    pub(crate) generic_records: PrimaryMap<GenericRecordId, GenericRecordDef>,
    pub(crate) record_insts: BTreeMap<(GenericRecordId, Vec<SpaceId>), RecordId>,
    pub(crate) generic_origin_of_record: BTreeMap<RecordId, (GenericRecordId, Vec<SpaceId>)>,
    pub(crate) instantiating_records: BTreeSet<(GenericRecordId, Vec<SpaceId>)>,
    pub(crate) generic_funcs: PrimaryMap<GenericFuncId, GenericFuncDef>,
    pub(crate) func_insts: BTreeMap<(GenericFuncId, Vec<SpaceId>), FuncSig>,
    pub(crate) record_methods: BTreeMap<RecordId, BTreeMap<String, MethodEntry>>,
    pub(crate) generic_record_methods: BTreeMap<GenericRecordId, BTreeMap<String, GenericMethodEntry>>,
    pub(crate) func_table: PrimaryMap<FuncId, String>,
    pub(crate) global_table: PrimaryMap<GlobalId, ValueType>,
    pub(crate) array_table: PrimaryMap<ArrayGlobalId, ValueType>,
    pub(crate) checked_funcs: PrimaryMap<FuncId, Option<FuncDef>>,
    pub(crate) func_local_array_sites:
        PrimaryMap<FuncId, Option<(String, Option<String>, kava_lex::Position)>>,
    pub(crate) exports: Vec<(String, FuncId)>,
    pub(crate) stmts: Vec<Stmt>,
    pub(crate) module_consts: Vec<ModuleConstOrigin>,
}

impl SharedTables {
    pub(crate) fn new() -> Self {
        Self {
            enum_defs: PrimaryMap::new(),
            enum_counts: PrimaryMap::new(),
            enum_modules: PrimaryMap::new(),
            record_defs: PrimaryMap::new(),
            record_counts: PrimaryMap::new(),
            record_modules: PrimaryMap::new(),
            space_names: PrimaryMap::new(),
            space_modules: PrimaryMap::new(),
            space_records: PrimaryMap::new(),
            affine_of_record: BTreeMap::new(),
            generic_records: PrimaryMap::new(),
            record_insts: BTreeMap::new(),
            generic_origin_of_record: BTreeMap::new(),
            instantiating_records: BTreeSet::new(),
            generic_funcs: PrimaryMap::new(),
            func_insts: BTreeMap::new(),
            record_methods: BTreeMap::new(),
            generic_record_methods: BTreeMap::new(),
            func_table: PrimaryMap::new(),
            global_table: PrimaryMap::new(),
            array_table: PrimaryMap::new(),
            checked_funcs: PrimaryMap::new(),
            func_local_array_sites: PrimaryMap::new(),
            exports: Vec::new(),
            stmts: Vec::new(),
            module_consts: Vec::new(),
        }
    }

    pub(crate) fn reserve_func(&mut self, name: String) -> FuncId {
        let id = self.func_table.push(name);
        let slot_id = self.checked_funcs.push(None);
        let site_id = self.func_local_array_sites.push(None);
        debug_assert_eq!(id, slot_id);
        debug_assert_eq!(id, site_id);
        id
    }

    pub(crate) fn finish_func(&mut self, id: FuncId, def: FuncDef) {
        *self.checked_funcs.get_mut(id) = Some(def);
    }

    pub(crate) fn verify_local_array_cycles(&self) -> Result<(), Refusal> {
        check_local_array_cycles(&self.checked_funcs, &self.func_local_array_sites)
    }

    pub(crate) fn into_program(self) -> CheckedProgram {
        let mut funcs = Vec::with_capacity(self.func_table.len());
        for (_, slot) in self.checked_funcs.iter() {
            if let Some(f) = slot {
                funcs.push(f.clone());
            }
        }
        debug_assert_eq!(funcs.len(), self.func_table.len());
        CheckedProgram {
            enums: self.enum_defs.iter().map(|(_, d)| d.clone()).collect(),
            records: self.record_defs.iter().map(|(_, d)| d.clone()).collect(),
            global_types: self.global_table.iter().map(|(_, &ty)| ty).collect(),
            array_elem_types: self.array_table.iter().map(|(_, &ty)| ty).collect(),
            funcs,
            exports: self.exports,
            stmts: self.stmts,
            module_consts: self.module_consts,
        }
    }
}

pub(crate) struct UnitBase<'a> {
    pub(crate) funcs: &'a BTreeMap<String, FuncSig>,
    pub(crate) generic_funcs: &'a BTreeMap<String, GenericFuncId>,
    pub(crate) enums: &'a BTreeMap<String, EnumId>,
    pub(crate) records: &'a BTreeMap<String, RecordId>,
    pub(crate) generic_records: &'a BTreeMap<String, GenericRecordId>,
    pub(crate) spaces: &'a BTreeMap<String, SpaceId>,
    pub(crate) vars: &'a BTreeMap<String, VarInfo>,
    pub(crate) arrays: &'a BTreeMap<String, ArrayInfo>,
    pub(crate) modules: &'a BTreeMap<String, ModuleExports>,
    pub(crate) current_module: Option<&'a str>,
    pub(crate) allow_lib_public: bool,
}

pub(crate) struct CheckedUnit {
    pub(crate) funcs: BTreeMap<String, FuncSig>,
    pub(crate) generic_funcs: BTreeMap<String, GenericFuncId>,
    pub(crate) enums: BTreeMap<String, EnumId>,
    pub(crate) records: BTreeMap<String, RecordId>,
    pub(crate) generic_records: BTreeMap<String, GenericRecordId>,
    pub(crate) spaces: BTreeMap<String, SpaceId>,
    pub(crate) vars: BTreeMap<String, VarInfo>,
    pub(crate) arrays: BTreeMap<String, ArrayInfo>,
}

pub(crate) struct FuncBodySpec<'a> {
    pub(crate) func_id: FuncId,
    pub(crate) ast: &'a parse::FuncDef,
    pub(crate) params: &'a [ParamType],
    pub(crate) ret_ty: Option<ValueType>,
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

pub(crate) fn check_func_body(
    spec: FuncBodySpec<'_>,
    tables: &mut SharedTables,
) -> Result<FuncDef, Refusal> {
    let mut locals: PrimaryMap<LocalId, ValueType> = PrimaryMap::new();
    let mut array_params_map: PrimaryMap<ArrayParamId, ValueType> = PrimaryMap::new();
    let mut local_vars: BTreeMap<String, VarInfo> = spec.global_consts;
    let mut func_arrays = spec.global_arrays;
    let mut param_slots = Vec::with_capacity(spec.ast.params.len());
    for (p, &param_ty) in spec.ast.params.iter().zip(spec.params) {
        let param_env = ExprEnv {
            funcs: spec.funcs,
            generic_funcs: spec.generic_funcs,
            enums: spec.enums,
            records: spec.records,
            generic_records: spec.generic_records,
            spaces: spec.spaces,
            vars: &local_vars,
            arrays: &func_arrays,
            modules: spec.modules,
            current_module: spec.current_module,
            match_binds: None,
            next_match_bind: 0,
            allow_lib_public: spec.allow_lib_public,
            tables,
        };
        ensure_fresh_name(&p.name, p.at, &param_env, spec.allow_lib_public)?;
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
            ParamType::Array { elem_ty, readonly } => {
                let id = array_params_map.push(elem_ty);
                param_slots.push(ParamSlot::Array(id));
                func_arrays.insert(
                    p.name.clone(),
                    ArrayInfo {
                        reference: ArrayRef::Param(id),
                        elem_ty,
                        readonly: if readonly {
                            Some(ReadonlyOrigin::Param)
                        } else {
                            None
                        },
                    },
                );
            }
        }
    }
    let mut func_tracker = LetTracker::new();
    let mut func_local_arrays: Vec<(ArrayGlobalId, ValueType, kava_lex::Position)> = Vec::new();
    let mut ctx = CheckCtx {
        funcs: spec.funcs,
        generic_funcs: spec.generic_funcs,
        enums: spec.enums,
        records: spec.records,
        generic_records: spec.generic_records,
        spaces: spec.spaces,
        tables,
        local_frame: Some(&mut locals),
        vars: &mut local_vars,
        arrays: &mut func_arrays,
        modules: spec.modules,
        current_module: spec.current_module,
        in_func: Some(spec.ret_ty),
        in_loop: false,
        at_top_level: false,
        at_func_root: true,
        func_local_arrays: Some(&mut func_local_arrays),
        allow_lib_public: spec.allow_lib_public,
        tracker: &mut func_tracker,
    };
    let body = ctx.check_stmts(&spec.ast.body)?;
    if spec.ret_ty.is_some() && !always_returns(&body) {
        return Err(Refusal::MissingReturn {
            name: spec.ast.name.clone(),
            at: spec.ast.end_at,
        });
    }
    if !func_local_arrays.is_empty() {
        *tables.func_local_array_sites.get_mut(spec.func_id) = Some((
            spec.ast.name.clone(),
            spec.current_module.map(str::to_owned),
            func_local_arrays[0].2,
        ));
    }
    func_tracker.verify()?;
    Ok(FuncDef {
        params: param_slots,
        local_types: locals.iter().map(|(_, &ty)| ty).collect(),
        array_param_types: array_params_map.iter().map(|(_, &ty)| ty).collect(),
        local_arrays: func_local_arrays
            .into_iter()
            .map(|(aid, ty, _)| (aid, ty))
            .collect(),
        ret_ty: spec.ret_ty,
        body,
    })
}

pub(crate) fn check_unit(
    items: &[parse::TopItem],
    tables: &mut SharedTables,
    base: UnitBase<'_>,
) -> Result<CheckedUnit, Refusal> {
    let mut enum_names: BTreeMap<String, EnumId> = base.enums.clone();
    let mut record_names: BTreeMap<String, RecordId> = base.records.clone();
    let mut generic_record_names: BTreeMap<String, GenericRecordId> =
        base.generic_records.clone();
    let mut space_names: BTreeMap<String, SpaceId> = base.spaces.clone();
    let mut func_names: BTreeMap<String, FuncSig> = base.funcs.clone();
    let mut generic_func_names: BTreeMap<String, GenericFuncId> = base.generic_funcs.clone();
    let mut global_vars: BTreeMap<String, VarInfo> = base.vars.clone();
    let mut global_arrays: BTreeMap<String, ArrayInfo> = base.arrays.clone();
    let mut global_tracker = LetTracker::new();
    let is_lib = base.allow_lib_public;

    for item in items {
        match item {
            parse::TopItem::Enum(e) => {
                if enum_names.contains_key(&e.name) {
                    return Err(Refusal::DuplicateEnum {
                        name: e.name.clone(),
                        at: e.name_at,
                    });
                }
                {
                    let env = ExprEnv {
                        funcs: &func_names,
                        generic_funcs: &generic_func_names,
                        enums: &enum_names,
                        records: &record_names,
                        generic_records: &generic_record_names,
                        spaces: &space_names,
                        vars: &global_vars,
                        arrays: &global_arrays,
                        modules: base.modules,
                        current_module: base.current_module,
                        match_binds: None,
                        next_match_bind: 0,
                        allow_lib_public: is_lib,
                        tables,
                    };
                    ensure_fresh_name(&e.name, e.name_at, &env, is_lib)?;
                }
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
                        if let parse::TypeName::Named {
                            module: None,
                            name: tname,
                            at: tat,
                            ..
                        } = fty
                        {
                            if tname == &e.name {
                                return Err(Refusal::CyclicEnum {
                                    name: e.name.clone(),
                                    at: *tat,
                                });
                            }
                        }
                        let ty = {
                            let mut env = ExprEnv {
                                funcs: &func_names,
                                generic_funcs: &generic_func_names,
                                enums: &enum_names,
                                records: &record_names,
                                generic_records: &generic_record_names,
                                spaces: &space_names,
                                vars: &global_vars,
                                arrays: &global_arrays,
                                modules: base.modules,
                                current_module: base.current_module,
                                match_binds: None,
                                next_match_bind: 0,
                                allow_lib_public: is_lib,
                                tables,
                            };
                            env.resolve_type(fty)?
                        };
                        let fc =
                            value_scalar_counts(ty, &tables.record_counts, &tables.enum_counts);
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
                let u8_bucket = ScalarType::Int(IntegerType::U8).bucket_index();
                total_counts[u8_bucket] = total_counts[u8_bucket].saturating_add(1);
                let leaves = sum_counts(total_counts);
                if leaves > MAX_AGGREGATE_LEAVES {
                    return Err(Refusal::EnumTooLarge {
                        name: e.name.clone(),
                        leaves,
                        limit: MAX_AGGREGATE_LEAVES,
                        at: e.name_at,
                    });
                }
                let id = tables.enum_defs.push(EnumDef {
                    name: e.name.clone(),
                    variants,
                });
                let count_id = tables.enum_counts.push(total_counts);
                let mod_id = tables
                    .enum_modules
                    .push(base.current_module.map(str::to_owned));
                debug_assert_eq!(id, count_id);
                debug_assert_eq!(id, mod_id);
                enum_names.insert(e.name.clone(), id);
            }
            parse::TopItem::Record(r) => {
                if record_names.contains_key(&r.name) || generic_record_names.contains_key(&r.name)
                {
                    return Err(Refusal::DuplicateRecord {
                        name: r.name.clone(),
                        at: r.name_at,
                    });
                }
                {
                    let resolve_env = ExprEnv {
                        funcs: &func_names,
                        generic_funcs: &generic_func_names,
                        enums: &enum_names,
                        records: &record_names,
                        generic_records: &generic_record_names,
                        spaces: &space_names,
                        vars: &global_vars,
                        arrays: &global_arrays,
                        modules: base.modules,
                        current_module: base.current_module,
                        match_binds: None,
                        next_match_bind: 0,
                        allow_lib_public: is_lib,
                        tables,
                    };
                    ensure_fresh_name(&r.name, r.name_at, &resolve_env, is_lib)?;
                    if !r.space_params.is_empty() {
                        validate_generic_record_def(r, &resolve_env)?;
                    }
                }
                if !r.space_params.is_empty() {
                    let scope = GenericScope {
                        funcs: func_names.clone(),
                        generic_funcs: generic_func_names.clone(),
                        enums: enum_names.clone(),
                        records: record_names.clone(),
                        generic_records: generic_record_names.clone(),
                        spaces: space_names.clone(),
                        vars: BTreeMap::new(),
                        arrays: BTreeMap::new(),
                        modules: base.modules.clone(),
                        current_module: base.current_module.map(str::to_owned),
                        allow_lib_public: is_lib,
                    };
                    let gen_id = tables.generic_records.push(GenericRecordDef {
                        ast: r.clone(),
                        scope,
                    });
                    generic_record_names.insert(r.name.clone(), gen_id);
                    continue;
                }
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
                    if let parse::TypeName::Named {
                        module: None,
                        name: tname,
                        at: tat,
                        ..
                    } = &f.ty
                    {
                        if tname == &r.name {
                            return Err(Refusal::CyclicRecord {
                                name: r.name.clone(),
                                at: *tat,
                            });
                        }
                    }
                    let ty = {
                        let mut resolve_env = ExprEnv {
                            funcs: &func_names,
                            generic_funcs: &generic_func_names,
                            enums: &enum_names,
                            records: &record_names,
                            generic_records: &generic_record_names,
                            spaces: &space_names,
                            vars: &global_vars,
                            arrays: &global_arrays,
                            modules: base.modules,
                            current_module: base.current_module,
                            match_binds: None,
                            next_match_bind: 0,
                            allow_lib_public: is_lib,
                            tables,
                        };
                        resolve_env.resolve_type(&f.ty)?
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
                let leaves = sum_counts(total_counts);
                if leaves > MAX_AGGREGATE_LEAVES {
                    return Err(Refusal::RecordTooLarge {
                        name: r.name.clone(),
                        leaves,
                        limit: MAX_AGGREGATE_LEAVES,
                        at: r.name_at,
                    });
                }
                let id = tables.record_defs.push(RecordDef {
                    name: r.name.clone(),
                    fields,
                });
                let count_id = tables.record_counts.push(total_counts);
                let mod_id = tables
                    .record_modules
                    .push(base.current_module.map(str::to_owned));
                debug_assert_eq!(id, count_id);
                debug_assert_eq!(id, mod_id);
                record_names.insert(r.name.clone(), id);
            }
            parse::TopItem::Methods(m) => {
                let global_consts: BTreeMap<String, VarInfo> = global_vars
                    .iter()
                    .filter(|(_, info)| info.mutability == Mutability::Const)
                    .map(|(k, v)| (k.clone(), *v))
                    .collect();
                check_methods_block(
                    m,
                    MethodsBlockScope {
                        funcs: &func_names,
                        generic_funcs: &generic_func_names,
                        enums: &enum_names,
                        records: &record_names,
                        generic_records: &generic_record_names,
                        spaces: &space_names,
                        global_consts,
                        global_arrays: global_arrays.clone(),
                        modules: base.modules,
                        current_module: base.current_module,
                        allow_lib_public: is_lib,
                    },
                    tables,
                )?;
            }
            parse::TopItem::Space(s) => {
                if space_names.contains_key(&s.name) {
                    return Err(Refusal::DuplicateSpace {
                        name: s.name.clone(),
                        at: s.name_at,
                    });
                }
                {
                    let resolve_env = ExprEnv {
                        funcs: &func_names,
                        generic_funcs: &generic_func_names,
                        enums: &enum_names,
                        records: &record_names,
                        generic_records: &generic_record_names,
                        spaces: &space_names,
                        vars: &global_vars,
                        arrays: &global_arrays,
                        modules: base.modules,
                        current_module: base.current_module,
                        match_binds: None,
                        next_match_bind: 0,
                        allow_lib_public: is_lib,
                        tables,
                    };
                    ensure_fresh_name(&s.name, s.name_at, &resolve_env, is_lib)?;
                }
                if let Some(axes) = &s.axes {
                    let slice: &[(String, kava_lex::Position)] = match axes {
                        parse::SpaceAxes::Two(a) => a,
                        parse::SpaceAxes::Three(a) => a,
                    };
                    let mut seen_axes = BTreeSet::new();
                    for (aname, aat) in slice {
                        if aname == "length" {
                            return Err(Refusal::ReservedAxisName {
                                space: s.name.clone(),
                                axis: aname.clone(),
                                at: *aat,
                            });
                        }
                        if !seen_axes.insert(aname.as_str()) {
                            return Err(Refusal::DuplicateAxis {
                                space: s.name.clone(),
                                axis: aname.clone(),
                                at: *aat,
                            });
                        }
                    }
                }
                let space_id = tables.space_names.push(s.name.clone());
                let smod_id = tables
                    .space_modules
                    .push(base.current_module.map(str::to_owned));
                debug_assert_eq!(space_id, smod_id);
                let f64_ty = ValueType::Scalar(ScalarType::F64);
                let f64_bucket = ScalarType::F64.bucket_index();
                let mut push_affine =
                    |kind: parse::AffineKind, axis_names: &[&str]| -> RecordId {
                        let fields = axis_names
                            .iter()
                            .map(|&n| RecordField {
                                name: n.to_owned(),
                                ty: f64_ty,
                            })
                            .collect();
                        let mut counts = [0usize; 6];
                        counts[f64_bucket] = axis_names.len();
                        let rid = tables.record_defs.push(RecordDef {
                            name: format!("{}<{}>", kind.as_str(), s.name),
                            fields,
                        });
                        let cid = tables.record_counts.push(counts);
                        let mid = tables
                            .record_modules
                            .push(base.current_module.map(str::to_owned));
                        debug_assert_eq!(rid, cid);
                        debug_assert_eq!(rid, mid);
                        tables.affine_of_record.insert(rid, (kind, space_id));
                        rid
                    };
                let recs = match &s.axes {
                    None => SpaceRecords::Both {
                        p2: push_affine(parse::AffineKind::Point2, &["x", "y"]),
                        v2: push_affine(parse::AffineKind::Vec2, &["x", "y"]),
                        p3: push_affine(parse::AffineKind::Point3, &["x", "y", "z"]),
                        v3: push_affine(parse::AffineKind::Vec3, &["x", "y", "z"]),
                    },
                    Some(parse::SpaceAxes::Two([(a0, _), (a1, _)])) => SpaceRecords::Dim2 {
                        p2: push_affine(parse::AffineKind::Point2, &[a0.as_str(), a1.as_str()]),
                        v2: push_affine(parse::AffineKind::Vec2, &[a0.as_str(), a1.as_str()]),
                    },
                    Some(parse::SpaceAxes::Three([(a0, _), (a1, _), (a2, _)])) => {
                        SpaceRecords::Dim3 {
                            p3: push_affine(
                                parse::AffineKind::Point3,
                                &[a0.as_str(), a1.as_str(), a2.as_str()],
                            ),
                            v3: push_affine(
                                parse::AffineKind::Vec3,
                                &[a0.as_str(), a1.as_str(), a2.as_str()],
                            ),
                        }
                    }
                };
                let sr_id = tables.space_records.push(recs);
                debug_assert_eq!(space_id, sr_id);
                space_names.insert(s.name.clone(), space_id);
            }
            parse::TopItem::Stmt(stmt) => {
                let mut ctx = CheckCtx {
                    funcs: &func_names,
                    generic_funcs: &generic_func_names,
                    enums: &enum_names,
                    records: &record_names,
                    generic_records: &generic_record_names,
                    spaces: &space_names,
                    tables,
                    local_frame: None,
                    vars: &mut global_vars,
                    arrays: &mut global_arrays,
                    modules: base.modules,
                    current_module: base.current_module,
                    in_func: None,
                    in_loop: false,
                    at_top_level: true,
                    at_func_root: false,
                    func_local_arrays: None,
                    allow_lib_public: is_lib,
                    tracker: &mut global_tracker,
                };
                let mut one = ctx.check_stmts(std::slice::from_ref(stmt))?;
                if base.current_module.is_some() || is_lib {
                    let (cname, line, column) = match stmt {
                        parse::Stmt::Const { name, name_at, .. }
                        | parse::Stmt::ConstArray { name, name_at, .. } => {
                            (name.clone(), name_at.line, name_at.column)
                        }
                        parse::Stmt::Let { name, name_at, .. }
                        | parse::Stmt::Assign { name, name_at, .. } => {
                            (name.clone(), name_at.line, name_at.column)
                        }
                        parse::Stmt::StoreIndex {
                            array, array_at, ..
                        } => (array.clone(), array_at.line, array_at.column),
                        parse::Stmt::While { .. }
                        | parse::Stmt::ForRange { .. }
                        | parse::Stmt::If { .. }
                        | parse::Stmt::Match { .. }
                        | parse::Stmt::Print { .. }
                        | parse::Stmt::Expect { .. }
                        | parse::Stmt::Ensure { .. }
                        | parse::Stmt::Return { .. }
                        | parse::Stmt::Break { .. }
                        | parse::Stmt::Continue { .. }
                        | parse::Stmt::CallStmt { .. }
                        | parse::Stmt::MethodCallStmt { .. } => ("<stmt>".to_owned(), 1, 1),
                    };
                    for _ in 0..one.len() {
                        tables.module_consts.push(ModuleConstOrigin {
                            module: base.current_module.map(str::to_owned),
                            name: cname.clone(),
                            line,
                            column,
                        });
                    }
                }
                tables.stmts.append(&mut one);
            }
            parse::TopItem::Func(f) => {
                if let Some(export_at) = f.exported {
                    if base.current_module.is_some() {
                        return Err(Refusal::ExportInModule { at: export_at });
                    }
                    if !f.space_params.is_empty() {
                        return Err(Refusal::ExportGenericFunc {
                            name: f.name.clone(),
                            at: f.name_at,
                        });
                    }
                    if f.name == "_start" || f.name == "memory" {
                        return Err(Refusal::ExportReservedName {
                            name: f.name.clone(),
                            at: f.name_at,
                        });
                    }
                }
                if func_names.contains_key(&f.name) || generic_func_names.contains_key(&f.name) {
                    return Err(Refusal::DuplicateFunction {
                        name: f.name.clone(),
                        at: f.name_at,
                    });
                }
                {
                    let resolve_env = ExprEnv {
                        funcs: &func_names,
                        generic_funcs: &generic_func_names,
                        enums: &enum_names,
                        records: &record_names,
                        generic_records: &generic_record_names,
                        spaces: &space_names,
                        vars: &global_vars,
                        arrays: &global_arrays,
                        modules: base.modules,
                        current_module: base.current_module,
                        match_binds: None,
                        next_match_bind: 0,
                        allow_lib_public: is_lib,
                        tables,
                    };
                    ensure_fresh_name(&f.name, f.name_at, &resolve_env, is_lib)?;
                    if !f.space_params.is_empty() {
                        validate_generic_func_def(f, &resolve_env)?;
                    }
                }
                let global_consts: BTreeMap<String, VarInfo> = global_vars
                    .iter()
                    .filter(|(_, info)| info.mutability == Mutability::Const)
                    .map(|(k, v)| (k.clone(), *v))
                    .collect();
                if !f.space_params.is_empty() {
                    let scope = GenericScope {
                        funcs: func_names.clone(),
                        generic_funcs: generic_func_names.clone(),
                        enums: enum_names.clone(),
                        records: record_names.clone(),
                        generic_records: generic_record_names.clone(),
                        spaces: space_names.clone(),
                        vars: global_consts,
                        arrays: global_arrays.clone(),
                        modules: base.modules.clone(),
                        current_module: base.current_module.map(str::to_owned),
                        allow_lib_public: is_lib,
                    };
                    let gen_id = tables.generic_funcs.push(GenericFuncDef {
                        ast: f.clone(),
                        scope,
                    });
                    tables
                        .generic_funcs
                        .get_mut(gen_id)
                        .scope
                        .generic_funcs
                        .insert(f.name.clone(), gen_id);
                    generic_func_names.insert(f.name.clone(), gen_id);
                    continue;
                }
                let (ret_ty, params) = {
                    let mut resolve_env = ExprEnv {
                        funcs: &func_names,
                        generic_funcs: &generic_func_names,
                        enums: &enum_names,
                        records: &record_names,
                        generic_records: &generic_record_names,
                        spaces: &space_names,
                        vars: &global_vars,
                        arrays: &global_arrays,
                        modules: base.modules,
                        current_module: base.current_module,
                        match_binds: None,
                        next_match_bind: 0,
                        allow_lib_public: is_lib,
                        tables,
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
                            parse::TypeSpec::Array { elem, readonly } => {
                                let elem_ty = resolve_env.resolve_type(elem)?;
                                params.push(ParamType::Array {
                                    elem_ty,
                                    readonly: *readonly,
                                });
                            }
                        }
                    }
                    (ret_ty, params)
                };
                if f.exported.is_some() {
                    let resolve_env = ExprEnv {
                        funcs: &func_names,
                        generic_funcs: &generic_func_names,
                        enums: &enum_names,
                        records: &record_names,
                        generic_records: &generic_record_names,
                        spaces: &space_names,
                        vars: &global_vars,
                        arrays: &global_arrays,
                        modules: base.modules,
                        current_module: base.current_module,
                        match_binds: None,
                        next_match_bind: 0,
                        allow_lib_public: is_lib,
                        tables,
                    };
                    let is_export_scalar = |ty: ValueType| {
                        matches!(
                            ty,
                            ValueType::Scalar(
                                ScalarType::F64 | ScalarType::Int(IntegerType::I64)
                            )
                        )
                    };
                    for (p_ast, p_ty) in f.params.iter().zip(params.iter()) {
                        match *p_ty {
                            ParamType::Scalar(vt) if is_export_scalar(vt) => {}
                            ParamType::Scalar(vt) => {
                                return Err(Refusal::ExportUnsupportedParam {
                                    name: f.name.clone(),
                                    found: resolve_env.type_name(vt),
                                    at: p_ast.at,
                                });
                            }
                            ParamType::Array { elem_ty, readonly } => {
                                let prefix = if readonly { "readonly " } else { "" };
                                return Err(Refusal::ExportUnsupportedParam {
                                    name: f.name.clone(),
                                    found: format!("{prefix}{}[]", resolve_env.type_name(elem_ty)),
                                    at: p_ast.at,
                                });
                            }
                        }
                    }
                    if let Some(rt) = ret_ty {
                        if !is_export_scalar(rt) {
                            return Err(Refusal::ExportUnsupportedReturn {
                                name: f.name.clone(),
                                found: resolve_env.type_name(rt),
                                at: f.name_at,
                            });
                        }
                    }
                }
                let id = tables.reserve_func(f.name.clone());
                if f.exported.is_some() {
                    tables.exports.push((f.name.clone(), id));
                }
                func_names.insert(
                    f.name.clone(),
                    FuncSig {
                        id,
                        params: params.clone(),
                        ret_ty,
                    },
                );
                let checked = check_func_body(
                    FuncBodySpec {
                        func_id: id,
                        ast: f,
                        params: &params,
                        ret_ty,
                        funcs: &func_names,
                        generic_funcs: &generic_func_names,
                        enums: &enum_names,
                        records: &record_names,
                        generic_records: &generic_record_names,
                        spaces: &space_names,
                        global_consts,
                        global_arrays: global_arrays.clone(),
                        modules: base.modules,
                        current_module: base.current_module,
                        allow_lib_public: is_lib,
                    },
                    tables,
                )?;
                tables.finish_func(id, checked);
            }
        }
    }
    global_tracker.verify()?;

    Ok(CheckedUnit {
        funcs: func_names,
        generic_funcs: generic_func_names,
        enums: enum_names,
        records: record_names,
        generic_records: generic_record_names,
        spaces: space_names,
        vars: global_vars,
        arrays: global_arrays,
    })
}
