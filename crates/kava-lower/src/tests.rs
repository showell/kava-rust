use super::*;
use kava_check::{ArgExpr, ArrayExpr, PrintableType, ScalarExpr, ValueType};
use kava_vocab::{BinOp, Id, IntegerType, Relation};

#[test]
fn lowers_void_return_and_statement_call() {
    let checked = CheckedProgram {
        enums: vec![],
        records: vec![],
        global_types: vec![],
        array_elem_types: vec![],
        funcs: vec![kava_check::FuncDef {
            params: vec![],
            local_types: vec![],
            array_param_types: vec![],
            local_arrays: vec![],
            ret_ty: None,
            body: vec![CheckedStmt::Return(None)],
        }],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![CheckedStmt::CallVoid {
            func: FuncId::from_index(0),
            args: vec![],
        }],
    };
    let lowered = run(&checked).unwrap();
    assert!(lowered.funcs[0].ret_tys.is_empty());
    assert!(matches!(lowered.stmts[0], Stmt::CallVoid { .. }));
}

#[test]
fn preserves_scalar_types_on_locals_values_and_globals() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let i64_vt = ValueType::Scalar(i64_ty);
    let g0 = Var::Global(GlobalId::from_index(0));
    let f = kava_check::FuncDef {
        params: vec![ParamSlot::Scalar(LocalId::from_index(0))],
        local_types: vec![ValueType::Scalar(ScalarType::F64)],
        array_param_types: vec![],
        local_arrays: vec![],
        ret_ty: Some(ValueType::Scalar(ScalarType::F64)),
        body: vec![CheckedStmt::Return(Some(ScalarExpr::F64Binary {
            op: kava_vocab::F64Op::Add,
            left: Box::new(ScalarExpr::Var {
                var: Var::Local(LocalId::from_index(0)),
                ty: ValueType::Scalar(ScalarType::F64),
            }),
            right: Box::new(ScalarExpr::Literal {
                ty: ScalarType::F64,
                bits: 1.0f64.to_bits(),
            }),
        }))],
    };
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
            CheckedStmt::While {
                cond: kava_check::BoolExpr::Compare {
                    rel: Relation::Less,
                    ty: i64_vt,
                    left: Box::new(ScalarExpr::Var { var: g0, ty: i64_vt }),
                    right: Box::new(ScalarExpr::Literal { ty: i64_ty, bits: 2 }),
                },
                body: vec![
                    CheckedStmt::Print {
                        ty: PrintableType::Scalar(ScalarType::F64),
                        value: ScalarExpr::Call {
                            func: FuncId::from_index(0),
                            ty: ValueType::Scalar(ScalarType::F64),
                            args: vec![ArgExpr::Scalar(ScalarExpr::ToF64 {
                                from: IntegerType::I64,
                                value: Box::new(ScalarExpr::Var { var: g0, ty: i64_vt }),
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
        ],
    };
    let lowered = run(&checked).unwrap();
    assert_eq!(lowered.global_types, vec![i64_ty]);
    assert_eq!(lowered.funcs[0].local_types, vec![ScalarType::F64]);
    assert_eq!(lowered.funcs[0].value_types, vec![ScalarType::F64; 3]);
}

#[test]
fn proves_range_loop_bounds_and_step_overflow_in_lower() {
    let a = ArrayRef::Param(ArrayParamId::from_index(0));
    let b = ArrayRef::Param(ArrayParamId::from_index(1));
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let u32_ty = ScalarType::Int(IntegerType::U32);
    let i64_vt = ValueType::Scalar(i64_ty);
    let u32_vt = ValueType::Scalar(u32_ty);
    let i_var = Var::Local(LocalId::from_index(0));
    let j_var = Var::Local(LocalId::from_index(1));
    let k_var = Var::Local(LocalId::from_index(2));

    let func = kava_check::FuncDef {
        params: vec![
            ParamSlot::Array(ArrayParamId::from_index(0)),
            ParamSlot::Array(ArrayParamId::from_index(1)),
        ],
        local_types: vec![i64_vt; 3],
        array_param_types: vec![u32_vt, u32_vt],
        local_arrays: vec![],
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
                    elem_ty: u32_vt,
                    index: ScalarExpr::Var {
                        var: i_var,
                        ty: i64_vt,
                    },
                    value: ScalarExpr::ArrayGet {
                        array: b,
                        elem_ty: u32_vt,
                        index: Box::new(ScalarExpr::Var {
                            var: i_var,
                            ty: i64_vt,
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
                    elem_ty: u32_vt,
                    value: ScalarExpr::ArrayGet {
                        array: b,
                        elem_ty: u32_vt,
                        index: Box::new(ScalarExpr::Var {
                            var: j_var,
                            ty: i64_vt,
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
                    elem_ty: u32_vt,
                    index: ScalarExpr::Var {
                        var: k_var,
                        ty: i64_vt,
                    },
                    value: ScalarExpr::Literal { ty: u32_ty, bits: 0 },
                }],
            },
        ],
    };
    let checked = CheckedProgram {
        enums: vec![],
        records: vec![],
        global_types: vec![],
        array_elem_types: vec![u32_vt, u32_vt],
        funcs: vec![func],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![
            CheckedStmt::InitArray {
                id: ArrayGlobalId::from_index(0),
                elem_ty: u32_vt,
                elements: vec![],
            },
            CheckedStmt::InitArray {
                id: ArrayGlobalId::from_index(1),
                elem_ty: u32_vt,
                elements: vec![],
            },
            CheckedStmt::CallVoid {
                func: FuncId::from_index(0),
                args: vec![
                    ArgExpr::Array(ArrayExpr::Ref(ArrayRef::Global(ArrayGlobalId::from_index(0)))),
                    ArgExpr::Array(ArrayExpr::Ref(ArrayRef::Global(ArrayGlobalId::from_index(1)))),
                ],
            },
        ],
    };
    let lowered = run(&checked).unwrap();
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

#[test]
fn proves_bounds_after_const_global_folding_and_inlining() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let u32_ty = ScalarType::Int(IntegerType::U32);
    let i64_vt = ValueType::Scalar(i64_ty);
    let u32_vt = ValueType::Scalar(u32_ty);
    let start_global = Var::Global(GlobalId::from_index(0));
    let arr_param = ArrayRef::Param(ArrayParamId::from_index(0));
    let helper_idx = Var::Local(LocalId::from_index(0));
    let loop_i = Var::Local(LocalId::from_index(0));

    // function read_elem(xs: u32[], idx: i64): u32 { return xs[idx]; }
    let helper = kava_check::FuncDef {
        params: vec![
            ParamSlot::Array(ArrayParamId::from_index(0)),
            ParamSlot::Scalar(LocalId::from_index(0)),
        ],
        local_types: vec![i64_vt],
        array_param_types: vec![u32_vt],
        local_arrays: vec![],
        ret_ty: Some(u32_vt),
        body: vec![CheckedStmt::Return(Some(ScalarExpr::ArrayGet {
            array: arr_param,
            elem_ty: u32_vt,
            index: Box::new(ScalarExpr::Var {
                var: helper_idx,
                ty: i64_vt,
            }),
        }))],
    };

    // const START: i64 = 0;
    // function copy_self(xs: u32[]): void {
    //   for (const i of range(START, xs.length)) { xs[i] = read_elem(xs, i); }
    // }
    let caller = kava_check::FuncDef {
        params: vec![ParamSlot::Array(ArrayParamId::from_index(0))],
        local_types: vec![i64_vt],
        array_param_types: vec![u32_vt],
        local_arrays: vec![],
        ret_ty: None,
        body: vec![CheckedStmt::ForRange {
            index: loop_i,
            ty: IntegerType::I64,
            lo: ScalarExpr::Var {
                var: start_global,
                ty: i64_vt,
            },
            hi: ScalarExpr::ArrayLen { array: arr_param },
            body: vec![CheckedStmt::ArraySet {
                array: arr_param,
                elem_ty: u32_vt,
                index: ScalarExpr::Var {
                    var: loop_i,
                    ty: i64_vt,
                },
                value: ScalarExpr::Call {
                    func: FuncId::from_index(0),
                    ty: u32_vt,
                    args: vec![
                        ArgExpr::Array(ArrayExpr::Ref(arr_param)),
                        ArgExpr::Scalar(ScalarExpr::Var {
                            var: loop_i,
                            ty: i64_vt,
                        }),
                    ],
                },
            }],
        }],
    };

    let checked = CheckedProgram {
        enums: vec![],
        records: vec![],
        global_types: vec![i64_vt],
        array_elem_types: vec![u32_vt],
        funcs: vec![helper, caller],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![
            CheckedStmt::Bind(
                start_global,
                ScalarExpr::Literal { ty: i64_ty, bits: 0 },
            ),
            CheckedStmt::InitArray {
                id: ArrayGlobalId::from_index(0),
                elem_ty: u32_vt,
                elements: vec![],
            },
            CheckedStmt::CallVoid {
                func: FuncId::from_index(1),
                args: vec![ArgExpr::Array(ArrayExpr::Ref(ArrayRef::Global(
                    ArrayGlobalId::from_index(0),
                )))],
            },
        ],
    };

    let lowered = run(&checked).unwrap();
    // `helper` was inlined into `caller` and pruned, so `caller` is now `funcs[0]`.
    assert_eq!(lowered.funcs.len(), 1);
    let while_stmt = lowered.funcs[0]
        .body
        .iter()
        .find(|s| matches!(s, Stmt::While { .. }))
        .expect("expected lowered While");
    let Stmt::While { body, facts, .. } = while_stmt else {
        unreachable!()
    };
    assert!(facts.pure_body);
    assert!(body.iter().any(|s| matches!(
        s,
        Stmt::Def(_, Op::ArrayGet { array, bounds: BoundsCheck::Proven, .. })
            if *array == arr_param
    )));
    assert!(body.iter().any(|s| matches!(
        s,
        Stmt::ArraySet { array, bounds: BoundsCheck::Proven, .. }
            if *array == arr_param
    )));
}

#[test]
fn lowers_record_arrays_via_soa_with_field_projection_and_if_expr() {
    let vec2_id = kava_check::RecordId::from_index(0);
    let f64_ty = ScalarType::F64;
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let f64_vt = ValueType::Scalar(f64_ty);
    let i64_vt = ValueType::Scalar(i64_ty);
    let vec2_vt = ValueType::Record(vec2_id);

    let rec = RecordDef {
        name: "Vec2".to_owned(),
        fields: vec![
            kava_check::RecordField {
                name: "x".to_owned(),
                ty: f64_vt,
            },
            kava_check::RecordField {
                name: "y".to_owned(),
                ty: f64_vt,
            },
        ],
    };

    // function get_y(pts: Vec2[], i: i64): f64 { return pts[i].y; }
    let get_y = kava_check::FuncDef {
        params: vec![
            ParamSlot::Array(ArrayParamId::from_index(0)),
            ParamSlot::Scalar(LocalId::from_index(0)),
        ],
        local_types: vec![i64_vt],
        array_param_types: vec![vec2_vt],
        local_arrays: vec![],
        ret_ty: Some(f64_vt),
        body: vec![CheckedStmt::Return(Some(ScalarExpr::FieldGet {
            base: Box::new(ScalarExpr::ArrayGet {
                array: ArrayRef::Param(ArrayParamId::from_index(0)),
                elem_ty: vec2_vt,
                index: Box::new(ScalarExpr::Var {
                    var: Var::Local(LocalId::from_index(0)),
                    ty: i64_vt,
                }),
            }),
            record_id: vec2_id,
            field_index: 1,
            field_ty: f64_vt,
        }))],
    };

    // const a: Vec2[] = [Vec2 { x: 1.0, y: 2.0 }];
    // const b: Vec2[] = [Vec2 { x: 3.0, y: 4.0 }];
    // print_line(get_y(0 == 0 ? a : b, 0));
    let make_pt = |x: f64, y: f64| ScalarExpr::RecordLit {
        record_id: vec2_id,
        fields: vec![
            (
                0,
                ScalarExpr::Literal {
                    ty: f64_ty,
                    bits: x.to_bits(),
                },
            ),
            (
                1,
                ScalarExpr::Literal {
                    ty: f64_ty,
                    bits: y.to_bits(),
                },
            ),
        ],
    };
    let checked = CheckedProgram {
        enums: vec![],
        records: vec![rec],
        global_types: vec![],
        array_elem_types: vec![vec2_vt, vec2_vt],
        funcs: vec![get_y],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![
            CheckedStmt::InitArray {
                id: ArrayGlobalId::from_index(0),
                elem_ty: vec2_vt,
                elements: vec![make_pt(1.0, 2.0)],
            },
            CheckedStmt::InitArray {
                id: ArrayGlobalId::from_index(1),
                elem_ty: vec2_vt,
                elements: vec![make_pt(3.0, 4.0)],
            },
            CheckedStmt::Print {
                ty: PrintableType::Scalar(ScalarType::F64),
                value: ScalarExpr::Call {
                    func: FuncId::from_index(0),
                    ty: f64_vt,
                    args: vec![
                        ArgExpr::Array(ArrayExpr::If {
                            cond: kava_check::BoolExpr::Compare {
                                rel: Relation::Equal,
                                ty: i64_vt,
                                left: Box::new(ScalarExpr::ArrayLen {
                                    array: ArrayRef::Global(ArrayGlobalId::from_index(0)),
                                }),
                                right: Box::new(ScalarExpr::ArrayLen {
                                    array: ArrayRef::Global(ArrayGlobalId::from_index(1)),
                                }),
                            },
                            then_arr: Box::new(ArrayExpr::Ref(ArrayRef::Global(
                                ArrayGlobalId::from_index(0),
                            ))),
                            else_arr: Box::new(ArrayExpr::Ref(ArrayRef::Global(
                                ArrayGlobalId::from_index(1),
                            ))),
                        }),
                        ArgExpr::Scalar(ScalarExpr::Literal { ty: i64_ty, bits: 0 }),
                    ],
                },
                newline: true,
            },
        ],
    };

    let lowered = run(&checked).unwrap();
    assert_eq!(lowered.array_count, 4);
    assert_eq!(lowered.funcs[0].array_param_count, 2);
    assert_eq!(lowered.funcs[0].params.len(), 3);
    let mut array_gets = Vec::new();
    visit_stmts(&lowered.funcs[0].body, &mut |s| {
        if let Stmt::Def(_, Op::ArrayGet { array, bounds, .. }) = s {
            array_gets.push((*array, *bounds));
        }
    });
    assert_eq!(
        array_gets,
        vec![(
            ArrayRef::Param(ArrayParamId::from_index(1)),
            BoundsCheck::Checked
        )]
    );
    // Multi-column ArrayExpr::If lowers via IfStmt storing handles into temp vars
    assert!(lowered
        .stmts
        .iter()
        .any(|s| matches!(s, Stmt::IfStmt { .. })));
}

#[test]
fn lowers_payload_enum_with_slot_sharing_and_soa_array() {
    // enum Item { Empty, Num(u64), Text(string), Pair(f64, f64) }
    // Tag (u8) + 1 shared u64 slot (Num & Text share it!) + 2 f64 slots = 4 leaves total!
    let enum_id = kava_check::EnumId::from_index(0);
    let enum_vt = ValueType::Enum(enum_id);
    let u64_ty = ScalarType::Int(IntegerType::U64);
    let f64_ty = ScalarType::F64;
    let def = EnumDef {
        name: "Item".to_owned(),
        variants: vec![
            kava_check::EnumVariant {
                name: "Empty".to_owned(),
                fields: vec![],
            },
            kava_check::EnumVariant {
                name: "Num".to_owned(),
                fields: vec![ValueType::Scalar(u64_ty)],
            },
            kava_check::EnumVariant {
                name: "Text".to_owned(),
                fields: vec![ValueType::String],
            },
            kava_check::EnumVariant {
                name: "Pair".to_owned(),
                fields: vec![ValueType::Scalar(f64_ty), ValueType::Scalar(f64_ty)],
            },
        ],
    };
    let checked = CheckedProgram {
        enums: vec![def],
        records: vec![],
        global_types: vec![enum_vt],
        array_elem_types: vec![enum_vt],
        funcs: vec![],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![
            CheckedStmt::Bind(
                Var::Global(GlobalId::from_index(0)),
                ScalarExpr::EnumVariant {
                    enum_id,
                    tag: 2,
                    payload: vec![ScalarExpr::StringLiteral("ok".to_owned())],
                },
            ),
            CheckedStmt::InitArray {
                id: ArrayGlobalId::from_index(0),
                elem_ty: enum_vt,
                elements: vec![ScalarExpr::EnumVariant {
                    enum_id,
                    tag: 1,
                    payload: vec![ScalarExpr::Literal {
                        ty: u64_ty,
                        bits: 42,
                    }],
                }],
            },
            CheckedStmt::Assign(
                Var::Global(GlobalId::from_index(0)),
                ScalarExpr::ArrayGet {
                    array: ArrayRef::Global(ArrayGlobalId::from_index(0)),
                    elem_ty: enum_vt,
                    index: Box::new(ScalarExpr::Literal {
                        ty: ScalarType::Int(IntegerType::I64),
                        bits: 0,
                    }),
                },
            ),
            CheckedStmt::ArrayPush {
                array: ArrayRef::Global(ArrayGlobalId::from_index(0)),
                elem_ty: enum_vt,
                value: ScalarExpr::Var {
                    var: Var::Global(GlobalId::from_index(0)),
                    ty: enum_vt,
                },
            },
        ],
    };
    let lowered = run(&checked).unwrap();
    assert_eq!(
        lowered.global_types,
        vec![
            ScalarType::Int(IntegerType::U8),
            u64_ty,
            f64_ty,
            f64_ty,
        ]
    );
    assert_eq!(lowered.array_count, 4);
}

#[test]
fn lowers_256_variant_match_with_logarithmic_nesting_depth() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let i64_vt = ValueType::Scalar(i64_ty);
    let enum_id = kava_check::EnumId::from_index(0);
    let variants: Vec<kava_check::EnumVariant> = (0..256)
        .map(|i| kava_check::EnumVariant {
            name: format!("V{i}"),
            fields: vec![],
        })
        .collect();
    let arms: Vec<kava_check::MatchArm> = (0..256)
        .map(|i| kava_check::MatchArm {
            bindings: vec![],
            body: vec![CheckedStmt::Print {
                ty: PrintableType::Scalar(i64_ty),
                value: ScalarExpr::Literal {
                    ty: i64_ty,
                    bits: i as u64,
                },
                newline: true,
            }],
        })
        .collect();
    let eq_zero = kava_check::BoolExpr::Compare {
        rel: Relation::Equal,
        ty: i64_vt,
        left: Box::new(ScalarExpr::Literal {
            ty: i64_ty,
            bits: 0,
        }),
        right: Box::new(ScalarExpr::Literal {
            ty: i64_ty,
            bits: 0,
        }),
    };
    let checked = CheckedProgram {
        enums: vec![EnumDef {
            name: "Big".to_owned(),
            variants,
        }],
        records: vec![],
        global_types: vec![],
        array_elem_types: vec![],
        funcs: vec![],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![CheckedStmt::If {
            cond: eq_zero.clone(),
            then_body: vec![CheckedStmt::If {
                cond: eq_zero,
                then_body: vec![CheckedStmt::Match {
                    enum_id,
                    scrutinee: ScalarExpr::EnumVariant {
                        enum_id,
                        tag: 200,
                        payload: vec![],
                    },
                    arms,
                }],
                else_body: vec![],
            }],
            else_body: vec![],
        }],
    };
    // Must not panic verify's MAX_STMT_NESTING (256): binary dispatch tree has depth 8 (+ 2 outer ifs = 10).
    let lowered = run(&checked).unwrap();
    assert!(verify::verify(&lowered).is_ok());
}

#[test]
fn lowers_300_term_and_chain_with_flat_nesting_depth() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let i64_vt = ValueType::Scalar(i64_ty);
    let mut cond = kava_check::BoolExpr::Compare {
        rel: Relation::Equal,
        ty: i64_vt,
        left: Box::new(ScalarExpr::Literal {
            ty: i64_ty,
            bits: 1,
        }),
        right: Box::new(ScalarExpr::Literal {
            ty: i64_ty,
            bits: 1,
        }),
    };
    for _ in 1..300 {
        let next = kava_check::BoolExpr::Compare {
            rel: Relation::Equal,
            ty: i64_vt,
            left: Box::new(ScalarExpr::Literal {
                ty: i64_ty,
                bits: 1,
            }),
            right: Box::new(ScalarExpr::Literal {
                ty: i64_ty,
                bits: 1,
            }),
        };
        cond = kava_check::BoolExpr::And(Box::new(cond), Box::new(next));
    }
    let checked = CheckedProgram {
        enums: vec![],
        records: vec![],
        global_types: vec![],
        array_elem_types: vec![],
        funcs: vec![],
        exports: vec![],
        func_names: vec![],
        module_consts: vec![],
        stmts: vec![CheckedStmt::If {
            cond,
            then_body: vec![CheckedStmt::Print {
                ty: PrintableType::Scalar(i64_ty),
                value: ScalarExpr::Literal {
                    ty: i64_ty,
                    bits: 7,
                },
                newline: true,
            }],
            else_body: vec![],
        }],
    };
    let lowered = run(&checked).unwrap();
    assert!(verify::verify(&lowered).is_ok());
}
