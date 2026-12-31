use std::collections::{BTreeMap, BTreeSet};

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, IntegerType, PrimaryMap, Relation, ScalarType};

use crate::env::{
    ensure_fresh_name, expr_pos, lookup_array, relation_of, scalar_type_of, ArrayInfo, Frame,
    FuncSig, Mutability, VarInfo,
};
use crate::expr::{bounds_for, check_args, check_bool, check_pair, check_val, infer_scalar_type};
use crate::ir::{
    ArrayGlobalId, ArrayRef, BoolExpr, ScalarExpr, OverflowCheck, RangeBound, Stmt, Var,
};
use crate::refusal::Refusal;

pub(crate) fn always_returns(stmts: &[Stmt]) -> bool {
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
        | Stmt::Print { .. }
        | Stmt::Line { .. } => false,
    })
}

pub(crate) struct LetTracker {
    pub(crate) lets: Vec<(String, Position, Var)>,
    pub(crate) assigned: BTreeSet<Var>,
}

impl LetTracker {
    pub(crate) fn new() -> Self {
        Self {
            lets: Vec::new(),
            assigned: BTreeSet::new(),
        }
    }

    pub(crate) fn verify(&self) -> Result<(), Refusal> {
        for (name, at, var) in &self.lets {
            if !self.assigned.contains(var) {
                return Err(Refusal::UnusedLet {
                    name: name.clone(),
                    at: *at,
                });
            }
        }
        Ok(())
    }
}

fn stmt_pos(stmt: &parse::Stmt) -> Position {
    match stmt {
        parse::Stmt::Const { name_at, .. }
        | parse::Stmt::ConstArray { name_at, .. }
        | parse::Stmt::Let { name_at, .. }
        | parse::Stmt::Assign { name_at, .. }
        | parse::Stmt::ForRange { name_at, .. }
        | parse::Stmt::CallStmt { name_at, .. } => *name_at,
        parse::Stmt::StoreIndex { array_at, .. } | parse::Stmt::Push { array_at, .. } => *array_at,
        parse::Stmt::While { cond_at, .. } | parse::Stmt::If { cond_at, .. } => *cond_at,
        parse::Stmt::Expect { at, .. } | parse::Stmt::Return { at, .. } => *at,
        parse::Stmt::Print { value, .. } => expr_pos(value),
    }
}

#[allow(clippy::too_many_arguments)]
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
    proven: &BTreeMap<Var, ArrayRef>,
    allow_lib_public: bool,
    tracker: &mut LetTracker,
) -> Result<Stmt, Refusal> {
    ensure_fresh_name(name, name_at, vars, arrays, funcs, allow_lib_public)?;
    let ty = scalar_type_of(ty);
    let checked = check_val(value, ty, funcs, vars, arrays, proven)?;
    let var = frame.mint(ty);
    if mutability == Mutability::Let {
        tracker.lets.push((name.to_owned(), name_at, var));
    }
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn check_stmts(
    stmts_in: &[parse::Stmt],
    funcs: &BTreeMap<String, FuncSig>,
    frame: &mut Frame<'_>,
    vars: &mut BTreeMap<String, VarInfo>,
    array_table: &mut PrimaryMap<ArrayGlobalId, ()>,
    arrays: &mut BTreeMap<String, ArrayInfo>,
    proven: &BTreeMap<Var, ArrayRef>,
    in_func: Option<Option<ScalarType>>,
    in_loop: bool,
    allow_lib_public: bool,
    tracker: &mut LetTracker,
) -> Result<Vec<Stmt>, Refusal> {
    let mut out = Vec::with_capacity(stmts_in.len());
    let mut terminated = false;
    for stmt in stmts_in {
        if terminated {
            return Err(Refusal::UnreachableCode { at: stmt_pos(stmt) });
        }
        let start_len = out.len();
        match stmt {
            parse::Stmt::Const {
                name,
                name_at,
                ty,
                value,
            } => {
                out.push(bind_var(
                    name,
                    *name_at,
                    *ty,
                    value,
                    Mutability::Const,
                    funcs,
                    frame,
                    vars,
                    arrays,
                    proven,
                    allow_lib_public,
                    tracker,
                )?);
            }
            parse::Stmt::ConstArray {
                name,
                name_at,
                elem_ty,
                elements,
            } => {
                if in_func.is_some() || in_loop {
                    return Err(Refusal::ArrayOutsideTopLevel { at: *name_at });
                }
                ensure_fresh_name(name, *name_at, vars, arrays, funcs, allow_lib_public)?;
                let ty = scalar_type_of(*elem_ty);
                let mut checked_elems = Vec::with_capacity(elements.len());
                for e in elements {
                    checked_elems.push(check_val(e, ty, funcs, vars, arrays, proven)?);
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
                out.push(bind_var(
                    name,
                    *name_at,
                    *ty,
                    value,
                    Mutability::Let,
                    funcs,
                    frame,
                    vars,
                    arrays,
                    proven,
                    allow_lib_public,
                    tracker,
                )?);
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
                tracker.assigned.insert(info.var);
                out.push(Stmt::Assign(
                    info.var,
                    check_val(value, info.ty, funcs, vars, arrays, proven)?,
                ));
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
                    proven,
                )?;
                let val = check_val(value, info.elem_ty, funcs, vars, arrays, proven)?;
                let bounds = bounds_for(info.reference, &idx, proven);
                out.push(Stmt::ArraySet {
                    array: info.reference,
                    elem_ty: info.elem_ty,
                    index: idx,
                    value: val,
                    bounds,
                });
            }
            parse::Stmt::Push {
                array,
                array_at,
                value,
                at: _,
            } => {
                let info = lookup_array(array, *array_at, arrays)?;
                let val = check_val(value, info.elem_ty, funcs, vars, arrays, proven)?;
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
                let checked_cond = check_bool(cond, funcs, vars, arrays, proven, *cond_at)?;
                let mut inner_vars = vars.clone();
                let mut inner_arrays = arrays.clone();
                let checked_body = check_stmts(
                    body,
                    funcs,
                    frame,
                    &mut inner_vars,
                    array_table,
                    &mut inner_arrays,
                    proven,
                    in_func,
                    true,
                    allow_lib_public,
                    tracker,
                )?;
                out.push(Stmt::While {
                    cond: checked_cond,
                    body: checked_body,
                    range_bound: None,
                });
            }
            parse::Stmt::ForRange {
                name,
                name_at,
                lo,
                hi,
                body,
            } => {
                ensure_fresh_name(name, *name_at, vars, arrays, funcs, allow_lib_public)?;
                let (scalar_ty, checked_lo, checked_hi) =
                    check_pair(lo, hi, funcs, vars, arrays, proven)?;
                let ty = match scalar_ty {
                    ScalarType::Int(t) => t,
                    ScalarType::F64 => return Err(Refusal::RangeF64Bounds { at: expr_pos(lo) }),
                };
                let cur = frame.mint(scalar_ty);
                let end = frame.mint(scalar_ty);
                let mut inner_proven = proven.clone();
                let mut range_bound = None;
                if ty == IntegerType::I64 {
                    let lo_nonneg = matches!(&checked_lo, ScalarExpr::Literal { bits, .. } if (*bits as i64) >= 0)
                        || matches!(&checked_lo, ScalarExpr::ArrayLen { .. });
                    if lo_nonneg {
                        if let ScalarExpr::ArrayLen { array: bound_arr } = &checked_hi {
                            // `cur` is const and captured `lo >= 0`; `end` is `bound_arr.length`
                            // and arrays are append-only, so `0 <= cur < end <= bound_arr.length`.
                            inner_proven.insert(cur, *bound_arr);
                            range_bound = Some(RangeBound {
                                index: cur,
                                limit: *bound_arr,
                            });
                        }
                    }
                }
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
                    &inner_proven,
                    in_func,
                    true,
                    allow_lib_public,
                    tracker,
                )?;
                checked_body.push(Stmt::Assign(
                    cur,
                    ScalarExpr::Binary {
                        op: BinOp::Add,
                        ty,
                        left: Box::new(ScalarExpr::Var {
                            var: cur,
                            ty: scalar_ty,
                        }),
                        right: Box::new(ScalarExpr::Literal {
                            ty: scalar_ty,
                            bits: 1,
                        }),
                        // Guard `cur < end` guarantees `cur + 1 <= end <= ty::MAX`.
                        overflow: OverflowCheck::Proven,
                    },
                ));
                out.push(Stmt::While {
                    cond: BoolExpr::Compare {
                        rel: Relation::Less,
                        ty: scalar_ty,
                        left: Box::new(ScalarExpr::Var {
                            var: cur,
                            ty: scalar_ty,
                        }),
                        right: Box::new(ScalarExpr::Var {
                            var: end,
                            ty: scalar_ty,
                        }),
                    },
                    body: checked_body,
                    range_bound,
                });
            }
            parse::Stmt::If {
                cond,
                cond_at,
                then_body,
                else_body,
            } => {
                let checked_cond = check_bool(cond, funcs, vars, arrays, proven, *cond_at)?;
                let mut then_vars = vars.clone();
                let mut then_arrays = arrays.clone();
                let checked_then = check_stmts(
                    then_body,
                    funcs,
                    frame,
                    &mut then_vars,
                    array_table,
                    &mut then_arrays,
                    proven,
                    in_func,
                    in_loop,
                    allow_lib_public,
                    tracker,
                )?;
                let mut else_vars = vars.clone();
                let mut else_arrays = arrays.clone();
                let checked_else = check_stmts(
                    else_body,
                    funcs,
                    frame,
                    &mut else_vars,
                    array_table,
                    &mut else_arrays,
                    proven,
                    in_func,
                    in_loop,
                    allow_lib_public,
                    tracker,
                )?;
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
                let (ty, cl, cr) = check_pair(left, right, funcs, vars, arrays, proven)?;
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
                    out.push(Stmt::Return(Some(check_val(
                        expr, ret_ty, funcs, vars, arrays, proven,
                    )?)));
                }
            },
            parse::Stmt::CallStmt {
                name,
                name_at,
                args,
            } if name == "line" => {
                if args.len() != 4 {
                    return Err(Refusal::WrongArgumentCount {
                        name: name.clone(),
                        expected: 4,
                        found: args.len(),
                        at: *name_at,
                    });
                }
                let f64_ty = ScalarType::F64;
                let x1 = check_val(&args[0], f64_ty, funcs, vars, arrays, proven)?;
                let y1 = check_val(&args[1], f64_ty, funcs, vars, arrays, proven)?;
                let x2 = check_val(&args[2], f64_ty, funcs, vars, arrays, proven)?;
                let y2 = check_val(&args[3], f64_ty, funcs, vars, arrays, proven)?;
                out.push(Stmt::Line { x1, y1, x2, y2 });
            }
            parse::Stmt::CallStmt {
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
                if sig.ret_ty.is_some() {
                    return Err(Refusal::NonVoidAsStatement {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                let checked_args =
                    check_args(name, *name_at, sig, args, funcs, vars, arrays, proven)?;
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
                    value: check_val(value, ty, funcs, vars, arrays, proven)?,
                    newline: *newline,
                });
            }
        }
        if always_returns(&out[start_len..]) {
            terminated = true;
        }
    }
    Ok(out)
}
