use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;
use kava_vocab::{IntegerType, PrimaryMap, ScalarType};

use crate::env::{
    ensure_fresh_name, ArrayInfo, ExprEnv, Frame, FuncSig, ModuleExports, Mutability, ParamType,
    SpaceRecords, VarInfo,
};
use crate::ir::{
    ArgExpr, ArrayExpr, ArrayGlobalId, ArrayParamId, ArrayRef, BoolExpr, CheckedProgram, EnumDef,
    EnumId, EnumVariant, FuncDef, FuncId, GlobalId, LocalId, ParamSlot, RecordDef, RecordField,
    RecordId, ScalarExpr, SpaceId, Stmt, ValueType, Var,
};
use crate::refusal::Refusal;
use crate::stmt::{always_returns, CheckCtx, LetTracker};

const MAX_AGGREGATE_LEAVES: usize = 64;

fn array_expr_calls_func(target: FuncId, expr: &ArrayExpr) -> bool {
    match expr {
        ArrayExpr::Ref(_) => false,
        ArrayExpr::If {
            cond,
            then_arr,
            else_arr,
        } => {
            bool_expr_calls_func(target, cond)
                || array_expr_calls_func(target, then_arr)
                || array_expr_calls_func(target, else_arr)
        }
    }
}

fn arg_expr_calls_func(target: FuncId, arg: &ArgExpr) -> bool {
    match arg {
        ArgExpr::Scalar(e) => scalar_expr_calls_func(target, e),
        ArgExpr::Array(a) => array_expr_calls_func(target, a),
    }
}

fn bool_expr_calls_func(target: FuncId, cond: &BoolExpr) -> bool {
    match cond {
        BoolExpr::Compare { left, right, .. } => {
            scalar_expr_calls_func(target, left) || scalar_expr_calls_func(target, right)
        }
        BoolExpr::Not(inner) => bool_expr_calls_func(target, inner),
        BoolExpr::And(l, r) | BoolExpr::Or(l, r) => {
            bool_expr_calls_func(target, l) || bool_expr_calls_func(target, r)
        }
    }
}

fn scalar_expr_calls_func(target: FuncId, expr: &ScalarExpr) -> bool {
    match expr {
        ScalarExpr::Literal { .. }
        | ScalarExpr::StringLiteral(_)
        | ScalarExpr::Var { .. }
        | ScalarExpr::MatchBind { .. }
        | ScalarExpr::ArrayLen { .. } => false,
        ScalarExpr::EnumVariant { payload, .. } => {
            payload.iter().any(|e| scalar_expr_calls_func(target, e))
        }
        ScalarExpr::Binary { left, right, .. }
        | ScalarExpr::F64Binary { left, right, .. }
        | ScalarExpr::StringConcat { left, right }
        | ScalarExpr::AffineBinary { left, right, .. }
        | ScalarExpr::AffineDot { left, right }
        | ScalarExpr::AffineCross { left, right, .. } => {
            scalar_expr_calls_func(target, left) || scalar_expr_calls_func(target, right)
        }
        ScalarExpr::AffineScale { vec, scalar, .. } => {
            scalar_expr_calls_func(target, vec) || scalar_expr_calls_func(target, scalar)
        }
        ScalarExpr::F64Negate(e)
        | ScalarExpr::Sqrt(e)
        | ScalarExpr::ToF64 { value: e, .. }
        | ScalarExpr::RoundToI64 { value: e, .. }
        | ScalarExpr::Widen { value: e, .. }
        | ScalarExpr::ArrayGet { index: e, .. }
        | ScalarExpr::StringLen(e)
        | ScalarExpr::ToString { value: e, .. }
        | ScalarExpr::FieldGet { base: e, .. }
        | ScalarExpr::AffineNegate { inner: e, .. }
        | ScalarExpr::AffineNorm { inner: e } => scalar_expr_calls_func(target, e),
        ScalarExpr::If {
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            bool_expr_calls_func(target, cond)
                || scalar_expr_calls_func(target, then_expr)
                || scalar_expr_calls_func(target, else_expr)
        }
        ScalarExpr::Call { func, args, .. } => {
            *func == target || args.iter().any(|a| arg_expr_calls_func(target, a))
        }
        ScalarExpr::RecordLit { fields, .. } => {
            fields.iter().any(|(_, e)| scalar_expr_calls_func(target, e))
        }
        ScalarExpr::RecordUpdate { base, updates, .. } => {
            scalar_expr_calls_func(target, base)
                || updates
                    .iter()
                    .any(|(_, e)| scalar_expr_calls_func(target, e))
        }
        ScalarExpr::Match {
            scrutinee, arms, ..
        } => {
            scalar_expr_calls_func(target, scrutinee)
                || arms.iter().any(|a| scalar_expr_calls_func(target, &a.value))
        }
    }
}

fn stmts_call_func(target: FuncId, stmts: &[Stmt]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Stmt::Bind(_, e)
        | Stmt::Assign(_, e)
        | Stmt::ArrayPush { value: e, .. }
        | Stmt::Print { value: e, .. }
        | Stmt::Background { color: e }
        | Stmt::Fill { color: e }
        | Stmt::Frame { ms: e } => scalar_expr_calls_func(target, e),
        Stmt::InitArray { elements, .. } => {
            elements.iter().any(|e| scalar_expr_calls_func(target, e))
        }
        Stmt::ArraySet { index, value, .. } => {
            scalar_expr_calls_func(target, index) || scalar_expr_calls_func(target, value)
        }
        Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Polygon { .. } => false,
        Stmt::While { cond, body } => {
            bool_expr_calls_func(target, cond) || stmts_call_func(target, body)
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            scalar_expr_calls_func(target, lo)
                || scalar_expr_calls_func(target, hi)
                || stmts_call_func(target, body)
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            bool_expr_calls_func(target, cond)
                || stmts_call_func(target, then_body)
                || stmts_call_func(target, else_body)
        }
        Stmt::Match {
            scrutinee, arms, ..
        } => {
            scalar_expr_calls_func(target, scrutinee)
                || arms.iter().any(|a| stmts_call_func(target, &a.body))
        }
        Stmt::Expect { left, right, .. } => {
            scalar_expr_calls_func(target, left) || scalar_expr_calls_func(target, right)
        }
        Stmt::Ensure { cond, msg, .. } => {
            bool_expr_calls_func(target, cond) || scalar_expr_calls_func(target, msg)
        }
        Stmt::Fail { msg, .. } => scalar_expr_calls_func(target, msg),
        Stmt::Return(expr) => expr
            .as_ref()
            .is_some_and(|e| scalar_expr_calls_func(target, e)),
        Stmt::CallVoid { func, args } => {
            *func == target || args.iter().any(|a| arg_expr_calls_func(target, a))
        }
        Stmt::Line { x1, y1, x2, y2 } => {
            scalar_expr_calls_func(target, x1)
                || scalar_expr_calls_func(target, y1)
                || scalar_expr_calls_func(target, x2)
                || scalar_expr_calls_func(target, y2)
        }
        Stmt::Stroke { color, width } => {
            scalar_expr_calls_func(target, color) || scalar_expr_calls_func(target, width)
        }
        Stmt::Circle { cx, cy, r } => {
            scalar_expr_calls_func(target, cx)
                || scalar_expr_calls_func(target, cy)
                || scalar_expr_calls_func(target, r)
        }
    })
}

fn value_scalar_counts(
    ty: ValueType,
    record_counts: &PrimaryMap<RecordId, [usize; 6]>,
    enum_counts: &PrimaryMap<EnumId, [usize; 6]>,
) -> [usize; 6] {
    let mut out = [0usize; 6];
    match ty {
        ValueType::Scalar(s) => out[s.bucket_index()] = 1,
        ValueType::String => out[ScalarType::Int(IntegerType::U64).bucket_index()] = 1,
        ValueType::Record(id) => out = *record_counts.get(id),
        ValueType::Enum(id) => out = *enum_counts.get(id),
    }
    out
}

fn sum_counts(counts: [usize; 6]) -> usize {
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
    pub(crate) func_table: PrimaryMap<FuncId, String>,
    pub(crate) global_table: PrimaryMap<GlobalId, ValueType>,
    pub(crate) array_table: PrimaryMap<ArrayGlobalId, ValueType>,
    pub(crate) checked_funcs: Vec<FuncDef>,
    pub(crate) stmts: Vec<Stmt>,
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
            func_table: PrimaryMap::new(),
            global_table: PrimaryMap::new(),
            array_table: PrimaryMap::new(),
            checked_funcs: Vec::new(),
            stmts: Vec::new(),
        }
    }

    pub(crate) fn into_program(self) -> CheckedProgram {
        CheckedProgram {
            enums: self.enum_defs.iter().map(|(_, d)| d.clone()).collect(),
            records: self.record_defs.iter().map(|(_, d)| d.clone()).collect(),
            global_types: self.global_table.iter().map(|(_, &ty)| ty).collect(),
            array_elem_types: self.array_table.iter().map(|(_, &ty)| ty).collect(),
            funcs: self.checked_funcs,
            stmts: self.stmts,
        }
    }
}

pub(crate) struct UnitBase<'a> {
    pub(crate) funcs: &'a BTreeMap<String, FuncSig>,
    pub(crate) enums: &'a BTreeMap<String, EnumId>,
    pub(crate) records: &'a BTreeMap<String, RecordId>,
    pub(crate) spaces: &'a BTreeMap<String, SpaceId>,
    pub(crate) vars: &'a BTreeMap<String, VarInfo>,
    pub(crate) arrays: &'a BTreeMap<String, ArrayInfo>,
    pub(crate) modules: &'a BTreeMap<String, ModuleExports>,
    pub(crate) current_module: Option<&'a str>,
    pub(crate) allow_lib_public: bool,
}

pub(crate) struct CheckedUnit {
    pub(crate) funcs: BTreeMap<String, FuncSig>,
    pub(crate) enums: BTreeMap<String, EnumId>,
    pub(crate) records: BTreeMap<String, RecordId>,
    pub(crate) spaces: BTreeMap<String, SpaceId>,
    pub(crate) vars: BTreeMap<String, VarInfo>,
    pub(crate) arrays: BTreeMap<String, ArrayInfo>,
}

pub(crate) fn check_unit(
    items: &[parse::TopItem],
    tables: &mut SharedTables,
    base: UnitBase<'_>,
) -> Result<CheckedUnit, Refusal> {
    let mut enum_names: BTreeMap<String, EnumId> = base.enums.clone();
    let mut record_names: BTreeMap<String, RecordId> = base.records.clone();
    let mut space_names: BTreeMap<String, SpaceId> = base.spaces.clone();
    let mut func_names: BTreeMap<String, FuncSig> = base.funcs.clone();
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
                let env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &tables.enum_defs,
                    enum_modules: &tables.enum_modules,
                    records: &record_names,
                    record_defs: &tables.record_defs,
                    record_modules: &tables.record_modules,
                    spaces: &space_names,
                    space_names: &tables.space_names,
                    space_modules: &tables.space_modules,
                    space_records: &tables.space_records,
                    affine_of_record: &tables.affine_of_record,
                    vars: &global_vars,
                    arrays: &global_arrays,
                    modules: base.modules,
                    current_module: base.current_module,
                    match_binds: None,
                    next_match_bind: 0,
                    allow_lib_public: is_lib,
                };
                ensure_fresh_name(&e.name, e.name_at, env, is_lib)?;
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
                        } = fty
                        {
                            if tname == &e.name {
                                return Err(Refusal::CyclicEnum {
                                    name: e.name.clone(),
                                    at: *tat,
                                });
                            }
                        }
                        let ty = env.resolve_type(fty)?;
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
                if record_names.contains_key(&r.name) {
                    return Err(Refusal::DuplicateRecord {
                        name: r.name.clone(),
                        at: r.name_at,
                    });
                }
                let resolve_env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &tables.enum_defs,
                    enum_modules: &tables.enum_modules,
                    records: &record_names,
                    record_defs: &tables.record_defs,
                    record_modules: &tables.record_modules,
                    spaces: &space_names,
                    space_names: &tables.space_names,
                    space_modules: &tables.space_modules,
                    space_records: &tables.space_records,
                    affine_of_record: &tables.affine_of_record,
                    vars: &global_vars,
                    arrays: &global_arrays,
                    modules: base.modules,
                    current_module: base.current_module,
                    match_binds: None,
                    next_match_bind: 0,
                    allow_lib_public: is_lib,
                };
                ensure_fresh_name(&r.name, r.name_at, resolve_env, is_lib)?;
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
                    } = &f.ty
                    {
                        if tname == &r.name {
                            return Err(Refusal::CyclicRecord {
                                name: r.name.clone(),
                                at: *tat,
                            });
                        }
                    }
                    let ty = resolve_env.resolve_type(&f.ty)?;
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
            parse::TopItem::Space(s) => {
                if space_names.contains_key(&s.name) {
                    return Err(Refusal::DuplicateSpace {
                        name: s.name.clone(),
                        at: s.name_at,
                    });
                }
                let resolve_env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &tables.enum_defs,
                    enum_modules: &tables.enum_modules,
                    records: &record_names,
                    record_defs: &tables.record_defs,
                    record_modules: &tables.record_modules,
                    spaces: &space_names,
                    space_names: &tables.space_names,
                    space_modules: &tables.space_modules,
                    space_records: &tables.space_records,
                    affine_of_record: &tables.affine_of_record,
                    vars: &global_vars,
                    arrays: &global_arrays,
                    modules: base.modules,
                    current_module: base.current_module,
                    match_binds: None,
                    next_match_bind: 0,
                    allow_lib_public: is_lib,
                };
                ensure_fresh_name(&s.name, s.name_at, resolve_env, is_lib)?;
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
                    enums: &enum_names,
                    enum_defs: &tables.enum_defs,
                    enum_modules: &tables.enum_modules,
                    records: &record_names,
                    record_defs: &tables.record_defs,
                    record_modules: &tables.record_modules,
                    spaces: &space_names,
                    space_names: &tables.space_names,
                    space_modules: &tables.space_modules,
                    space_records: &tables.space_records,
                    affine_of_record: &tables.affine_of_record,
                    frame: Frame::Global(&mut tables.global_table),
                    vars: &mut global_vars,
                    array_table: &mut tables.array_table,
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
                tables.stmts.append(&mut one);
            }
            parse::TopItem::Func(f) => {
                if func_names.contains_key(&f.name) {
                    return Err(Refusal::DuplicateFunction {
                        name: f.name.clone(),
                        at: f.name_at,
                    });
                }
                let resolve_env = ExprEnv {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &tables.enum_defs,
                    enum_modules: &tables.enum_modules,
                    records: &record_names,
                    record_defs: &tables.record_defs,
                    record_modules: &tables.record_modules,
                    spaces: &space_names,
                    space_names: &tables.space_names,
                    space_modules: &tables.space_modules,
                    space_records: &tables.space_records,
                    affine_of_record: &tables.affine_of_record,
                    vars: &global_vars,
                    arrays: &global_arrays,
                    modules: base.modules,
                    current_module: base.current_module,
                    match_binds: None,
                    next_match_bind: 0,
                    allow_lib_public: is_lib,
                };
                ensure_fresh_name(&f.name, f.name_at, resolve_env, is_lib)?;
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
                        parse::TypeSpec::Array(t) => {
                            let elem_ty = resolve_env.resolve_type(t)?;
                            params.push(ParamType::Array(elem_ty));
                        }
                    }
                }
                let id = tables.func_table.push(f.name.clone());
                func_names.insert(
                    f.name.clone(),
                    FuncSig {
                        id,
                        params: params.clone(),
                        ret_ty,
                    },
                );

                let global_consts: BTreeMap<String, VarInfo> = global_vars
                    .iter()
                    .filter(|(_, info)| info.mutability == Mutability::Const)
                    .map(|(k, v)| (k.clone(), *v))
                    .collect();
                let mut locals: PrimaryMap<LocalId, ValueType> = PrimaryMap::new();
                let mut array_params_map: PrimaryMap<ArrayParamId, ValueType> = PrimaryMap::new();
                let mut local_vars: BTreeMap<String, VarInfo> = global_consts;
                let mut func_arrays = global_arrays.clone();
                let mut param_slots = Vec::with_capacity(f.params.len());
                for (p, &param_ty) in f.params.iter().zip(&params) {
                    let param_env = ExprEnv {
                        funcs: &func_names,
                        enums: &enum_names,
                        enum_defs: &tables.enum_defs,
                        enum_modules: &tables.enum_modules,
                        records: &record_names,
                        record_defs: &tables.record_defs,
                        record_modules: &tables.record_modules,
                        spaces: &space_names,
                        space_names: &tables.space_names,
                        space_modules: &tables.space_modules,
                        space_records: &tables.space_records,
                        affine_of_record: &tables.affine_of_record,
                        vars: &local_vars,
                        arrays: &func_arrays,
                        modules: base.modules,
                        current_module: base.current_module,
                        match_binds: None,
                        next_match_bind: 0,
                        allow_lib_public: is_lib,
                    };
                    ensure_fresh_name(&p.name, p.at, param_env, is_lib)?;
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
                        ParamType::Array(elem_ty) => {
                            let id = array_params_map.push(elem_ty);
                            param_slots.push(ParamSlot::Array(id));
                            func_arrays.insert(
                                p.name.clone(),
                                ArrayInfo {
                                    reference: ArrayRef::Param(id),
                                    elem_ty,
                                    readonly: false,
                                },
                            );
                        }
                    }
                }
                let mut func_tracker = LetTracker::new();
                let mut func_local_arrays: Vec<(ArrayGlobalId, ValueType, kava_lex::Position)> =
                    Vec::new();
                let mut ctx = CheckCtx {
                    funcs: &func_names,
                    enums: &enum_names,
                    enum_defs: &tables.enum_defs,
                    enum_modules: &tables.enum_modules,
                    records: &record_names,
                    record_defs: &tables.record_defs,
                    record_modules: &tables.record_modules,
                    spaces: &space_names,
                    space_names: &tables.space_names,
                    space_modules: &tables.space_modules,
                    space_records: &tables.space_records,
                    affine_of_record: &tables.affine_of_record,
                    frame: Frame::Local(&mut locals),
                    vars: &mut local_vars,
                    array_table: &mut tables.array_table,
                    arrays: &mut func_arrays,
                    modules: base.modules,
                    current_module: base.current_module,
                    in_func: Some(ret_ty),
                    in_loop: false,
                    at_top_level: false,
                    at_func_root: true,
                    func_local_arrays: Some(&mut func_local_arrays),
                    allow_lib_public: is_lib,
                    tracker: &mut func_tracker,
                };
                let body = ctx.check_stmts(&f.body)?;
                if ret_ty.is_some() && !always_returns(&body) {
                    return Err(Refusal::MissingReturn {
                        name: f.name.clone(),
                        at: f.end_at,
                    });
                }
                if !func_local_arrays.is_empty() && stmts_call_func(id, &body) {
                    return Err(Refusal::LocalArrayInRecursiveFunc {
                        name: f.name.clone(),
                        at: func_local_arrays[0].2,
                    });
                }
                func_tracker.verify()?;
                tables.checked_funcs.push(FuncDef {
                    params: param_slots,
                    local_types: locals.iter().map(|(_, &ty)| ty).collect(),
                    array_param_types: array_params_map.iter().map(|(_, &ty)| ty).collect(),
                    local_arrays: func_local_arrays
                        .into_iter()
                        .map(|(aid, ty, _)| (aid, ty))
                        .collect(),
                    ret_ty,
                    body,
                });
            }
        }
    }
    global_tracker.verify()?;

    Ok(CheckedUnit {
        funcs: func_names,
        enums: enum_names,
        records: record_names,
        spaces: space_names,
        vars: global_vars,
        arrays: global_arrays,
    })
}
