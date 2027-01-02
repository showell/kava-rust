use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::facts::{analyze_loop, analyze_program, RangeBound};
use crate::{
    ArrayGlobalId, ArrayParamId, ArrayRef, BoundsCheck, Cond, FuncId, LocalId, LoopArrayUse,
    LoopBoundGuard, LoopFacts, LoopGuard, LowerFunc, LowerParam, LowerProgram, Op, Stmt, ValueId,
    Var,
};

#[test]
fn summarizes_loop_array_stability_and_bound_guard() {
    let a = ArrayRef::Param(ArrayParamId::from_index(0));
    let b = ArrayRef::Param(ArrayParamId::from_index(1));
    let i_var = Var::Local(LocalId::from_index(0));
    let idx = ValueId::from_index(0);
    let stable_body = vec![
        Stmt::Def(idx, Op::LoadVar(i_var)),
        Stmt::Def(
            ValueId::from_index(1),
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
    let rb = Some(RangeBound {
        index: i_var,
        limit: a,
    });
    let facts = analyze_loop(&[], &stable_body, rb);
    assert!(facts.pure_body);
    assert_eq!(
        facts.stable_arrays,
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
    assert_eq!(
        facts.guard,
        Some(LoopGuard::ArrayLen(LoopBoundGuard {
            index: i_var,
            limit: a,
            guarded_arrays: vec![b],
        }))
    );

    let push_body = vec![Stmt::ArrayPush {
        array: a,
        elem_ty: ScalarType::Int(IntegerType::U32),
        value: idx,
    }];
    let push_facts = analyze_loop(&[], &push_body, rb);
    assert!(push_facts.stable_arrays.is_empty());
    assert!(!push_facts.pure_body);
    assert!(push_facts.guard.is_none());
}

#[test]
fn preserves_loop_bounds_across_non_shrinking_calls_and_invalidates_across_shrinking_calls() {
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let arr = ArrayRef::Global(ArrayGlobalId::from_index(0));

    // func#0: pure helper (does not shrink arrays)
    let pure_fn = LowerFunc {
        params: vec![],
        local_types: vec![],
        array_param_count: 0,
        ret_tys: vec![],
        value_types: vec![],
        slot_local_words: PrimaryMap::new(),
        slot_param_words: PrimaryMap::new(),
        slot_array_param_layouts: PrimaryMap::new(),
        ret_slot_words: None,
        body: vec![],
    };
    // func#1: shrinking helper (calls ArrayPop)
    let shrink_fn = LowerFunc {
        params: vec![],
        local_types: vec![],
        array_param_count: 0,
        ret_tys: vec![],
        value_types: vec![],
        slot_local_words: PrimaryMap::new(),
        slot_param_words: PrimaryMap::new(),
        slot_array_param_layouts: PrimaryMap::new(),
        ret_slot_words: None,
        body: vec![Stmt::ArrayPop {
            array: arr,
            elem_ty: i64_ty,
            bounds: BoundsCheck::Checked,
        }],
    };
    // func#2: transitively shrinking helper (calls func#1)
    let trans_shrink_fn = LowerFunc {
        params: vec![],
        local_types: vec![],
        array_param_count: 0,
        ret_tys: vec![],
        value_types: vec![],
        slot_local_words: PrimaryMap::new(),
        slot_param_words: PrimaryMap::new(),
        slot_array_param_layouts: PrimaryMap::new(),
        ret_slot_words: None,
        body: vec![Stmt::CallVoid {
            func: FuncId::from_index(1),
            args: vec![],
        }],
    };

    let make_loop_fn = |callee: FuncId| -> LowerFunc {
        let i_var = Var::Local(LocalId::from_index(0));
        let end_var = Var::Local(LocalId::from_index(1));
        LowerFunc {
            params: vec![LowerParam::Scalar(LocalId::from_index(0))],
            local_types: vec![i64_ty, i64_ty],
            array_param_count: 0,
            ret_tys: vec![],
            value_types: vec![i64_ty; 9],
            slot_local_words: PrimaryMap::new(),
            slot_param_words: PrimaryMap::new(),
            slot_array_param_layouts: PrimaryMap::new(),
            ret_slot_words: None,
            body: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(0)),
                Stmt::StoreVar(i_var, ValueId::from_index(0)),
                Stmt::Def(ValueId::from_index(1), Op::ArrayLen(arr)),
                Stmt::StoreVar(end_var, ValueId::from_index(1)),
                Stmt::While {
                    cond_stmts: vec![
                        Stmt::Def(ValueId::from_index(2), Op::LoadVar(i_var)),
                        Stmt::Def(ValueId::from_index(3), Op::LoadVar(end_var)),
                    ],
                    cond: Cond::Compare {
                        rel: Relation::Less,
                        ty: i64_ty,
                        left: ValueId::from_index(2),
                        right: ValueId::from_index(3),
                    },
                    body: vec![
                        Stmt::CallVoid {
                            func: callee,
                            args: vec![],
                        },
                        Stmt::Def(ValueId::from_index(4), Op::LoadVar(i_var)),
                        Stmt::Def(
                            ValueId::from_index(5),
                            Op::ArrayGet {
                                array: arr,
                                elem_ty: i64_ty,
                                index: ValueId::from_index(4),
                                bounds: BoundsCheck::Checked,
                            },
                        ),
                        Stmt::Def(ValueId::from_index(6), Op::LoadVar(i_var)),
                        Stmt::Def(ValueId::from_index(7), Op::ConstBits(1)),
                        Stmt::Def(
                            ValueId::from_index(8),
                            Op::Binary {
                                op: BinOp::Add,
                                ty: IntegerType::I64,
                                left: ValueId::from_index(6),
                                right: ValueId::from_index(7),
                                overflow: crate::OverflowCheck::Proven,
                            },
                        ),
                        Stmt::StoreVar(i_var, ValueId::from_index(8)),
                    ],
                    facts: LoopFacts::empty(),
                },
            ],
        }
    };

    let mut prog = LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![],
        array_count: 1,
        slot_global_words: PrimaryMap::new(),
        slot_array_layouts: PrimaryMap::new(),
        funcs: vec![
            pure_fn,
            shrink_fn,
            trans_shrink_fn,
            make_loop_fn(FuncId::from_index(0)),
            make_loop_fn(FuncId::from_index(2)),
        ],
        exports: vec![],
        main_value_types: vec![],
        stmts: vec![],
    };
    analyze_program(&mut prog);

    let get_bounds = |fidx: usize| -> BoundsCheck {
        let Stmt::While { body, .. } = &prog.funcs[fidx].body[4] else {
            panic!("expected while");
        };
        let Stmt::Def(_, Op::ArrayGet { bounds, .. }) = body[2] else {
            panic!("expected ArrayGet");
        };
        bounds
    };
    assert_eq!(get_bounds(3), BoundsCheck::Proven);
    assert_eq!(get_bounds(4), BoundsCheck::Checked);
}
