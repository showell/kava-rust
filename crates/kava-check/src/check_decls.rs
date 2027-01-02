use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;
use kava_vocab::{IntegerType, ScalarType};

use crate::check::{
    check_func_body, sum_counts, value_scalar_counts, FuncBodySpec, SharedTables, UnitChecker,
    MAX_AGGREGATE_LEAVES,
};
use crate::env::{ensure_fresh_name, FuncSig, ParamType, SpaceRecords};
use crate::generics::{
    validate_generic_func_def, validate_generic_record_def, GenericFuncDef, GenericRecordDef,
    GenericScope,
};
use crate::ir::{
    EnumDef, EnumVariant, ModuleConstOrigin, RecordDef, RecordField, RecordId, ValueType,
};
use crate::methods::{check_methods_block, MethodsBlockScope};
use crate::refusal::Refusal;
use crate::stmt::CheckCtx;

impl UnitChecker<'_> {
    pub(crate) fn check_enum(
        &mut self,
        e: &parse::EnumDef,
        tables: &mut SharedTables,
    ) -> Result<(), Refusal> {
        if self.enum_names.contains_key(&e.name) {
            return Err(Refusal::DuplicateEnum {
                name: e.name.clone(),
                at: e.name_at,
            });
        }
        {
            let env = self.expr_env(tables);
            ensure_fresh_name(&e.name, e.name_at, &env, self.allow_lib_public)?;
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
                let ty = self.expr_env(tables).resolve_type(fty)?;
                let fc = value_scalar_counts(ty, &tables.record_counts, &tables.enum_counts);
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
            .push(self.current_module.map(str::to_owned));
        debug_assert_eq!(id, count_id);
        debug_assert_eq!(id, mod_id);
        self.enum_names.insert(e.name.clone(), id);
        Ok(())
    }

    pub(crate) fn check_record(
        &mut self,
        r: &parse::RecordDef,
        tables: &mut SharedTables,
    ) -> Result<(), Refusal> {
        if self.record_names.contains_key(&r.name)
            || self.generic_record_names.contains_key(&r.name)
        {
            return Err(Refusal::DuplicateRecord {
                name: r.name.clone(),
                at: r.name_at,
            });
        }
        {
            let resolve_env = self.expr_env(tables);
            ensure_fresh_name(&r.name, r.name_at, &resolve_env, self.allow_lib_public)?;
            if !r.space_params.is_empty() {
                validate_generic_record_def(r, &resolve_env)?;
            }
        }
        if !r.space_params.is_empty() {
            let scope = GenericScope {
                funcs: self.func_names.clone(),
                generic_funcs: self.generic_func_names.clone(),
                enums: self.enum_names.clone(),
                records: self.record_names.clone(),
                generic_records: self.generic_record_names.clone(),
                spaces: self.space_names.clone(),
                vars: BTreeMap::new(),
                arrays: BTreeMap::new(),
                modules: self.modules.clone(),
                current_module: self.current_module.map(str::to_owned),
                allow_lib_public: self.allow_lib_public,
            };
            let gen_id = tables.generic_records.push(GenericRecordDef {
                ast: r.clone(),
                scope,
            });
            self.generic_record_names.insert(r.name.clone(), gen_id);
            return Ok(());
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
            let ty = self.expr_env(tables).resolve_type(&f.ty)?;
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
            .push(self.current_module.map(str::to_owned));
        debug_assert_eq!(id, count_id);
        debug_assert_eq!(id, mod_id);
        self.record_names.insert(r.name.clone(), id);
        Ok(())
    }

    pub(crate) fn check_methods(
        &mut self,
        m: &parse::MethodsDef,
        tables: &mut SharedTables,
    ) -> Result<(), Refusal> {
        let global_consts = self.global_consts();
        check_methods_block(
            m,
            MethodsBlockScope {
                funcs: &self.func_names,
                generic_funcs: &self.generic_func_names,
                enums: &self.enum_names,
                records: &self.record_names,
                generic_records: &self.generic_record_names,
                spaces: &self.space_names,
                global_consts,
                global_arrays: self.global_arrays.clone(),
                modules: self.modules,
                current_module: self.current_module,
                allow_lib_public: self.allow_lib_public,
            },
            tables,
        )
    }

    pub(crate) fn check_space(
        &mut self,
        s: &parse::SpaceDef,
        tables: &mut SharedTables,
    ) -> Result<(), Refusal> {
        if self.space_names.contains_key(&s.name) {
            return Err(Refusal::DuplicateSpace {
                name: s.name.clone(),
                at: s.name_at,
            });
        }
        {
            let resolve_env = self.expr_env(tables);
            ensure_fresh_name(&s.name, s.name_at, &resolve_env, self.allow_lib_public)?;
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
            .push(self.current_module.map(str::to_owned));
        debug_assert_eq!(space_id, smod_id);
        let f64_ty = ValueType::Scalar(ScalarType::F64);
        let f64_bucket = ScalarType::F64.bucket_index();
        let mut push_affine = |kind: parse::AffineKind, axis_names: &[&str]| -> RecordId {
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
                .push(self.current_module.map(str::to_owned));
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
            Some(parse::SpaceAxes::Three([(a0, _), (a1, _), (a2, _)])) => SpaceRecords::Dim3 {
                p3: push_affine(
                    parse::AffineKind::Point3,
                    &[a0.as_str(), a1.as_str(), a2.as_str()],
                ),
                v3: push_affine(
                    parse::AffineKind::Vec3,
                    &[a0.as_str(), a1.as_str(), a2.as_str()],
                ),
            },
        };
        let sr_id = tables.space_records.push(recs);
        debug_assert_eq!(space_id, sr_id);
        self.space_names.insert(s.name.clone(), space_id);
        Ok(())
    }

    pub(crate) fn check_top_stmt(
        &mut self,
        stmt: &parse::Stmt,
        tables: &mut SharedTables,
    ) -> Result<(), Refusal> {
        let mut ctx = CheckCtx {
            funcs: &self.func_names,
            generic_funcs: &self.generic_func_names,
            enums: &self.enum_names,
            records: &self.record_names,
            generic_records: &self.generic_record_names,
            spaces: &self.space_names,
            tables,
            local_frame: None,
            vars: &mut self.global_vars,
            arrays: &mut self.global_arrays,
            modules: self.modules,
            current_module: self.current_module,
            in_func: None,
            in_loop: false,
            at_top_level: true,
            at_func_root: false,
            func_local_arrays: None,
            allow_lib_public: self.allow_lib_public,
            tracker: &mut self.global_tracker,
        };
        let mut one = ctx.check_stmts(std::slice::from_ref(stmt))?;
        if self.current_module.is_some() || self.allow_lib_public {
            let (cname, line, column) = match stmt {
                parse::Stmt::Const { name, name_at, .. }
                | parse::Stmt::ConstArray { name, name_at, .. }
                | parse::Stmt::Let { name, name_at, .. }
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
                    module: self.current_module.map(str::to_owned),
                    name: cname.clone(),
                    line,
                    column,
                });
            }
        }
        tables.stmts.append(&mut one);
        Ok(())
    }

    pub(crate) fn check_func(
        &mut self,
        f: &parse::FuncDef,
        tables: &mut SharedTables,
    ) -> Result<(), Refusal> {
        if let Some(export_at) = f.exported {
            if self.current_module.is_some() {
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
        if self.func_names.contains_key(&f.name) || self.generic_func_names.contains_key(&f.name) {
            return Err(Refusal::DuplicateFunction {
                name: f.name.clone(),
                at: f.name_at,
            });
        }
        {
            let resolve_env = self.expr_env(tables);
            ensure_fresh_name(&f.name, f.name_at, &resolve_env, self.allow_lib_public)?;
            if !f.space_params.is_empty() {
                validate_generic_func_def(f, &resolve_env)?;
            }
        }
        let global_consts = self.global_consts();
        if !f.space_params.is_empty() {
            let scope = GenericScope {
                funcs: self.func_names.clone(),
                generic_funcs: self.generic_func_names.clone(),
                enums: self.enum_names.clone(),
                records: self.record_names.clone(),
                generic_records: self.generic_record_names.clone(),
                spaces: self.space_names.clone(),
                vars: global_consts,
                arrays: self.global_arrays.clone(),
                modules: self.modules.clone(),
                current_module: self.current_module.map(str::to_owned),
                allow_lib_public: self.allow_lib_public,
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
            self.generic_func_names.insert(f.name.clone(), gen_id);
            return Ok(());
        }
        let (ret_ty, params) = {
            let mut resolve_env = self.expr_env(tables);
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
            let resolve_env = self.expr_env(tables);
            let is_export_scalar = |ty: ValueType| {
                matches!(
                    ty,
                    ValueType::Scalar(ScalarType::F64 | ScalarType::Int(IntegerType::I64))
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
        self.func_names.insert(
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
                funcs: &self.func_names,
                generic_funcs: &self.generic_func_names,
                enums: &self.enum_names,
                records: &self.record_names,
                generic_records: &self.generic_record_names,
                spaces: &self.space_names,
                global_consts,
                global_arrays: self.global_arrays.clone(),
                modules: self.modules,
                current_module: self.current_module,
                allow_lib_public: self.allow_lib_public,
            },
            tables,
        )?;
        tables.finish_func(id, checked);
        Ok(())
    }
}
