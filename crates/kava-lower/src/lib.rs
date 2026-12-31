#![deny(dead_code, unused, unreachable_patterns)]

mod arrays;
mod facts;
mod fold;
mod inline;
mod ir;
mod range;

use std::collections::BTreeMap;

pub use facts::{LoopArrayUse, LoopBoundGuard, LoopConstGuard, LoopFacts, LoopGuard};
pub use ir::{
    BoundsCheck, Cond, LowerArg, LowerFunc, LowerProgram, Op, OverflowCheck, Stmt, ValueId,
};
pub use kava_check::{
    ArrayGlobalId, ArrayParamId, ArrayRef, FuncId, GlobalId, LocalId, ParamSlot, Var,
};
use kava_check::{ArgExpr, ArrayExpr, BoolExpr, CheckedProgram, ScalarExpr, Stmt as CheckedStmt};
use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType};

enum VarFrame<'a> {
    Global(&'a mut Vec<ScalarType>),
    Local(&'a mut Vec<ScalarType>),
}

impl VarFrame<'_> {
    fn mint(&mut self, ty: ScalarType) -> Var {
        match self {
            VarFrame::Global(v) => {
                let id = GlobalId::from_index(v.len());
                v.push(ty);
                Var::Global(id)
            }
            VarFrame::Local(v) => {
                let id = LocalId::from_index(v.len());
                v.push(ty);
                Var::Local(id)
            }
        }
    }
}

fn bounds_for(
    array: ArrayRef,
    idx: &ScalarExpr,
    proven: &BTreeMap<Var, ArrayRef>,
) -> BoundsCheck {
    match idx {
        ScalarExpr::Var { var, .. } if proven.get(var) == Some(&array) => BoundsCheck::Proven,
        _ => BoundsCheck::Checked,
    }
}

fn lower_cond(
    cond: &BoolExpr,
    proven: &BTreeMap<Var, ArrayRef>,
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
            left: lower_val(left, proven, values, out),
            right: lower_val(right, proven, values, out),
        },
    }
}

fn lower_array_expr(
    expr: &ArrayExpr,
    proven: &BTreeMap<Var, ArrayRef>,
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
            let lowered_cond = lower_cond(cond, proven, values, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_array_expr(then_arr, proven, values, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_array_expr(else_arr, proven, values, &mut else_stmts);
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
    proven: &BTreeMap<Var, ArrayRef>,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> Vec<LowerArg> {
    args.iter()
        .map(|arg| match arg {
            ArgExpr::Scalar(expr) => LowerArg::Scalar(lower_val(expr, proven, values, out)),
            ArgExpr::Array(arr_expr) => {
                LowerArg::ArrayHandle(lower_array_expr(arr_expr, proven, values, out))
            }
        })
        .collect()
}

fn lower_val(
    expr: &ScalarExpr,
    proven: &BTreeMap<Var, ArrayRef>,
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
        } => {
            let l = lower_val(left, proven, values, out);
            let r = lower_val(right, proven, values, out);
            let id = values.push(ScalarType::Int(*ty));
            out.push(Stmt::Def(
                id,
                Op::Binary {
                    op: *op,
                    ty: *ty,
                    left: l,
                    right: r,
                    overflow: OverflowCheck::Checked,
                },
            ));
            id
        }
        ScalarExpr::F64Binary { op, left, right } => {
            let l = lower_val(left, proven, values, out);
            let r = lower_val(right, proven, values, out);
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
            let v = lower_val(inner, proven, values, out);
            let id = values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::F64Negate(v)));
            id
        }
        ScalarExpr::Sqrt(inner) => {
            let v = lower_val(inner, proven, values, out);
            let id = values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::Sqrt(v)));
            id
        }
        ScalarExpr::ToF64 { from, value } => {
            let v = lower_val(value, proven, values, out);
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
            let v = lower_val(value, proven, values, out);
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
        ScalarExpr::Widen { to: _, value } => lower_val(value, proven, values, out),
        ScalarExpr::ArrayGet {
            array,
            elem_ty,
            index,
        } => {
            let bounds = bounds_for(*array, index, proven);
            let idx = lower_val(index, proven, values, out);
            let id = values.push(*elem_ty);
            out.push(Stmt::Def(
                id,
                Op::ArrayGet {
                    array: *array,
                    elem_ty: *elem_ty,
                    index: idx,
                    bounds,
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
            let lowered_cond = lower_cond(cond, proven, values, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_val(then_expr, proven, values, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_val(else_expr, proven, values, &mut else_stmts);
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
            let lowered_args = lower_args(args, proven, values, out);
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
    proven: &BTreeMap<Var, ArrayRef>,
    frame: &mut VarFrame<'_>,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) {
    for stmt in stmts_in {
        match stmt {
            CheckedStmt::Bind(var, expr) | CheckedStmt::Assign(var, expr) => {
                let value = lower_val(expr, proven, values, out);
                out.push(Stmt::StoreVar(*var, value));
            }
            CheckedStmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                let elems: Vec<ValueId> = elements
                    .iter()
                    .map(|e| lower_val(e, proven, values, out))
                    .collect();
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
            } => {
                let bounds = bounds_for(*array, index, proven);
                let idx = lower_val(index, proven, values, out);
                let val = lower_val(value, proven, values, out);
                out.push(Stmt::ArraySet {
                    array: *array,
                    elem_ty: *elem_ty,
                    index: idx,
                    value: val,
                    bounds,
                });
            }
            CheckedStmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                let val = lower_val(value, proven, values, out);
                out.push(Stmt::ArrayPush {
                    array: *array,
                    elem_ty: *elem_ty,
                    value: val,
                });
            }
            CheckedStmt::While { cond, body } => {
                let mut cond_stmts = Vec::new();
                let lowered_cond = lower_cond(cond, proven, values, &mut cond_stmts);
                let mut lowered_body = Vec::new();
                lower_stmts(body, proven, frame, values, &mut lowered_body);
                let facts = facts::analyze_loop(&cond_stmts, &lowered_body, None);
                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    facts,
                });
            }
            CheckedStmt::ForRange {
                index,
                ty,
                lo,
                hi,
                body,
            } => {
                let scalar_ty = ScalarType::Int(*ty);
                let end = frame.mint(scalar_ty);
                let mut inner_proven = proven.clone();
                let mut range_bound = None;
                if *ty == IntegerType::I64 {
                    let lo_nonneg = matches!(lo, ScalarExpr::Literal { bits, .. } if (*bits as i64) >= 0)
                        || matches!(lo, ScalarExpr::ArrayLen { .. });
                    if lo_nonneg {
                        if let ScalarExpr::ArrayLen { array: bound_arr } = hi {
                            // `index` is const and captured `lo >= 0`; `end` is `bound_arr.length`
                            // and arrays are append-only, so `0 <= index < end <= bound_arr.length`.
                            inner_proven.insert(*index, *bound_arr);
                            range_bound = Some(facts::RangeBound {
                                index: *index,
                                limit: *bound_arr,
                            });
                        }
                    }
                }
                let lo_val = lower_val(lo, proven, values, out);
                out.push(Stmt::StoreVar(*index, lo_val));
                let hi_val = lower_val(hi, proven, values, out);
                out.push(Stmt::StoreVar(end, hi_val));

                let mut cond_stmts = Vec::new();
                let cur_cond = values.push(scalar_ty);
                cond_stmts.push(Stmt::Def(cur_cond, Op::LoadVar(*index)));
                let end_cond = values.push(scalar_ty);
                cond_stmts.push(Stmt::Def(end_cond, Op::LoadVar(end)));
                let lowered_cond = Cond::Compare {
                    rel: Relation::Less,
                    ty: scalar_ty,
                    left: cur_cond,
                    right: end_cond,
                };

                let mut lowered_body = Vec::new();
                lower_stmts(body, &inner_proven, frame, values, &mut lowered_body);
                let cur_step = values.push(scalar_ty);
                lowered_body.push(Stmt::Def(cur_step, Op::LoadVar(*index)));
                let one_step = values.push(scalar_ty);
                lowered_body.push(Stmt::Def(one_step, Op::ConstBits(1)));
                let next_step = values.push(scalar_ty);
                lowered_body.push(Stmt::Def(
                    next_step,
                    Op::Binary {
                        op: BinOp::Add,
                        ty: *ty,
                        left: cur_step,
                        right: one_step,
                        // Guard `index < end` guarantees `index + 1 <= end <= ty::MAX`.
                        overflow: OverflowCheck::Proven,
                    },
                ));
                lowered_body.push(Stmt::StoreVar(*index, next_step));

                let facts = facts::analyze_loop(&cond_stmts, &lowered_body, range_bound);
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
                let lowered_cond = lower_cond(cond, proven, values, out);
                let mut then_stmts = Vec::new();
                lower_stmts(then_body, proven, frame, values, &mut then_stmts);
                let mut else_stmts = Vec::new();
                lower_stmts(else_body, proven, frame, values, &mut else_stmts);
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
                let l = lower_val(left, proven, values, out);
                let r = lower_val(right, proven, values, out);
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
                let val = expr.as_ref().map(|e| lower_val(e, proven, values, out));
                out.push(Stmt::Return(val));
            }
            CheckedStmt::CallVoid { func, args } => {
                let lowered_args = lower_args(args, proven, values, out);
                out.push(Stmt::CallVoid {
                    func: *func,
                    args: lowered_args,
                });
            }
            CheckedStmt::Print { value, newline } => {
                let ty = value.ty();
                let lowered_val = lower_val(value, proven, values, out);
                out.push(Stmt::Print {
                    ty,
                    value: lowered_val,
                    newline: *newline,
                });
            }
            CheckedStmt::Line { x1, y1, x2, y2 } => {
                let x1 = lower_val(x1, proven, values, out);
                let y1 = lower_val(y1, proven, values, out);
                let x2 = lower_val(x2, proven, values, out);
                let y2 = lower_val(y2, proven, values, out);
                out.push(Stmt::Line { x1, y1, x2, y2 });
            }
        }
    }
}

pub fn run(program: &CheckedProgram) -> LowerProgram {
    let empty_proven = BTreeMap::new();
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let mut local_types = func.local_types.clone();
        let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
        let mut body = Vec::new();
        lower_stmts(
            &func.body,
            &empty_proven,
            &mut VarFrame::Local(&mut local_types),
            &mut values,
            &mut body,
        );
        funcs.push(LowerFunc {
            params: func.params.clone(),
            local_types,
            array_param_count: func.array_param_count,
            ret_ty: func.ret_ty,
            value_types: values.iter().map(|(_, &ty)| ty).collect(),
            body,
        });
    }

    let mut global_types = program.global_types.clone();
    let mut main_values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
    let mut stmts = Vec::new();
    lower_stmts(
        &program.stmts,
        &empty_proven,
        &mut VarFrame::Global(&mut global_types),
        &mut main_values,
        &mut stmts,
    );

    let mut lowered = LowerProgram {
        global_types,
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
    use kava_vocab::Id;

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
        assert_eq!(lowered.funcs[0].ret_ty, None);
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

    #[test]
    fn proves_range_loop_bounds_and_step_overflow_in_lower() {
        let a = ArrayRef::Param(ArrayParamId::from_index(0));
        let b = ArrayRef::Param(ArrayParamId::from_index(1));
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u32_ty = ScalarType::Int(IntegerType::U32);
        let i_var = Var::Local(LocalId::from_index(0));
        let j_var = Var::Local(LocalId::from_index(1));
        let k_var = Var::Local(LocalId::from_index(2));

        let func = kava_check::FuncDef {
            params: vec![
                ParamSlot::Array(ArrayParamId::from_index(0)),
                ParamSlot::Array(ArrayParamId::from_index(1)),
            ],
            local_types: vec![i64_ty; 3],
            array_param_count: 2,
            ret_ty: None,
            body: vec![
                // Loop 1: for i in 0..a.length { a[i] = b[i]; }
                CheckedStmt::ForRange {
                    index: i_var,
                    ty: IntegerType::I64,
                    lo: ScalarExpr::Literal { ty: i64_ty, bits: 0 },
                    hi: ScalarExpr::ArrayLen { array: a },
                    body: vec![CheckedStmt::ArraySet {
                        array: a,
                        elem_ty: u32_ty,
                        index: ScalarExpr::Var {
                            var: i_var,
                            ty: i64_ty,
                        },
                        value: ScalarExpr::ArrayGet {
                            array: b,
                            elem_ty: u32_ty,
                            index: Box::new(ScalarExpr::Var {
                                var: i_var,
                                ty: i64_ty,
                            }),
                        },
                    }],
                },
                // Loop 2: for j in a.length..b.length { a.push(b[j]); }
                CheckedStmt::ForRange {
                    index: j_var,
                    ty: IntegerType::I64,
                    lo: ScalarExpr::ArrayLen { array: a },
                    hi: ScalarExpr::ArrayLen { array: b },
                    body: vec![CheckedStmt::ArrayPush {
                        array: a,
                        elem_ty: u32_ty,
                        value: ScalarExpr::ArrayGet {
                            array: b,
                            elem_ty: u32_ty,
                            index: Box::new(ScalarExpr::Var {
                                var: j_var,
                                ty: i64_ty,
                            }),
                        },
                    }],
                },
                // Loop 3: for k in -1..a.length { a[k] = 0; } -> must stay Checked
                CheckedStmt::ForRange {
                    index: k_var,
                    ty: IntegerType::I64,
                    lo: ScalarExpr::Literal {
                        ty: i64_ty,
                        bits: (-1i64) as u64,
                    },
                    hi: ScalarExpr::ArrayLen { array: a },
                    body: vec![CheckedStmt::ArraySet {
                        array: a,
                        elem_ty: u32_ty,
                        index: ScalarExpr::Var {
                            var: k_var,
                            ty: i64_ty,
                        },
                        value: ScalarExpr::Literal { ty: u32_ty, bits: 0 },
                    }],
                },
            ],
        };
        let checked = CheckedProgram {
            global_types: vec![],
            array_count: 0,
            funcs: vec![func],
            stmts: vec![],
        };
        let lowered = run(&checked);
        let whiles: Vec<&Stmt> = lowered.funcs[0]
            .body
            .iter()
            .filter(|s| matches!(s, Stmt::While { .. }))
            .collect();
        assert_eq!(whiles.len(), 3);

        // Loop 1: a[i] Proven, b[i] Checked, bound_guard covers b, step Add Proven
        let Stmt::While {
            body: b1,
            facts: f1,
            ..
        } = whiles[0]
        else {
            unreachable!()
        };
        assert!(b1.iter().any(|s| matches!(
            s,
            Stmt::ArraySet {
                array,
                bounds: BoundsCheck::Proven,
                ..
            } if *array == a
        )));
        assert!(b1.iter().any(|s| matches!(
            s,
            Stmt::Def(_, Op::ArrayGet { array, bounds: BoundsCheck::Checked, .. }) if *array == b
        )));
        assert_eq!(
            f1.guard,
            Some(LoopGuard::ArrayLen(LoopBoundGuard {
                index: i_var,
                limit: a,
                guarded_arrays: vec![b],
            }))
        );
        assert!(b1.iter().any(|s| matches!(
            s,
            Stmt::Def(_, Op::Binary { op: BinOp::Add, overflow: OverflowCheck::Proven, .. })
        )));

        // Loop 2: b[j] Proven
        let Stmt::While { body: b2, .. } = whiles[1] else {
            unreachable!()
        };
        assert!(b2.iter().any(|s| matches!(
            s,
            Stmt::Def(_, Op::ArrayGet { array, bounds: BoundsCheck::Proven, .. }) if *array == b
        )));

        // Loop 3: negative lo keeps a[k] Checked
        let Stmt::While { body: b3, .. } = whiles[2] else {
            unreachable!()
        };
        assert!(b3.iter().any(|s| matches!(
            s,
            Stmt::ArraySet {
                array,
                bounds: BoundsCheck::Checked,
                ..
            } if *array == a
        )));
    }
}
