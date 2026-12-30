use std::collections::BTreeMap;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, F64Op, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::ir::{ArrayRef, FuncId, GlobalId, LocalId, Var};
use crate::refusal::Refusal;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Mutability {
    Const,
    Let,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum ParamType {
    Scalar(ScalarType),
    Array(ScalarType),
}

#[derive(Clone)]
pub(crate) struct FuncSig {
    pub(crate) id: FuncId,
    pub(crate) params: Vec<ParamType>,
    pub(crate) ret_ty: Option<ScalarType>,
}

#[derive(Copy, Clone)]
pub(crate) struct VarInfo {
    pub(crate) var: Var,
    pub(crate) ty: ScalarType,
    pub(crate) mutability: Mutability,
}

#[derive(Copy, Clone)]
pub(crate) struct ArrayInfo {
    pub(crate) reference: ArrayRef,
    pub(crate) elem_ty: ScalarType,
}

pub(crate) enum Frame<'a> {
    Global(&'a mut PrimaryMap<GlobalId, ScalarType>),
    Local(&'a mut PrimaryMap<LocalId, ScalarType>),
}

impl Frame<'_> {
    pub(crate) fn mint(&mut self, ty: ScalarType) -> Var {
        match self {
            Frame::Global(t) => Var::Global(t.push(ty)),
            Frame::Local(t) => Var::Local(t.push(ty)),
        }
    }
}

pub(crate) fn scalar_type_of(ty: parse::ScalarType) -> ScalarType {
    match ty {
        parse::ScalarType::U8 => ScalarType::Int(IntegerType::U8),
        parse::ScalarType::U32 => ScalarType::Int(IntegerType::U32),
        parse::ScalarType::I32 => ScalarType::Int(IntegerType::I32),
        parse::ScalarType::U64 => ScalarType::Int(IntegerType::U64),
        parse::ScalarType::I64 => ScalarType::Int(IntegerType::I64),
        parse::ScalarType::F64 => ScalarType::F64,
    }
}

pub(crate) fn binop_of(op: parse::BinOp) -> BinOp {
    match op {
        parse::BinOp::Add => BinOp::Add,
        parse::BinOp::Sub => BinOp::Sub,
        parse::BinOp::Mul => BinOp::Mul,
        parse::BinOp::Div => BinOp::Div,
        parse::BinOp::Rem => BinOp::Rem,
    }
}

pub(crate) fn f64_op_of(op: parse::BinOp, at: Position) -> Result<F64Op, Refusal> {
    match op {
        parse::BinOp::Add => Ok(F64Op::Add),
        parse::BinOp::Sub => Ok(F64Op::Sub),
        parse::BinOp::Mul => Ok(F64Op::Mul),
        parse::BinOp::Div => Ok(F64Op::Div),
        parse::BinOp::Rem => Err(Refusal::F64Remainder { at }),
    }
}

pub(crate) fn relation_of(rel: parse::Relation) -> Relation {
    match rel {
        parse::Relation::Less => Relation::Less,
        parse::Relation::LessEqual => Relation::LessEqual,
        parse::Relation::Greater => Relation::Greater,
        parse::Relation::GreaterEqual => Relation::GreaterEqual,
        parse::Relation::Equal => Relation::Equal,
        parse::Relation::NotEqual => Relation::NotEqual,
    }
}

pub(crate) fn expr_pos(expr: &parse::Expr) -> Position {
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

pub(crate) fn lookup_array(
    name: &str,
    at: Position,
    arrays: &BTreeMap<String, ArrayInfo>,
) -> Result<ArrayInfo, Refusal> {
    arrays.get(name).copied().ok_or_else(|| Refusal::ExpectedArray {
        name: name.to_owned(),
        at,
    })
}

pub(crate) fn is_reserved_name(name: &str) -> bool {
    matches!(
        name,
        "print"
            | "print_line"
            | "line"
            | "sqrt"
            | "to_f64"
            | "to_u32"
            | "to_u64"
            | "to_i32"
            | "to_i64"
            | "round_to_i64"
            | "truncate_to_i64"
            | "PI"
            | "abs"
            | "sin"
            | "cos"
            | "atan2"
            | "acos"
    )
}

pub(crate) fn ensure_fresh_name(
    name: &str,
    at: Position,
    vars: &BTreeMap<String, VarInfo>,
    arrays: &BTreeMap<String, ArrayInfo>,
    funcs: &BTreeMap<String, FuncSig>,
    allow_lib_public: bool,
) -> Result<(), Refusal> {
    if vars.contains_key(name)
        || arrays.contains_key(name)
        || funcs.contains_key(name)
        || (!allow_lib_public && is_reserved_name(name))
    {
        return Err(Refusal::DuplicateName {
            name: name.to_owned(),
            at,
        });
    }
    Ok(())
}

pub(crate) fn widen_target(name: &str) -> Option<IntegerType> {
    match name {
        "to_u32" => Some(IntegerType::U32),
        "to_u64" => Some(IntegerType::U64),
        "to_i32" => Some(IntegerType::I32),
        "to_i64" => Some(IntegerType::I64),
        _ => None,
    }
}

pub(crate) fn can_widen(from: IntegerType, to: IntegerType) -> bool {
    matches!(
        (from, to),
        (
            IntegerType::U8,
            IntegerType::U32 | IntegerType::U64 | IntegerType::I32 | IntegerType::I64
        ) | (IntegerType::U32, IntegerType::U64 | IntegerType::I64)
            | (IntegerType::I32, IntegerType::I64)
    )
}
