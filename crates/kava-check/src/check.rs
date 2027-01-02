use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{IntegerType, PrimaryMap, ScalarType};

use crate::call_scan::check_local_array_cycles;
use crate::env::{ArrayInfo, ExprEnv, FuncSig, Mutability, ParamType, SpaceRecords, VarInfo};
use crate::generics::{GenericFuncDef, GenericFuncId, GenericRecordDef, GenericRecordId};
use crate::ir::{
    ArrayGlobalId, ArrayParamId, ArrayRef, CheckedProgram, EnumDef, EnumId, FuncDef, FuncId,
    GlobalId, LocalId, ModuleConstOrigin, ParamSlot, RecordDef, RecordId, SpaceId, Stmt,
    ValueType, Var,
};
use crate::methods::{GenericMethodEntry, MethodEntry};
use crate::refusal::{ReadonlyOrigin, Refusal};
use crate::scope::{LocalScope, ModuleExports, ModuleId, UnitScope, UnitScopeAccess};
use crate::stmt::{always_returns, CheckCtx, CheckMode, LetTracker};

pub(crate) const MAX_AGGREGATE_LEAVES: usize = 2048;

pub(crate) struct DiagSink {
    errors: Vec<Refusal>,
    max_errors: usize,
    module_context: Option<String>,
}

impl DiagSink {
    pub(crate) fn new(max_errors: usize) -> Self {
        Self {
            errors: Vec::new(),
            max_errors: max_errors.max(1),
            module_context: None,
        }
    }

    pub(crate) fn is_full(&self) -> bool {
        self.errors.len() >= self.max_errors
    }

    pub(crate) fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub(crate) fn len(&self) -> usize {
        self.errors.len()
    }

    pub(crate) fn set_module(&mut self, module: Option<String>) {
        self.module_context = module;
    }

    pub(crate) fn swap_module(&mut self, module: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.module_context, module)
    }

    pub(crate) fn push(&mut self, err: Refusal) {
        if self.is_full() {
            return;
        }
        let wrapped = match (&self.module_context, err) {
            (_, err @ Refusal::InModule { .. }) => err,
            (Some(m), other) => Refusal::in_module(m, other.text()),
            (None, other) => other,
        };
        self.errors.push(wrapped);
    }

    pub(crate) fn push_raw(&mut self, err: Refusal) {
        if self.is_full() {
            return;
        }
        self.errors.push(err);
    }

    pub(crate) fn remap_since(
        &mut self,
        start: usize,
        def_module: Option<&str>,
        caller_module: Option<&str>,
        inst_at: Position,
    ) {
        for err in &mut self.errors[start..] {
            let taken = std::mem::replace(err, Refusal::EmptyProgram);
            let remapped =
                crate::generics::remap_inst_error(taken, def_module, caller_module, inst_at);
            *err = match (&self.module_context, remapped) {
                (_, e @ Refusal::InModule { .. }) => e,
                (Some(m), other) => Refusal::in_module(m, other.text()),
                (None, other) => other,
            };
        }
    }

    pub(crate) fn into_errors(self) -> Vec<Refusal> {
        self.errors
    }
}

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
    pub(crate) func_insts: BTreeMap<(GenericFuncId, Vec<SpaceId>), FuncId>,
    pub(crate) record_methods: BTreeMap<RecordId, BTreeMap<String, MethodEntry>>,
    pub(crate) generic_record_methods:
        BTreeMap<GenericRecordId, BTreeMap<String, GenericMethodEntry>>,
    pub(crate) func_table: PrimaryMap<FuncId, String>,
    pub(crate) func_sigs: PrimaryMap<FuncId, FuncSig>,
    pub(crate) modules: PrimaryMap<ModuleId, Rc<ModuleExports>>,
    pub(crate) global_table: PrimaryMap<GlobalId, ValueType>,
    pub(crate) array_table: PrimaryMap<ArrayGlobalId, ValueType>,
    pub(crate) checked_funcs: PrimaryMap<FuncId, Option<FuncDef>>,
    pub(crate) func_local_array_sites:
        PrimaryMap<FuncId, Option<(String, Option<String>, Position)>>,
    pub(crate) exports: Vec<(String, FuncId)>,
    pub(crate) stmts: Vec<Stmt>,
    pub(crate) module_consts: Vec<ModuleConstOrigin>,
    pub(crate) diags: DiagSink,
}

impl SharedTables {
    pub(crate) fn new(max_errors: usize) -> Self {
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
            func_sigs: PrimaryMap::new(),
            modules: PrimaryMap::new(),
            global_table: PrimaryMap::new(),
            array_table: PrimaryMap::new(),
            checked_funcs: PrimaryMap::new(),
            func_local_array_sites: PrimaryMap::new(),
            exports: Vec::new(),
            stmts: Vec::new(),
            module_consts: Vec::new(),
            diags: DiagSink::new(max_errors),
        }
    }

    pub(crate) fn reserve_func(
        &mut self,
        name: String,
        params: Vec<ParamType>,
        ret_ty: Option<ValueType>,
    ) -> FuncId {
        let id = self.func_table.push(name);
        let sig_id = self.func_sigs.push(FuncSig { params, ret_ty });
        let slot_id = self.checked_funcs.push(None);
        let site_id = self.func_local_array_sites.push(None);
        debug_assert_eq!(id, sig_id);
        debug_assert_eq!(id, slot_id);
        debug_assert_eq!(id, site_id);
        id
    }

    pub(crate) fn finish_func(&mut self, id: FuncId, def: FuncDef) {
        *self.checked_funcs.get_mut(id) = Some(def);
    }

    pub(crate) fn verify_local_array_cycles(&mut self) {
        check_local_array_cycles(
            &self.checked_funcs,
            &self.func_local_array_sites,
            &mut self.diags,
        );
    }

    pub(crate) fn into_program(self) -> CheckedProgram {
        let func_names = self.func_table.into_vec();
        let expected_funcs = func_names.len();
        let funcs: Vec<FuncDef> = self.checked_funcs.into_vec().into_iter().flatten().collect();
        assert_eq!(funcs.len(), expected_funcs, "all reserved functions finished");
        CheckedProgram {
            enums: self.enum_defs.into_vec(),
            records: self.record_defs.into_vec(),
            global_types: self.global_table.into_vec(),
            array_elem_types: self.array_table.into_vec(),
            funcs,
            func_names,
            exports: self.exports,
            stmts: self.stmts,
            module_consts: self.module_consts,
        }
    }
}

pub(crate) struct FuncBodySpec<'a> {
    pub(crate) func_id: FuncId,
    pub(crate) ast: &'a parse::FuncDef,
    pub(crate) params: &'a [ParamType],
    pub(crate) ret_ty: Option<ValueType>,
    pub(crate) unit: &'a UnitScope,
    pub(crate) space_bindings: &'a [(String, SpaceId)],
}

pub(crate) fn check_func_body(
    spec: FuncBodySpec<'_>,
    tables: &mut SharedTables,
) -> Option<FuncDef> {
    let errs_before = tables.diags.len();
    let mut locals: PrimaryMap<LocalId, ValueType> = PrimaryMap::new();
    let mut array_params_map: PrimaryMap<ArrayParamId, ValueType> = PrimaryMap::new();
    let mut local_scope = LocalScope::default();
    for (name, sid) in spec.space_bindings {
        local_scope.space_params.insert(name.clone(), *sid);
    }
    let mut param_slots = Vec::with_capacity(spec.ast.params.len());
    for (p, &param_ty) in spec.ast.params.iter().zip(spec.params) {
        let fresh = {
            let param_env = ExprEnv::new(spec.unit, &local_scope, false, tables);
            param_env.ensure_fresh(&p.name, p.at)
        };
        if let Err(err) = fresh {
            tables.diags.push(err);
            return None;
        }
        match param_ty {
            ParamType::Scalar(ty) => {
                let id = locals.push(ty);
                param_slots.push(ParamSlot::Scalar(id));
                local_scope.vars.insert(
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
                local_scope.arrays.insert(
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
    let mut func_local_arrays: Vec<(ArrayGlobalId, ValueType, Position)> = Vec::new();
    let body = {
        let mut ctx = CheckCtx {
            unit: UnitScopeAccess::ReadOnly(spec.unit),
            locals: &mut local_scope,
            tables,
            local_frame: Some(&mut locals),
            func_local_arrays: Some(&mut func_local_arrays),
            mode: CheckMode::for_func(spec.ret_ty),
            tracker: &mut func_tracker,
        };
        ctx.check_stmts(&spec.ast.body)
    };
    if tables.diags.len() > errs_before {
        return None;
    }
    if spec.ret_ty.is_some() && !always_returns(&body) {
        tables.diags.push(Refusal::MissingReturn {
            name: spec.ast.name.clone(),
            at: spec.ast.end_at,
        });
        return None;
    }
    if !func_local_arrays.is_empty() {
        *tables.func_local_array_sites.get_mut(spec.func_id) = Some((
            spec.ast.name.clone(),
            spec.unit.current_module.clone(),
            func_local_arrays[0].2,
        ));
    }
    func_tracker.verify_into(&mut tables.diags);
    if tables.diags.len() > errs_before {
        return None;
    }
    Some(FuncDef {
        params: param_slots,
        local_types: locals.into_vec(),
        array_param_types: array_params_map.into_vec(),
        local_arrays: func_local_arrays
            .into_iter()
            .map(|(aid, ty, _)| (aid, ty))
            .collect(),
        ret_ty: spec.ret_ty,
        body,
    })
}

pub(crate) struct UnitChecker {
    pub(crate) scope: Rc<UnitScope>,
    pub(crate) global_tracker: LetTracker,
}

impl UnitChecker {
    fn new(base: UnitScope) -> Self {
        Self {
            scope: Rc::new(base),
            global_tracker: LetTracker::new(),
        }
    }

    pub(crate) fn expr_env<'b>(
        &'b self,
        locals: &'b LocalScope,
        tables: &'b mut SharedTables,
    ) -> ExprEnv<'b> {
        ExprEnv::new(&self.scope, locals, true, tables)
    }
}

pub(crate) fn check_unit(
    items: &[parse::TopItem],
    tables: &mut SharedTables,
    base: UnitScope,
) -> UnitScope {
    let errs_before = tables.diags.len();
    let mut checker = UnitChecker::new(base);
    for item in items {
        if tables.diags.is_full() {
            break;
        }
        let res = match item {
            parse::TopItem::Enum(e) => checker.check_enum(e, tables),
            parse::TopItem::Record(r) => checker.check_record(r, tables),
            parse::TopItem::Methods(m) => {
                checker.check_methods(m, tables);
                Ok(())
            }
            parse::TopItem::Space(s) => checker.check_space(s, tables),
            parse::TopItem::Stmt(stmt) => {
                checker.check_top_stmt(stmt, tables);
                Ok(())
            }
            parse::TopItem::Func(f) => checker.check_func(f, tables),
        };
        if let Err(err) = res {
            tables.diags.push(err);
        }
    }
    if tables.diags.len() == errs_before {
        checker.global_tracker.verify_into(&mut tables.diags);
    }

    Rc::unwrap_or_clone(checker.scope)
}
