use crate::arrays::optimize_fixed_arrays;
use crate::{
    ArrayGlobalId, ArrayRef, BoundsCheck, LocalId, LowerFunc, LowerProgram, Op, OverflowCheck,
    Stmt, ValueId, Var,
};
use kava_vocab::{BinOp, F64Op, Id, IntegerType, ScalarType};

#[test]
fn forwards_fixed_scratch_stores_and_drops_dead_writes() {
    let scratch = ArrayGlobalId::from_index(0);
    let f64_ty = ScalarType::F64;
    let i64_ty = ScalarType::Int(IntegerType::I64);
    let v0 = ValueId::from_index(0);
    let v1 = ValueId::from_index(1);
    let v2 = ValueId::from_index(2);
    let v3 = ValueId::from_index(3);
    let v4 = ValueId::from_index(4);
    let v5 = ValueId::from_index(5);
    let v6 = ValueId::from_index(6);

    // func 0: scratch[0] = x; scratch[0 + 1] = x; return scratch[0] + scratch[1];
    let x_local = LocalId::from_index(0);
    let f0 = LowerFunc {
        params: vec![crate::LowerParam::Scalar(x_local)],
        local_types: vec![f64_ty],
        array_param_count: 0,
        ret_tys: vec![f64_ty],
        value_types: vec![f64_ty, i64_ty, i64_ty, i64_ty, f64_ty, f64_ty, f64_ty],
        slot_local_words: kava_vocab::PrimaryMap::new(),
        slot_param_words: kava_vocab::PrimaryMap::new(),
        slot_array_param_layouts: kava_vocab::PrimaryMap::new(),
        ret_slot_words: None,
        body: vec![
            Stmt::Def(v0, Op::LoadVar(Var::Local(x_local))),
            Stmt::Def(v1, Op::ConstBits(0)),
            Stmt::ArraySet {
                array: ArrayRef::Global(scratch),
                elem_ty: f64_ty,
                index: v1,
                value: v0,
                bounds: BoundsCheck::Checked,
            },
            Stmt::Def(v2, Op::ConstBits(1)),
            Stmt::Def(
                v3,
                Op::Binary {
                    op: BinOp::Add,
                    ty: IntegerType::I64,
                    left: v1,
                    right: v2,
                    overflow: OverflowCheck::Checked,
                },
            ),
            Stmt::ArraySet {
                array: ArrayRef::Global(scratch),
                elem_ty: f64_ty,
                index: v3,
                value: v0,
                bounds: BoundsCheck::Checked,
            },
            Stmt::Def(
                v4,
                Op::ArrayGet {
                    array: ArrayRef::Global(scratch),
                    elem_ty: f64_ty,
                    index: v1,
                    bounds: BoundsCheck::Checked,
                },
            ),
            Stmt::Def(
                v5,
                Op::ArrayGet {
                    array: ArrayRef::Global(scratch),
                    elem_ty: f64_ty,
                    index: v2,
                    bounds: BoundsCheck::Checked,
                },
            ),
            Stmt::Def(
                v6,
                Op::F64Binary {
                    op: F64Op::Add,
                    left: v4,
                    right: v5,
                },
            ),
            Stmt::Return(vec![v6]),
        ],
    };
    let m0 = ValueId::from_index(0);
    let mut prog = LowerProgram {
        enum_tables: vec![],
        strings: vec![],
        global_types: vec![],
        array_count: 1,
        slot_global_words: kava_vocab::PrimaryMap::new(),
        slot_array_layouts: kava_vocab::PrimaryMap::new(),
        funcs: vec![f0],
        exports: vec![],
        main_value_types: vec![f64_ty],
        stmts: vec![
            Stmt::Def(m0, Op::ConstBits(0)),
            Stmt::InitArray {
                id: scratch,
                elem_ty: f64_ty,
                elements: vec![m0, m0],
            },
        ],
    };
    optimize_fixed_arrays(&mut prog);
    // Both ArrayGets forwarded to v0, and both write-only ArraySets dropped!
    assert!(prog.funcs[0]
        .body
        .iter()
        .all(|s| !matches!(s, Stmt::ArraySet { .. } | Stmt::Def(_, Op::ArrayGet { .. }))));
    assert!(prog.funcs[0].body.iter().any(|s| matches!(
        s,
        Stmt::Def(
            v,
            Op::F64Binary {
                op: F64Op::Add,
                left,
                right,
            }
        ) if *v == v6 && *left == v0 && *right == v0
    )));
}
