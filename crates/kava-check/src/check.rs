use std::collections::BTreeMap;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, IntegerType, PrimaryMap, Relation};

use crate::ir::{BoolExpr, CheckedProgram, FuncDef, FuncId, GlobalId, IntExpr, LocalId, Stmt, Var};
use crate::refusal::Refusal;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Mutability {
    Const,
    Let,
}

#[derive(Clone)]
struct FuncSig {
    id: FuncId,
    params: Vec<IntegerType>,
    ret_ty: Option<IntegerType>,
}

#[derive(Copy, Clone)]
struct VarInfo {
    var: Var,
    ty: IntegerType,
    mutability: Mutability,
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

fn int_type_of(ty: parse::IntType) -> IntegerType {
    match ty {
        parse::IntType::U8 => IntegerType::U8,
        parse::IntType::U32 => IntegerType::U32,
        parse::IntType::I32 => IntegerType::I32,
        parse::IntType::U64 => IntegerType::U64,
        parse::IntType::I64 => IntegerType::I64,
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
        | parse::Expr::Name(_, at)
        | parse::Expr::Binary { at, .. }
        | parse::Expr::Compare { at, .. }
        | parse::Expr::Ternary { at, .. }
        | parse::Expr::Call { name_at: at, .. } => *at,
    }
}

fn infer_int_type(
    expr: &parse::Expr,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
) -> Option<IntegerType> {
    match expr {
        parse::Expr::Integer(_, _) | parse::Expr::Compare { .. } => None,
        parse::Expr::Name(name, _) => vars.get(name).map(|v| v.ty),
        parse::Expr::Binary { left, right, .. } => {
            infer_int_type(left, funcs, vars).or_else(|| infer_int_type(right, funcs, vars))
        }
        parse::Expr::Ternary {
            then_expr,
            else_expr,
            ..
        } => infer_int_type(then_expr, funcs, vars).or_else(|| infer_int_type(else_expr, funcs, vars)),
        parse::Expr::Call { name, .. } => funcs.get(name).and_then(|f| f.ret_ty),
    }
}

fn check_args(
    name: &str,
    name_at: Position,
    sig: &FuncSig,
    args: &[parse::Expr],
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
) -> Result<Vec<IntExpr>, Refusal> {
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
        checked.push(check_int(arg, param_ty, funcs, vars)?);
    }
    Ok(checked)
}

fn check_int(
    expr: &parse::Expr,
    expected: IntegerType,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
) -> Result<IntExpr, Refusal> {
    match expr {
        parse::Expr::Integer(mag, at) => {
            let bits = mag.bits();
            if !expected.fits_literal(bits) {
                return Err(Refusal::LiteralOutOfRange {
                    ty: expected,
                    at: *at,
                });
            }
            Ok(IntExpr::Literal { ty: expected, bits })
        }
        parse::Expr::Name(name, at) => {
            let info = vars
                .get(name)
                .copied()
                .ok_or_else(|| Refusal::UnknownName {
                    name: name.clone(),
                    at: *at,
                })?;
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
        }
        parse::Expr::Binary {
            op,
            left,
            right,
            at: _,
        } => Ok(IntExpr::Binary {
            op: binop_of(*op),
            ty: expected,
            left: Box::new(check_int(left, expected, funcs, vars)?),
            right: Box::new(check_int(right, expected, funcs, vars)?),
        }),
        parse::Expr::Compare { at, .. } => Err(Refusal::ExpectedInt { at: *at }),
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            at,
        } => Ok(IntExpr::If {
            ty: expected,
            cond: check_bool(cond, funcs, vars, *at)?,
            then_expr: Box::new(check_int(then_expr, expected, funcs, vars)?),
            else_expr: Box::new(check_int(else_expr, expected, funcs, vars)?),
        }),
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
            let checked_args = check_args(name, *name_at, sig, args, funcs, vars)?;
            Ok(IntExpr::Call {
                func: sig.id,
                ty: ret_ty,
                args: checked_args,
            })
        }
    }
}

fn check_pair(
    left: &parse::Expr,
    right: &parse::Expr,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
) -> Result<(IntegerType, IntExpr, IntExpr), Refusal> {
    let ty = infer_int_type(left, funcs, vars)
        .or_else(|| infer_int_type(right, funcs, vars))
        .unwrap_or(IntegerType::I64);
    Ok((
        ty,
        check_int(left, ty, funcs, vars)?,
        check_int(right, ty, funcs, vars)?,
    ))
}

fn check_bool(
    expr: &parse::Expr,
    funcs: &BTreeMap<String, FuncSig>,
    vars: &BTreeMap<String, VarInfo>,
    at: Position,
) -> Result<BoolExpr, Refusal> {
    match expr {
        parse::Expr::Compare {
            rel,
            left,
            right,
            at: _,
        } => {
            let (ty, cl, cr) = check_pair(left, right, funcs, vars)?;
            Ok(BoolExpr::Compare {
                rel: relation_of(*rel),
                ty,
                left: Box::new(cl),
                right: Box::new(cr),
            })
        }
        parse::Expr::Integer(_, _)
        | parse::Expr::Name(_, _)
        | parse::Expr::Binary { .. }
        | parse::Expr::Ternary { .. }
        | parse::Expr::Call { .. } => Err(Refusal::ExpectedBool { at }),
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
        | Stmt::While { .. }
        | Stmt::Expect { .. }
        | Stmt::CallVoid { .. }
        | Stmt::PrintLine(_) => false,
    })
}

fn bind_var(
    name: &str,
    name_at: Position,
    ty: parse::IntType,
    value: &parse::Expr,
    mutability: Mutability,
    funcs: &BTreeMap<String, FuncSig>,
    frame: &mut Frame<'_>,
    vars: &mut BTreeMap<String, VarInfo>,
) -> Result<Stmt, Refusal> {
    if vars.contains_key(name) {
        return Err(Refusal::DuplicateName {
            name: name.to_owned(),
            at: name_at,
        });
    }
    let ty = int_type_of(ty);
    let checked = check_int(value, ty, funcs, vars)?;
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
    in_func: Option<Option<IntegerType>>,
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
                out.push(bind_var(name, *name_at, *ty, value, Mutability::Const, funcs, frame, vars)?);
            }
            parse::Stmt::Let {
                name,
                name_at,
                ty,
                value,
            } => {
                out.push(bind_var(name, *name_at, *ty, value, Mutability::Let, funcs, frame, vars)?);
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
                out.push(Stmt::Assign(info.var, check_int(value, info.ty, funcs, vars)?));
            }
            parse::Stmt::While {
                cond,
                cond_at,
                body,
            } => {
                let checked_cond = check_bool(cond, funcs, vars, *cond_at)?;
                let mut inner_vars = vars.clone();
                let checked_body = check_stmts(body, funcs, frame, &mut inner_vars, in_func)?;
                out.push(Stmt::While {
                    cond: checked_cond,
                    body: checked_body,
                });
            }
            parse::Stmt::If {
                cond,
                cond_at,
                then_body,
                else_body,
            } => {
                let checked_cond = check_bool(cond, funcs, vars, *cond_at)?;
                let mut then_vars = vars.clone();
                let checked_then = check_stmts(then_body, funcs, frame, &mut then_vars, in_func)?;
                let mut else_vars = vars.clone();
                let checked_else = check_stmts(else_body, funcs, frame, &mut else_vars, in_func)?;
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
                let (ty, cl, cr) = check_pair(left, right, funcs, vars)?;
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
                    out.push(Stmt::Return(Some(check_int(expr, ret_ty, funcs, vars)?)));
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
                let checked_args = check_args(name, *name_at, sig, args, funcs, vars)?;
                out.push(Stmt::CallVoid {
                    func: sig.id,
                    args: checked_args,
                });
            }
            parse::Stmt::PrintLine { value } => {
                let ty = infer_int_type(value, funcs, vars).ok_or_else(|| Refusal::ExpectedInt {
                    at: expr_pos(value),
                })?;
                out.push(Stmt::PrintLine(check_int(value, ty, funcs, vars)?));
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
            parse::ReturnType::Int(t) => Some(int_type_of(t)),
            parse::ReturnType::Void => None,
        };
        func_names.insert(
            f.name.clone(),
            FuncSig {
                id,
                params: f.params.iter().map(|p| int_type_of(p.ty)).collect(),
                ret_ty,
            },
        );
    }

    let mut checked_funcs = Vec::with_capacity(program.funcs.len());
    for f in &program.funcs {
        let mut locals: PrimaryMap<LocalId, ()> = PrimaryMap::new();
        let mut local_vars: BTreeMap<String, VarInfo> = BTreeMap::new();
        let mut param_ids = Vec::with_capacity(f.params.len());
        for p in &f.params {
            if local_vars.contains_key(&p.name) {
                return Err(Refusal::DuplicateName {
                    name: p.name.clone(),
                    at: p.at,
                });
            }
            let id = locals.push(());
            param_ids.push(id);
            local_vars.insert(
                p.name.clone(),
                VarInfo {
                    var: Var::Local(id),
                    ty: int_type_of(p.ty),
                    mutability: Mutability::Const,
                },
            );
        }
        let ret_ty = match f.ret_ty {
            parse::ReturnType::Int(t) => Some(int_type_of(t)),
            parse::ReturnType::Void => None,
        };
        let mut frame = Frame::Local(&mut locals);
        let body = check_stmts(&f.body, &func_names, &mut frame, &mut local_vars, Some(ret_ty))?;
        if ret_ty.is_some() && !always_returns(&body) {
            return Err(Refusal::MissingReturn {
                name: f.name.clone(),
                at: f.end_at,
            });
        }
        checked_funcs.push(FuncDef {
            params: param_ids,
            local_count: locals.len(),
            ret_ty,
            body,
        });
    }

    let mut global_table: PrimaryMap<GlobalId, ()> = PrimaryMap::new();
    let mut global_vars: BTreeMap<String, VarInfo> = BTreeMap::new();
    let mut frame = Frame::Global(&mut global_table);
    let stmts = check_stmts(&program.stmts, &func_names, &mut frame, &mut global_vars, None)?;

    Ok(CheckedProgram {
        global_count: global_table.len(),
        funcs: checked_funcs,
        stmts,
    })
}
