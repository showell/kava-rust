use std::collections::BTreeMap;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, F64Op, IntegerType, PrimaryMap, Relation, Rounding, ScalarType};

use crate::ir::{
    ArgExpr, ArrayExpr, ArrayGlobalId, ArrayParamId, ArrayRef, BoolExpr, CheckedProgram, FuncDef,
    FuncId, GlobalId, IntExpr, LocalId, ParamSlot, Stmt, Var,
};
use crate::refusal::Refusal;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Mutability {
    Const,
    Let,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum ParamType {
    Scalar(ScalarType),
    Array(ScalarType),
}

#[derive(Clone)]
struct FuncSig {
    id: FuncId,
    params: Vec<ParamType>,
    ret_ty: Option<ScalarType>,
}

#[derive(Copy, Clone)]
struct VarInfo {
    var: Var,
    ty: ScalarType,
    mutability: Mutability,
}

#[derive(Copy, Clone)]
struct ArrayInfo {
    reference: ArrayRef,
    elem_ty: ScalarType,
}

enum Frame<'a> {
    Global(&'a mut PrimaryMap<GlobalId, ()>),
    Local(&'a mut PrimaryMap<LocalId, ()>),
}

impl Frame<'_> {
    fn mint(&mut self) -> Var {
        match self {
            Frame::Global(t) => Var::Global(t.push(())),
            Frame::Local(t) => Var::Local(t.push(())),
        }
    }
}

fn scalar_type_of(ty: parse::ScalarType) -> ScalarType {
    match ty {
        parse::ScalarType::U8 => ScalarType::Int(IntegerType::U8),
        parse::ScalarType::U32 => ScalarType::Int(IntegerType::U32),
        parse::ScalarType::I32 => ScalarType::Int(IntegerType::I32),
        parse::ScalarType::U64 => ScalarType::Int(IntegerType::U64),
        parse::ScalarType::I64 => ScalarType::Int(IntegerType::I64),
        parse::ScalarType::F64 => ScalarType::F64,
    }
}

fn binop_of(op: parse::BinOp) -> BinOp {
    match op {
        parse::BinOp::Add => BinOp::Add,
        parse::BinOp::Sub => BinOp::Sub,
        parse::BinOp::Mul => BinOp::Mul,
        parse::BinOp::Div => BinOp::Div,
        parse::BinOp::Rem => BinOp::Rem,
    }
}

fn f64_op_of(op: parse::BinOp, at: Position) -> Result<F64Op, Refusal> {
    match op {
        parse::BinOp::Add => Ok(F64Op::Add),
        parse::BinOp::Sub => Ok(F64Op::Sub),
        parse::BinOp::Mul => Ok(F64Op::Mul),
        parse::BinOp::Div => Ok(F64Op::Div),
        parse::BinOp::Rem => Err(Refusal::F64Remainder { at }),
    }
}

fn relation_of(rel: parse::Relation) -> Relation {
    match rel {
        parse::Relation::Less => Relation::Less,
        parse::Relation::LessEqual => Relation::LessEqual,
        parse::Relation::Greater => Relation::Greater,
        parse::Relation::GreaterEqual => Relation::GreaterEqual,
        parse::Relation::Equal => Relation::Equal,
        parse::Relation::NotEqual => Relation::NotEqual,
    }
}

fn expr_pos(expr: &parse::Expr) -> Position {
    match expr {
        parse::Expr::Integer(_, at)
        | parse::Expr::F64(_, at)
        | parse::Expr::Negate(_, at)
        | parse::Expr::Name(_, at)
        | parse::Expr::Binary { at, .. }
        | parse::Expr::Compare { at, .. }
        | parse::Expr::Ternary { at, .. }
        | parse::Expr::Call { name_at: at, .. }
        | parse::Expr::Index { at, .. }
        | parse::Expr::Length { at, .. } => *at,
    }
}

fn lookup_array<'a>(
    name: &str,
    at: Position,
    arrays: &'a BTreeMap<String, ArrayInfo>,
) -> Result<ArrayInfo, Refusal> {
    arrays.get(name).copied().ok_or_else(|| Refusal::ExpectedArray {
        name: name.to_owned(),
        at,
    })
}

fn widen_target(name: &str) -> Option<IntegerType> {
    match name {
        "to_u32" => Some(IntegerType::U32),
        "to_u64" => Some(IntegerType::U64),
        "to_i32" => Some(IntegerType::I32),
        "to_i64" => Some(IntegerType::I64),
        _ => None,
    }
}

fn can_widen(from: IntegerType, to: IntegerType) -> bool {
    matches!(
        (from, to),
        (
            IntegerType::U8,
            IntegerType::U32 | IntegerType::U64 | IntegerType::I32 | IntegerType::I64
        ) | (IntegerType::U32, IntegerType::U64 | IntegerType::I64)
            | (IntegerType::I32, IntegerType::I64)
    )
}

fn infer_scalar_type(
    expr: &parse::Expr,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
) -> Option<ScalarType> {
    match expr {
        parse::Expr::Integer(_, _) | parse::Expr::Compare { .. } => None,
        parse::Expr::F64(_, _) => Some(ScalarType::F64),
        parse::Expr::Negate(inner, _) => infer_scalar_type(inner, funcs, vars, arrays),
        parse::Expr::Name(name, _) => vars.get(name).map(|v| v.ty),
        parse::Expr::Binary { left, right, .. } => infer_scalar_type(left, funcs, vars, arrays)
            .or_else(|| infer_scalar_type(right, funcs, vars, arrays)),
        parse::Expr::Ternary {
            then_expr,
            else_expr,
            ..
        } => infer_scalar_type(then_expr, funcs, vars, arrays)
            .or_else(|| infer_scalar_type(else_expr, funcs, vars, arrays)),
        parse::Expr::Call { name, .. } if name == "sqrt" || name == "to_f64" => {
            Some(ScalarType::F64)
        }
        parse::Expr::Call { name, .. } if name == "round_to_i64" || name == "truncate_to_i64" => {
            Some(ScalarType::Int(IntegerType::I64))
        }
        parse::Expr::Call { name, .. } if widen_target(name).is_some() => {
            widen_target(name).map(ScalarType::Int)
        }
        parse::Expr::Call { name, .. } => funcs.get(name).and_then(|f| f.ret_ty),
        parse::Expr::Index { array, .. } => arrays.get(array).map(|a| a.elem_ty),
        parse::Expr::Length { .. } => Some(ScalarType::Int(IntegerType::I64)),
    }
}

fn check_array_expr(
    expr: &parse::Expr,
    expected_elem: ScalarType,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
) -> Result<ArrayExpr, Refusal> {
    match expr {
        parse::Expr::Name(aname, at) => {
            let info = lookup_array(aname, *at, arrays)?;
            if info.elem_ty != expected_elem {
                return Err(Refusal::ArrayElemMismatch {
                    expected: expected_elem,
                    found: info.elem_ty,
                    at: *at,
                });
            }
            Ok(ArrayExpr::Ref(info.reference))
        }
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            at,
        } => Ok(ArrayExpr::If {
            cond: check_bool(cond, funcs, vars, arrays, *at)?,
            then_arr: Box::new(check_array_expr(then_expr, expected_elem, funcs, vars, arrays)?),
            else_arr: Box::new(check_array_expr(else_expr, expected_elem, funcs, vars, arrays)?),
        }),
        _ => Err(Refusal::ExpectedArray {
            name: "<expr>".to_owned(),
            at: expr_pos(expr),
        }),
    }
}

fn check_args(
    name: &str,
    name_at: Position,
    sig: &FuncSig,
    args: &[parse::Expr],
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
) -> Result<Vec<ArgExpr>, Refusal> {
    if args.len() != sig.params.len() {
        return Err(Refusal::WrongArgumentCount {
            name: name.to_owned(),
            expected: sig.params.len(),
            found: args.len(),
            at: name_at,
        });
    }
    let mut checked = Vec::with_capacity(args.len());
    for (arg, &param_ty) in args.iter().zip(&sig.params) {
        match param_ty {
            ParamType::Scalar(ty) => {
                checked.push(ArgExpr::Scalar(check_val(arg, ty, funcs, vars, arrays)?));
            }
            ParamType::Array(elem_ty) => {
                checked.push(ArgExpr::Array(check_array_expr(
                    arg, elem_ty, funcs, vars, arrays,
                )?));
            }
        }
    }
    Ok(checked)
}

fn check_val(
    expr: &parse::Expr,
    expected: ScalarType,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
) -> Result<IntExpr, Refusal> {
    match expr {
        parse::Expr::Integer(mag, at) => match expected {
            ScalarType::F64 => Err(Refusal::IntegerLiteralWhereF64 { at: *at }),
            ScalarType::Int(ty) => {
                let bits = mag.bits();
                if !ty.fits_literal(bits) {
                    return Err(Refusal::LiteralOutOfRange { ty, at: *at });
                }
                Ok(IntExpr::Literal { ty: expected, bits })
            }
        },
        parse::Expr::F64(lit, at) => match expected {
            ScalarType::F64 => Ok(IntExpr::Literal {
                ty: ScalarType::F64,
                bits: lit.bits(),
            }),
            ScalarType::Int(_) => Err(Refusal::F64WhereInteger { at: *at }),
        },
        parse::Expr::Negate(inner, at) => match expected {
            ScalarType::F64 => {
                if let parse::Expr::F64(lit, _) = inner.as_ref() {
                    Ok(IntExpr::Literal {
                        ty: ScalarType::F64,
                        bits: lit.bits() ^ (1u64 << 63),
                    })
                } else {
                    Ok(IntExpr::F64Negate(Box::new(check_val(
                        inner,
                        ScalarType::F64,
                        funcs,
                        vars,
                        arrays,
                    )?)))
                }
            }
            ScalarType::Int(ty) => {
                if !ty.is_signed() {
                    return Err(Refusal::UnsignedNegation { ty, at: *at });
                }
                if let parse::Expr::Integer(mag, lit_at) = inner.as_ref() {
                    let limit = (ty.min_bits() as i64).unsigned_abs();
                    if mag.bits() > limit {
                        return Err(Refusal::LiteralOutOfRange { ty, at: *lit_at });
                    }
                    Ok(IntExpr::Literal {
                        ty: expected,
                        bits: 0u64.wrapping_sub(mag.bits()),
                    })
                } else {
                    Ok(IntExpr::Binary {
                        op: BinOp::Sub,
                        ty,
                        left: Box::new(IntExpr::Literal {
                            ty: expected,
                            bits: 0,
                        }),
                        right: Box::new(check_val(inner, expected, funcs, vars, arrays)?),
                    })
                }
            }
        },
        parse::Expr::Name(name, at) => {
            if let Some(info) = vars.get(name).copied() {
                if info.ty != expected {
                    return Err(Refusal::TypeMismatch {
                        expected,
                        found: info.ty,
                        at: *at,
                    });
                }
                Ok(IntExpr::Var {
                    var: info.var,
                    ty: info.ty,
                })
            } else if arrays.contains_key(name) {
                Err(Refusal::ArrayWhereInt {
                    name: name.clone(),
                    at: *at,
                })
            } else {
                Err(Refusal::UnknownName {
                    name: name.clone(),
                    at: *at,
                })
            }
        }
        parse::Expr::Binary {
            op,
            left,
            right,
            at,
        } => match expected {
            ScalarType::F64 => Ok(IntExpr::F64Binary {
                op: f64_op_of(*op, *at)?,
                left: Box::new(check_val(left, expected, funcs, vars, arrays)?),
                right: Box::new(check_val(right, expected, funcs, vars, arrays)?),
            }),
            ScalarType::Int(ty) => Ok(IntExpr::Binary {
                op: binop_of(*op),
                ty,
                left: Box::new(check_val(left, expected, funcs, vars, arrays)?),
                right: Box::new(check_val(right, expected, funcs, vars, arrays)?),
            }),
        },
        parse::Expr::Compare { at, .. } => Err(Refusal::ExpectedScalar { at: *at }),
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            at,
        } => Ok(IntExpr::If {
            ty: expected,
            cond: check_bool(cond, funcs, vars, arrays, *at)?,
            then_expr: Box::new(check_val(then_expr, expected, funcs, vars, arrays)?),
            else_expr: Box::new(check_val(else_expr, expected, funcs, vars, arrays)?),
        }),
        parse::Expr::Call {
            name,
            name_at,
            args,
        } if name == "sqrt" => {
            if args.len() != 1 {
                return Err(Refusal::WrongArgumentCount {
                    name: name.clone(),
                    expected: 1,
                    found: args.len(),
                    at: *name_at,
                });
            }
            if expected != ScalarType::F64 {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: ScalarType::F64,
                    at: *name_at,
                });
            }
            let arg = check_val(&args[0], ScalarType::F64, funcs, vars, arrays)?;
            Ok(IntExpr::Sqrt(Box::new(arg)))
        }
        parse::Expr::Call {
            name,
            name_at,
            args,
        } if name == "to_f64" => {
            if args.len() != 1 {
                return Err(Refusal::WrongArgumentCount {
                    name: name.clone(),
                    expected: 1,
                    found: args.len(),
                    at: *name_at,
                });
            }
            if expected != ScalarType::F64 {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: ScalarType::F64,
                    at: *name_at,
                });
            }
            let arg_ty = infer_scalar_type(&args[0], funcs, vars, arrays)
                .unwrap_or(ScalarType::Int(IntegerType::I64));
            let from = match arg_ty {
                ScalarType::Int(ty) => ty,
                ScalarType::F64 => return Err(Refusal::ToF64OfF64 { at: expr_pos(&args[0]) }),
            };
            let val = check_val(&args[0], ScalarType::Int(from), funcs, vars, arrays)?;
            Ok(IntExpr::ToF64 {
                from,
                value: Box::new(val),
            })
        }
        parse::Expr::Call {
            name,
            name_at,
            args,
        } if name == "round_to_i64" || name == "truncate_to_i64" => {
            if args.len() != 1 {
                return Err(Refusal::WrongArgumentCount {
                    name: name.clone(),
                    expected: 1,
                    found: args.len(),
                    at: *name_at,
                });
            }
            let i64_ty = ScalarType::Int(IntegerType::I64);
            if expected != i64_ty {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: i64_ty,
                    at: *name_at,
                });
            }
            let arg_ty = infer_scalar_type(&args[0], funcs, vars, arrays).unwrap_or(ScalarType::F64);
            if arg_ty != ScalarType::F64 {
                return Err(Refusal::NoConversion {
                    from: arg_ty,
                    to: i64_ty,
                    at: expr_pos(&args[0]),
                });
            }
            let rounding = if name == "round_to_i64" {
                Rounding::TiesToEven
            } else {
                Rounding::TowardZero
            };
            let val = check_val(&args[0], ScalarType::F64, funcs, vars, arrays)?;
            Ok(IntExpr::RoundToI64 {
                rounding,
                value: Box::new(val),
            })
        }
        parse::Expr::Call {
            name,
            name_at,
            args,
        } if widen_target(name).is_some() => {
            let to = widen_target(name).unwrap();
            if args.len() != 1 {
                return Err(Refusal::WrongArgumentCount {
                    name: name.clone(),
                    expected: 1,
                    found: args.len(),
                    at: *name_at,
                });
            }
            let to_s = ScalarType::Int(to);
            if expected != to_s {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: to_s,
                    at: *name_at,
                });
            }
            let from_s = infer_scalar_type(&args[0], funcs, vars, arrays)
                .ok_or_else(|| Refusal::ExpectedInt { at: expr_pos(&args[0]) })?;
            let from = match from_s {
                ScalarType::Int(t) if can_widen(t, to) => t,
                _ => {
                    return Err(Refusal::NoConversion {
                        from: from_s,
                        to: to_s,
                        at: expr_pos(&args[0]),
                    });
                }
            };
            let val = check_val(&args[0], ScalarType::Int(from), funcs, vars, arrays)?;
            Ok(IntExpr::Widen {
                to,
                value: Box::new(val),
            })
        }
        parse::Expr::Call {
            name,
            name_at,
            args,
        } => {
            let sig = funcs
                .get(name)
                .ok_or_else(|| Refusal::UnknownFunction {
                    name: name.clone(),
                    at: *name_at,
                })?;
            let ret_ty = sig.ret_ty.ok_or_else(|| Refusal::VoidAsValue {
                name: name.clone(),
                at: *name_at,
            })?;
            if ret_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: ret_ty,
                    at: *name_at,
                });
            }
            let checked_args = check_args(name, *name_at, sig, args, funcs, vars, arrays)?;
            Ok(IntExpr::Call {
                func: sig.id,
                ty: ret_ty,
                args: checked_args,
            })
        }
        parse::Expr::Index {
            array,
            array_at,
            index,
            at,
        } => {
            let info = lookup_array(array, *array_at, arrays)?;
            if info.elem_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: info.elem_ty,
                    at: *at,
                });
            }
            let idx = check_val(
                index,
                ScalarType::Int(IntegerType::I64),
                funcs,
                vars,
                arrays,
            )?;
            Ok(IntExpr::ArrayGet {
                array: info.reference,
                elem_ty: info.elem_ty,
                index: Box::new(idx),
            })
        }
        parse::Expr::Length {
            array,
            array_at,
            at,
        } => {
            let info = lookup_array(array, *array_at, arrays)?;
            let i64_ty = ScalarType::Int(IntegerType::I64);
            if expected != i64_ty {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: i64_ty,
                    at: *at,
                });
            }
            Ok(IntExpr::ArrayLen {
                array: info.reference,
            })
        }
    }
}

fn check_pair(
    left: &parse::Expr,
    right: &parse::Expr,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
) -> Result<(ScalarType, IntExpr, IntExpr), Refusal> {
    let ty = infer_scalar_type(left, funcs, vars, arrays)
        .or_else(|| infer_scalar_type(right, funcs, vars, arrays))
        .unwrap_or(ScalarType::Int(IntegerType::I64));
    Ok((
        ty,
        check_val(left, ty, funcs, vars, arrays)?,
        check_val(right, ty, funcs, vars, arrays)?,
    ))
}

fn check_bool(
    expr: &parse::Expr,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    at: Position,
) -> Result<BoolExpr, Refusal> {
    match expr {
        parse::Expr::Compare {
            rel,
            left,
            right,
            at: _,
        } => {
            let (ty, cl, cr) = check_pair(left, right, funcs, vars, arrays)?;
            Ok(BoolExpr::Compare {
                rel: relation_of(*rel),
                ty,
                left: Box::new(cl),
                right: Box::new(cr),
            })
        }
        _ => Err(Refusal::ExpectedBool { at }),
    }
}

fn always_returns(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Stmt::Return(_) => true,
        Stmt::If {
            then_body,
            else_body,
            ..
        } => always_returns(then_body) && always_returns(else_body),
        Stmt::Bind(..)
        | Stmt::Assign(..)
        | Stmt::InitArray { .. }
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::While { .. }
        | Stmt::Expect { .. }
        | Stmt::CallVoid { .. }
        | Stmt::Print { .. } => false,
    })
}

fn bind_var(
    name: &str,
    name_at: Position,
    ty: parse::ScalarType,
    value: &parse::Expr,
    mutability: Mutability,
    funcs: &BTreeMap<String, FuncSig>,
    frame: &mut Frame<'_>,
    vars: &mut BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
) -> Result<Stmt, Refusal> {
    if vars.contains_key(name) {
        return Err(Refusal::DuplicateName {
            name: name.to_owned(),
            at: name_at,
        });
    }
    let ty = scalar_type_of(ty);
    let checked = check_val(value, ty, funcs, vars, arrays)?;
    let var = frame.mint();
    vars.insert(
        name.to_owned(),
        VarInfo {
            var,
            ty,
            mutability,
        },
    );
    Ok(Stmt::Bind(var, checked))
}

fn check_stmts(
    stmts_in: &[parse::Stmt],
    funcs: &BTreeMap<String, FuncSig>,
    frame: &mut Frame<'_>,
    vars: &mut BTreeMap<String, VarInfo>,
    array_table: &mut PrimaryMap<ArrayGlobalId, ()>,
    arrays: &mut BTreeMap<String, ArrayInfo>,
    in_func: Option<Option<ScalarType>>,
) -> Result<Vec<Stmt>, Refusal> {
    let mut out = Vec::with_capacity(stmts_in.len());
    for stmt in stmts_in {
        match stmt {
            parse::Stmt::Const {
                name,
                name_at,
                ty,
                value,
            } => {
                out.push(bind_var(name, *name_at, *ty, value, Mutability::Const, funcs, frame, vars, arrays)?);
            }
            parse::Stmt::ConstArray {
                name,
                name_at,
                elem_ty,
                elements,
            } => {
                if in_func.is_some() {
                    return Err(Refusal::ArrayOutsideTopLevel { at: *name_at });
                }
                if vars.contains_key(name) || arrays.contains_key(name) {
                    return Err(Refusal::DuplicateName {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                let ty = scalar_type_of(*elem_ty);
                let mut checked_elems = Vec::with_capacity(elements.len());
                for e in elements {
                    checked_elems.push(check_val(e, ty, funcs, vars, arrays)?);
                }
                let id = array_table.push(());
                arrays.insert(
                    name.clone(),
                    ArrayInfo {
                        reference: ArrayRef::Global(id),
                        elem_ty: ty,
                    },
                );
                out.push(Stmt::InitArray {
                    id,
                    elem_ty: ty,
                    elements: checked_elems,
                });
            }
            parse::Stmt::Let {
                name,
                name_at,
                ty,
                value,
            } => {
                out.push(bind_var(name, *name_at, *ty, value, Mutability::Let, funcs, frame, vars, arrays)?);
            }
            parse::Stmt::Assign {
                name,
                name_at,
                value,
            } => {
                let info = vars.get(name).copied().ok_or_else(|| Refusal::UnknownName {
                    name: name.clone(),
                    at: *name_at,
                })?;
                if info.mutability == Mutability::Const {
                    return Err(Refusal::AssignToConst {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                out.push(Stmt::Assign(info.var, check_val(value, info.ty, funcs, vars, arrays)?));
            }
            parse::Stmt::StoreIndex {
                array,
                array_at,
                index,
                value,
                at: _,
            } => {
                let info = lookup_array(array, *array_at, arrays)?;
                let idx = check_val(
                    index,
                    ScalarType::Int(IntegerType::I64),
                    funcs,
                    vars,
                    arrays,
                )?;
                let val = check_val(value, info.elem_ty, funcs, vars, arrays)?;
                out.push(Stmt::ArraySet {
                    array: info.reference,
                    elem_ty: info.elem_ty,
                    index: idx,
                    value: val,
                });
            }
            parse::Stmt::Push {
                array,
                array_at,
                value,
                at: _,
            } => {
                let info = lookup_array(array, *array_at, arrays)?;
                let val = check_val(value, info.elem_ty, funcs, vars, arrays)?;
                out.push(Stmt::ArrayPush {
                    array: info.reference,
                    elem_ty: info.elem_ty,
                    value: val,
                });
            }
            parse::Stmt::While {
                cond,
                cond_at,
                body,
            } => {
                let checked_cond = check_bool(cond, funcs, vars, arrays, *cond_at)?;
                let mut inner_vars = vars.clone();
                let mut inner_arrays = arrays.clone();
                let checked_body = check_stmts(body, funcs, frame, &mut inner_vars, array_table, &mut inner_arrays, in_func)?;
                out.push(Stmt::While {
                    cond: checked_cond,
                    body: checked_body,
                });
            }
            parse::Stmt::ForRange {
                name,
                name_at,
                lo,
                hi,
                body,
            } => {
                if vars.contains_key(name) || arrays.contains_key(name) {
                    return Err(Refusal::DuplicateName {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                let (scalar_ty, checked_lo, checked_hi) = check_pair(lo, hi, funcs, vars, arrays)?;
                let ty = match scalar_ty {
                    ScalarType::Int(t) => t,
                    ScalarType::F64 => return Err(Refusal::RangeF64Bounds { at: expr_pos(lo) }),
                };
                let cur = frame.mint();
                let end = frame.mint();
                out.push(Stmt::Bind(cur, checked_lo));
                out.push(Stmt::Bind(end, checked_hi));
                let mut inner_vars = vars.clone();
                inner_vars.insert(
                    name.clone(),
                    VarInfo {
                        var: cur,
                        ty: scalar_ty,
                        mutability: Mutability::Const,
                    },
                );
                let mut inner_arrays = arrays.clone();
                let mut checked_body = check_stmts(
                    body,
                    funcs,
                    frame,
                    &mut inner_vars,
                    array_table,
                    &mut inner_arrays,
                    in_func,
                )?;
                checked_body.push(Stmt::Assign(
                    cur,
                    IntExpr::Binary {
                        op: BinOp::Add,
                        ty,
                        left: Box::new(IntExpr::Var {
                            var: cur,
                            ty: scalar_ty,
                        }),
                        right: Box::new(IntExpr::Literal {
                            ty: scalar_ty,
                            bits: 1,
                        }),
                    },
                ));
                out.push(Stmt::While {
                    cond: BoolExpr::Compare {
                        rel: Relation::Less,
                        ty: scalar_ty,
                        left: Box::new(IntExpr::Var {
                            var: cur,
                            ty: scalar_ty,
                        }),
                        right: Box::new(IntExpr::Var {
                            var: end,
                            ty: scalar_ty,
                        }),
                    },
                    body: checked_body,
                });
            }
            parse::Stmt::If {
                cond,
                cond_at,
                then_body,
                else_body,
            } => {
                let checked_cond = check_bool(cond, funcs, vars, arrays, *cond_at)?;
                let mut then_vars = vars.clone();
                let mut then_arrays = arrays.clone();
                let checked_then = check_stmts(then_body, funcs, frame, &mut then_vars, array_table, &mut then_arrays, in_func)?;
                let mut else_vars = vars.clone();
                let mut else_arrays = arrays.clone();
                let checked_else = check_stmts(else_body, funcs, frame, &mut else_vars, array_table, &mut else_arrays, in_func)?;
                out.push(Stmt::If {
                    cond: checked_cond,
                    then_body: checked_then,
                    else_body: checked_else,
                });
            }
            parse::Stmt::Expect {
                rel,
                left,
                right,
                at,
            } => {
                let (ty, cl, cr) = check_pair(left, right, funcs, vars, arrays)?;
                out.push(Stmt::Expect {
                    rel: relation_of(*rel),
                    ty,
                    left: cl,
                    right: cr,
                    line: at.line,
                    column: at.column,
                });
            }
            parse::Stmt::Return { value, at } => match (in_func, value) {
                (None, _) => return Err(Refusal::ReturnAtTopLevel { at: *at }),
                (Some(None), None) => out.push(Stmt::Return(None)),
                (Some(None), Some(_)) => return Err(Refusal::ReturnValueInVoid { at: *at }),
                (Some(Some(_)), None) => return Err(Refusal::MissingReturnValue { at: *at }),
                (Some(Some(ret_ty)), Some(expr)) => {
                    out.push(Stmt::Return(Some(check_val(expr, ret_ty, funcs, vars, arrays)?)));
                }
            },
            parse::Stmt::CallStmt {
                name,
                name_at,
                args,
            } => {
                let sig = funcs.get(name).ok_or_else(|| Refusal::UnknownFunction {
                    name: name.clone(),
                    at: *name_at,
                })?;
                if sig.ret_ty.is_some() {
                    return Err(Refusal::NonVoidAsStatement {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                let checked_args = check_args(name, *name_at, sig, args, funcs, vars, arrays)?;
                out.push(Stmt::CallVoid {
                    func: sig.id,
                    args: checked_args,
                });
            }
            parse::Stmt::Print { value, newline } => {
                let ty = infer_scalar_type(value, funcs, vars, arrays).ok_or_else(|| {
                    Refusal::ExpectedInt {
                        at: expr_pos(value),
                    }
                })?;
                out.push(Stmt::Print {
                    value: check_val(value, ty, funcs, vars, arrays)?,
                    newline: *newline,
                });
            }
        }
    }
    Ok(out)
}

pub(crate) fn run(program: &parse::Program) -> Result<CheckedProgram, Refusal> {
    if program.funcs.is_empty() && program.stmts.is_empty() {
        return Err(Refusal::EmptyProgram);
    }

    let mut func_table: PrimaryMap<FuncId, ()> = PrimaryMap::new();
    let mut func_names: BTreeMap<String, FuncSig> = BTreeMap::new();
    for f in &program.funcs {
        if func_names.contains_key(&f.name) {
            return Err(Refusal::DuplicateFunction {
                name: f.name.clone(),
                at: f.name_at,
            });
        }
        let id = func_table.push(());
        let ret_ty = match f.ret_ty {
            parse::ReturnType::Scalar(t) => Some(scalar_type_of(t)),
            parse::ReturnType::Void => None,
        };
        let params = f
            .params
            .iter()
            .map(|p| match p.ty {
                parse::TypeSpec::Scalar(t) => ParamType::Scalar(scalar_type_of(t)),
                parse::TypeSpec::Array(t) => ParamType::Array(scalar_type_of(t)),
            })
            .collect();
        func_names.insert(f.name.clone(), FuncSig { id, params, ret_ty });
    }

    let mut global_table: PrimaryMap<GlobalId, ()> = PrimaryMap::new();
    let mut array_table: PrimaryMap<ArrayGlobalId, ()> = PrimaryMap::new();
    let mut global_vars: BTreeMap<String, VarInfo> = BTreeMap::new();
    let mut global_arrays: BTreeMap<String, ArrayInfo> = BTreeMap::new();
    let mut global_frame = Frame::Global(&mut global_table);
    let stmts = check_stmts(
        &program.stmts,
        &func_names,
        &mut global_frame,
        &mut global_vars,
        &mut array_table,
        &mut global_arrays,
        None,
    )?;

    let global_consts: BTreeMap<String, VarInfo> = global_vars
        .iter()
        .filter(|(_, info)| info.mutability == Mutability::Const)
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let mut checked_funcs = Vec::with_capacity(program.funcs.len());
    for f in &program.funcs {
        let mut locals: PrimaryMap<LocalId, ()> = PrimaryMap::new();
        let mut array_params_map: PrimaryMap<ArrayParamId, ()> = PrimaryMap::new();
        let mut local_vars: BTreeMap<String, VarInfo> = global_consts.clone();
        let mut seen_params: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut func_arrays = global_arrays.clone();
        let mut param_slots = Vec::with_capacity(f.params.len());
        for p in &f.params {
            if !seen_params.insert(p.name.clone()) {
                return Err(Refusal::DuplicateName {
                    name: p.name.clone(),
                    at: p.at,
                });
            }
            match p.ty {
                parse::TypeSpec::Scalar(t) => {
                    let id = locals.push(());
                    param_slots.push(ParamSlot::Scalar(id));
                    local_vars.insert(
                        p.name.clone(),
                        VarInfo {
                            var: Var::Local(id),
                            ty: scalar_type_of(t),
                            mutability: Mutability::Const,
                        },
                    );
                }
                parse::TypeSpec::Array(t) => {
                    let id = array_params_map.push(());
                    param_slots.push(ParamSlot::Array(id));
                    func_arrays.insert(
                        p.name.clone(),
                        ArrayInfo {
                            reference: ArrayRef::Param(id),
                            elem_ty: scalar_type_of(t),
                        },
                    );
                }
            }
        }
        let ret_ty = match f.ret_ty {
            parse::ReturnType::Scalar(t) => Some(scalar_type_of(t)),
            parse::ReturnType::Void => None,
        };
        let mut frame = Frame::Local(&mut locals);
        let body = check_stmts(
            &f.body,
            &func_names,
            &mut frame,
            &mut local_vars,
            &mut array_table,
            &mut func_arrays,
            Some(ret_ty),
        )?;
        if ret_ty.is_some() && !always_returns(&body) {
            return Err(Refusal::MissingReturn {
                name: f.name.clone(),
                at: f.end_at,
            });
        }
        checked_funcs.push(FuncDef {
            params: param_slots,
            local_count: locals.len(),
            array_param_count: array_params_map.len(),
            ret_ty,
            body,
        });
    }

    Ok(CheckedProgram {
        global_count: global_table.len(),
        array_count: array_table.len(),
        funcs: checked_funcs,
        stmts,
    })
}
