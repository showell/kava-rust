use std::collections::BTreeMap;

use kava_vocab::{Id, MAX_STMT_NESTING};

use crate::{
    ArrayGlobalId, ArrayParamId, ArrayRef, BoundsCheck, Cond, LowerArg, LowerProgram, Op, Stmt,
    ValueFmt, ValueId, Var,
};

struct Scope<'a> {
    ctx: &'a str,
    program: &'a LowerProgram,
    local_count: Option<usize>,
    array_param_count: usize,
    ret_tys: Option<&'a [kava_vocab::ScalarType]>,
    value_types: &'a [kava_vocab::ScalarType],
    defined_ever: Vec<bool>,
    in_loop: bool,
}

impl Scope<'_> {
    fn check_val(&self, v: ValueId, in_scope: &[bool]) -> Result<(), String> {
        let i = v.index();
        if i >= self.value_types.len() {
            return Err(format!(
                "{}: ValueId {} out of range (count {})",
                self.ctx,
                i,
                self.value_types.len()
            ));
        }
        if !in_scope[i] {
            return Err(format!(
                "{}: ValueId {} used before definition in dominating scope",
                self.ctx, i
            ));
        }
        Ok(())
    }

    fn define_val(&mut self, v: ValueId, in_scope: &mut [bool]) -> Result<(), String> {
        let i = v.index();
        if i >= self.value_types.len() {
            return Err(format!(
                "{}: defined ValueId {} out of range (count {})",
                self.ctx,
                i,
                self.value_types.len()
            ));
        }
        if self.defined_ever[i] {
            return Err(format!(
                "{}: ValueId {} defined more than once (SSA violated)",
                self.ctx, i
            ));
        }
        self.defined_ever[i] = true;
        in_scope[i] = true;
        Ok(())
    }

    fn check_var(&self, var: Var) -> Result<(), String> {
        match var {
            Var::Global(g) => {
                if g.index() >= self.program.global_count() {
                    return Err(format!(
                        "{}: GlobalId {} out of range (count {})",
                        self.ctx,
                        g.index(),
                        self.program.global_count()
                    ));
                }
            }
            Var::Local(l) => match self.local_count {
                Some(n) if l.index() < n => {}
                Some(n) => {
                    return Err(format!(
                        "{}: LocalId {} out of range (count {})",
                        self.ctx,
                        l.index(),
                        n
                    ));
                }
                None => {
                    return Err(format!("{}: LocalId {} used in main", self.ctx, l.index()));
                }
            },
        }
        Ok(())
    }

    fn check_array(&self, array: ArrayRef) -> Result<(), String> {
        match array {
            ArrayRef::Global(id) => {
                if id.index() >= self.program.array_count {
                    return Err(format!(
                        "{}: ArrayGlobalId {} out of range (count {})",
                        self.ctx,
                        id.index(),
                        self.program.array_count
                    ));
                }
            }
            ArrayRef::Param(id) => {
                if id.index() >= self.array_param_count {
                    return Err(format!(
                        "{}: ArrayParamId {} out of range (count {})",
                        self.ctx,
                        id.index(),
                        self.array_param_count
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_fmt(&self, fmt: ValueFmt) -> Result<(), String> {
        if let ValueFmt::Enum(idx) = fmt {
            if (idx as usize) >= self.program.enum_tables.len() {
                return Err(format!(
                    "{}: enum table {} out of range (count {})",
                    self.ctx,
                    idx,
                    self.program.enum_tables.len()
                ));
            }
        }
        Ok(())
    }

    fn check_cond(&self, cond: &Cond, in_scope: &[bool]) -> Result<(), String> {
        let (l, r) = cond.operands();
        self.check_val(l, in_scope)?;
        self.check_val(r, in_scope)
    }

    fn check_call_args(
        &self,
        func: crate::FuncId,
        args: &[LowerArg],
        in_scope: &[bool],
    ) -> Result<&crate::LowerFunc, String> {
        let Some(callee) = self.program.funcs.get(func.index()) else {
            return Err(format!(
                "{}: FuncId {} out of range (count {})",
                self.ctx,
                func.index(),
                self.program.funcs.len()
            ));
        };
        if args.len() != callee.params.len() {
            return Err(format!(
                "{}: call to func#{} has {} args, expected {}",
                self.ctx,
                func.index(),
                args.len(),
                callee.params.len()
            ));
        }
        for arg in args {
            match *arg {
                LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) => self.check_val(v, in_scope)?,
            }
        }
        Ok(callee)
    }

    #[inline(never)]
    fn check_def_op(&mut self, v: ValueId, op: &Op, in_scope: &mut [bool]) -> Result<(), String> {
        match op {
            Op::ConstBits(_) => {}
            Op::ConstString(idx) => {
                if (*idx as usize) >= self.program.strings.len() {
                    return Err(format!(
                        "{}: ConstString {} out of range (count {})",
                        self.ctx,
                        idx,
                        self.program.strings.len()
                    ));
                }
            }
            Op::StringConcat { left, right } => {
                self.check_val(*left, in_scope)?;
                self.check_val(*right, in_scope)?;
            }
            Op::StringLen(s) => self.check_val(*s, in_scope)?,
            Op::ToString { fmt, value } => {
                if let crate::ToStringFmt::Enum(idx) = *fmt {
                    self.check_fmt(ValueFmt::Enum(idx))?;
                }
                self.check_val(*value, in_scope)?;
            }
            Op::LoadVar(var) => self.check_var(*var)?,
            Op::Binary { left, right, .. } | Op::F64Binary { left, right, .. } => {
                self.check_val(*left, in_scope)?;
                self.check_val(*right, in_scope)?;
            }
            Op::F64Negate(x)
            | Op::Sqrt(x)
            | Op::ToF64 { value: x, .. }
            | Op::RoundToI64 { value: x, .. } => {
                self.check_val(*x, in_scope)?;
            }
            Op::ArrayGet { array, index, .. } => {
                self.check_array(*array)?;
                self.check_val(*index, in_scope)?;
            }
            Op::ArrayLen(array) | Op::ArrayHandle(array) => {
                self.check_array(*array)?;
            }
            Op::Call { func, args } => {
                let callee = self.check_call_args(*func, args, in_scope)?;
                if callee.ret_tys.len() != 1 {
                    return Err(format!(
                        "{}: Op::Call to func#{} expects 1 return value, got {}",
                        self.ctx,
                        func.index(),
                        callee.ret_tys.len()
                    ));
                }
                let expected_ty = callee.ret_tys[0];
                if v.index() < self.value_types.len()
                    && self.value_types[v.index()] != expected_ty
                {
                    return Err(format!(
                        "{}: Op::Call dst {:?} type {:?} mismatches callee return {:?}",
                        self.ctx,
                        v,
                        self.value_types[v.index()],
                        expected_ty
                    ));
                }
            }
        }
        self.define_val(v, in_scope)
    }

    #[inline(never)]
    fn check_return(&self, vals: &[ValueId], in_scope: &[bool]) -> Result<(), String> {
        match self.ret_tys {
            None => Err(format!("{}: Return not allowed in main", self.ctx)),
            Some(expected) => {
                if vals.len() != expected.len() {
                    return Err(format!(
                        "{}: Return arity {} mismatches function signature {}",
                        self.ctx,
                        vals.len(),
                        expected.len()
                    ));
                }
                for (&v, &ty) in vals.iter().zip(expected.iter()) {
                    self.check_val(v, in_scope)?;
                    if !self.value_types[v.index()].can_assign_to(ty) {
                        return Err(format!(
                            "{}: Return value type {:?} mismatches signature {:?}",
                            self.ctx,
                            self.value_types[v.index()],
                            ty
                        ));
                    }
                }
                Ok(())
            }
        }
    }

    #[inline(never)]
    fn check_call_multi(
        &mut self,
        dsts: &[ValueId],
        func: crate::FuncId,
        args: &[LowerArg],
        in_scope: &mut [bool],
    ) -> Result<(), String> {
        let callee = self.check_call_args(func, args, in_scope)?;
        if callee.ret_tys.len() < 2 {
            return Err(format!(
                "{}: CallMulti to func#{} expects >= 2 returns, got {}",
                self.ctx,
                func.index(),
                callee.ret_tys.len()
            ));
        }
        if dsts.len() != callee.ret_tys.len() {
            return Err(format!(
                "{}: CallMulti dst count {} mismatches callee return count {}",
                self.ctx,
                dsts.len(),
                callee.ret_tys.len()
            ));
        }
        let expected_tys = callee.ret_tys.clone();
        for (&d, ty) in dsts.iter().zip(expected_tys) {
            self.define_val(d, in_scope)?;
            if self.value_types[d.index()] != ty {
                return Err(format!(
                    "{}: CallMulti dst {:?} type {:?} mismatches callee return {:?}",
                    self.ctx,
                    d,
                    self.value_types[d.index()],
                    ty
                ));
            }
        }
        Ok(())
    }

    fn check_stmts(
        &mut self,
        stmts: &[Stmt],
        in_scope: &mut [bool],
        depth: usize,
    ) -> Result<(), String> {
        if depth > MAX_STMT_NESTING {
            return Err(format!(
                "{}: statement nesting depth {depth} exceeds limit {MAX_STMT_NESTING}",
                self.ctx
            ));
        }
        for stmt in stmts {
            match stmt {
                Stmt::Def(v, op) => self.check_def_op(*v, op, in_scope)?,
                Stmt::InitArray { id, elements, .. } => {
                    self.check_array(ArrayRef::Global(*id))?;
                    for &e in elements {
                        self.check_val(e, in_scope)?;
                    }
                }
                Stmt::ArraySet {
                    array,
                    index,
                    value,
                    ..
                } => {
                    self.check_array(*array)?;
                    self.check_val(*index, in_scope)?;
                    self.check_val(*value, in_scope)?;
                }
                Stmt::ArrayPush { array, value, .. } => {
                    self.check_array(*array)?;
                    self.check_val(*value, in_scope)?;
                }
                Stmt::ArrayPop { array, .. } | Stmt::ArrayClear { array, .. } => {
                    self.check_array(*array)?;
                }
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    self.check_cond(cond, in_scope)?;
                    let prev_loop = self.in_loop;
                    self.in_loop = false;
                    let mut then_scope = in_scope.to_vec();
                    self.check_stmts(then_stmts, &mut then_scope, depth + 1)?;
                    self.check_val(*then_result, &then_scope)?;
                    let mut else_scope = in_scope.to_vec();
                    self.check_stmts(else_stmts, &mut else_scope, depth + 1)?;
                    self.check_val(*else_result, &else_scope)?;
                    self.in_loop = prev_loop;
                    self.define_val(*dst, in_scope)?;
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    self.check_cond(cond, in_scope)?;
                    let mut then_scope = in_scope.to_vec();
                    self.check_stmts(then_stmts, &mut then_scope, depth + 1)?;
                    let mut else_scope = in_scope.to_vec();
                    self.check_stmts(else_stmts, &mut else_scope, depth + 1)?;
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    ..
                } => {
                    // `cond_stmts` runs on every iteration before `cond` and dominates `body`.
                    let prev_loop = self.in_loop;
                    self.in_loop = false;
                    let mut cond_scope = in_scope.to_vec();
                    self.check_stmts(cond_stmts, &mut cond_scope, depth + 1)?;
                    self.check_cond(cond, &cond_scope)?;
                    let mut body_scope = cond_scope;
                    self.in_loop = true;
                    self.check_stmts(body, &mut body_scope, depth + 1)?;
                    self.in_loop = prev_loop;
                }
                Stmt::Expect {
                    fmt, left, right, ..
                } => {
                    self.check_fmt(*fmt)?;
                    self.check_val(*left, in_scope)?;
                    self.check_val(*right, in_scope)?;
                }
                Stmt::Fail { msg, .. } => {
                    self.check_val(*msg, in_scope)?;
                    let ty = self.value_types[msg.index()];
                    if ty != kava_vocab::ScalarType::Int(kava_vocab::IntegerType::U64) {
                        return Err(format!(
                            "{}: Fail msg v{} has type {}, expected u64 string handle",
                            self.ctx,
                            msg.index(),
                            ty.as_str()
                        ));
                    }
                }
                Stmt::StoreVar(var, val) => {
                    self.check_var(*var)?;
                    self.check_val(*val, in_scope)?;
                }
                Stmt::Return(vals) => self.check_return(vals, in_scope)?,
                Stmt::Break => {
                    if !self.in_loop {
                        return Err(format!("{}: Break outside loop", self.ctx));
                    }
                }
                Stmt::Continue => {
                    if !self.in_loop {
                        return Err(format!("{}: Continue outside loop", self.ctx));
                    }
                }
                Stmt::CallVoid { func, args } => {
                    let callee = self.check_call_args(*func, args, in_scope)?;
                    if !callee.ret_tys.is_empty() {
                        return Err(format!(
                            "{}: CallVoid to func#{} expects void callee, got {} returns",
                            self.ctx,
                            func.index(),
                            callee.ret_tys.len()
                        ));
                    }
                }
                Stmt::CallMulti { dsts, func, args } => {
                    self.check_call_multi(dsts, *func, args, in_scope)?;
                }
                Stmt::Print { fmt, value, .. } => {
                    self.check_fmt(*fmt)?;
                    self.check_val(*value, in_scope)?;
                }
                Stmt::Line { x1, y1, x2, y2 } => {
                    for &v in [x1, y1, x2, y2].iter() {
                        self.check_val(*v, in_scope)?;
                    }
                }
                Stmt::Background { color } => self.check_val(*color, in_scope)?,
                Stmt::Stroke { color, width } => {
                    self.check_val(*color, in_scope)?;
                    self.check_val(*width, in_scope)?;
                }
                Stmt::Fill { color } => self.check_val(*color, in_scope)?,
                Stmt::Circle { cx, cy, r } => {
                    for &v in [cx, cy, r].iter() {
                        self.check_val(*v, in_scope)?;
                    }
                }
                Stmt::Polygon { xs, ys } => {
                    self.check_array(*xs)?;
                    self.check_array(*ys)?;
                }
                Stmt::Frame { ms } => self.check_val(*ms, in_scope)?,
            }
        }
        Ok(())
    }
}

/// Verifies structural and SSA invariants of a `LowerProgram`:
/// every `ValueId` is defined at most once across each function/`main` and only
/// read in a scope dominated by its definition, and all variable, array,
/// function, string, and enum-table indices are in bounds.
pub fn verify(program: &LowerProgram) -> Result<(), String> {
    for (idx, func) in program.funcs.iter().enumerate() {
        let ctx = format!("func#{idx}");
        let mut scope = Scope {
            ctx: &ctx,
            program,
            local_count: Some(func.local_count()),
            array_param_count: func.array_param_count,
            ret_tys: Some(&func.ret_tys),
            value_types: &func.value_types,
            defined_ever: vec![false; func.value_count()],
            in_loop: false,
        };
        let mut in_scope = vec![false; func.value_count()];
        scope.check_stmts(&func.body, &mut in_scope, 0)?;
    }
    let mut main_scope = Scope {
        ctx: "main",
        program,
        local_count: None,
        array_param_count: 0,
        ret_tys: None,
        value_types: &program.main_value_types,
        defined_ever: vec![false; program.main_value_count()],
        in_loop: false,
    };
    let mut in_scope = vec![false; program.main_value_count()];
    main_scope.check_stmts(&program.stmts, &mut in_scope, 0)
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum MutKind {
    Init(usize),
    Push,
    Pop,
    Clear,
}

fn mut_op_info(stmt: &Stmt) -> Option<(MutKind, ArrayRef, Option<BoundsCheck>)> {
    match stmt {
        Stmt::InitArray { id, elements, .. } => {
            Some((MutKind::Init(elements.len()), ArrayRef::Global(*id), None))
        }
        Stmt::ArrayPush { array, .. } => Some((MutKind::Push, *array, None)),
        Stmt::ArrayPop { array, bounds, .. } => Some((MutKind::Pop, *array, Some(*bounds))),
        Stmt::ArrayClear { array, .. } => Some((MutKind::Clear, *array, None)),
        Stmt::Def(_, _)
        | Stmt::ArraySet { .. }
        | Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
        | Stmt::Expect { .. }
        | Stmt::Fail { .. }
        | Stmt::StoreVar(_, _)
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::CallVoid { .. }
        | Stmt::CallMulti { .. }
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::Background { .. }
        | Stmt::Stroke { .. }
        | Stmt::Fill { .. }
        | Stmt::Circle { .. }
        | Stmt::Polygon { .. }
        | Stmt::Frame { .. } => None,
    }
}

struct LockstepCtx<'a> {
    ctx: &'a str,
    program: &'a LowerProgram,
    func_param_groups: &'a [Vec<Vec<ArrayParamId>>],
    groups: &'a [Vec<ArrayRef>],
    lookup: &'a BTreeMap<ArrayRef, (usize, usize)>,
}

fn check_call_handle_groups(
    lc: &LockstepCtx<'_>,
    func: crate::FuncId,
    args: &[LowerArg],
    handles: &BTreeMap<ValueId, ArrayRef>,
) -> Result<(), String> {
    let callee = lc.program.funcs.get(func.index());
    let callee_pgroups = lc
        .func_param_groups
        .get(func.index())
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut callee_param_len: BTreeMap<ArrayParamId, usize> = BTreeMap::new();
    for g in callee_pgroups {
        if let Some(&first) = g.first() {
            callee_param_len.insert(first, g.len());
        }
    }

    let mut j = 0;
    while j < args.len() {
        let expected_callee_len = callee
            .and_then(|c| c.params.get(j))
            .and_then(|p| match *p {
                crate::ParamSlot::Array(pid) => Some(callee_param_len.get(&pid).copied().unwrap_or(1)),
                crate::ParamSlot::Scalar(_) => None,
            });
        if let LowerArg::ArrayHandle(v) = args[j] {
            if let Some(&arr) = handles.get(&v) {
                let caller_group = lc.lookup.get(&arr).copied();
                let caller_len = caller_group.map_or(1, |(gidx, _)| lc.groups[gidx].len());
                if let Some(k) = expected_callee_len {
                    if caller_len != k {
                        return Err(format!(
                            "{}: SoA lockstep violated: call passes {caller_len}-column handle {arr:?} to {k}-column param",
                            lc.ctx
                        ));
                    }
                }
                if let Some((gidx, col)) = caller_group {
                    let cols = &lc.groups[gidx];
                    if col != 0 {
                        return Err(format!(
                            "{}: SoA lockstep violated: call passes non-leading column handle {arr:?} without column 0",
                            lc.ctx
                        ));
                    }
                    if j + cols.len() > args.len() {
                        return Err(format!(
                            "{}: SoA lockstep violated: call passes truncated column handles starting at {arr:?}",
                            lc.ctx
                        ));
                    }
                    for (c, &expected_arr) in cols.iter().enumerate() {
                        let LowerArg::ArrayHandle(av) = args[j + c] else {
                            return Err(format!(
                                "{}: SoA lockstep violated: expected ArrayHandle for {expected_arr:?} at arg column {c}",
                                lc.ctx
                            ));
                        };
                        if handles.get(&av) != Some(&expected_arr) {
                            return Err(format!(
                                "{}: SoA lockstep violated: call arg column {c} expected {expected_arr:?}, got {:?}",
                                lc.ctx,
                                handles.get(&av)
                            ));
                        }
                    }
                    j += cols.len();
                    continue;
                }
            }
        }
        j += 1;
    }
    Ok(())
}

fn check_lockstep_stmts(
    lc: &LockstepCtx<'_>,
    stmts: &[Stmt],
    handles: &mut BTreeMap<ValueId, ArrayRef>,
) -> Result<(), String> {
    let mut i = 0;
    while i < stmts.len() {
        if let Some((kind, arr, bounds)) = mut_op_info(&stmts[i]) {
            if let Some(&(gidx, col)) = lc.lookup.get(&arr) {
                let cols = &lc.groups[gidx];
                if col != 0 {
                    return Err(format!(
                        "{}: SoA lockstep violated: non-leading column {arr:?} mutated without column 0",
                        lc.ctx
                    ));
                }
                if kind == MutKind::Pop && bounds != Some(BoundsCheck::Checked) {
                    return Err(format!(
                        "{}: SoA lockstep violated: leading column {arr:?} ArrayPop must be Checked",
                        lc.ctx
                    ));
                }
                if i + cols.len() > stmts.len() {
                    return Err(format!(
                        "{}: SoA lockstep violated: truncated column mutation at {arr:?}",
                        lc.ctx
                    ));
                }
                for (c, &expected_arr) in cols.iter().enumerate() {
                    let Some((k2, a2, _)) = mut_op_info(&stmts[i + c]) else {
                        return Err(format!(
                            "{}: SoA lockstep violated: missing column {c} mutation for {expected_arr:?}",
                            lc.ctx
                        ));
                    };
                    if k2 != kind || a2 != expected_arr {
                        return Err(format!(
                            "{}: SoA lockstep violated: expected {expected_arr:?} at column {c}, got {a2:?}",
                            lc.ctx
                        ));
                    }
                }
                i += cols.len();
                continue;
            }
            if kind == MutKind::Pop && bounds == Some(BoundsCheck::Proven) {
                return Err(format!(
                    "{}: single-column ArrayPop on {arr:?} cannot be BoundsCheck::Proven",
                    lc.ctx
                ));
            }
        }
        match &stmts[i] {
            Stmt::Def(v, Op::ArrayHandle(arr)) => {
                handles.insert(*v, *arr);
            }
            Stmt::Def(_, Op::Call { func, args })
            | Stmt::CallVoid { func, args }
            | Stmt::CallMulti { func, args, .. } => {
                check_call_handle_groups(lc, *func, args, handles)?;
            }
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            }
            | Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                let mut then_handles = handles.clone();
                check_lockstep_stmts(lc, then_stmts, &mut then_handles)?;
                let mut else_handles = handles.clone();
                check_lockstep_stmts(lc, else_stmts, &mut else_handles)?;
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                let mut cond_handles = handles.clone();
                check_lockstep_stmts(lc, cond_stmts, &mut cond_handles)?;
                let mut body_handles = cond_handles;
                check_lockstep_stmts(lc, body, &mut body_handles)?;
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Expect { .. }
        | Stmt::Fail { .. }
            | Stmt::StoreVar(_, _)
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::Background { .. }
            | Stmt::Stroke { .. }
            | Stmt::Fill { .. }
            | Stmt::Circle { .. }
            | Stmt::Polygon { .. }
            | Stmt::Frame { .. } => {}
        }
        i += 1;
    }
    Ok(())
}

/// Verifies that every multi-column SoA `Record[]`/`Enum[]` array group keeps
/// all length-mutating operations (`InitArray`, `ArrayPush`, `ArrayPop`,
/// `ArrayClear`) and `ArrayHandle` call arguments in strict adjacent lockstep,
/// justifying `BoundsCheck::Proven` on trailing SoA columns after column 0 is checked.
pub(crate) fn verify_soa_lockstep(
    program: &LowerProgram,
    global_groups: &[Vec<ArrayGlobalId>],
    func_param_groups: &[Vec<Vec<ArrayParamId>>],
) -> Result<(), String> {
    let build_lookup = |param_groups: &[Vec<ArrayParamId>]| {
        let mut groups: Vec<Vec<ArrayRef>> = Vec::new();
        let mut lookup: BTreeMap<ArrayRef, (usize, usize)> = BTreeMap::new();
        for g in global_groups {
            if g.len() >= 2 {
                let gidx = groups.len();
                let refs: Vec<ArrayRef> = g.iter().map(|&id| ArrayRef::Global(id)).collect();
                for (c, &r) in refs.iter().enumerate() {
                    lookup.insert(r, (gidx, c));
                }
                groups.push(refs);
            }
        }
        for g in param_groups {
            if g.len() >= 2 {
                let gidx = groups.len();
                let refs: Vec<ArrayRef> = g.iter().map(|&id| ArrayRef::Param(id)).collect();
                for (c, &r) in refs.iter().enumerate() {
                    lookup.insert(r, (gidx, c));
                }
                groups.push(refs);
            }
        }
        (groups, lookup)
    };

    for (idx, func) in program.funcs.iter().enumerate() {
        let pgroups = func_param_groups.get(idx).map(Vec::as_slice).unwrap_or(&[]);
        let (groups, lookup) = build_lookup(pgroups);
        let ctx = format!("func#{idx}");
        let lc = LockstepCtx {
            ctx: &ctx,
            program,
            func_param_groups,
            groups: &groups,
            lookup: &lookup,
        };
        let mut handles = BTreeMap::new();
        check_lockstep_stmts(&lc, &func.body, &mut handles)?;
    }
    let (groups, lookup) = build_lookup(&[]);
    let lc = LockstepCtx {
        ctx: "main",
        program,
        func_param_groups,
        groups: &groups,
        lookup: &lookup,
    };
    let mut handles = BTreeMap::new();
    check_lockstep_stmts(&lc, &program.stmts, &mut handles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_vocab::{IntegerType, Relation, ScalarType};

    fn empty_program(main_value_types: Vec<ScalarType>, stmts: Vec<Stmt>) -> LowerProgram {
        LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types,
            stmts,
        }
    }

    #[test]
    fn rejects_duplicate_value_id_definition() {
        let v0 = ValueId::from_index(0);
        let prog = empty_program(
            vec![ScalarType::Int(IntegerType::I64)],
            vec![
                Stmt::Def(v0, Op::ConstBits(1)),
                Stmt::Def(v0, Op::ConstBits(2)),
            ],
        );
        let err = verify(&prog).unwrap_err();
        assert!(err.contains("SSA violated"), "unexpected err: {err}");
    }

    #[test]
    fn rejects_use_before_definition_and_branch_leak() {
        let v0 = ValueId::from_index(0);
        let v1 = ValueId::from_index(1);
        let i64_ty = ScalarType::Int(IntegerType::I64);

        let use_before = empty_program(
            vec![i64_ty],
            vec![Stmt::Print {
                fmt: ValueFmt::Scalar(i64_ty),
                value: v0,
                newline: true,
            }],
        );
        assert!(verify(&use_before).is_err());

        let leak = empty_program(
            vec![i64_ty, i64_ty],
            vec![
                Stmt::Def(v0, Op::ConstBits(1)),
                Stmt::IfStmt {
                    cond: Cond::Compare {
                        rel: Relation::Equal,
                        ty: i64_ty,
                        left: v0,
                        right: v0,
                    },
                    then_stmts: vec![Stmt::Def(v1, Op::ConstBits(2))],
                    else_stmts: vec![],
                },
                Stmt::Print {
                    fmt: ValueFmt::Scalar(i64_ty),
                    value: v1,
                    newline: true,
                },
            ],
        );
        assert!(verify(&leak).is_err());
    }

    #[test]
    fn rejects_nesting_depth_past_max_stmt_nesting() {
        let v0 = ValueId::from_index(0);
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let mut inner = Vec::new();
        for _ in 0..=MAX_STMT_NESTING {
            inner = vec![Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: Relation::Equal,
                    ty: i64_ty,
                    left: v0,
                    right: v0,
                },
                then_stmts: inner,
                else_stmts: vec![],
            }];
        }
        let mut stmts = vec![Stmt::Def(v0, Op::ConstBits(1))];
        stmts.extend(inner);
        let prog = empty_program(vec![i64_ty], stmts);
        let err = verify(&prog).unwrap_err();
        assert!(err.contains("nesting depth"), "unexpected err: {err}");
    }

    #[test]
    fn rejects_broken_soa_lockstep_mutations() {
        let g0 = ArrayGlobalId::from_index(0);
        let g1 = ArrayGlobalId::from_index(1);
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let v0 = ValueId::from_index(0);

        let bad_push = empty_program(
            vec![i64_ty],
            vec![
                Stmt::Def(v0, Op::ConstBits(1)),
                Stmt::ArrayPush {
                    array: ArrayRef::Global(g0),
                    elem_ty: i64_ty,
                    value: v0,
                },
            ],
        );
        let err = verify_soa_lockstep(&bad_push, &[vec![g0, g1]], &[]).unwrap_err();
        assert!(err.contains("SoA lockstep violated"), "unexpected err: {err}");

        let bad_solo_pop = empty_program(
            vec![],
            vec![Stmt::ArrayPop {
                array: ArrayRef::Global(g0),
                elem_ty: i64_ty,
                bounds: BoundsCheck::Proven,
            }],
        );
        let err = verify_soa_lockstep(&bad_solo_pop, &[], &[]).unwrap_err();
        assert!(
            err.contains("single-column ArrayPop"),
            "unexpected err: {err}"
        );

        let u64_ty = ScalarType::Int(IntegerType::U64);
        let bad_call_handles = empty_program(
            vec![u64_ty],
            vec![
                Stmt::Def(v0, Op::ArrayHandle(ArrayRef::Global(g0))),
                Stmt::CallVoid {
                    func: crate::FuncId::from_index(0),
                    args: vec![LowerArg::ArrayHandle(v0)],
                },
            ],
        );
        let err = verify_soa_lockstep(&bad_call_handles, &[vec![g0, g1]], &[]).unwrap_err();
        assert!(
            err.contains("truncated column handles"),
            "unexpected err: {err}"
        );

        // Passing two unrelated single-column globals to a 2-column SoA callee param must fail.
        let p0 = ArrayParamId::from_index(0);
        let p1 = ArrayParamId::from_index(1);
        let v1 = ValueId::from_index(1);
        let bad_callee_arity = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 2,
            funcs: vec![crate::LowerFunc {
                params: vec![crate::ParamSlot::Array(p0), crate::ParamSlot::Array(p1)],
                local_types: vec![],
                array_param_count: 2,
                ret_tys: vec![],
                value_types: vec![],
                body: vec![],
            }],
            main_value_types: vec![u64_ty, u64_ty],
            stmts: vec![
                Stmt::Def(v0, Op::ArrayHandle(ArrayRef::Global(g0))),
                Stmt::Def(v1, Op::ArrayHandle(ArrayRef::Global(g1))),
                Stmt::CallVoid {
                    func: crate::FuncId::from_index(0),
                    args: vec![LowerArg::ArrayHandle(v0), LowerArg::ArrayHandle(v1)],
                },
            ],
        };
        let err = verify_soa_lockstep(&bad_callee_arity, &[], &[vec![vec![p0, p1]]]).unwrap_err();
        assert!(
            err.contains("1-column handle") && err.contains("2-column param"),
            "unexpected err: {err}"
        );
    }
}
