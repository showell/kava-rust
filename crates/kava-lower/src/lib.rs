#![deny(dead_code, unused, unreachable_patterns)]

mod arrays;
mod facts;
mod fold;
mod inline;
mod range;

pub use facts::{LoopArrayUse, LoopBoundGuard, LoopConstGuard, LoopFacts};
pub use kava_check::{
    ArrayGlobalId, ArrayParamId, ArrayRef, BoundsCheck, FuncId, GlobalId, LocalId, OverflowCheck,
    ParamSlot, Var,
};
use kava_check::{ArgExpr, ArrayExpr, BoolExpr, CheckedProgram, ScalarExpr, Stmt as CheckedStmt};
use kava_vocab::{BinOp, F64Op, Id, IntegerType, PrimaryMap, Relation, Rounding, ScalarType};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct ValueId(u32);

impl Id for ValueId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("value id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum LowerArg {
    Scalar(ValueId),
    ArrayHandle(ValueId),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Op {
    ConstBits(u64),
    LoadVar(Var),
    Binary {
        op: BinOp,
        ty: IntegerType,
        left: ValueId,
        right: ValueId,
        overflow: OverflowCheck,
    },
    F64Binary {
        op: F64Op,
        left: ValueId,
        right: ValueId,
    },
    F64Negate(ValueId),
    Sqrt(ValueId),
    ToF64 {
        from: IntegerType,
        value: ValueId,
    },
    RoundToI64 {
        rounding: Rounding,
        value: ValueId,
    },
    ArrayGet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: ValueId,
        bounds: BoundsCheck,
    },
    ArrayLen(ArrayRef),
    ArrayHandle(ArrayRef),
    Call {
        func: FuncId,
        args: Vec<LowerArg>,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Cond {
    Compare {
        rel: Relation,
        ty: ScalarType,
        left: ValueId,
        right: ValueId,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Def(ValueId, Op),
    InitArray {
        id: ArrayGlobalId,
        elem_ty: ScalarType,
        elements: Vec<ValueId>,
    },
    ArraySet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: ValueId,
        value: ValueId,
        bounds: BoundsCheck,
    },
    ArrayPush {
        array: ArrayRef,
        elem_ty: ScalarType,
        value: ValueId,
    },
    IfElse {
        cond: Cond,
        then_stmts: Vec<Stmt>,
        then_result: ValueId,
        else_stmts: Vec<Stmt>,
        else_result: ValueId,
        dst: ValueId,
    },
    IfStmt {
        cond: Cond,
        then_stmts: Vec<Stmt>,
        else_stmts: Vec<Stmt>,
    },
    While {
        cond_stmts: Vec<Stmt>,
        cond: Cond,
        body: Vec<Stmt>,
        facts: LoopFacts,
    },
    Expect {
        rel: Relation,
        ty: ScalarType,
        left: ValueId,
        right: ValueId,
        line: usize,
        column: usize,
    },
    StoreVar(Var, ValueId),
    Return(Option<ValueId>),
    CallVoid {
        func: FuncId,
        args: Vec<LowerArg>,
    },
    Print {
        ty: ScalarType,
        value: ValueId,
        newline: bool,
    },
    Line {
        x1: ValueId,
        y1: ValueId,
        x2: ValueId,
        y2: ValueId,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerFunc {
    pub params: Vec<ParamSlot>,
    pub local_types: Vec<ScalarType>,
    pub array_param_count: usize,
    pub returns_value: bool,
    pub value_types: Vec<ScalarType>,
    pub body: Vec<Stmt>,
}

impl LowerFunc {
    pub fn local_count(&self) -> usize {
        self.local_types.len()
    }

    pub fn value_count(&self) -> usize {
        self.value_types.len()
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerProgram {
    pub global_types: Vec<ScalarType>,
    pub array_count: usize,
    pub funcs: Vec<LowerFunc>,
    pub main_value_types: Vec<ScalarType>,
    pub stmts: Vec<Stmt>,
}

impl LowerProgram {
    pub fn global_count(&self) -> usize {
        self.global_types.len()
    }

    pub fn main_value_count(&self) -> usize {
        self.main_value_types.len()
    }
}

fn lower_cond(
    cond: &BoolExpr,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> Cond {
    match cond {
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => Cond::Compare {
            rel: *rel,
            ty: *ty,
            left: lower_val(left, values, out),
            right: lower_val(right, values, out),
        },
    }
}

fn lower_array_expr(
    expr: &ArrayExpr,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let ptr_ty = ScalarType::Int(IntegerType::U64);
    match expr {
        ArrayExpr::Ref(r) => {
            let id = values.push(ptr_ty);
            out.push(Stmt::Def(id, Op::ArrayHandle(*r)));
            id
        }
        ArrayExpr::If {
            cond,
            then_arr,
            else_arr,
        } => {
            let lowered_cond = lower_cond(cond, values, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_array_expr(then_arr, values, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_array_expr(else_arr, values, &mut else_stmts);
            let dst = values.push(ptr_ty);
            out.push(Stmt::IfElse {
                cond: lowered_cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            });
            dst
        }
    }
}

fn lower_args(
    args: &[ArgExpr],
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> Vec<LowerArg> {
    args.iter()
        .map(|arg| match arg {
            ArgExpr::Scalar(expr) => LowerArg::Scalar(lower_val(expr, values, out)),
            ArgExpr::Array(arr_expr) => LowerArg::ArrayHandle(lower_array_expr(arr_expr, values, out)),
        })
        .collect()
}

fn lower_val(
    expr: &ScalarExpr,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    match expr {
        ScalarExpr::Literal { ty, bits } => {
            let id = values.push(*ty);
            out.push(Stmt::Def(id, Op::ConstBits(*bits)));
            id
        }
        ScalarExpr::Var { var, ty } => {
            let id = values.push(*ty);
            out.push(Stmt::Def(id, Op::LoadVar(*var)));
            id
        }
        ScalarExpr::Binary {
            op,
            ty,
            left,
            right,
            overflow,
        } => {
            let l = lower_val(left, values, out);
            let r = lower_val(right, values, out);
            let id = values.push(ScalarType::Int(*ty));
            out.push(Stmt::Def(
                id,
                Op::Binary {
                    op: *op,
                    ty: *ty,
                    left: l,
                    right: r,
                    overflow: *overflow,
                },
            ));
            id
        }
        ScalarExpr::F64Binary { op, left, right } => {
            let l = lower_val(left, values, out);
            let r = lower_val(right, values, out);
            let id = values.push(ScalarType::F64);
            out.push(Stmt::Def(
                id,
                Op::F64Binary {
                    op: *op,
                    left: l,
                    right: r,
                },
            ));
            id
        }
        ScalarExpr::F64Negate(inner) => {
            let v = lower_val(inner, values, out);
            let id = values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::F64Negate(v)));
            id
        }
        ScalarExpr::Sqrt(inner) => {
            let v = lower_val(inner, values, out);
            let id = values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::Sqrt(v)));
            id
        }
        ScalarExpr::ToF64 { from, value } => {
            let v = lower_val(value, values, out);
            let id = values.push(ScalarType::F64);
            out.push(Stmt::Def(
                id,
                Op::ToF64 {
                    from: *from,
                    value: v,
                },
            ));
            id
        }
        ScalarExpr::RoundToI64 { rounding, value } => {
            let v = lower_val(value, values, out);
            let id = values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(
                id,
                Op::RoundToI64 {
                    rounding: *rounding,
                    value: v,
                },
            ));
            id
        }
        ScalarExpr::Widen { to: _, value } => lower_val(value, values, out),
        ScalarExpr::ArrayGet {
            array,
            elem_ty,
            index,
            bounds,
        } => {
            let idx = lower_val(index, values, out);
            let id = values.push(*elem_ty);
            out.push(Stmt::Def(
                id,
                Op::ArrayGet {
                    array: *array,
                    elem_ty: *elem_ty,
                    index: idx,
                    bounds: *bounds,
                },
            ));
            id
        }
        ScalarExpr::ArrayLen { array } => {
            let id = values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(id, Op::ArrayLen(*array)));
            id
        }
        ScalarExpr::If {
            ty,
            cond,
            then_expr,
            else_expr,
        } => {
            let lowered_cond = lower_cond(cond, values, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_val(then_expr, values, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_val(else_expr, values, &mut else_stmts);
            let dst = values.push(*ty);
            out.push(Stmt::IfElse {
                cond: lowered_cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            });
            dst
        }
        ScalarExpr::Call { func, ty, args } => {
            let lowered_args = lower_args(args, values, out);
            let id = values.push(*ty);
            out.push(Stmt::Def(
                id,
                Op::Call {
                    func: *func,
                    args: lowered_args,
                },
            ));
            id
        }
    }
}

fn lower_stmts(
    stmts_in: &[CheckedStmt],
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) {
    for stmt in stmts_in {
        match stmt {
            CheckedStmt::Bind(var, expr) | CheckedStmt::Assign(var, expr) => {
                let value = lower_val(expr, values, out);
                out.push(Stmt::StoreVar(*var, value));
            }
            CheckedStmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                let elems: Vec<ValueId> =
                    elements.iter().map(|e| lower_val(e, values, out)).collect();
                out.push(Stmt::InitArray {
                    id: *id,
                    elem_ty: *elem_ty,
                    elements: elems,
                });
            }
            CheckedStmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
                bounds,
            } => {
                let idx = lower_val(index, values, out);
                let val = lower_val(value, values, out);
                out.push(Stmt::ArraySet {
                    array: *array,
                    elem_ty: *elem_ty,
                    index: idx,
                    value: val,
                    bounds: *bounds,
                });
            }
            CheckedStmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                let val = lower_val(value, values, out);
                out.push(Stmt::ArrayPush {
                    array: *array,
                    elem_ty: *elem_ty,
                    value: val,
                });
            }
            CheckedStmt::While {
                cond,
                body,
                range_bound,
            } => {
                let mut cond_stmts = Vec::new();
                let lowered_cond = lower_cond(cond, values, &mut cond_stmts);
                let mut lowered_body = Vec::new();
                lower_stmts(body, values, &mut lowered_body);
                let facts = facts::analyze_loop(&cond_stmts, &lowered_body, *range_bound);
                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    facts,
                });
            }
            CheckedStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let lowered_cond = lower_cond(cond, values, out);
                let mut then_stmts = Vec::new();
                lower_stmts(then_body, values, &mut then_stmts);
                let mut else_stmts = Vec::new();
                lower_stmts(else_body, values, &mut else_stmts);
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
                });
            }
            CheckedStmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                let l = lower_val(left, values, out);
                let r = lower_val(right, values, out);
                out.push(Stmt::Expect {
                    rel: *rel,
                    ty: *ty,
                    left: l,
                    right: r,
                    line: *line,
                    column: *column,
                });
            }
            CheckedStmt::Return(expr) => {
                let val = expr.as_ref().map(|e| lower_val(e, values, out));
                out.push(Stmt::Return(val));
            }
            CheckedStmt::CallVoid { func, args } => {
                let lowered_args = lower_args(args, values, out);
                out.push(Stmt::CallVoid {
                    func: *func,
                    args: lowered_args,
                });
            }
            CheckedStmt::Print { value, newline } => {
                let ty = value.ty();
                let lowered_val = lower_val(value, values, out);
                out.push(Stmt::Print {
                    ty,
                    value: lowered_val,
                    newline: *newline,
                });
            }
            CheckedStmt::Line { x1, y1, x2, y2 } => {
                let x1 = lower_val(x1, values, out);
                let y1 = lower_val(y1, values, out);
                let x2 = lower_val(x2, values, out);
                let y2 = lower_val(y2, values, out);
                out.push(Stmt::Line { x1, y1, x2, y2 });
            }
        }
    }
}

pub fn run(program: &CheckedProgram) -> LowerProgram {
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
        let mut body = Vec::new();
        lower_stmts(&func.body, &mut values, &mut body);
        funcs.push(LowerFunc {
            params: func.params.clone(),
            local_types: func.local_types.clone(),
            array_param_count: func.array_param_count,
            returns_value: func.ret_ty.is_some(),
            value_types: values.iter().map(|(_, &ty)| ty).collect(),
            body,
        });
    }

    let mut main_values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
    let mut stmts = Vec::new();
    lower_stmts(&program.stmts, &mut main_values, &mut stmts);

    let mut lowered = LowerProgram {
        global_types: program.global_types.clone(),
        array_count: program.array_count,
        funcs,
        main_value_types: main_values.iter().map(|(_, &ty)| ty).collect(),
        stmts,
    };
    fold::fold_const_globals(&mut lowered);
    inline::inline_small_funcs(&mut lowered);
    arrays::optimize_fixed_arrays(&mut lowered);
    facts::refresh_loop_facts(&mut lowered);
    range::prove_ranges(&mut lowered);
    fold::fold_select_arith(&mut lowered);
    lowered
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowers_void_return_and_statement_call() {
        let checked = CheckedProgram {
            global_types: vec![],
            array_count: 0,
            funcs: vec![kava_check::FuncDef {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_ty: None,
                body: vec![CheckedStmt::Return(None)],
            }],
            stmts: vec![CheckedStmt::CallVoid {
                func: FuncId::from_index(0),
                args: vec![],
            }],
        };
        let lowered = run(&checked);
        assert!(!lowered.funcs[0].returns_value);
        assert!(matches!(lowered.stmts[0], Stmt::CallVoid { .. }));
    }

    #[test]
    fn preserves_scalar_types_on_locals_values_and_globals() {
        let f = kava_check::FuncDef {
            params: vec![ParamSlot::Scalar(LocalId::from_index(0))],
            local_types: vec![ScalarType::F64],
            array_param_count: 0,
            ret_ty: Some(ScalarType::F64),
            body: vec![CheckedStmt::Return(Some(ScalarExpr::F64Binary {
                op: kava_vocab::F64Op::Add,
                left: Box::new(ScalarExpr::Var {
                    var: Var::Local(LocalId::from_index(0)),
                    ty: ScalarType::F64,
                }),
                right: Box::new(ScalarExpr::Literal {
                    ty: ScalarType::F64,
                    bits: 1.0f64.to_bits(),
                }),
            }))],
        };
        let checked = CheckedProgram {
            global_types: vec![ScalarType::Int(IntegerType::I64)],
            array_count: 0,
            funcs: vec![f],
            stmts: vec![],
        };
        let lowered = run(&checked);
        assert_eq!(lowered.global_types, vec![ScalarType::Int(IntegerType::I64)]);
        assert_eq!(lowered.funcs[0].local_types, vec![ScalarType::F64]);
        assert_eq!(lowered.funcs[0].value_types, vec![ScalarType::F64; 3]);
    }
}
