use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;
use kava_vocab::{IntegerType, PrimaryMap, ScalarType};

use crate::call_scan::check_local_array_cycles;
use crate::env::{
    ensure_fresh_name, ArrayInfo, ExprEnv, FuncSig, ModuleExports, Mutability, ParamType,
    SpaceRecords, VarInfo,
};
use crate::generics::{GenericFuncDef, GenericFuncId, GenericRecordDef, GenericRecordId};
use crate::ir::{
    ArrayGlobalId, ArrayParamId, ArrayRef, CheckedProgram, EnumDef, EnumId, FuncDef, FuncId,
    GlobalId, LocalId, ModuleConstOrigin, ParamSlot, RecordDef, RecordId, SpaceId, Stmt,
    ValueType, Var,
};
use crate::methods::{GenericMethodEntry, MethodEntry};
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

pub(crate) struct UnitChecker<'a> {
    pub(crate) enum_names: BTreeMap<String, EnumId>,
    pub(crate) record_names: BTreeMap<String, RecordId>,
    pub(crate) generic_record_names: BTreeMap<String, GenericRecordId>,
    pub(crate) space_names: BTreeMap<String, SpaceId>,
    pub(crate) func_names: BTreeMap<String, FuncSig>,
    pub(crate) generic_func_names: BTreeMap<String, GenericFuncId>,
    pub(crate) global_vars: BTreeMap<String, VarInfo>,
    pub(crate) global_arrays: BTreeMap<String, ArrayInfo>,
    pub(crate) global_tracker: LetTracker,
    pub(crate) modules: &'a BTreeMap<String, ModuleExports>,
    pub(crate) current_module: Option<&'a str>,
    pub(crate) allow_lib_public: bool,
}

impl<'a> UnitChecker<'a> {
    fn new(base: UnitBase<'a>) -> Self {
        Self {
            enum_names: base.enums.clone(),
            record_names: base.records.clone(),
            generic_record_names: base.generic_records.clone(),
            space_names: base.spaces.clone(),
            func_names: base.funcs.clone(),
            generic_func_names: base.generic_funcs.clone(),
            global_vars: base.vars.clone(),
            global_arrays: base.arrays.clone(),
            global_tracker: LetTracker::new(),
            modules: base.modules,
            current_module: base.current_module,
            allow_lib_public: base.allow_lib_public,
        }
    }

    pub(crate) fn expr_env<'b>(&'b self, tables: &'b mut SharedTables) -> ExprEnv<'b> {
        ExprEnv {
            funcs: &self.func_names,
            generic_funcs: &self.generic_func_names,
            enums: &self.enum_names,
            records: &self.record_names,
            generic_records: &self.generic_record_names,
            spaces: &self.space_names,
            vars: &self.global_vars,
            arrays: &self.global_arrays,
            modules: self.modules,
            current_module: self.current_module,
            match_binds: None,
            next_match_bind: 0,
            allow_lib_public: self.allow_lib_public,
            tables,
        }
    }

    pub(crate) fn global_consts(&self) -> BTreeMap<String, VarInfo> {
        self.global_vars
            .iter()
            .filter(|(_, info)| info.mutability == Mutability::Const)
            .map(|(k, v)| (k.clone(), *v))
            .collect()
    }
}

pub(crate) fn check_unit(
    items: &[parse::TopItem],
    tables: &mut SharedTables,
    base: UnitBase<'_>,
) -> Result<CheckedUnit, Refusal> {
    let mut checker = UnitChecker::new(base);
    for item in items {
        match item {
            parse::TopItem::Enum(e) => checker.check_enum(e, tables)?,
            parse::TopItem::Record(r) => checker.check_record(r, tables)?,
            parse::TopItem::Methods(m) => checker.check_methods(m, tables)?,
            parse::TopItem::Space(s) => checker.check_space(s, tables)?,
            parse::TopItem::Stmt(stmt) => checker.check_top_stmt(stmt, tables)?,
            parse::TopItem::Func(f) => checker.check_func(f, tables)?,
        }
    }
    checker.global_tracker.verify()?;

    Ok(CheckedUnit {
        funcs: checker.func_names,
        generic_funcs: checker.generic_func_names,
        enums: checker.enum_names,
        records: checker.record_names,
        generic_records: checker.generic_record_names,
        spaces: checker.space_names,
        vars: checker.global_vars,
        arrays: checker.global_arrays,
    })
}
