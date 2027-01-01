use std::collections::{BTreeMap, BTreeSet};

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{IntegerType, PrimaryMap, Relation, ScalarType};

use crate::env::{
    ensure_fresh_name, expr_pos, ArrayInfo, ExprBuiltin, ExprEnv, Frame, FuncSig, ModuleExports,
    Mutability, StmtBuiltin, VarInfo,
};
use crate::expr::{check_args, check_bool, check_pair, check_val, infer_value_type};
use crate::ir::{
    ArrayGlobalId, ArrayRef, EnumDef, EnumId, MatchArm, RecordDef, RecordId, Stmt, ValueType, Var,
};
use crate::refusal::{ExitKind, Refusal};

pub(crate) fn always_returns(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Stmt::Return(_) => true,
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
        | Stmt::CallVoid { .. }
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::Background { .. }
        | Stmt::Stroke { .. }
        | Stmt::Fill { .. }
        | Stmt::Circle { .. }
        | Stmt::Polygon { .. }
        | Stmt::Frame { .. } => false,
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
            | Stmt::CallVoid { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::Background { .. }
            | Stmt::Stroke { .. }
            | Stmt::Fill { .. }
            | Stmt::Circle { .. }
            | Stmt::Polygon { .. }
            | Stmt::Frame { .. } => None,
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
        parse::Stmt::StoreIndex { array_at, .. }
        | parse::Stmt::Push { array_at, .. }
        | parse::Stmt::Pop { array_at, .. }
        | parse::Stmt::Clear { array_at, .. } => *array_at,
        parse::Stmt::While { cond_at, .. } | parse::Stmt::If { cond_at, .. } => *cond_at,
        parse::Stmt::Match { at, .. }
        | parse::Stmt::Expect { at, .. }
        | parse::Stmt::Return { at, .. }
        | parse::Stmt::Break { at }
        | parse::Stmt::Continue { at } => *at,
        parse::Stmt::Print { value, .. } => expr_pos(value),
    }
}

pub(crate) struct CheckCtx<'a> {
    pub(crate) funcs: &'a BTreeMap<String, FuncSig>,
    pub(crate) enums: &'a BTreeMap<String, EnumId>,
    pub(crate) enum_defs: &'a PrimaryMap<EnumId, EnumDef>,
    pub(crate) enum_modules: &'a PrimaryMap<EnumId, Option<String>>,
    pub(crate) records: &'a BTreeMap<String, RecordId>,
    pub(crate) record_defs: &'a PrimaryMap<RecordId, RecordDef>,
    pub(crate) record_modules: &'a PrimaryMap<RecordId, Option<String>>,
    pub(crate) frame: Frame<'a>,
    pub(crate) vars: &'a mut BTreeMap<String, VarInfo>,
    pub(crate) array_table: &'a mut PrimaryMap<ArrayGlobalId, ValueType>,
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
    fn env(&self) -> ExprEnv<'_> {
        ExprEnv {
            funcs: self.funcs,
            enums: self.enums,
            enum_defs: self.enum_defs,
            enum_modules: self.enum_modules,
            records: self.records,
            record_defs: self.record_defs,
            record_modules: self.record_modules,
            vars: self.vars,
            arrays: self.arrays,
            modules: self.modules,
            current_module: self.current_module,
        }
    }

    fn ensure_fresh(&self, name: &str, at: Position) -> Result<(), Refusal> {
        ensure_fresh_name(name, at, self.env(), self.allow_lib_public)
    }

    fn bind_var(
        &mut self,
        name: &str,
        name_at: Position,
        ty: &parse::TypeName,
        value: &parse::Expr,
        mutability: Mutability,
    ) -> Result<Stmt, Refusal> {
        self.ensure_fresh(name, name_at)?;
        let ty = self.env().resolve_type(ty)?;
        let checked = check_val(value, ty, self.env())?;
        let var = self.frame.mint(ty);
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
            enums: self.enums,
            enum_defs: self.enum_defs,
            enum_modules: self.enum_modules,
            records: self.records,
            record_defs: self.record_defs,
            record_modules: self.record_modules,
            frame: self.frame.reborrow(),
            vars: &mut child_vars,
            array_table: self.array_table,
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
        let env = self.env();
        let scrut_ty = infer_value_type(scrutinee, env)?;
        let Some(ValueType::Enum(enum_id)) = scrut_ty else {
            return Err(Refusal::MatchNonEnum { at: scrutinee_at });
        };
        let checked_scrutinee = check_val(scrutinee, ValueType::Enum(enum_id), env)?;
        let enum_name = env.enum_display_name(enum_id);
        let variant_count = self.enum_defs.get(enum_id).variants.len();
        let mut checked_arms: Vec<Option<MatchArm>> = vec![None; variant_count];
        for arm in arms {
            let arm_enum_id = match &arm.module {
                Some((mod_name, mod_at)) => {
                    let exports = self.env().lookup_module(mod_name, *mod_at)?;
                    exports.check_access(mod_name, &arm.enum_name, arm.enum_at)?;
                    match exports.enums.get(&arm.enum_name).copied() {
                        Some(id) => id,
                        None if exports.records.contains_key(&arm.enum_name)
                            || exports.funcs.contains_key(&arm.enum_name)
                            || exports.vars.contains_key(&arm.enum_name)
                            || exports.arrays.contains_key(&arm.enum_name) =>
                        {
                            return Err(Refusal::NotAnEnum {
                                name: format!("{mod_name}.{}", arm.enum_name),
                                at: arm.enum_at,
                            });
                        }
                        None => {
                            return Err(Refusal::UnknownModuleMember {
                                module: mod_name.clone(),
                                member: arm.enum_name.clone(),
                                at: arm.enum_at,
                            });
                        }
                    }
                }
                None => match self.enums.get(&arm.enum_name).copied() {
                    Some(id) => id,
                    None => {
                        return Err(Refusal::MatchWrongEnum {
                            expected: enum_name,
                            found: arm.enum_name.clone(),
                            at: arm.enum_at,
                        });
                    }
                },
            };
            if arm_enum_id != enum_id {
                let found = match &arm.module {
                    Some((m, _)) => format!("{m}.{}", arm.enum_name),
                    None => arm.enum_name.clone(),
                };
                return Err(Refusal::MatchWrongEnum {
                    expected: enum_name,
                    found,
                    at: arm.enum_at,
                });
            }
            let tag = self
                .env()
                .lookup_variant(enum_id, &arm.variant, arm.variant_at)?;
            if checked_arms[usize::from(tag)].is_some() {
                return Err(Refusal::MatchDuplicateArm {
                    enum_name,
                    variant: arm.variant.clone(),
                    at: arm.variant_at,
                });
            }
            let variant_fields = self.enum_defs.get(enum_id).variants[usize::from(tag)]
                .fields
                .clone();
            if arm.bindings.len() != variant_fields.len() {
                return Err(Refusal::WrongBindingCount {
                    enum_name,
                    variant: arm.variant.clone(),
                    expected: variant_fields.len(),
                    found: arm.bindings.len(),
                    at: arm.variant_at,
                });
            }
            let mut seen_bindings = BTreeSet::new();
            let mut binding_vars = Vec::with_capacity(arm.bindings.len());
            let mut extra_vars = Vec::with_capacity(arm.bindings.len());
            for ((bname, bat), fty) in arm.bindings.iter().zip(variant_fields) {
                if !seen_bindings.insert(bname.as_str()) {
                    return Err(Refusal::DuplicateBinding {
                        name: bname.clone(),
                        at: *bat,
                    });
                }
                self.ensure_fresh(bname, *bat)?;
                let var = self.frame.mint(fty);
                binding_vars.push(var);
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
        }
        let mut ordered = Vec::with_capacity(variant_count);
        for (tag, slot) in checked_arms.into_iter().enumerate() {
            match slot {
                Some(arm) => ordered.push(arm),
                None => {
                    return Err(Refusal::MatchMissingVariant {
                        enum_name,
                        variant: self.enum_defs.get(enum_id).variants[tag].name.clone(),
                        at,
                    });
                }
            }
        }
        Ok(Stmt::Match {
            enum_id,
            scrutinee: checked_scrutinee,
            arms: ordered,
        })
    }

    fn check_qualified_call_stmt(
        &mut self,
        mod_name: &str,
        mod_at: Position,
        name: &str,
        name_at: Position,
        args: &[parse::Expr],
    ) -> Result<Stmt, Refusal> {
        let exports = match self.modules.get(mod_name) {
            Some(exports) => exports,
            None => {
                if self.arrays.contains_key(mod_name)
                    || self.vars.contains_key(mod_name)
                    || self.enums.contains_key(mod_name)
                    || self.records.contains_key(mod_name)
                    || self.funcs.contains_key(mod_name)
                {
                    return Err(Refusal::UnknownMember {
                        base: mod_name.to_owned(),
                        member: name.to_owned(),
                        at: name_at,
                    });
                }
                return Err(Refusal::UnknownModule {
                    name: mod_name.to_owned(),
                    at: mod_at,
                });
            }
        };
        exports.check_access(mod_name, name, name_at)?;
        let sig = match exports.funcs.get(name) {
            Some(sig) => sig,
            None if exports.vars.contains_key(name)
                || exports.records.contains_key(name)
                || exports.enums.contains_key(name)
                || exports.arrays.contains_key(name) =>
            {
                return Err(Refusal::NotAFunction {
                    name: format!("{mod_name}.{name}"),
                    at: name_at,
                });
            }
            None => {
                return Err(Refusal::UnknownModuleMember {
                    module: mod_name.to_owned(),
                    member: name.to_owned(),
                    at: name_at,
                });
            }
        };
        let qname = format!("{mod_name}.{name}");
        if sig.ret_ty.is_some() {
            return Err(Refusal::NonVoidAsStatement {
                name: qname,
                at: name_at,
            });
        }
        let checked_args = check_args(&qname, name_at, sig, args, self.env())?;
        Ok(Stmt::CallVoid {
            func: sig.id,
            args: checked_args,
        })
    }

    fn check_bare_call_stmt(
        &mut self,
        name: &str,
        name_at: Position,
        args: &[parse::Expr],
    ) -> Result<Stmt, Refusal> {
        if let Some(builtin) = StmtBuiltin::from_name(name) {
            match builtin {
                StmtBuiltin::Line => {
                    if args.len() != 4 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 4,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let env = self.env();
                    let f64_ty = ValueType::Scalar(ScalarType::F64);
                    let x1 = check_val(&args[0], f64_ty, env)?;
                    let y1 = check_val(&args[1], f64_ty, env)?;
                    let x2 = check_val(&args[2], f64_ty, env)?;
                    let y2 = check_val(&args[3], f64_ty, env)?;
                    Ok(Stmt::Line { x1, y1, x2, y2 })
                }
                StmtBuiltin::Background => {
                    if args.len() != 1 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 1,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let color = check_val(&args[0], ValueType::String, self.env())?;
                    Ok(Stmt::Background { color })
                }
                StmtBuiltin::Stroke => {
                    if args.len() != 2 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 2,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let env = self.env();
                    let color = check_val(&args[0], ValueType::String, env)?;
                    let width = check_val(&args[1], ValueType::Scalar(ScalarType::F64), env)?;
                    Ok(Stmt::Stroke { color, width })
                }
                StmtBuiltin::Fill => {
                    if args.len() != 1 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 1,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let color = check_val(&args[0], ValueType::String, self.env())?;
                    Ok(Stmt::Fill { color })
                }
                StmtBuiltin::Circle => {
                    if args.len() != 3 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 3,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let env = self.env();
                    let f64_ty = ValueType::Scalar(ScalarType::F64);
                    let cx = check_val(&args[0], f64_ty, env)?;
                    let cy = check_val(&args[1], f64_ty, env)?;
                    let r = check_val(&args[2], f64_ty, env)?;
                    Ok(Stmt::Circle { cx, cy, r })
                }
                StmtBuiltin::Polygon => {
                    if args.len() != 2 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 2,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let env = self.env();
                    let f64_ty = ValueType::Scalar(ScalarType::F64);
                    let check_f64_arr = |arg: &parse::Expr| -> Result<ArrayRef, Refusal> {
                        let (info, at) = if let parse::Expr::Name(aname, at) = arg {
                            (env.lookup_array(aname, *at)?, *at)
                        } else if let parse::Expr::Field {
                            base,
                            member,
                            member_at,
                            ..
                        } = arg
                        {
                            if let parse::Expr::Name(mod_name, mod_at) = base.as_ref() {
                                (
                                    env.lookup_module_array(mod_name, *mod_at, member, *member_at)?,
                                    *member_at,
                                )
                            } else {
                                return Err(Refusal::ExpectedArray {
                                    name: "<expr>".to_owned(),
                                    at: expr_pos(arg),
                                });
                            }
                        } else {
                            return Err(Refusal::ExpectedArray {
                                name: "<expr>".to_owned(),
                                at: expr_pos(arg),
                            });
                        };
                        if info.elem_ty != f64_ty {
                            return Err(Refusal::ArrayElemMismatch {
                                expected: env.type_name(f64_ty),
                                found: env.type_name(info.elem_ty),
                                at,
                            });
                        }
                        Ok(info.reference)
                    };
                    let xs = check_f64_arr(&args[0])?;
                    let ys = check_f64_arr(&args[1])?;
                    Ok(Stmt::Polygon { xs, ys })
                }
                StmtBuiltin::Frame => {
                    if args.len() != 1 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 1,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let ms =
                        check_val(&args[0], ValueType::Scalar(ScalarType::F64), self.env())?;
                    Ok(Stmt::Frame { ms })
                }
            }
        } else if ExprBuiltin::from_name(name).is_some() {
            Err(Refusal::NonVoidAsStatement {
                name: name.to_owned(),
                at: name_at,
            })
        } else {
            let sig = self.funcs.get(name).ok_or_else(|| Refusal::UnknownFunction {
                name: name.to_owned(),
                at: name_at,
            })?;
            if sig.ret_ty.is_some() {
                return Err(Refusal::NonVoidAsStatement {
                    name: name.to_owned(),
                    at: name_at,
                });
            }
            let checked_args = check_args(name, name_at, sig, args, self.env())?;
            Ok(Stmt::CallVoid {
                func: sig.id,
                args: checked_args,
            })
        }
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
                    out.push(self.bind_var(name, *name_at, ty, value, Mutability::Const)?);
                }
                parse::Stmt::ConstArray {
                    name,
                    name_at,
                    elem_ty,
                    elements,
                } => {
                    if !self.at_top_level && !self.at_func_root {
                        return Err(Refusal::ArrayOutsideTopLevel { at: *name_at });
                    }
                    self.ensure_fresh(name, *name_at)?;
                    let ty = self.env().resolve_type(elem_ty)?;
                    let mut checked_elems = Vec::with_capacity(elements.len());
                    for e in elements {
                        checked_elems.push(check_val(e, ty, self.env())?);
                    }
                    let id = self.array_table.push(ty);
                    if let Some(local_arrays) = self.func_local_arrays.as_deref_mut() {
                        local_arrays.push((id, ty, *name_at));
                    }
                    let readonly = self.current_module.is_some() && self.at_top_level;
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
                    out.push(self.bind_var(name, *name_at, ty, value, Mutability::Let)?);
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
                    let checked = check_val(value, info.ty, self.env())?;
                    out.push(Stmt::Assign(info.var, checked));
                }
                parse::Stmt::StoreIndex {
                    array,
                    array_at,
                    index,
                    value,
                    at: _,
                } => {
                    let env = self.env();
                    let info = env.lookup_array(array, *array_at)?;
                    if info.readonly {
                        return Err(Refusal::MutateReadonlyArray {
                            name: array.clone(),
                            at: *array_at,
                        });
                    }
                    let idx = check_val(
                        index,
                        ValueType::Scalar(ScalarType::Int(IntegerType::I64)),
                        env,
                    )?;
                    let val = check_val(value, info.elem_ty, env)?;
                    out.push(Stmt::ArraySet {
                        array: info.reference,
                        elem_ty: info.elem_ty,
                        index: idx,
                        value: val,
                    });
                }
                parse::Stmt::Push {
                    array,
                    array_at,
                    value,
                    at: _,
                } => {
                    let env = self.env();
                    let info = env.lookup_array(array, *array_at)?;
                    if info.readonly {
                        return Err(Refusal::MutateReadonlyArray {
                            name: array.clone(),
                            at: *array_at,
                        });
                    }
                    let val = check_val(value, info.elem_ty, env)?;
                    out.push(Stmt::ArrayPush {
                        array: info.reference,
                        elem_ty: info.elem_ty,
                        value: val,
                    });
                }
                parse::Stmt::Pop {
                    array,
                    array_at,
                    at: _,
                } => {
                    let info = self.env().lookup_array(array, *array_at)?;
                    if info.readonly {
                        return Err(Refusal::MutateReadonlyArray {
                            name: array.clone(),
                            at: *array_at,
                        });
                    }
                    out.push(Stmt::ArrayPop {
                        array: info.reference,
                        elem_ty: info.elem_ty,
                    });
                }
                parse::Stmt::Clear {
                    array,
                    array_at,
                    at: _,
                } => {
                    let info = self.env().lookup_array(array, *array_at)?;
                    if info.readonly {
                        return Err(Refusal::MutateReadonlyArray {
                            name: array.clone(),
                            at: *array_at,
                        });
                    }
                    out.push(Stmt::ArrayClear {
                        array: info.reference,
                        elem_ty: info.elem_ty,
                    });
                }
                parse::Stmt::While {
                    cond,
                    cond_at,
                    body,
                } => {
                    let checked_cond = check_bool(cond, self.env(), *cond_at)?;
                    let checked_body = self.check_child_block(body, true, &[])?;
                    out.push(Stmt::While {
                        cond: checked_cond,
                        body: checked_body,
                    });
                }
                parse::Stmt::ForRange {
                    name,
                    name_at,
                    lo,
                    hi,
                    body,
                } => {
                    self.ensure_fresh(name, *name_at)?;
                    let (val_ty, checked_lo, checked_hi) = check_pair(lo, hi, self.env())?;
                    let ty = match val_ty {
                        ValueType::Scalar(ScalarType::Int(t)) => t,
                        ValueType::Scalar(ScalarType::F64) => {
                            return Err(Refusal::RangeF64Bounds { at: expr_pos(lo) });
                        }
                        ValueType::Enum(_) => {
                            return Err(Refusal::RangeEnumBounds { at: expr_pos(lo) });
                        }
                        ValueType::String => {
                            return Err(Refusal::RangeStringBounds { at: expr_pos(lo) });
                        }
                        ValueType::Record(_) => {
                            return Err(Refusal::RangeRecordBounds { at: expr_pos(lo) });
                        }
                    };
                    let cur = self.frame.mint(val_ty);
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
                    let checked_cond = check_bool(cond, self.env(), *cond_at)?;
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
                    let (ty, cl, cr) = check_pair(left, right, self.env())?;
                    match ty {
                        ValueType::Enum(id) => {
                            let def = self.enum_defs.get(id);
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
                        }
                        ValueType::String
                            if !matches!(rel, Relation::Equal | Relation::NotEqual) =>
                        {
                            return Err(Refusal::StringOrderedCompare { at: *at });
                        }
                        ValueType::Record(id) => {
                            return Err(Refusal::ExpectOnRecord {
                                record_name: self.record_defs.get(id).name.clone(),
                                at: *at,
                            });
                        }
                        _ => {}
                    }
                    out.push(Stmt::Expect {
                        rel: *rel,
                        ty,
                        left: cl,
                        right: cr,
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
                        out.push(Stmt::Return(Some(check_val(expr, ret_ty, self.env())?)));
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
                    args,
                } => {
                    out.push(self.check_qualified_call_stmt(
                        mod_name, *mod_at, name, *name_at, args,
                    )?);
                }
                parse::Stmt::CallStmt {
                    module: None,
                    name,
                    name_at,
                    args,
                } => {
                    out.push(self.check_bare_call_stmt(name, *name_at, args)?);
                }
                parse::Stmt::Print { value, newline } => {
                    let env = self.env();
                    let ty = infer_value_type(value, env)?.ok_or_else(|| {
                        Refusal::UntypedLiteral {
                            at: expr_pos(value),
                        }
                    })?;
                    if let ValueType::Record(id) = ty {
                        return Err(Refusal::PrintRecord {
                            record_name: self.record_defs.get(id).name.clone(),
                            at: expr_pos(value),
                        });
                    }
                    if let ValueType::Enum(id) = ty {
                        let def = self.enum_defs.get(id);
                        if def.has_payload() {
                            return Err(Refusal::PrintPayloadEnum {
                                enum_name: def.name.clone(),
                                at: expr_pos(value),
                            });
                        }
                    }
                    out.push(Stmt::Print {
                        value: check_val(value, ty, env)?,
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
