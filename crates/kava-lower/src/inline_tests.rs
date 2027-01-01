use kava_vocab::{Id, IntegerType, ScalarType};

use crate::inline::inline_small_funcs;
use crate::{
    ArrayGlobalId, ArrayParamId, ArrayRef, BoundsCheck, Cond, FuncId, LocalId, LowerArg,
    LowerFunc, LowerProgram, Op, ParamSlot, Stmt, ValueId, Var,
};

#[test]
fn inlines_acyclic_helper_with_array_substitution() {
    let g_arr = ArrayGlobalId::from_index(0);
    let p_arr = ArrayParamId::from_index(0);
    let f64_ty = ScalarType::F64;
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let u64_ty = ScalarType::Int(IntegerType::U64);

    // func 0: fn load0(a: f64[]): f64 { return a[0]; }
    let f0 = LowerFunc {
        params: vec![ParamSlot::Array(p_arr)],
        local_types: vec![],
        array_param_count: 1,
        ret_tys: vec![f64_ty],
        value_types: vec![i64_ty, f64_ty],
        body: vec![
            Stmt::Def(ValueId::from_index(0), Op::ConstBits(0)),
            Stmt::Def(
                ValueId::from_index(1),
                Op::ArrayGet {
                    array: ArrayRef::Param(p_arr),
                    elem_ty: f64_ty,
                    index: ValueId::from_index(0),
                    bounds: BoundsCheck::Checked,
                },
            ),
            Stmt::Return(vec![ValueId::from_index(1)]),
        ],
    };
    // func 1: fn caller(): f64 { return load0(g_arr); }
    let f1 = LowerFunc {
        params: vec![],
        local_types: vec![],
        array_param_count: 0,
        ret_tys: vec![f64_ty],
        value_types: vec![u64_ty, f64_ty],
        body: vec![
            Stmt::Def(
                ValueId::from_index(0),
                Op::ArrayHandle(ArrayRef::Global(g_arr)),
            ),
            Stmt::Def(
                ValueId::from_index(1),
                Op::Call {
                    func: FuncId::from_index(0),
                    args: vec![LowerArg::ArrayHandle(ValueId::from_index(0))],
                },
            ),
            Stmt::Return(vec![ValueId::from_index(1)]),
        ],
    };
    let mut prog = LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![],
        array_count: 1,
        funcs: vec![f0, f1],
        exports: vec![],
        main_value_types: vec![],
        stmts: vec![],
    };
    inline_small_funcs(&mut prog);
    // Caller now reads `ArrayRef::Global(g_arr)` directly with no `Op::Call`.
    assert!(prog.funcs[1]
        .body
        .iter()
        .all(|s| !matches!(s, Stmt::Def(_, Op::Call { .. }))));
    assert!(prog.funcs[1].body.iter().any(|s| matches!(
        s,
        Stmt::Def(
            v,
            Op::ArrayGet {
                array: ArrayRef::Global(a),
                ..
            }
        ) if *v == ValueId::from_index(1) && *a == g_arr
    )));
}

#[test]
fn skips_inlining_into_recursive_caller() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    // func 0: leaf
    let leaf = LowerFunc {
        params: vec![],
        local_types: vec![],
        array_param_count: 0,
        ret_tys: vec![],
        value_types: vec![],
        body: vec![],
    };
    // func 1: recursive, calls leaf and self
    let rec = LowerFunc {
        params: vec![],
        local_types: vec![],
        array_param_count: 0,
        ret_tys: vec![],
        value_types: vec![],
        body: vec![
            Stmt::CallVoid {
                func: FuncId::from_index(0),
                args: vec![],
            },
            Stmt::CallVoid {
                func: FuncId::from_index(1),
                args: vec![],
            },
        ],
    };
    let mut prog = LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![i64_ty],
        array_count: 0,
        funcs: vec![leaf, rec],
        exports: vec![],
        main_value_types: vec![],
        stmts: vec![],
    };
    inline_small_funcs(&mut prog);
    // Call to leaf inside recursive func must remain intact for DEPTH_LIMIT.
    assert!(matches!(
        prog.funcs[1].body[0],
        Stmt::CallVoid { func, .. } if func == FuncId::from_index(0)
    ));
}

#[test]
fn inlines_multi_return_with_duplicate_return_values_preserving_ssa() {
    let f64_ty = ScalarType::F64;
    let x_local = LocalId::from_index(0);
    // func 0: dup(x) -> (x, x)
    let dup = LowerFunc {
        params: vec![ParamSlot::Scalar(x_local)],
        local_types: vec![f64_ty],
        array_param_count: 0,
        ret_tys: vec![f64_ty, f64_ty],
        value_types: vec![f64_ty],
        body: vec![
            Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(x_local))),
            Stmt::Return(vec![ValueId::from_index(0), ValueId::from_index(0)]),
        ],
    };
    // func 1: caller(a) -> dup(a)
    let a_local = LocalId::from_index(0);
    let caller = LowerFunc {
        params: vec![ParamSlot::Scalar(a_local)],
        local_types: vec![f64_ty],
        array_param_count: 0,
        ret_tys: vec![f64_ty, f64_ty],
        value_types: vec![f64_ty, f64_ty, f64_ty],
        body: vec![
            Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(a_local))),
            Stmt::CallMulti {
                dsts: vec![ValueId::from_index(1), ValueId::from_index(2)],
                func: FuncId::from_index(0),
                args: vec![LowerArg::Scalar(ValueId::from_index(0))],
            },
            Stmt::Return(vec![ValueId::from_index(1), ValueId::from_index(2)]),
        ],
    };
    let mut prog = LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![],
        array_count: 0,
        funcs: vec![dup, caller],
        exports: vec![],
        main_value_types: vec![],
        stmts: vec![],
    };
    inline_small_funcs(&mut prog);
    assert!(prog.funcs[1]
        .body
        .iter()
        .all(|s| !matches!(s, Stmt::CallMulti { .. })));
    crate::verify::verify(&prog).expect("inlined duplicate multi-return verifies cleanly");
}

#[test]
fn inlines_acyclic_branch_returns_preserving_ssa() {
    let f64_ty = ScalarType::F64;
    let x_local = LocalId::from_index(0);
    // func 0: fn clamp_pair(x: f64) -> (f64, f64) { if x == 0.0 { return (0.0, 1.0); } return (x, x); }
    let clamp_pair = LowerFunc {
        params: vec![ParamSlot::Scalar(x_local)],
        local_types: vec![f64_ty],
        array_param_count: 0,
        ret_tys: vec![f64_ty, f64_ty],
        value_types: vec![f64_ty, f64_ty, f64_ty, f64_ty],
        body: vec![
            Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(x_local))),
            Stmt::Def(ValueId::from_index(1), Op::ConstBits(0.0f64.to_bits())),
            Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: kava_vocab::Relation::Equal,
                    ty: f64_ty,
                    left: ValueId::from_index(0),
                    right: ValueId::from_index(1),
                },
                then_stmts: vec![
                    Stmt::Def(ValueId::from_index(2), Op::ConstBits(1.0f64.to_bits())),
                    Stmt::Return(vec![ValueId::from_index(1), ValueId::from_index(2)]),
                ],
                else_stmts: vec![],
            },
            Stmt::Def(ValueId::from_index(3), Op::LoadVar(Var::Local(x_local))),
            Stmt::Return(vec![ValueId::from_index(3), ValueId::from_index(3)]),
        ],
    };
    let a_local = LocalId::from_index(0);
    let caller = LowerFunc {
        params: vec![ParamSlot::Scalar(a_local)],
        local_types: vec![f64_ty],
        array_param_count: 0,
        ret_tys: vec![f64_ty, f64_ty],
        value_types: vec![f64_ty, f64_ty, f64_ty],
        body: vec![
            Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(a_local))),
            Stmt::CallMulti {
                dsts: vec![ValueId::from_index(1), ValueId::from_index(2)],
                func: FuncId::from_index(0),
                args: vec![LowerArg::Scalar(ValueId::from_index(0))],
            },
            Stmt::Return(vec![ValueId::from_index(1), ValueId::from_index(2)]),
        ],
    };
    let mut prog = LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![],
        array_count: 0,
        funcs: vec![clamp_pair, caller],
        exports: vec![],
        main_value_types: vec![],
        stmts: vec![],
    };
    inline_small_funcs(&mut prog);
    assert!(prog.funcs[1]
        .body
        .iter()
        .all(|s| !matches!(s, Stmt::CallMulti { .. })));
    crate::verify::verify(&prog).expect("inlined branch multi-return verifies cleanly");
}

#[test]
fn inlines_void_early_return_and_multi_arm_branch_call_multi() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let u8_ty = ScalarType::Int(IntegerType::U8);
    let f64_ty = ScalarType::F64;
    // func 0: void fn maybe_print(x: i64) { if x == 0 { return; } print_line(x); }
    let x_local = LocalId::from_index(0);
    let maybe_print = LowerFunc {
        params: vec![ParamSlot::Scalar(x_local)],
        local_types: vec![i64_ty],
        array_param_count: 0,
        ret_tys: vec![],
        value_types: vec![i64_ty, i64_ty],
        body: vec![
            Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(x_local))),
            Stmt::Def(ValueId::from_index(1), Op::ConstBits(0)),
            Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: kava_vocab::Relation::Equal,
                    ty: i64_ty,
                    left: ValueId::from_index(0),
                    right: ValueId::from_index(1),
                },
                then_stmts: vec![Stmt::Return(vec![])],
                else_stmts: vec![],
            },
            Stmt::Print {
                fmt: crate::ValueFmt::Scalar(i64_ty),
                value: ValueId::from_index(0),
                newline: true,
            },
        ],
    };
    // func 1: match-shaped 3-arm multi-return returning (u8, f64)
    let tag_local = LocalId::from_index(0);
    let classify_shape = LowerFunc {
        params: vec![ParamSlot::Scalar(tag_local)],
        local_types: vec![u8_ty],
        array_param_count: 0,
        ret_tys: vec![u8_ty, f64_ty],
        value_types: vec![u8_ty, u8_ty, f64_ty, u8_ty, f64_ty, u8_ty, f64_ty],
        body: vec![
            Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(tag_local))),
            Stmt::Def(ValueId::from_index(1), Op::ConstBits(0)),
            Stmt::IfStmt {
                cond: Cond::Compare {
                    rel: kava_vocab::Relation::Equal,
                    ty: u8_ty,
                    left: ValueId::from_index(0),
                    right: ValueId::from_index(1),
                },
                then_stmts: vec![
                    Stmt::Def(ValueId::from_index(2), Op::ConstBits(1.0f64.to_bits())),
                    Stmt::Return(vec![ValueId::from_index(1), ValueId::from_index(2)]),
                ],
                else_stmts: vec![
                    Stmt::Def(ValueId::from_index(3), Op::ConstBits(1)),
                    Stmt::IfStmt {
                        cond: Cond::Compare {
                            rel: kava_vocab::Relation::Equal,
                            ty: u8_ty,
                            left: ValueId::from_index(0),
                            right: ValueId::from_index(3),
                        },
                        then_stmts: vec![
                            Stmt::Def(ValueId::from_index(4), Op::ConstBits(2.0f64.to_bits())),
                            Stmt::Return(vec![ValueId::from_index(3), ValueId::from_index(4)]),
                        ],
                        else_stmts: vec![
                            Stmt::Def(ValueId::from_index(5), Op::ConstBits(2)),
                            Stmt::Def(ValueId::from_index(6), Op::ConstBits(3.0f64.to_bits())),
                            Stmt::Return(vec![ValueId::from_index(5), ValueId::from_index(6)]),
                        ],
                    },
                ],
            },
        ],
    };
    let caller = LowerFunc {
        params: vec![],
        local_types: vec![],
        array_param_count: 0,
        ret_tys: vec![u8_ty, f64_ty],
        value_types: vec![i64_ty, u8_ty, u8_ty, f64_ty],
        body: vec![
            Stmt::Def(ValueId::from_index(0), Op::ConstBits(5)),
            Stmt::CallVoid {
                func: FuncId::from_index(0),
                args: vec![LowerArg::Scalar(ValueId::from_index(0))],
            },
            Stmt::Def(ValueId::from_index(1), Op::ConstBits(1)),
            Stmt::CallMulti {
                dsts: vec![ValueId::from_index(2), ValueId::from_index(3)],
                func: FuncId::from_index(1),
                args: vec![LowerArg::Scalar(ValueId::from_index(1))],
            },
            Stmt::Return(vec![ValueId::from_index(2), ValueId::from_index(3)]),
        ],
    };
    let mut prog = LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![],
        array_count: 0,
        funcs: vec![maybe_print, classify_shape, caller],
        exports: vec![],
        main_value_types: vec![],
        stmts: vec![],
    };
    inline_small_funcs(&mut prog);
    assert!(prog.funcs[2]
        .body
        .iter()
        .all(|s| !matches!(s, Stmt::CallVoid { .. } | Stmt::CallMulti { .. })));
    crate::verify::verify(&prog).expect("void early-return and match multi-return verify");
}

#[test]
fn skips_inlining_when_branch_guards_would_exceed_max_stmt_nesting() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let x_local = LocalId::from_index(0);
    // Callee with 85 early-return guards (stmts_with_ret produces depth 85).
    let mut callee_values = vec![i64_ty];
    let mut callee_body = vec![Stmt::Def(ValueId::from_index(0), Op::LoadVar(Var::Local(x_local)))];
    for i in 0..85u64 {
        let k = ValueId::from_index(callee_values.len());
        callee_values.push(i64_ty);
        callee_body.push(Stmt::Def(k, Op::ConstBits(i)));
        callee_body.push(Stmt::IfStmt {
            cond: Cond::Compare {
                rel: kava_vocab::Relation::Equal,
                ty: i64_ty,
                left: ValueId::from_index(0),
                right: k,
            },
            then_stmts: vec![Stmt::Return(vec![k])],
            else_stmts: vec![],
        });
    }
    callee_body.push(Stmt::Return(vec![ValueId::from_index(0)]));
    let callee = LowerFunc {
        params: vec![ParamSlot::Scalar(x_local)],
        local_types: vec![i64_ty],
        array_param_count: 0,
        ret_tys: vec![i64_ty],
        value_types: callee_values,
        body: callee_body,
    };

    // Caller nests the call 180 levels deep: 180 + 85 = 265 > MAX_STMT_NESTING (256).
    let v_arg = ValueId::from_index(0);
    let v_res = ValueId::from_index(1);
    let mut nested = vec![
        Stmt::Def(
            v_res,
            Op::Call {
                func: FuncId::from_index(0),
                args: vec![LowerArg::Scalar(v_arg)],
            },
        ),
        Stmt::Return(vec![v_res]),
    ];
    for _ in 0..180 {
        nested = vec![Stmt::IfStmt {
            cond: Cond::Compare {
                rel: kava_vocab::Relation::Equal,
                ty: i64_ty,
                left: v_arg,
                right: v_arg,
            },
            then_stmts: nested,
            else_stmts: vec![],
        }];
    }
    let mut caller_body = vec![Stmt::Def(v_arg, Op::ConstBits(1))];
    caller_body.extend(nested);
    caller_body.push(Stmt::Return(vec![v_arg]));

    let caller = LowerFunc {
        params: vec![],
        local_types: vec![],
        array_param_count: 0,
        ret_tys: vec![i64_ty],
        value_types: vec![i64_ty, i64_ty],
        body: caller_body,
    };

    let mut prog = LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![],
        array_count: 0,
        funcs: vec![callee, caller],
        exports: vec![],
        main_value_types: vec![],
        stmts: vec![],
    };
    inline_small_funcs(&mut prog);
    crate::verify::verify(&prog).expect("nesting limit preserved by inliner");
}
