use crate::verify::verify;
use crate::verify_soa::verify_soa_lockstep;
use crate::{
    ArrayGlobalId, ArrayParamId, ArrayRef, BoundsCheck, Cond, LowerArg, LowerParam, LowerProgram,
    Op, Stmt, ValueFmt, ValueId,
};
use kava_vocab::{Id, IntegerType, PrimaryMap, Relation, ScalarType, MAX_STMT_NESTING};

fn empty_program(main_value_types: Vec<ScalarType>, stmts: Vec<Stmt>) -> LowerProgram {
    LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![],
        array_count: 0,
        slot_global_words: PrimaryMap::new(),
        slot_array_layouts: PrimaryMap::new(),
        funcs: vec![],
        exports: vec![],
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
        slot_global_words: PrimaryMap::new(),
        slot_array_layouts: PrimaryMap::new(),
        funcs: vec![crate::LowerFunc {
            params: vec![LowerParam::Array(p0), LowerParam::Array(p1)],
            local_types: vec![],
            array_param_count: 2,
            ret_tys: vec![],
            value_types: vec![],
            slot_local_words: PrimaryMap::new(),
            slot_param_words: PrimaryMap::new(),
            slot_array_param_layouts: PrimaryMap::new(),
            ret_slot_words: None,
            body: vec![],
        }],
        main_value_types: vec![u64_ty, u64_ty],
        exports: vec![],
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
