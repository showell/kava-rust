#![deny(dead_code, unused, unreachable_patterns)]

use std::collections::BTreeMap;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct GlobalId(u32);

impl Id for GlobalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("global id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct FuncId(u32);

impl Id for FuncId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("func id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct LocalId(u32);

impl Id for LocalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("local id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum IntExpr {
    Literal { ty: IntegerType, bits: u64 },
    Global { id: GlobalId, ty: IntegerType },
    Local { id: LocalId, ty: IntegerType },
    Binary {
        op: BinOp,
        ty: IntegerType,
        left: Box<IntExpr>,
        right: Box<IntExpr>,
    },
    If {
        ty: IntegerType,
        cond: BoolExpr,
        then_expr: Box<IntExpr>,
        else_expr: Box<IntExpr>,
    },
    Call {
        func: FuncId,
        ty: IntegerType,
        arg: Box<IntExpr>,
    },
}

impl IntExpr {
    pub fn ty(&self) -> IntegerType {
        match self {
            IntExpr::Literal { ty, .. }
            | IntExpr::Global { ty, .. }
            | IntExpr::Local { ty, .. }
            | IntExpr::Binary { ty, .. }
            | IntExpr::If { ty, .. }
            | IntExpr::Call { ty, .. } => *ty,
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum BoolExpr {
    Compare {
        rel: Relation,
        ty: IntegerType,
        left: Box<IntExpr>,
        right: Box<IntExpr>,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FuncDef {
    pub param: LocalId,
    pub param_ty: IntegerType,
    pub ret_ty: IntegerType,
    pub body: IntExpr,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Mutability {
    Const,
    Let,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Bind(GlobalId, IntExpr),
    Assign(GlobalId, IntExpr),
    While {
        cond: BoolExpr,
        body: Vec<Stmt>,
    },
    If {
        cond: BoolExpr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Expect {
        rel: Relation,
        ty: IntegerType,
        left: IntExpr,
        right: IntExpr,
        line: usize,
        column: usize,
    },
    PrintLine(IntExpr),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct CheckedProgram {
    pub global_count: usize,
    pub funcs: Vec<FuncDef>,
    pub stmts: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    EmptyProgram,
    DuplicateGlobal { name: String, at: Position },
    DuplicateFunction { name: String, at: Position },
    AssignToConst { name: String, at: Position },
    UnknownName { name: String, at: Position },
    UnknownFunction { name: String, at: Position },
    LiteralOutOfRange { ty: IntegerType, at: Position },
    TypeMismatch { expected: IntegerType, found: IntegerType, at: Position },
    ExpectedBool { at: Position },
    ExpectedInt { at: Position },
}

impl Refusal {
    pub fn text(&self) -> String {
        match self {
            Refusal::EmptyProgram => "kava: refused: the program is empty\n".to_owned(),
            Refusal::DuplicateGlobal { name, at } => format!(
                "kava: refused: `{name}` is already defined (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::DuplicateFunction { name, at } => format!(
                "kava: refused: function `{name}` is already defined (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::AssignToConst { name, at } => format!(
                "kava: refused: cannot assign to const `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownName { name, at } => format!(
                "kava: refused: unknown name `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownFunction { name, at } => format!(
                "kava: refused: unknown function `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::LiteralOutOfRange { ty, at } => format!(
                "kava: refused: integer literal does not fit in {} (line {}, column {})\n",
                ty.as_str(),
                at.line,
                at.column
            ),
            Refusal::TypeMismatch { expected, found, at } => format!(
                "kava: refused: expected {}, got {} (line {}, column {})\n",
                expected.as_str(),
                found.as_str(),
                at.line,
                at.column
            ),
            Refusal::ExpectedBool { at } => format!(
                "kava: refused: expected a boolean condition (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectedInt { at } => format!(
                "kava: refused: expected an integer expression (line {}, column {})\n",
                at.line, at.column
            ),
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

#[derive(Copy, Clone)]
struct FuncSig {
    id: FuncId,
    param_ty: IntegerType,
    ret_ty: IntegerType,
}

#[derive(Copy, Clone)]
struct GlobalInfo {
    id: GlobalId,
    ty: IntegerType,
    mutability: Mutability,
}

struct Scope<'a> {
    funcs: &'a BTreeMap<String, FuncSig>,
    globals: &'a BTreeMap<String, GlobalInfo>,
    param: Option<(&'a str, LocalId, IntegerType)>,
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

fn infer_int_type(expr: &parse::Expr, scope: &Scope<'_>) -> Option<IntegerType> {
    match expr {
        parse::Expr::Integer(_, _) => None,
        parse::Expr::Name(name, _) => {
            if let Some((pname, _, ty)) = scope.param {
                if name == pname {
                    return Some(ty);
                }
            }
            scope.globals.get(name).map(|g| g.ty)
        }
        parse::Expr::Binary { left, right, .. } => {
            infer_int_type(left, scope).or_else(|| infer_int_type(right, scope))
        }
        parse::Expr::Ternary {
            then_expr,
            else_expr,
            ..
        } => infer_int_type(then_expr, scope).or_else(|| infer_int_type(else_expr, scope)),
        parse::Expr::Call { name, .. } => scope.funcs.get(name).map(|f| f.ret_ty),
        parse::Expr::Compare { .. } => None,
    }
}

fn check_int(
    expr: &parse::Expr,
    expected: IntegerType,
    scope: &Scope<'_>,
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
            if let Some((param_name, local_id, ty)) = scope.param {
                if name == param_name {
                    if ty != expected {
                        return Err(Refusal::TypeMismatch {
                            expected,
                            found: ty,
                            at: *at,
                        });
                    }
                    return Ok(IntExpr::Local { id: local_id, ty });
                }
            }
            let info = scope
                .globals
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
            Ok(IntExpr::Global {
                id: info.id,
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
            left: Box::new(check_int(left, expected, scope)?),
            right: Box::new(check_int(right, expected, scope)?),
        }),
        parse::Expr::Compare { at, .. } => Err(Refusal::ExpectedInt { at: *at }),
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            at,
        } => {
            let checked_cond = check_bool(cond, scope, *at)?;
            let checked_then = check_int(then_expr, expected, scope)?;
            let checked_else = check_int(else_expr, expected, scope)?;
            Ok(IntExpr::If {
                ty: expected,
                cond: checked_cond,
                then_expr: Box::new(checked_then),
                else_expr: Box::new(checked_else),
            })
        }
        parse::Expr::Call { name, name_at, arg } => {
            let sig = scope
                .funcs
                .get(name)
                .copied()
                .ok_or_else(|| Refusal::UnknownFunction {
                    name: name.clone(),
                    at: *name_at,
                })?;
            if sig.ret_ty != expected {
                return Err(Refusal::TypeMismatch {
                    expected,
                    found: sig.ret_ty,
                    at: *name_at,
                });
            }
            let checked_arg = check_int(arg, sig.param_ty, scope)?;
            Ok(IntExpr::Call {
                func: sig.id,
                ty: sig.ret_ty,
                arg: Box::new(checked_arg),
            })
        }
    }
}

fn check_pair(
    left: &parse::Expr,
    right: &parse::Expr,
    scope: &Scope<'_>,
) -> Result<(IntegerType, IntExpr, IntExpr), Refusal> {
    let ty = infer_int_type(left, scope)
        .or_else(|| infer_int_type(right, scope))
        .unwrap_or(IntegerType::I64);
    let cl = check_int(left, ty, scope)?;
    let cr = check_int(right, ty, scope)?;
    Ok((ty, cl, cr))
}

fn check_bool(expr: &parse::Expr, scope: &Scope<'_>, at: Position) -> Result<BoolExpr, Refusal> {
    match expr {
        parse::Expr::Compare {
            rel,
            left,
            right,
            at: _,
        } => {
            let (ty, cl, cr) = check_pair(left, right, scope)?;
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

fn bind_global(
    name: &str,
    name_at: Position,
    ty: parse::IntType,
    value: &parse::Expr,
    mutability: Mutability,
    func_names: &BTreeMap<String, FuncSig>,
    global_table: &mut PrimaryMap<GlobalId, ()>,
    global_names: &mut BTreeMap<String, GlobalInfo>,
) -> Result<Stmt, Refusal> {
    if global_names.contains_key(name) {
        return Err(Refusal::DuplicateGlobal {
            name: name.to_owned(),
            at: name_at,
        });
    }
    let ty = int_type_of(ty);
    let scope = Scope {
        funcs: func_names,
        globals: global_names,
        param: None,
    };
    let checked = check_int(value, ty, &scope)?;
    let id = global_table.push(());
    global_names.insert(
        name.to_owned(),
        GlobalInfo {
            id,
            ty,
            mutability,
        },
    );
    Ok(Stmt::Bind(id, checked))
}

fn check_stmts(
    stmts_in: &[parse::Stmt],
    func_names: &BTreeMap<String, FuncSig>,
    global_table: &mut PrimaryMap<GlobalId, ()>,
    global_names: &mut BTreeMap<String, GlobalInfo>,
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
                out.push(bind_global(
                    name,
                    *name_at,
                    *ty,
                    value,
                    Mutability::Const,
                    func_names,
                    global_table,
                    global_names,
                )?);
            }
            parse::Stmt::Let {
                name,
                name_at,
                ty,
                value,
            } => {
                out.push(bind_global(
                    name,
                    *name_at,
                    *ty,
                    value,
                    Mutability::Let,
                    func_names,
                    global_table,
                    global_names,
                )?);
            }
            parse::Stmt::Assign {
                name,
                name_at,
                value,
            } => {
                let info = global_names
                    .get(name)
                    .copied()
                    .ok_or_else(|| Refusal::UnknownName {
                        name: name.clone(),
                        at: *name_at,
                    })?;
                if info.mutability == Mutability::Const {
                    return Err(Refusal::AssignToConst {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                let scope = Scope {
                    funcs: func_names,
                    globals: global_names,
                    param: None,
                };
                let checked = check_int(value, info.ty, &scope)?;
                out.push(Stmt::Assign(info.id, checked));
            }
            parse::Stmt::While {
                cond,
                cond_at,
                body,
            } => {
                let scope = Scope {
                    funcs: func_names,
                    globals: global_names,
                    param: None,
                };
                let checked_cond = check_bool(cond, &scope, *cond_at)?;
                let mut inner_names = global_names.clone();
                let checked_body =
                    check_stmts(body, func_names, global_table, &mut inner_names)?;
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
                let scope = Scope {
                    funcs: func_names,
                    globals: global_names,
                    param: None,
                };
                let checked_cond = check_bool(cond, &scope, *cond_at)?;
                let mut then_names = global_names.clone();
                let checked_then =
                    check_stmts(then_body, func_names, global_table, &mut then_names)?;
                let mut else_names = global_names.clone();
                let checked_else =
                    check_stmts(else_body, func_names, global_table, &mut else_names)?;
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
                let scope = Scope {
                    funcs: func_names,
                    globals: global_names,
                    param: None,
                };
                let (ty, cl, cr) = check_pair(left, right, &scope)?;
                out.push(Stmt::Expect {
                    rel: relation_of(*rel),
                    ty,
                    left: cl,
                    right: cr,
                    line: at.line,
                    column: at.column,
                });
            }
            parse::Stmt::PrintLine { value } => {
                let scope = Scope {
                    funcs: func_names,
                    globals: global_names,
                    param: None,
                };
                let ty = infer_int_type(value, &scope).ok_or_else(|| Refusal::ExpectedInt {
                    at: expr_pos(value),
                })?;
                let checked = check_int(value, ty, &scope)?;
                out.push(Stmt::PrintLine(checked));
            }
        }
    }
    Ok(out)
}

pub fn run(program: &parse::Program) -> Result<CheckedProgram, Refusal> {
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
        func_names.insert(
            f.name.clone(),
            FuncSig {
                id,
                param_ty: int_type_of(f.param_ty),
                ret_ty: int_type_of(f.ret_ty),
            },
        );
    }

    let empty_globals = BTreeMap::new();
    let mut checked_funcs = Vec::with_capacity(program.funcs.len());
    for f in &program.funcs {
        let mut locals: PrimaryMap<LocalId, ()> = PrimaryMap::new();
        let param_id = locals.push(());
        let param_ty = int_type_of(f.param_ty);
        let ret_ty = int_type_of(f.ret_ty);
        let scope = Scope {
            funcs: &func_names,
            globals: &empty_globals,
            param: Some((&f.param, param_id, param_ty)),
        };
        let body = check_int(&f.body, ret_ty, &scope)?;
        checked_funcs.push(FuncDef {
            param: param_id,
            param_ty,
            ret_ty,
            body,
        });
    }

    let mut global_table: PrimaryMap<GlobalId, ()> = PrimaryMap::new();
    let mut global_names: BTreeMap<String, GlobalInfo> = BTreeMap::new();
    let stmts = check_stmts(
        &program.stmts,
        &func_names,
        &mut global_table,
        &mut global_names,
    )?;

    Ok(CheckedProgram {
        global_count: global_table.len(),
        funcs: checked_funcs,
        stmts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_fib_recursive_and_rejects_int_condition() {
        let src = b"function fib(n: i64): i64 {\n  return n < 2 ? n : fib(n - 1) + fib(n - 2);\n}\nprint_line(fib(15));\n";
        let checked = run(&parse::run(&kava_lex::run(src).unwrap()).unwrap()).unwrap();
        assert_eq!(checked.funcs.len(), 1);
        assert_eq!(checked.stmts.len(), 1);

        let bad = b"function bad(n: i64): i64 { return n ? 1 : 2; }\n";
        let err = run(&parse::run(&kava_lex::run(bad).unwrap()).unwrap()).unwrap_err();
        assert!(matches!(err, Refusal::ExpectedBool { .. }));
    }

    #[test]
    fn refuses_assigning_to_const() {
        let bad = b"const x: i64 = 1;\nx = 2;\n";
        let err = run(&parse::run(&kava_lex::run(bad).unwrap()).unwrap()).unwrap_err();
        assert!(matches!(err, Refusal::AssignToConst { .. }));
    }

    #[test]
    fn reports_exact_position_for_less_as_i64() {
        let bad = b"\nconst x: i64 = 1 < 2;\n";
        let err = run(&parse::run(&kava_lex::run(bad).unwrap()).unwrap()).unwrap_err();
        assert_eq!(
            err,
            Refusal::ExpectedInt {
                at: Position { line: 2, column: 18 }
            }
        );
    }

    #[test]
    fn enforces_integer_ranges_and_mismatches() {
        let over = b"const x: u8 = 256;\n";
        let err = run(&parse::run(&kava_lex::run(over).unwrap()).unwrap()).unwrap_err();
        assert!(matches!(err, Refusal::LiteralOutOfRange { ty: IntegerType::U8, .. }));

        let mismatch = b"const a: u8 = 1;\nconst b: u32 = a;\n";
        let err = run(&parse::run(&kava_lex::run(mismatch).unwrap()).unwrap()).unwrap_err();
        assert!(matches!(err, Refusal::TypeMismatch { .. }));
    }
}
