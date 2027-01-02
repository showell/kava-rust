use std::collections::{BTreeMap, BTreeSet};

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{IntegerType, PrimaryMap, Relation, ScalarType};

use crate::check::SharedTables;
use crate::env::{
    ensure_fresh_name, expr_pos, ArrayInfo, ExprEnv, FuncSig, ModuleExports, Mutability, VarInfo,
};
use crate::expr::{check_bool, check_pair, check_val, infer_value_type};
use crate::generics::{GenericFuncId, GenericRecordId};
use crate::ir::{
    ArrayGlobalId, ArrayRef, EnumId, LocalId, MatchArm, PrintableType, RecordId, SpaceId, Stmt,
    ValueType, Var,
};
use crate::methods::check_method_call_void;
use crate::refusal::{ExitKind, ReadonlyOrigin, Refusal};

pub(crate) fn always_returns(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Stmt::Return(_) | Stmt::Fail { .. } => true,
        Stmt::If {
            then_body,
            else_body,
            ..
        } => always_returns(then_body) && always_returns(else_body),
        Stmt::Match { arms, .. } => {
            !arms.is_empty() && arms.iter().all(|a| always_returns(&a.body))
        }
        Stmt::Bind(..)
        | Stmt::Assign(..)
        | Stmt::InitArray { .. }
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::While { .. }
        | Stmt::ForRange { .. }
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Expect { .. }
        | Stmt::Ensure { .. }
        | Stmt::CallVoid { .. }
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::WriteBin { .. }
        | Stmt::WriteFlush => false,
    })
}

fn combine_exit_kinds(a: Option<ExitKind>, b: Option<ExitKind>) -> Option<ExitKind> {
    match (a, b) {
        (Some(x), Some(y)) => Some(if x == y { x } else { ExitKind::Branch }),
        _ => None,
    }
}

fn block_exit_kind(stmts: &[Stmt]) -> Option<ExitKind> {
    for stmt in stmts {
        let exit = match stmt {
            Stmt::Return(_) => Some(ExitKind::Return),
            Stmt::Fail { .. } => Some(ExitKind::Fail),
            Stmt::Break => Some(ExitKind::Break),
            Stmt::Continue => Some(ExitKind::Continue),
            Stmt::If {
                then_body,
                else_body,
                ..
            } => combine_exit_kinds(block_exit_kind(then_body), block_exit_kind(else_body)),
            Stmt::Match { arms, .. } => {
                let mut iter = arms.iter().map(|a| block_exit_kind(&a.body));
                let first = iter.next()?;
                iter.fold(first, combine_exit_kinds)
            }
            Stmt::Bind(..)
            | Stmt::Assign(..)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::While { .. }
            | Stmt::ForRange { .. }
            | Stmt::Expect { .. }
            | Stmt::Ensure { .. }
            | Stmt::CallVoid { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::WriteBin { .. }
            | Stmt::WriteFlush => None,
        };
        if exit.is_some() {
            return exit;
        }
    }
    None
}

pub(crate) struct LetTracker {
    pub(crate) lets: Vec<(String, Position, Var)>,
    pub(crate) assigned: BTreeSet<Var>,
}

impl LetTracker {
    pub(crate) fn new() -> Self {
        Self {
            lets: Vec::new(),
            assigned: BTreeSet::new(),
        }
    }

    pub(crate) fn verify(&self) -> Result<(), Refusal> {
        for (name, at, var) in &self.lets {
            if !self.assigned.contains(var) {
                return Err(Refusal::UnusedLet {
                    name: name.clone(),
                    at: *at,
                });
            }
        }
        Ok(())
    }
}

fn require_range_int(val_ty: ValueType, at: Position) -> Result<IntegerType, Refusal> {
    match val_ty {
        ValueType::Scalar(ScalarType::Int(t)) => Ok(t),
        ValueType::Scalar(ScalarType::F64) => Err(Refusal::RangeF64Bounds { at }),
        ValueType::Bool => Err(Refusal::RangeBoolBounds { at }),
        ValueType::Enum(_) => Err(Refusal::RangeEnumBounds { at }),
        ValueType::String => Err(Refusal::RangeStringBounds { at }),
        ValueType::Record(_) => Err(Refusal::RangeRecordBounds { at }),
    }
}

pub(crate) fn stmt_pos(stmt: &parse::Stmt) -> Position {
    match stmt {
        parse::Stmt::Const { name_at, .. }
        | parse::Stmt::ConstArray { name_at, .. }
        | parse::Stmt::Let { name_at, .. }
        | parse::Stmt::Assign { name_at, .. }
        | parse::Stmt::ForRange { name_at, .. }
        | parse::Stmt::CallStmt {
            module: None,
            name_at,
            ..
        } => *name_at,
        parse::Stmt::CallStmt {
            module: Some((_, mod_at)),
            ..
        } => *mod_at,
        parse::Stmt::MethodCallStmt { at, .. } => *at,
        parse::Stmt::StoreIndex { array_at, .. } => *array_at,
        parse::Stmt::While { cond_at, .. } | parse::Stmt::If { cond_at, .. } => *cond_at,
        parse::Stmt::Match { at, .. }
        | parse::Stmt::Expect { at, .. }
        | parse::Stmt::Ensure { at, .. }
        | parse::Stmt::Return { at, .. }
        | parse::Stmt::Break { at }
        | parse::Stmt::Continue { at } => *at,
        parse::Stmt::Print { value, .. } => expr_pos(value),
    }
}

pub(crate) struct CheckCtx<'a> {
    pub(crate) funcs: &'a BTreeMap<String, FuncSig>,
    pub(crate) generic_funcs: &'a BTreeMap<String, GenericFuncId>,
    pub(crate) enums: &'a BTreeMap<String, EnumId>,
    pub(crate) records: &'a BTreeMap<String, RecordId>,
    pub(crate) generic_records: &'a BTreeMap<String, GenericRecordId>,
    pub(crate) spaces: &'a BTreeMap<String, SpaceId>,
    pub(crate) tables: &'a mut SharedTables,
    pub(crate) local_frame: Option<&'a mut PrimaryMap<LocalId, ValueType>>,
    pub(crate) vars: &'a mut BTreeMap<String, VarInfo>,
    pub(crate) arrays: &'a mut BTreeMap<String, ArrayInfo>,
    pub(crate) modules: &'a BTreeMap<String, ModuleExports>,
    pub(crate) current_module: Option<&'a str>,
    pub(crate) in_func: Option<Option<ValueType>>,
    pub(crate) in_loop: bool,
    pub(crate) at_top_level: bool,
    pub(crate) at_func_root: bool,
    pub(crate) func_local_arrays: Option<&'a mut Vec<(ArrayGlobalId, ValueType, Position)>>,
    pub(crate) allow_lib_public: bool,
    pub(crate) tracker: &'a mut LetTracker,
}

impl CheckCtx<'_> {
    pub(crate) fn env(&mut self) -> ExprEnv<'_> {
        ExprEnv {
            funcs: self.funcs,
            generic_funcs: self.generic_funcs,
            enums: self.enums,
            records: self.records,
            generic_records: self.generic_records,
            spaces: self.spaces,
            vars: self.vars,
            arrays: self.arrays,
            modules: self.modules,
            current_module: self.current_module,
            match_binds: None,
            next_match_bind: 0,
            allow_lib_public: self.allow_lib_public,
            tables: self.tables,
        }
    }

    fn mint_var(&mut self, ty: ValueType) -> Var {
        match self.local_frame.as_deref_mut() {
            Some(locals) => Var::Local(locals.push(ty)),
            None => Var::Global(self.tables.global_table.push(ty)),
        }
    }

    fn ensure_fresh(&mut self, name: &str, at: Position) -> Result<(), Refusal> {
        let allow = self.allow_lib_public;
        let env = self.env();
        ensure_fresh_name(name, at, &env, allow)
    }

    fn bind_var(
        &mut self,
        name: &str,
        name_at: Position,
        ty: Option<&parse::TypeName>,
        value: &parse::Expr,
        mutability: Mutability,
    ) -> Result<Stmt, Refusal> {
        self.ensure_fresh(name, name_at)?;
        let ty = match ty {
            Some(t) => self.env().resolve_type(t)?,
            None => infer_value_type(value, &mut self.env())?.ok_or_else(|| {
                Refusal::UntypedLiteral {
                    at: expr_pos(value),
                }
            })?,
        };
        let checked = check_val(value, ty, &mut self.env())?;
        let var = self.mint_var(ty);
        if mutability == Mutability::Let {
            self.tracker.lets.push((name.to_owned(), name_at, var));
        }
        self.vars.insert(
            name.to_owned(),
            VarInfo {
                var,
                ty,
                mutability,
            },
        );
        Ok(Stmt::Bind(var, checked))
    }

    fn resolve_stmt_match_enum(
        &mut self,
        pat: &parse::VariantPattern,
        enum_id: EnumId,
        enum_name: &str,
    ) -> Result<u8, Refusal> {
        let arm_enum_id = match &pat.module {
            Some((mod_name, mod_at)) => {
                let exports = self.env().lookup_module(mod_name, *mod_at)?;
                exports.check_access(&pat.enum_name, pat.enum_at)?;
                match exports.enums.get(&pat.enum_name).copied() {
                    Some(id) => id,
                    None if exports.records.contains_key(&pat.enum_name)
                        || exports.generic_records.contains_key(&pat.enum_name)
                        || exports.spaces.contains_key(&pat.enum_name)
                        || exports.funcs.contains_key(&pat.enum_name)
                        || exports.generic_funcs.contains_key(&pat.enum_name)
                        || exports.vars.contains_key(&pat.enum_name)
                        || exports.arrays.contains_key(&pat.enum_name) =>
                    {
                        return Err(Refusal::NotAnEnum {
                            name: format!("{mod_name}.{}", pat.enum_name),
                            at: pat.enum_at,
                        });
                    }
                    None => {
                        return Err(exports.unknown_member(&pat.enum_name, pat.enum_at));
                    }
                }
            }
            None => match self.enums.get(&pat.enum_name).copied() {
                Some(id) => id,
                None => {
                    return Err(Refusal::MatchWrongEnum {
                        expected: enum_name.to_owned(),
                        found: pat.enum_name.clone(),
                        at: pat.enum_at,
                    });
                }
            },
        };
        if arm_enum_id != enum_id {
            let found = match &pat.module {
                Some((m, _)) => format!("{m}.{}", pat.enum_name),
                None => pat.enum_name.clone(),
            };
            return Err(Refusal::MatchWrongEnum {
                expected: enum_name.to_owned(),
                found,
                at: pat.enum_at,
            });
        }
        self.env().lookup_variant(enum_id, &pat.variant, pat.variant_at)
    }

    fn check_child_block(
        &mut self,
        stmts: &[parse::Stmt],
        in_loop: bool,
        extra_vars: &[(String, VarInfo)],
    ) -> Result<Vec<Stmt>, Refusal> {
        let mut child_vars = self.vars.clone();
        for (name, info) in extra_vars {
            child_vars.insert(name.clone(), *info);
        }
        let mut child_arrays = self.arrays.clone();
        let mut child = CheckCtx {
            funcs: self.funcs,
            generic_funcs: self.generic_funcs,
            enums: self.enums,
            records: self.records,
            generic_records: self.generic_records,
            spaces: self.spaces,
            tables: self.tables,
            local_frame: self.local_frame.as_deref_mut(),
            vars: &mut child_vars,
            arrays: &mut child_arrays,
            modules: self.modules,
            current_module: self.current_module,
            in_func: self.in_func,
            in_loop: self.in_loop || in_loop,
            at_top_level: false,
            at_func_root: false,
            func_local_arrays: None,
            allow_lib_public: self.allow_lib_public,
            tracker: self.tracker,
        };
        child.check_stmts(stmts)
    }

    fn check_match_stmt(
        &mut self,
        scrutinee: &parse::Expr,
        scrutinee_at: Position,
        arms: &[parse::MatchArm],
        at: Position,
    ) -> Result<Stmt, Refusal> {
        let (enum_id, checked_scrutinee, enum_name) = {
            let mut env = self.env();
            let scrut_ty = infer_value_type(scrutinee, &mut env)?;
            let Some(ValueType::Enum(enum_id)) = scrut_ty else {
                return Err(Refusal::MatchNonEnum { at: scrutinee_at });
            };
            let checked_scrutinee = check_val(scrutinee, ValueType::Enum(enum_id), &mut env)?;
            let enum_name = env.enum_display_name(enum_id);
            (enum_id, checked_scrutinee, enum_name)
        };
        let variant_count = self.tables.enum_defs.get(enum_id).variants.len();
        let mut checked_arms: Vec<Option<MatchArm>> = vec![None; variant_count];
        let mut wildcard_body: Option<(Position, Vec<Stmt>)> = None;
        for (idx, arm) in arms.iter().enumerate() {
            match &arm.pattern {
                parse::MatchPattern::Wildcard { at: wat } => {
                    if idx + 1 != arms.len() {
                        return Err(Refusal::MatchWildcardNotLast { at: *wat });
                    }
                    let checked_body = self.check_child_block(&arm.body, false, &[])?;
                    wildcard_body = Some((*wat, checked_body));
                }
                parse::MatchPattern::Variants(pats) => {
                    if pats.len() == 1 {
                        let pat = &pats[0];
                        let tag = self.resolve_stmt_match_enum(pat, enum_id, &enum_name)?;
                        if checked_arms[usize::from(tag)].is_some() {
                            return Err(Refusal::MatchDuplicateArm {
                                enum_name,
                                variant: pat.variant.clone(),
                                at: pat.variant_at,
                            });
                        }
                        let variant_fields = self.tables.enum_defs.get(enum_id).variants
                            [usize::from(tag)]
                        .fields
                        .clone();
                        if pat.bindings.len() != variant_fields.len() {
                            return Err(Refusal::WrongBindingCount {
                                enum_name,
                                variant: pat.variant.clone(),
                                expected: variant_fields.len(),
                                found: pat.bindings.len(),
                                at: pat.variant_at,
                            });
                        }
                        let mut seen_bindings = BTreeSet::new();
                        let mut binding_vars = Vec::with_capacity(pat.bindings.len());
                        let mut extra_vars = Vec::with_capacity(pat.bindings.len());
                        for ((bname, bat), fty) in pat.bindings.iter().zip(variant_fields) {
                            if bname == "_" {
                                binding_vars.push(None);
                                continue;
                            }
                            if !seen_bindings.insert(bname.as_str()) {
                                return Err(Refusal::DuplicateBinding {
                                    name: bname.clone(),
                                    at: *bat,
                                });
                            }
                            self.ensure_fresh(bname, *bat)?;
                            let var = self.mint_var(fty);
                            binding_vars.push(Some(var));
                            extra_vars.push((
                                bname.clone(),
                                VarInfo {
                                    var,
                                    ty: fty,
                                    mutability: Mutability::Const,
                                },
                            ));
                        }
                        let checked_body = self.check_child_block(&arm.body, false, &extra_vars)?;
                        checked_arms[usize::from(tag)] = Some(MatchArm {
                            bindings: binding_vars,
                            body: checked_body,
                        });
                    } else {
                        let mut tags = Vec::with_capacity(pats.len());
                        let mut arm_seen = BTreeSet::new();
                        for pat in pats {
                            let tag = self.resolve_stmt_match_enum(pat, enum_id, &enum_name)?;
                            if checked_arms[usize::from(tag)].is_some() || !arm_seen.insert(tag) {
                                return Err(Refusal::MatchDuplicateArm {
                                    enum_name,
                                    variant: pat.variant.clone(),
                                    at: pat.variant_at,
                                });
                            }
                            let field_count = self.tables.enum_defs.get(enum_id).variants
                                [usize::from(tag)]
                            .fields
                            .len();
                            if pat.bindings.len() != field_count {
                                return Err(Refusal::WrongBindingCount {
                                    enum_name,
                                    variant: pat.variant.clone(),
                                    expected: field_count,
                                    found: pat.bindings.len(),
                                    at: pat.variant_at,
                                });
                            }
                            for (bname, bat) in &pat.bindings {
                                if bname != "_" {
                                    return Err(Refusal::OrPatternBinding {
                                        name: bname.clone(),
                                        at: *bat,
                                    });
                                }
                            }
                            tags.push((tag, field_count));
                        }
                        let checked_body = self.check_child_block(&arm.body, false, &[])?;
                        for (tag, field_count) in tags {
                            checked_arms[usize::from(tag)] = Some(MatchArm {
                                bindings: vec![None; field_count],
                                body: checked_body.clone(),
                            });
                        }
                    }
                }
            }
        }
        let mut used_wildcard = false;
        let mut ordered = Vec::with_capacity(variant_count);
        for (tag, slot) in checked_arms.into_iter().enumerate() {
            match slot {
                Some(arm) => ordered.push(arm),
                None => match &wildcard_body {
                    Some((_, body)) => {
                        used_wildcard = true;
                        let field_count =
                            self.tables.enum_defs.get(enum_id).variants[tag].fields.len();
                        ordered.push(MatchArm {
                            bindings: vec![None; field_count],
                            body: body.clone(),
                        });
                    }
                    None => {
                        return Err(Refusal::MatchMissingVariant {
                            enum_name,
                            variant: self.tables.enum_defs.get(enum_id).variants[tag]
                                .name
                                .clone(),
                            at,
                        });
                    }
                },
            }
        }
        if let Some((wat, _)) = wildcard_body {
            if !used_wildcard {
                return Err(Refusal::MatchRedundantWildcard { enum_name, at: wat });
            }
        }
        Ok(Stmt::Match {
            enum_id,
            scrutinee: checked_scrutinee,
            arms: ordered,
        })
    }

    pub(crate) fn check_stmts(&mut self, stmts_in: &[parse::Stmt]) -> Result<Vec<Stmt>, Refusal> {
        let mut out = Vec::with_capacity(stmts_in.len());
        let mut terminated: Option<ExitKind> = None;
        for stmt in stmts_in {
            if let Some(after) = terminated {
                return Err(Refusal::UnreachableCode {
                    after,
                    at: stmt_pos(stmt),
                });
            }
            let start_len = out.len();
            match stmt {
                parse::Stmt::Const {
                    name,
                    name_at,
                    ty,
                    value,
                } => {
                    out.push(self.bind_var(name, *name_at, ty.as_ref(), value, Mutability::Const)?);
                }
                parse::Stmt::ConstArray {
                    name,
                    name_at,
                    elem_ty,
                    readonly: declared_readonly,
                    elements,
                } => {
                    if !self.at_top_level && !self.at_func_root {
                        return Err(Refusal::ArrayOutsideTopLevel { at: *name_at });
                    }
                    self.ensure_fresh(name, *name_at)?;
                    let ty = self.env().resolve_type(elem_ty)?;
                    let mut checked_elems = Vec::with_capacity(elements.len());
                    for e in elements {
                        checked_elems.push(check_val(e, ty, &mut self.env())?);
                    }
                    let id = self.tables.array_table.push(ty);
                    if let Some(local_arrays) = self.func_local_arrays.as_deref_mut() {
                        local_arrays.push((id, ty, *name_at));
                    }
                    let readonly = if self.current_module.is_some() && self.at_top_level {
                        Some(ReadonlyOrigin::Module)
                    } else if *declared_readonly {
                        Some(ReadonlyOrigin::LocalConst)
                    } else {
                        None
                    };
                    self.arrays.insert(
                        name.clone(),
                        ArrayInfo {
                            reference: ArrayRef::Global(id),
                            elem_ty: ty,
                            readonly,
                        },
                    );
                    out.push(Stmt::InitArray {
                        id,
                        elem_ty: ty,
                        elements: checked_elems,
                    });
                }
                parse::Stmt::Let {
                    name,
                    name_at,
                    ty,
                    value,
                } => {
                    out.push(self.bind_var(name, *name_at, Some(ty), value, Mutability::Let)?);
                }
                parse::Stmt::Assign {
                    name,
                    name_at,
                    value,
                } => {
                    let info = self.vars.get(name).copied().ok_or_else(|| {
                        Refusal::UnknownName {
                            name: name.clone(),
                            at: *name_at,
                        }
                    })?;
                    if info.mutability == Mutability::Const {
                        return Err(Refusal::AssignToConst {
                            name: name.clone(),
                            at: *name_at,
                        });
                    }
                    self.tracker.assigned.insert(info.var);
                    let checked = check_val(value, info.ty, &mut self.env())?;
                    out.push(Stmt::Assign(info.var, checked));
                }
                parse::Stmt::StoreIndex {
                    array,
                    array_at,
                    index,
                    value,
                    at: _,
                } => {
                    let mut env = self.env();
                    let info = env.lookup_array(array, *array_at)?;
                    if let Some(origin) = info.readonly {
                        return Err(Refusal::MutateReadonlyArray {
                            origin,
                            name: array.clone(),
                            at: *array_at,
                        });
                    }
                    let idx = check_val(
                        index,
                        ValueType::Scalar(ScalarType::Int(IntegerType::I64)),
                        &mut env,
                    )?;
                    let val = check_val(value, info.elem_ty, &mut env)?;
                    out.push(Stmt::ArraySet {
                        array: info.reference,
                        elem_ty: info.elem_ty,
                        index: idx,
                        value: val,
                    });
                }
                parse::Stmt::While {
                    cond,
                    cond_at,
                    body,
                } => {
                    let checked_cond = check_bool(cond, &mut self.env(), *cond_at)?;
                    let checked_body = self.check_child_block(body, true, &[])?;
                    out.push(Stmt::While {
                        cond: checked_cond,
                        body: checked_body,
                    });
                }
                parse::Stmt::ForRange {
                    name,
                    name_at,
                    ty: declared_ty,
                    lo,
                    hi,
                    body,
                } => {
                    self.ensure_fresh(name, *name_at)?;
                    let (ty, checked_lo, checked_hi) =
                        if let Some((ty_name, ty_at)) = declared_ty {
                            let mut env = self.env();
                            let val_ty = env.resolve_type(ty_name)?;
                            let ty = require_range_int(val_ty, *ty_at)?;
                            let clo = check_val(lo, val_ty, &mut env)?;
                            let chi = check_val(hi, val_ty, &mut env)?;
                            (ty, clo, chi)
                        } else {
                            let (val_ty, clo, chi) = check_pair(lo, hi, &mut self.env())?;
                            let ty = require_range_int(val_ty, expr_pos(lo))?;
                            (ty, clo, chi)
                        };
                    let val_ty = ValueType::Scalar(ScalarType::Int(ty));
                    let cur = self.mint_var(val_ty);
                    let loop_var = (
                        name.clone(),
                        VarInfo {
                            var: cur,
                            ty: val_ty,
                            mutability: Mutability::Const,
                        },
                    );
                    let checked_body = self.check_child_block(body, true, &[loop_var])?;
                    out.push(Stmt::ForRange {
                        index: cur,
                        ty,
                        lo: checked_lo,
                        hi: checked_hi,
                        body: checked_body,
                    });
                }
                parse::Stmt::If {
                    cond,
                    cond_at,
                    then_body,
                    else_body,
                } => {
                    let checked_cond = check_bool(cond, &mut self.env(), *cond_at)?;
                    let checked_then = self.check_child_block(then_body, false, &[])?;
                    let checked_else = self.check_child_block(else_body, false, &[])?;
                    out.push(Stmt::If {
                        cond: checked_cond,
                        then_body: checked_then,
                        else_body: checked_else,
                    });
                }
                parse::Stmt::Match {
                    scrutinee,
                    scrutinee_at,
                    arms,
                    at,
                } => {
                    out.push(self.check_match_stmt(scrutinee, *scrutinee_at, arms, *at)?);
                }
                parse::Stmt::Expect {
                    rel,
                    left,
                    right,
                    at,
                } => {
                    let (ty, cl, cr) = check_pair(left, right, &mut self.env())?;
                    let print_ty = match ty {
                        ValueType::Scalar(s) => PrintableType::Scalar(s),
                        ValueType::Bool => {
                            if !matches!(rel, Relation::Equal | Relation::NotEqual) {
                                return Err(Refusal::BoolOrderedCompare { at: *at });
                            }
                            PrintableType::Bool
                        }
                        ValueType::Enum(id) => {
                            let def = self.tables.enum_defs.get(id);
                            if def.has_payload() {
                                return Err(Refusal::ExpectOnPayloadEnum {
                                    enum_name: def.name.clone(),
                                    at: *at,
                                });
                            }
                            if !matches!(rel, Relation::Equal | Relation::NotEqual) {
                                return Err(Refusal::EnumOrderedCompare {
                                    enum_name: def.name.clone(),
                                    at: *at,
                                });
                            }
                            PrintableType::Enum(id)
                        }
                        ValueType::String => {
                            if !matches!(rel, Relation::Equal | Relation::NotEqual) {
                                return Err(Refusal::StringOrderedCompare { at: *at });
                            }
                            PrintableType::String
                        }
                        ValueType::Record(id) => {
                            return Err(Refusal::ExpectOnRecord {
                                record_name: self.env().record_display_name(id),
                                at: *at,
                            });
                        }
                    };
                    out.push(Stmt::Expect {
                        rel: *rel,
                        ty: print_ty,
                        left: cl,
                        right: cr,
                        line: at.line,
                        column: at.column,
                    });
                }
                parse::Stmt::Ensure {
                    cond,
                    cond_at,
                    msg,
                    at,
                } => {
                    let mut env = self.env();
                    let checked_cond = check_bool(cond, &mut env, *cond_at)?;
                    let checked_msg = check_val(msg, ValueType::String, &mut env)?;
                    out.push(Stmt::Ensure {
                        cond: checked_cond,
                        msg: checked_msg,
                        line: at.line,
                        column: at.column,
                    });
                }
                parse::Stmt::Return { value, at } => match (self.in_func, value) {
                    (None, _) => return Err(Refusal::ReturnAtTopLevel { at: *at }),
                    (Some(None), None) => out.push(Stmt::Return(None)),
                    (Some(None), Some(_)) => return Err(Refusal::ReturnValueInVoid { at: *at }),
                    (Some(Some(_)), None) => return Err(Refusal::MissingReturnValue { at: *at }),
                    (Some(Some(ret_ty)), Some(expr)) => {
                        out.push(Stmt::Return(Some(check_val(expr, ret_ty, &mut self.env())?)));
                    }
                },
                parse::Stmt::Break { at } => {
                    if !self.in_loop {
                        return Err(Refusal::BreakOutsideLoop { at: *at });
                    }
                    out.push(Stmt::Break);
                }
                parse::Stmt::Continue { at } => {
                    if !self.in_loop {
                        return Err(Refusal::ContinueOutsideLoop { at: *at });
                    }
                    out.push(Stmt::Continue);
                }
                parse::Stmt::CallStmt {
                    module: Some((mod_name, mod_at)),
                    name,
                    name_at,
                    space_args,
                    args,
                } => {
                    out.push(self.check_qualified_call_stmt(
                        mod_name, *mod_at, name, *name_at, space_args, args,
                    )?);
                }
                parse::Stmt::CallStmt {
                    module: None,
                    name,
                    name_at,
                    space_args,
                    args,
                } => {
                    out.push(self.check_bare_call_stmt(name, *name_at, space_args, args)?);
                }
                parse::Stmt::MethodCallStmt {
                    receiver,
                    method,
                    method_at,
                    args,
                    ..
                } => {
                    out.push(check_method_call_void(
                        receiver,
                        method,
                        *method_at,
                        args,
                        &mut self.env(),
                    )?);
                }
                parse::Stmt::Print { value, newline } => {
                    let mut env = self.env();
                    let ty = infer_value_type(value, &mut env)?.ok_or_else(|| {
                        Refusal::UntypedLiteral {
                            at: expr_pos(value),
                        }
                    })?;
                    let print_ty = match ty {
                        ValueType::Scalar(s) => PrintableType::Scalar(s),
                        ValueType::Bool => PrintableType::Bool,
                        ValueType::String => PrintableType::String,
                        ValueType::Enum(id) => {
                            let def = env.tables.enum_defs.get(id);
                            if def.has_payload() {
                                return Err(Refusal::PrintPayloadEnum {
                                    enum_name: def.name.clone(),
                                    at: expr_pos(value),
                                });
                            }
                            PrintableType::Enum(id)
                        }
                        ValueType::Record(id) => {
                            return Err(Refusal::PrintRecord {
                                record_name: env.record_display_name(id),
                                at: expr_pos(value),
                            });
                        }
                    };
                    out.push(Stmt::Print {
                        ty: print_ty,
                        value: check_val(value, ty, &mut env)?,
                        newline: *newline,
                    });
                }
            }
            if let Some(exit) = block_exit_kind(&out[start_len..]) {
                terminated = Some(exit);
            }
        }
        Ok(out)
    }
}
