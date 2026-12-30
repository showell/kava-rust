#![deny(dead_code, unused, unreachable_patterns)]

use std::collections::BTreeMap;

pub use kava_check::{
    ArrayGlobalId, ArrayParamId, ArrayRef, BoundsCheck, FuncId, GlobalId, LocalId, ParamSlot, Var,
};
use kava_check::{ArgExpr, ArrayExpr, BoolExpr, CheckedProgram, IntExpr, Stmt as CheckedStmt};
use kava_vocab::{BinOp, F64Op, Id, IntegerType, PrimaryMap, Relation, Rounding, ScalarType};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct IntValue(u32);

impl Id for IntValue {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("value id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum LowerArg {
    Scalar(IntValue),
    ArrayHandle(IntValue),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Op {
    ConstBits(u64),
    LoadVar(Var),
    Binary {
        op: BinOp,
        ty: IntegerType,
        left: IntValue,
        right: IntValue,
    },
    F64Binary {
        op: F64Op,
        left: IntValue,
        right: IntValue,
    },
    F64Negate(IntValue),
    Sqrt(IntValue),
    ToF64 {
        from: IntegerType,
        value: IntValue,
    },
    RoundToI64 {
        rounding: Rounding,
        value: IntValue,
    },
    ArrayGet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: IntValue,
        bounds: BoundsCheck,
    },
    ArrayLen(ArrayRef),
    ArrayHandle(ArrayRef),
    Call {
        func: FuncId,
        args: Vec<LowerArg>,
    },
}

/// An array referenced inside a loop whose header (`ptr`, `len`) is provably
/// invariant across every iteration.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct LoopArrayUse {
    pub array: ArrayRef,
    pub needs_len: bool,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Cond {
    Compare {
        rel: Relation,
        ty: ScalarType,
        left: IntValue,
        right: IntValue,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Def(IntValue, Op),
    InitArray {
        id: ArrayGlobalId,
        elem_ty: ScalarType,
        elements: Vec<IntValue>,
    },
    ArraySet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: IntValue,
        value: IntValue,
        bounds: BoundsCheck,
    },
    ArrayPush {
        array: ArrayRef,
        elem_ty: ScalarType,
        value: IntValue,
    },
    IfElse {
        cond: Cond,
        then_stmts: Vec<Stmt>,
        then_result: IntValue,
        else_stmts: Vec<Stmt>,
        else_result: IntValue,
        dst: IntValue,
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
        /// Non-empty when neither `cond_stmts` nor `body` contains `ArrayPush`
        /// or any call (so every array's `ptr` and `len` are loop-invariant).
        stable_arrays: Vec<LoopArrayUse>,
        /// True when the loop also avoids `Print`, `Expect`, and `InitArray`,
        /// allowing x86 to hold hoisted pointers in scratch registers.
        no_io: bool,
    },
    Expect {
        rel: Relation,
        ty: ScalarType,
        left: IntValue,
        right: IntValue,
        line: usize,
        column: usize,
    },
    StoreVar(Var, IntValue),
    Return(Option<IntValue>),
    CallVoid {
        func: FuncId,
        args: Vec<LowerArg>,
    },
    Print {
        ty: ScalarType,
        value: IntValue,
        newline: bool,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerFunc {
    pub params: Vec<ParamSlot>,
    pub local_count: usize,
    pub array_param_count: usize,
    pub returns_value: bool,
    pub value_count: usize,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerProgram {
    pub global_count: usize,
    pub array_count: usize,
    pub funcs: Vec<LowerFunc>,
    pub main_value_count: usize,
    pub stmts: Vec<Stmt>,
}

fn lower_cond(cond: &BoolExpr, values: &mut PrimaryMap<IntValue, ()>, out: &mut Vec<Stmt>) -> Cond {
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
    values: &mut PrimaryMap<IntValue, ()>,
    out: &mut Vec<Stmt>,
) -> IntValue {
    match expr {
        ArrayExpr::Ref(r) => {
            let id = values.push(());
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
            let dst = values.push(());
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
    values: &mut PrimaryMap<IntValue, ()>,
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
    expr: &IntExpr,
    values: &mut PrimaryMap<IntValue, ()>,
    out: &mut Vec<Stmt>,
) -> IntValue {
    match expr {
        IntExpr::Literal { ty: _, bits } => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::ConstBits(*bits)));
            id
        }
        IntExpr::Var { var, ty: _ } => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::LoadVar(*var)));
            id
        }
        IntExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            let l = lower_val(left, values, out);
            let r = lower_val(right, values, out);
            let id = values.push(());
            out.push(Stmt::Def(
                id,
                Op::Binary {
                    op: *op,
                    ty: *ty,
                    left: l,
                    right: r,
                },
            ));
            id
        }
        IntExpr::F64Binary { op, left, right } => {
            let l = lower_val(left, values, out);
            let r = lower_val(right, values, out);
            let id = values.push(());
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
        IntExpr::F64Negate(inner) => {
            let v = lower_val(inner, values, out);
            let id = values.push(());
            out.push(Stmt::Def(id, Op::F64Negate(v)));
            id
        }
        IntExpr::Sqrt(inner) => {
            let v = lower_val(inner, values, out);
            let id = values.push(());
            out.push(Stmt::Def(id, Op::Sqrt(v)));
            id
        }
        IntExpr::ToF64 { from, value } => {
            let v = lower_val(value, values, out);
            let id = values.push(());
            out.push(Stmt::Def(
                id,
                Op::ToF64 {
                    from: *from,
                    value: v,
                },
            ));
            id
        }
        IntExpr::RoundToI64 { rounding, value } => {
            let v = lower_val(value, values, out);
            let id = values.push(());
            out.push(Stmt::Def(
                id,
                Op::RoundToI64 {
                    rounding: *rounding,
                    value: v,
                },
            ));
            id
        }
        IntExpr::Widen { to: _, value } => lower_val(value, values, out),
        IntExpr::ArrayGet {
            array,
            elem_ty,
            index,
            bounds,
        } => {
            let idx = lower_val(index, values, out);
            let id = values.push(());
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
        IntExpr::ArrayLen { array } => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::ArrayLen(*array)));
            id
        }
        IntExpr::If {
            ty: _,
            cond,
            then_expr,
            else_expr,
        } => {
            let lowered_cond = lower_cond(cond, values, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_val(then_expr, values, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_val(else_expr, values, &mut else_stmts);
            let dst = values.push(());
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
        IntExpr::Call { func, ty: _, args } => {
            let lowered_args = lower_args(args, values, out);
            let id = values.push(());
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
    values: &mut PrimaryMap<IntValue, ()>,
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
                let elems: Vec<IntValue> =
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
            CheckedStmt::While { cond, body } => {
                let mut cond_stmts = Vec::new();
                let lowered_cond = lower_cond(cond, values, &mut cond_stmts);
                let mut lowered_body = Vec::new();
                lower_stmts(body, values, &mut lowered_body);
                let (stable_arrays, no_io) = analyze_loop(&cond_stmts, &lowered_body);
                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    stable_arrays,
                    no_io,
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
        }
    }
}

fn scan_loop_stmts(
    stmts: &[Stmt],
    arrays: &mut BTreeMap<ArrayRef, bool>,
    can_grow: &mut bool,
    no_io: &mut bool,
) {
    for stmt in stmts {
        match stmt {
            Stmt::Def(_, op) => match op {
                Op::ArrayGet { array, bounds, .. } => {
                    let entry = arrays.entry(*array).or_insert(false);
                    if *bounds == BoundsCheck::Checked {
                        *entry = true;
                    }
                }
                Op::ArrayLen(array) => {
                    arrays.insert(*array, true);
                }
                Op::Call { .. } => {
                    *can_grow = true;
                    *no_io = false;
                }
                Op::ConstBits(_)
                | Op::LoadVar(_)
                | Op::Binary { .. }
                | Op::F64Binary { .. }
                | Op::F64Negate(_)
                | Op::Sqrt(_)
                | Op::ToF64 { .. }
                | Op::RoundToI64 { .. }
                | Op::ArrayHandle(_) => {}
            },
            Stmt::ArraySet { array, bounds, .. } => {
                let entry = arrays.entry(*array).or_insert(false);
                if *bounds == BoundsCheck::Checked {
                    *entry = true;
                }
            }
            Stmt::ArrayPush { .. } => {
                *can_grow = true;
                *no_io = false;
            }
            Stmt::InitArray { .. } | Stmt::Expect { .. } | Stmt::Print { .. } => {
                *no_io = false;
            }
            Stmt::CallVoid { .. } => {
                *can_grow = true;
                *no_io = false;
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
                scan_loop_stmts(then_stmts, arrays, can_grow, no_io);
                scan_loop_stmts(else_stmts, arrays, can_grow, no_io);
            }
            Stmt::While {
                cond_stmts,
                body,
                ..
            } => {
                scan_loop_stmts(cond_stmts, arrays, can_grow, no_io);
                scan_loop_stmts(body, arrays, can_grow, no_io);
            }
            Stmt::StoreVar(_, _) | Stmt::Return(_) => {}
        }
    }
}

fn analyze_loop(cond_stmts: &[Stmt], body: &[Stmt]) -> (Vec<LoopArrayUse>, bool) {
    let mut arrays = BTreeMap::new();
    let mut can_grow = false;
    let mut no_io = true;
    scan_loop_stmts(cond_stmts, &mut arrays, &mut can_grow, &mut no_io);
    scan_loop_stmts(body, &mut arrays, &mut can_grow, &mut no_io);
    if can_grow {
        return (Vec::new(), false);
    }
    let uses = arrays
        .into_iter()
        .map(|(array, needs_len)| LoopArrayUse { array, needs_len })
        .collect();
    (uses, no_io)
}

pub fn run(program: &CheckedProgram) -> LowerProgram {
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let mut values: PrimaryMap<IntValue, ()> = PrimaryMap::new();
        let mut body = Vec::new();
        lower_stmts(&func.body, &mut values, &mut body);
        funcs.push(LowerFunc {
            params: func.params.clone(),
            local_count: func.local_count,
            array_param_count: func.array_param_count,
            returns_value: func.ret_ty.is_some(),
            value_count: values.len(),
            body,
        });
    }

    let mut main_values: PrimaryMap<IntValue, ()> = PrimaryMap::new();
    let mut stmts = Vec::new();
    lower_stmts(&program.stmts, &mut main_values, &mut stmts);

    LowerProgram {
        global_count: program.global_count,
        array_count: program.array_count,
        funcs,
        main_value_count: main_values.len(),
        stmts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowers_void_return_and_statement_call() {
        let checked = CheckedProgram {
            global_count: 0,
            array_count: 0,
            funcs: vec![kava_check::FuncDef {
                params: vec![],
                local_count: 0,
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
    fn summarizes_loop_array_stability() {
        let a = ArrayRef::Param(ArrayParamId::from_index(0));
        let b = ArrayRef::Param(ArrayParamId::from_index(1));
        let idx = IntValue::from_index(0);
        let stable_body = vec![
            Stmt::Def(
                idx,
                Op::ArrayGet {
                    array: a,
                    elem_ty: ScalarType::Int(IntegerType::U32),
                    index: idx,
                    bounds: BoundsCheck::Proven,
                },
            ),
            Stmt::ArraySet {
                array: b,
                elem_ty: ScalarType::Int(IntegerType::U32),
                index: idx,
                value: idx,
                bounds: BoundsCheck::Checked,
            },
        ];
        let (uses, no_io) = analyze_loop(&[], &stable_body);
        assert!(no_io);
        assert_eq!(
            uses,
            vec![
                LoopArrayUse {
                    array: a,
                    needs_len: false,
                },
                LoopArrayUse {
                    array: b,
                    needs_len: true,
                },
            ]
        );

        let push_body = vec![Stmt::ArrayPush {
            array: a,
            elem_ty: ScalarType::Int(IntegerType::U32),
            value: idx,
        }];
        let (uses2, no_io2) = analyze_loop(&[], &push_body);
        assert!(uses2.is_empty());
        assert!(!no_io2);
    }
}
