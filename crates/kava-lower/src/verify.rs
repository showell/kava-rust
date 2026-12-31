use kava_vocab::Id;

use crate::{ArrayRef, Cond, LowerArg, LowerProgram, Op, Stmt, ValueFmt, ValueId, Var};

struct Scope<'a> {
    ctx: &'a str,
    program: &'a LowerProgram,
    local_count: Option<usize>,
    array_param_count: usize,
    ret_ty: Option<Option<kava_vocab::ScalarType>>,
    value_count: usize,
    defined_ever: Vec<bool>,
}

impl Scope<'_> {
    fn check_val(&self, v: ValueId, in_scope: &[bool]) -> Result<(), String> {
        let i = v.index();
        if i >= self.value_count {
            return Err(format!(
                "{}: ValueId {} out of range (count {})",
                self.ctx, i, self.value_count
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
        if i >= self.value_count {
            return Err(format!(
                "{}: defined ValueId {} out of range (count {})",
                self.ctx, i, self.value_count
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
    ) -> Result<(), String> {
        if func.index() >= self.program.funcs.len() {
            return Err(format!(
                "{}: FuncId {} out of range (count {})",
                self.ctx,
                func.index(),
                self.program.funcs.len()
            ));
        }
        for arg in args {
            match *arg {
                LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) => self.check_val(v, in_scope)?,
            }
        }
        Ok(())
    }

    fn check_stmts(&mut self, stmts: &[Stmt], in_scope: &mut [bool]) -> Result<(), String> {
        for stmt in stmts {
            match stmt {
                Stmt::Def(v, op) => {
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
                            if *fmt == ValueFmt::String {
                                return Err(format!(
                                    "{}: ToString cannot have ValueFmt::String",
                                    self.ctx
                                ));
                            }
                            self.check_fmt(*fmt)?;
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
                        Op::Call { func, args } => self.check_call_args(*func, args, in_scope)?,
                    }
                    self.define_val(*v, in_scope)?;
                }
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
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    self.check_cond(cond, in_scope)?;
                    let mut then_scope = in_scope.to_vec();
                    self.check_stmts(then_stmts, &mut then_scope)?;
                    self.check_val(*then_result, &then_scope)?;
                    let mut else_scope = in_scope.to_vec();
                    self.check_stmts(else_stmts, &mut else_scope)?;
                    self.check_val(*else_result, &else_scope)?;
                    self.define_val(*dst, in_scope)?;
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    self.check_cond(cond, in_scope)?;
                    let mut then_scope = in_scope.to_vec();
                    self.check_stmts(then_stmts, &mut then_scope)?;
                    let mut else_scope = in_scope.to_vec();
                    self.check_stmts(else_stmts, &mut else_scope)?;
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    ..
                } => {
                    // `cond_stmts` runs on every iteration before `cond` and dominates `body`.
                    let mut cond_scope = in_scope.to_vec();
                    self.check_stmts(cond_stmts, &mut cond_scope)?;
                    self.check_cond(cond, &cond_scope)?;
                    let mut body_scope = cond_scope;
                    self.check_stmts(body, &mut body_scope)?;
                }
                Stmt::Expect {
                    fmt, left, right, ..
                } => {
                    self.check_fmt(*fmt)?;
                    self.check_val(*left, in_scope)?;
                    self.check_val(*right, in_scope)?;
                }
                Stmt::StoreVar(var, val) => {
                    self.check_var(*var)?;
                    self.check_val(*val, in_scope)?;
                }
                Stmt::Return(val) => match (self.ret_ty, *val) {
                    (Some(Some(_)), Some(v)) => self.check_val(v, in_scope)?,
                    (Some(None), None) => {}
                    (None, _) => {
                        return Err(format!("{}: Return not allowed in main", self.ctx));
                    }
                    _ => {
                        return Err(format!(
                            "{}: Return value presence mismatches function signature",
                            self.ctx
                        ));
                    }
                },
                Stmt::CallVoid { func, args } => self.check_call_args(*func, args, in_scope)?,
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
            ret_ty: Some(func.ret_ty),
            value_count: func.value_count(),
            defined_ever: vec![false; func.value_count()],
        };
        let mut in_scope = vec![false; func.value_count()];
        scope.check_stmts(&func.body, &mut in_scope)?;
    }
    let mut main_scope = Scope {
        ctx: "main",
        program,
        local_count: None,
        array_param_count: 0,
        ret_ty: None,
        value_count: program.main_value_count(),
        defined_ever: vec![false; program.main_value_count()],
    };
    let mut in_scope = vec![false; program.main_value_count()];
    main_scope.check_stmts(&program.stmts, &mut in_scope)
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
}
