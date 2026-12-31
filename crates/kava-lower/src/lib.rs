#![deny(dead_code, unused, unreachable_patterns)]

mod arrays;
mod facts;
mod fold;
mod inline;
mod ir;
mod range;
mod verify;

pub use facts::{LoopArrayUse, LoopBoundGuard, LoopConstGuard, LoopFacts, LoopGuard};
pub use ir::{
    BoundsCheck, Cond, LowerArg, LowerFunc, LowerProgram, Op, OverflowCheck, Stmt, ValueFmt,
    ValueId,
};
pub use verify::verify;
pub use kava_check::{
    ArrayGlobalId, ArrayParamId, ArrayRef, FuncId, GlobalId, LocalId, ParamSlot, Var,
};
use std::collections::BTreeMap;

use kava_check::{
    ArgExpr, ArrayExpr, BoolExpr, CheckedProgram, ScalarExpr, Stmt as CheckedStmt, ValueType,
};
use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation, ScalarType};

#[derive(Default)]
struct StringPool {
    strings: Vec<String>,
    intern: BTreeMap<String, u32>,
}

impl StringPool {
    fn intern(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.intern.get(s) {
            return id;
        }
        let id = u32::try_from(self.strings.len()).expect("string count fits u32");
        self.strings.push(s.to_owned());
        self.intern.insert(s.to_owned(), id);
        id
    }
}

fn lower_value_type(ty: ValueType) -> ScalarType {
    match ty {
        ValueType::Scalar(s) => s,
        ValueType::Enum(_) => ScalarType::Int(IntegerType::U8),
        ValueType::String => ScalarType::Int(IntegerType::U64),
    }
}

fn lower_value_fmt(ty: ValueType) -> ValueFmt {
    match ty {
        ValueType::Scalar(s) => ValueFmt::Scalar(s),
        ValueType::Enum(id) => ValueFmt::Enum(u32::try_from(id.index()).expect("enum id fits u32")),
        ValueType::String => ValueFmt::String,
    }
}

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

fn lower_bool_val(
    cond: &BoolExpr,
    strings: &mut StringPool,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    let u8_ty = ScalarType::Int(IntegerType::U8);
    match cond {
        BoolExpr::Compare { .. } => {
            let c = lower_cond(cond, strings, values, out);
            let one = values.push(u8_ty);
            let zero = values.push(u8_ty);
            let dst = values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                then_result: one,
                else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                else_result: zero,
                dst,
            });
            dst
        }
        BoolExpr::Not(inner) => {
            let c = lower_cond(inner, strings, values, out);
            let zero = values.push(u8_ty);
            let one = values.push(u8_ty);
            let dst = values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                then_result: zero,
                else_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                else_result: one,
                dst,
            });
            dst
        }
        BoolExpr::And(lhs, rhs) => {
            let c = lower_cond(lhs, strings, values, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_bool_val(rhs, strings, values, &mut then_stmts);
            let zero = values.push(u8_ty);
            let dst = values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts,
                then_result,
                else_stmts: vec![Stmt::Def(zero, Op::ConstBits(0))],
                else_result: zero,
                dst,
            });
            dst
        }
        BoolExpr::Or(lhs, rhs) => {
            let c = lower_cond(lhs, strings, values, out);
            let one = values.push(u8_ty);
            let mut else_stmts = Vec::new();
            let else_result = lower_bool_val(rhs, strings, values, &mut else_stmts);
            let dst = values.push(u8_ty);
            out.push(Stmt::IfElse {
                cond: c,
                then_stmts: vec![Stmt::Def(one, Op::ConstBits(1))],
                then_result: one,
                else_stmts,
                else_result,
                dst,
            });
            dst
        }
    }
}

fn lower_cond(
    cond: &BoolExpr,
    strings: &mut StringPool,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> Cond {
    match cond {
        BoolExpr::Compare {
            rel,
            ty: ValueType::String,
            left,
            right,
        } => Cond::StringEq {
            equal: *rel == Relation::Equal,
            left: lower_val(left, strings, values, out),
            right: lower_val(right, strings, values, out),
        },
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => Cond::Compare {
            rel: *rel,
            ty: lower_value_type(*ty),
            left: lower_val(left, strings, values, out),
            right: lower_val(right, strings, values, out),
        },
        BoolExpr::Not(inner) => match inner.as_ref() {
            BoolExpr::Compare {
                rel,
                ty: ValueType::String,
                left,
                right,
            } => Cond::StringEq {
                equal: *rel == Relation::NotEqual,
                left: lower_val(left, strings, values, out),
                right: lower_val(right, strings, values, out),
            },
            BoolExpr::Compare {
                rel,
                ty,
                left,
                right,
            } if !lower_value_type(*ty).is_f64() => Cond::Compare {
                rel: rel.invert(),
                ty: lower_value_type(*ty),
                left: lower_val(left, strings, values, out),
                right: lower_val(right, strings, values, out),
            },
            _ => {
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let val = lower_bool_val(inner, strings, values, out);
                let zero = values.push(u8_ty);
                out.push(Stmt::Def(zero, Op::ConstBits(0)));
                Cond::Compare {
                    rel: Relation::Equal,
                    ty: u8_ty,
                    left: val,
                    right: zero,
                }
            }
        },
        BoolExpr::And(_, _) | BoolExpr::Or(_, _) => {
            let u8_ty = ScalarType::Int(IntegerType::U8);
            let val = lower_bool_val(cond, strings, values, out);
            let zero = values.push(u8_ty);
            out.push(Stmt::Def(zero, Op::ConstBits(0)));
            Cond::Compare {
                rel: Relation::NotEqual,
                ty: u8_ty,
                left: val,
                right: zero,
            }
        }
    }
}

fn lower_array_expr(
    expr: &ArrayExpr,
    strings: &mut StringPool,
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
            let lowered_cond = lower_cond(cond, strings, values, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_array_expr(then_arr, strings, values, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_array_expr(else_arr, strings, values, &mut else_stmts);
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
    strings: &mut StringPool,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> Vec<LowerArg> {
    args.iter()
        .map(|arg| match arg {
            ArgExpr::Scalar(expr) => LowerArg::Scalar(lower_val(expr, strings, values, out)),
            ArgExpr::Array(arr_expr) => {
                LowerArg::ArrayHandle(lower_array_expr(arr_expr, strings, values, out))
            }
        })
        .collect()
}

fn lower_val(
    expr: &ScalarExpr,
    strings: &mut StringPool,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) -> ValueId {
    match expr {
        ScalarExpr::Literal { ty, bits } => {
            let id = values.push(*ty);
            out.push(Stmt::Def(id, Op::ConstBits(*bits)));
            id
        }
        ScalarExpr::EnumVariant { tag, .. } => {
            let id = values.push(ScalarType::Int(IntegerType::U8));
            out.push(Stmt::Def(id, Op::ConstBits(u64::from(*tag))));
            id
        }
        ScalarExpr::StringLiteral(s) => {
            let idx = strings.intern(s);
            let id = values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(id, Op::ConstString(idx)));
            id
        }
        ScalarExpr::Var { var, ty } => {
            let id = values.push(lower_value_type(*ty));
            out.push(Stmt::Def(id, Op::LoadVar(*var)));
            id
        }
        ScalarExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            let l = lower_val(left, strings, values, out);
            let r = lower_val(right, strings, values, out);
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
            let l = lower_val(left, strings, values, out);
            let r = lower_val(right, strings, values, out);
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
            let v = lower_val(inner, strings, values, out);
            let id = values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::F64Negate(v)));
            id
        }
        ScalarExpr::Sqrt(inner) => {
            let v = lower_val(inner, strings, values, out);
            let id = values.push(ScalarType::F64);
            out.push(Stmt::Def(id, Op::Sqrt(v)));
            id
        }
        ScalarExpr::ToF64 { from, value } => {
            let v = lower_val(value, strings, values, out);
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
            let v = lower_val(value, strings, values, out);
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
        ScalarExpr::Widen { to: _, value } => lower_val(value, strings, values, out),
        ScalarExpr::ArrayGet {
            array,
            elem_ty,
            index,
        } => {
            let elem_ty = lower_value_type(*elem_ty);
            let idx = lower_val(index, strings, values, out);
            let id = values.push(elem_ty);
            out.push(Stmt::Def(
                id,
                Op::ArrayGet {
                    array: *array,
                    elem_ty,
                    index: idx,
                    bounds: BoundsCheck::Checked,
                },
            ));
            id
        }
        ScalarExpr::ArrayLen { array } => {
            let id = values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(id, Op::ArrayLen(*array)));
            id
        }
        ScalarExpr::StringConcat { left, right } => {
            let l = lower_val(left, strings, values, out);
            let r = lower_val(right, strings, values, out);
            let id = values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(id, Op::StringConcat { left: l, right: r }));
            id
        }
        ScalarExpr::StringLen(inner) => {
            let s = lower_val(inner, strings, values, out);
            let id = values.push(ScalarType::Int(IntegerType::I64));
            out.push(Stmt::Def(id, Op::StringLen(s)));
            id
        }
        ScalarExpr::ToString { ty, value } => {
            let v = lower_val(value, strings, values, out);
            let id = values.push(ScalarType::Int(IntegerType::U64));
            out.push(Stmt::Def(
                id,
                Op::ToString {
                    fmt: lower_value_fmt(*ty),
                    value: v,
                },
            ));
            id
        }
        ScalarExpr::If {
            ty,
            cond,
            then_expr,
            else_expr,
        } => {
            let lowered_cond = lower_cond(cond, strings, values, out);
            let mut then_stmts = Vec::new();
            let then_result = lower_val(then_expr, strings, values, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_val(else_expr, strings, values, &mut else_stmts);
            let dst = values.push(lower_value_type(*ty));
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
            let lowered_args = lower_args(args, strings, values, out);
            let id = values.push(lower_value_type(*ty));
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
    strings: &mut StringPool,
    frame: &mut VarFrame<'_>,
    values: &mut PrimaryMap<ValueId, ScalarType>,
    out: &mut Vec<Stmt>,
) {
    for stmt in stmts_in {
        match stmt {
            CheckedStmt::Bind(var, expr) | CheckedStmt::Assign(var, expr) => {
                let value = lower_val(expr, strings, values, out);
                out.push(Stmt::StoreVar(*var, value));
            }
            CheckedStmt::InitArray {
                id,
                elem_ty,
                elements,
            } => {
                let elems: Vec<ValueId> = elements
                    .iter()
                    .map(|e| lower_val(e, strings, values, out))
                    .collect();
                out.push(Stmt::InitArray {
                    id: *id,
                    elem_ty: lower_value_type(*elem_ty),
                    elements: elems,
                });
            }
            CheckedStmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
            } => {
                let idx = lower_val(index, strings, values, out);
                let val = lower_val(value, strings, values, out);
                out.push(Stmt::ArraySet {
                    array: *array,
                    elem_ty: lower_value_type(*elem_ty),
                    index: idx,
                    value: val,
                    bounds: BoundsCheck::Checked,
                });
            }
            CheckedStmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                let val = lower_val(value, strings, values, out);
                out.push(Stmt::ArrayPush {
                    array: *array,
                    elem_ty: lower_value_type(*elem_ty),
                    value: val,
                });
            }
            CheckedStmt::While { cond, body } => {
                let mut cond_stmts = Vec::new();
                let lowered_cond = lower_cond(cond, strings, values, &mut cond_stmts);
                let mut lowered_body = Vec::new();
                lower_stmts(body, strings, frame, values, &mut lowered_body);
                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    facts: LoopFacts::empty(),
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
                let lo_val = lower_val(lo, strings, values, out);
                out.push(Stmt::StoreVar(*index, lo_val));
                let hi_val = lower_val(hi, strings, values, out);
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
                lower_stmts(body, strings, frame, values, &mut lowered_body);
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

                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                    facts: LoopFacts::empty(),
                });
            }
            CheckedStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let lowered_cond = lower_cond(cond, strings, values, out);
                let mut then_stmts = Vec::new();
                lower_stmts(then_body, strings, frame, values, &mut then_stmts);
                let mut else_stmts = Vec::new();
                lower_stmts(else_body, strings, frame, values, &mut else_stmts);
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
                });
            }
            CheckedStmt::Match {
                enum_id: _,
                scrutinee,
                arms,
            } => {
                let scrut_val = lower_val(scrutinee, strings, values, out);
                let u8_ty = ScalarType::Int(IntegerType::U8);
                let mut lowered_arms: Vec<Vec<Stmt>> = Vec::with_capacity(arms.len());
                for arm in arms {
                    let mut body = Vec::new();
                    lower_stmts(arm, strings, frame, values, &mut body);
                    lowered_arms.push(body);
                }
                if lowered_arms.len() == 1 {
                    out.append(&mut lowered_arms[0]);
                } else {
                    let mut cur_else = lowered_arms.pop().expect("non-empty match");
                    for (tag, arm_body) in lowered_arms.into_iter().enumerate().rev() {
                        let tag_val = values.push(u8_ty);
                        let check_stmt = Stmt::Def(tag_val, Op::ConstBits(tag as u64));
                        let if_stmt = Stmt::IfStmt {
                            cond: Cond::Compare {
                                rel: Relation::Equal,
                                ty: u8_ty,
                                left: scrut_val,
                                right: tag_val,
                            },
                            then_stmts: arm_body,
                            else_stmts: cur_else,
                        };
                        cur_else = vec![check_stmt, if_stmt];
                    }
                    out.extend(cur_else);
                }
            }
            CheckedStmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                let l = lower_val(left, strings, values, out);
                let r = lower_val(right, strings, values, out);
                out.push(Stmt::Expect {
                    rel: *rel,
                    fmt: lower_value_fmt(*ty),
                    left: l,
                    right: r,
                    line: *line,
                    column: *column,
                });
            }
            CheckedStmt::Return(expr) => {
                let val = expr.as_ref().map(|e| lower_val(e, strings, values, out));
                out.push(Stmt::Return(val));
            }
            CheckedStmt::CallVoid { func, args } => {
                let lowered_args = lower_args(args, strings, values, out);
                out.push(Stmt::CallVoid {
                    func: *func,
                    args: lowered_args,
                });
            }
            CheckedStmt::Print { value, newline } => {
                let fmt = lower_value_fmt(value.ty());
                let lowered_val = lower_val(value, strings, values, out);
                out.push(Stmt::Print {
                    fmt,
                    value: lowered_val,
                    newline: *newline,
                });
            }
            CheckedStmt::Line { x1, y1, x2, y2 } => {
                let x1 = lower_val(x1, strings, values, out);
                let y1 = lower_val(y1, strings, values, out);
                let x2 = lower_val(x2, strings, values, out);
                let y2 = lower_val(y2, strings, values, out);
                out.push(Stmt::Line { x1, y1, x2, y2 });
            }
            CheckedStmt::Background { color } => {
                let color = lower_val(color, strings, values, out);
                out.push(Stmt::Background { color });
            }
            CheckedStmt::Stroke { color, width } => {
                let color = lower_val(color, strings, values, out);
                let width = lower_val(width, strings, values, out);
                out.push(Stmt::Stroke { color, width });
            }
        }
    }
}

pub fn run(program: &CheckedProgram) -> LowerProgram {
    let enum_tables: Vec<Vec<String>> = program
        .enums
        .iter()
        .map(|def| {
            def.variants
                .iter()
                .map(|v| format!("{}.{v}", def.name))
                .collect()
        })
        .collect();
    let mut strings = StringPool::default();
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let mut local_types: Vec<ScalarType> =
            func.local_types.iter().copied().map(lower_value_type).collect();
        let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
        let mut body = Vec::new();
        lower_stmts(
            &func.body,
            &mut strings,
            &mut VarFrame::Local(&mut local_types),
            &mut values,
            &mut body,
        );
        funcs.push(LowerFunc {
            params: func.params.clone(),
            local_types,
            array_param_count: func.array_param_count,
            ret_ty: func.ret_ty.map(lower_value_type),
            value_types: values.iter().map(|(_, &ty)| ty).collect(),
            body,
        });
    }

    let mut global_types: Vec<ScalarType> = program
        .global_types
        .iter()
        .copied()
        .map(lower_value_type)
        .collect();
    let mut main_values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
    let mut stmts = Vec::new();
    lower_stmts(
        &program.stmts,
        &mut strings,
        &mut VarFrame::Global(&mut global_types),
        &mut main_values,
        &mut stmts,
    );

    let mut lowered = LowerProgram {
        enum_tables,
        strings: strings.strings,
        global_types,
        array_count: program.array_count,
        funcs,
        main_value_types: main_values.iter().map(|(_, &ty)| ty).collect(),
        stmts,
    };
    fold::fold_const_globals(&mut lowered);
    inline::inline_small_funcs(&mut lowered);
    arrays::optimize_fixed_arrays(&mut lowered);
    facts::analyze_program(&mut lowered);
    range::prove_ranges(&mut lowered);
    fold::fold_select_arith(&mut lowered);
    verify::verify(&lowered).unwrap_or_else(|e| panic!("kava-lower IR verification failed: {e}"));
    lowered
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_vocab::Id;

    #[test]
    fn lowers_void_return_and_statement_call() {
        let checked = CheckedProgram {
            enums: vec![],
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
            local_types: vec![ValueType::Scalar(ScalarType::F64)],
            array_param_count: 0,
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
            global_types: vec![ValueType::Scalar(ScalarType::Int(IntegerType::I64))],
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
            array_param_count: 1,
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
            array_param_count: 1,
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
            global_types: vec![i64_vt],
            array_count: 0,
            funcs: vec![helper, caller],
            stmts: vec![CheckedStmt::Bind(
                start_global,
                ScalarExpr::Literal { ty: i64_ty, bits: 0 },
            )],
        };

        let lowered = run(&checked);
        let while_stmt = lowered.funcs[1]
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
}
