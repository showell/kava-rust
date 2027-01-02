use super::*;
use kava_check::{ArgExpr, BoolExpr, PrintableType, ScalarExpr, ValueType};
use kava_vocab::{BinOp, F64Op, Id, IntegerType, Relation, Rounding};

#[test]
fn bakes_const_rescaling_record_builder_to_zero_globals_and_zero_funcs() {
    let rig_id = kava_check::RecordId::from_index(0);
    let f64_ty = ScalarType::F64;
    let f64_vt = ValueType::Scalar(f64_ty);
    let rig_vt = ValueType::Record(rig_id);
    let rec = RecordDef {
        name: "Rig".to_owned(),
        fields: vec![
            kava_check::RecordField {
                name: "w".to_owned(),
                ty: f64_vt,
            },
            kava_check::RecordField {
                name: "h".to_owned(),
                ty: f64_vt,
            },
        ],
    };
    let s_local = Var::Local(LocalId::from_index(0));
    let scale_rig = kava_check::FuncDef {
        params: vec![ParamSlot::Scalar(LocalId::from_index(0))],
        local_types: vec![f64_vt],
        array_param_types: vec![],
        local_arrays: vec![],
        ret_ty: Some(rig_vt),
        body: vec![CheckedStmt::Return(Some(ScalarExpr::RecordLit {
            record_id: rig_id,
            fields: vec![
                (
                    0,
                    ScalarExpr::F64Binary {
                        op: F64Op::Mul,
                        left: Box::new(ScalarExpr::Literal {
                            ty: f64_ty,
                            bits: 16.0f64.to_bits(),
                        }),
                        right: Box::new(ScalarExpr::Var {
                            var: s_local,
                            ty: f64_vt,
                        }),
                    },
                ),
                (
                    1,
                    ScalarExpr::F64Binary {
                        op: F64Op::Mul,
                        left: Box::new(ScalarExpr::Literal {
                            ty: f64_ty,
                            bits: 23.0f64.to_bits(),
                        }),
                        right: Box::new(ScalarExpr::Var {
                            var: s_local,
                            ty: f64_vt,
                        }),
                    },
                ),
            ],
        }))],
    };
    let rig_global = Var::Global(GlobalId::from_index(0));
    let checked = CheckedProgram {
        enums: vec![],
        records: vec![rec],
        global_types: vec![rig_vt],
        array_elem_types: vec![],
        funcs: vec![scale_rig],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![
            CheckedStmt::Bind(
                rig_global,
                ScalarExpr::Call {
                    func: FuncId::from_index(0),
                    ty: rig_vt,
                    args: vec![ArgExpr::Scalar(ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: 0.5f64.to_bits(),
                    })],
                },
            ),
            CheckedStmt::Print {
                ty: PrintableType::Scalar(f64_ty),
                value: ScalarExpr::F64Binary {
                    op: F64Op::Add,
                    left: Box::new(ScalarExpr::FieldGet {
                        record_id: rig_id,
                        base: Box::new(ScalarExpr::Var {
                            var: rig_global,
                            ty: rig_vt,
                        }),
                        field_index: 0,
                        field_ty: f64_vt,
                    }),
                    right: Box::new(ScalarExpr::FieldGet {
                        record_id: rig_id,
                        base: Box::new(ScalarExpr::Var {
                            var: rig_global,
                            ty: rig_vt,
                        }),
                        field_index: 1,
                        field_ty: f64_vt,
                    }),
                },
                newline: true,
            },
        ],
    };
    let lowered = run(&checked).unwrap();
    assert!(lowered.funcs.is_empty(), "builder should inline and prune");
    assert!(
        lowered.global_types.is_empty(),
        "baked rig globals should fold and prune"
    );
    let expected_bits = (16.0f64 * 0.5 + 23.0f64 * 0.5).to_bits();
    assert!(
        lowered
            .stmts
            .iter()
            .any(|s| matches!(s, Stmt::Def(_, Op::ConstBits(b)) if *b == expected_bits)),
        "expected baked sum {expected_bits:#x} in {:?}",
        lowered.stmts
    );
}

#[test]
fn does_not_fold_trapping_or_nan_ops() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let f64_ty = ScalarType::F64;
    let checked = CheckedProgram {
        enums: vec![],
        records: vec![],
        global_types: vec![],
        array_elem_types: vec![],
        funcs: vec![],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![
            CheckedStmt::Print {
                ty: PrintableType::Scalar(i64_ty),
                value: ScalarExpr::Binary {
                    op: BinOp::Add,
                    ty: IntegerType::I64,
                    left: Box::new(ScalarExpr::Literal {
                        ty: i64_ty,
                        bits: i64::MAX as u64,
                    }),
                    right: Box::new(ScalarExpr::Literal {
                        ty: i64_ty,
                        bits: 1,
                    }),
                },
                newline: true,
            },
            CheckedStmt::Print {
                ty: PrintableType::Scalar(f64_ty),
                value: ScalarExpr::F64Binary {
                    op: F64Op::Div,
                    left: Box::new(ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: 0.0f64.to_bits(),
                    }),
                    right: Box::new(ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: 0.0f64.to_bits(),
                    }),
                },
                newline: true,
            },
            CheckedStmt::Print {
                ty: PrintableType::Scalar(f64_ty),
                value: ScalarExpr::Sqrt(Box::new(ScalarExpr::Literal {
                    ty: f64_ty,
                    bits: (-1.0f64).to_bits(),
                })),
                newline: true,
            },
            CheckedStmt::Print {
                ty: PrintableType::Scalar(i64_ty),
                value: ScalarExpr::RoundToI64 {
                    rounding: Rounding::TiesToEven,
                    value: Box::new(ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: 1e30f64.to_bits(),
                    }),
                },
                newline: true,
            },
        ],
    };
    let lowered = run(&checked).unwrap();
    assert!(lowered
        .stmts
        .iter()
        .any(|s| matches!(s, Stmt::Def(_, Op::Binary { .. }))));
    assert!(lowered
        .stmts
        .iter()
        .any(|s| matches!(s, Stmt::Def(_, Op::F64Binary { .. }))));
    assert!(lowered
        .stmts
        .iter()
        .any(|s| matches!(s, Stmt::Def(_, Op::Sqrt(_)))));
    assert!(lowered
        .stmts
        .iter()
        .any(|s| matches!(s, Stmt::Def(_, Op::RoundToI64 { .. }))));
}

#[test]
fn does_not_fold_loop_mutated_var_to_initial_value() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let i64_vt = ValueType::Scalar(i64_ty);
    let g0 = Var::Global(GlobalId::from_index(0));
    let checked = CheckedProgram {
        enums: vec![],
        records: vec![],
        global_types: vec![i64_vt],
        array_elem_types: vec![],
        funcs: vec![],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![
            CheckedStmt::Bind(g0, ScalarExpr::Literal { ty: i64_ty, bits: 0 }),
            CheckedStmt::While {
                cond: BoolExpr::Compare {
                    rel: Relation::Less,
                    ty: i64_vt,
                    left: Box::new(ScalarExpr::Var { var: g0, ty: i64_vt }),
                    right: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 3 }),
                },
                body: vec![
                    CheckedStmt::Print {
                        ty: PrintableType::Scalar(i64_ty),
                        value: ScalarExpr::Var { var: g0, ty: i64_vt },
                        newline: true,
                    },
                    CheckedStmt::Assign(
                        g0,
                        ScalarExpr::Binary {
                            op: BinOp::Add,
                            ty: IntegerType::I64,
                            left: Box::new(ScalarExpr::Var { var: g0, ty: i64_vt }),
                            right: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 1 }),
                        },
                    ),
                ],
            },
        ],
    };
    let lowered = run(&checked).unwrap();
    assert_eq!(lowered.global_types, vec![i64_ty]);
    let Stmt::While { cond_stmts, .. } = &lowered.stmts[2] else {
        panic!("expected While in {:?}", lowered.stmts);
    };
    assert!(cond_stmts
        .iter()
        .any(|s| matches!(s, Stmt::Def(_, Op::LoadVar(Var::Global(_))))));
}

#[test]
fn splices_const_if_stmt_truncates_after_return_and_preserves_f64_boundaries() {
    let f64_ty = ScalarType::F64;
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let f64_vt = ValueType::Scalar(f64_ty);
    let i64_vt = ValueType::Scalar(i64_ty);

    // Function with constant `if (1 == 1) { return -0.0.sqrt(); } else { ... } return 9.0;`
    // -> spliced to single `ConstBits(-0.0)` return; trailing dead `return 9.0` truncated.
    let f = kava_check::FuncDef {
        params: vec![ParamSlot::Scalar(LocalId::from_index(0))],
        local_types: vec![i64_vt],
        array_param_types: vec![],
        local_arrays: vec![],
        ret_ty: Some(f64_vt),
        body: vec![
            CheckedStmt::If {
                cond: BoolExpr::Compare {
                    rel: Relation::Equal,
                    ty: i64_vt,
                    left: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 1 }),
                    right: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 1 }),
                },
                then_body: vec![CheckedStmt::Return(Some(ScalarExpr::Sqrt(Box::new(
                    ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: (-0.0f64).to_bits(),
                    },
                ))))],
                else_body: vec![CheckedStmt::Return(Some(ScalarExpr::Literal {
                    ty: f64_ty,
                    bits: 1.0f64.to_bits(),
                }))],
            },
            CheckedStmt::Return(Some(ScalarExpr::Literal {
                ty: f64_ty,
                bits: 9.0f64.to_bits(),
            })),
        ],
    };
    let g0 = Var::Global(GlobalId::from_index(0));
    let checked = CheckedProgram {
        enums: vec![],
        records: vec![],
        global_types: vec![i64_vt],
        array_elem_types: vec![],
        funcs: vec![f],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![
            CheckedStmt::Bind(g0, ScalarExpr::Literal { ty: i64_ty, bits: 0 }),
            // Loop forces `f` to stay live (not inlined into main prefix) so we inspect `f.body`.
            CheckedStmt::While {
                cond: BoolExpr::Compare {
                    rel: Relation::Less,
                    ty: i64_vt,
                    left: Box::new(ScalarExpr::Var { var: g0, ty: i64_vt }),
                    right: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 1 }),
                },
                body: vec![
                    CheckedStmt::Print {
                        ty: PrintableType::Scalar(f64_ty),
                        value: ScalarExpr::Call {
                            func: FuncId::from_index(0),
                            ty: f64_vt,
                            args: vec![ArgExpr::Scalar(ScalarExpr::Var {
                                var: g0,
                                ty: i64_vt,
                            })],
                        },
                        newline: true,
                    },
                    CheckedStmt::Assign(
                        g0,
                        ScalarExpr::Binary {
                            op: BinOp::Add,
                            ty: IntegerType::I64,
                            left: Box::new(ScalarExpr::Var { var: g0, ty: i64_vt }),
                            right: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 1 }),
                        },
                    ),
                ],
            },
            // RoundToI64 boundary: `I64_MIN_F64` folds cleanly; `I64_UPPER_F64` does NOT fold.
            CheckedStmt::Print {
                ty: PrintableType::Scalar(i64_ty),
                value: ScalarExpr::RoundToI64 {
                    rounding: Rounding::TowardZero,
                    value: Box::new(ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: kava_vocab::I64_MIN_F64.to_bits(),
                    }),
                },
                newline: true,
            },
            CheckedStmt::Print {
                ty: PrintableType::Scalar(i64_ty),
                value: ScalarExpr::RoundToI64 {
                    rounding: Rounding::TowardZero,
                    value: Box::new(ScalarExpr::Literal {
                        ty: f64_ty,
                        bits: kava_vocab::I64_UPPER_F64.to_bits(),
                    }),
                },
                newline: true,
            },
        ],
    };
    let lowered = run(&checked).unwrap();
    // `f` body should have no IfStmt and exactly 2 stmts: Def(v0, ConstBits(-0.0)), Return([v0]).
    assert_eq!(lowered.funcs.len(), 1);
    assert_eq!(lowered.funcs[0].body.len(), 2);
    assert_eq!(
        lowered.funcs[0].body[0],
        Stmt::Def(ValueId::from_index(0), Op::ConstBits((-0.0f64).to_bits()))
    );
    // I64_MIN_F64 folded to i64::MIN; I64_UPPER_F64 stayed Op::RoundToI64 (for Trap::NoI64).
    assert!(lowered
        .stmts
        .iter()
        .any(|s| matches!(s, Stmt::Def(_, Op::ConstBits(b)) if *b == (i64::MIN as u64))));
    assert!(lowered
        .stmts
        .iter()
        .any(|s| matches!(s, Stmt::Def(_, Op::RoundToI64 { .. }))));
}
