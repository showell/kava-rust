#![deny(dead_code, unused, unreachable_patterns)]

use std::collections::BTreeMap;

use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::{Id, PrimaryMap};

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
    I64(i64),
    Global(GlobalId),
    Local(LocalId),
    Add(Box<IntExpr>, Box<IntExpr>),
    Sub(Box<IntExpr>, Box<IntExpr>),
    If {
        cond: BoolExpr,
        then_expr: Box<IntExpr>,
        else_expr: Box<IntExpr>,
    },
    Call {
        func: FuncId,
        arg: Box<IntExpr>,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum BoolExpr {
    Less(Box<IntExpr>, Box<IntExpr>),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FuncDef {
    pub param: LocalId,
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
    I64OutOfRange { at: Position },
    ExpectedBool { at: Position },
    ExpectedI64 { at: Position },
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
            Refusal::I64OutOfRange { at } => format!(
                "kava: refused: integer literal does not fit in i64 (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectedBool { at } => format!(
                "kava: refused: expected a boolean condition (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::ExpectedI64 { at } => format!(
                "kava: refused: expected an i64 expression (line {}, column {})\n",
                at.line, at.column
            ),
        }
    }
}

struct Scope<'a> {
    funcs: &'a BTreeMap<String, FuncId>,
    globals: &'a BTreeMap<String, GlobalId>,
    param: Option<(&'a str, LocalId)>,
}

fn check_int(expr: &parse::Expr, scope: &Scope<'_>) -> Result<IntExpr, Refusal> {
    match expr {
        parse::Expr::Integer(mag, at) => {
            let value = i64::try_from(mag.bits()).map_err(|_| Refusal::I64OutOfRange { at: *at })?;
            Ok(IntExpr::I64(value))
        }
        parse::Expr::Name(name, at) => {
            if let Some((param_name, local_id)) = scope.param {
                if name == param_name {
                    return Ok(IntExpr::Local(local_id));
                }
            }
            let id = scope
                .globals
                .get(name)
                .copied()
                .ok_or_else(|| Refusal::UnknownName {
                    name: name.clone(),
                    at: *at,
                })?;
            Ok(IntExpr::Global(id))
        }
        parse::Expr::Add(left, right) => Ok(IntExpr::Add(
            Box::new(check_int(left, scope)?),
            Box::new(check_int(right, scope)?),
        )),
        parse::Expr::Sub(left, right) => Ok(IntExpr::Sub(
            Box::new(check_int(left, scope)?),
            Box::new(check_int(right, scope)?),
        )),
        parse::Expr::Less(_, _, at) => Err(Refusal::ExpectedI64 { at: *at }),
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            at,
        } => {
            let checked_cond = check_bool(cond, scope, *at)?;
            let checked_then = check_int(then_expr, scope)?;
            let checked_else = check_int(else_expr, scope)?;
            Ok(IntExpr::If {
                cond: checked_cond,
                then_expr: Box::new(checked_then),
                else_expr: Box::new(checked_else),
            })
        }
        parse::Expr::Call { name, name_at, arg } => {
            let func = scope
                .funcs
                .get(name)
                .copied()
                .ok_or_else(|| Refusal::UnknownFunction {
                    name: name.clone(),
                    at: *name_at,
                })?;
            let checked_arg = check_int(arg, scope)?;
            Ok(IntExpr::Call {
                func,
                arg: Box::new(checked_arg),
            })
        }
    }
}

fn check_bool(expr: &parse::Expr, scope: &Scope<'_>, at: Position) -> Result<BoolExpr, Refusal> {
    match expr {
        parse::Expr::Less(left, right, _) => Ok(BoolExpr::Less(
            Box::new(check_int(left, scope)?),
            Box::new(check_int(right, scope)?),
        )),
        parse::Expr::Integer(_, _)
        | parse::Expr::Name(_, _)
        | parse::Expr::Add(_, _)
        | parse::Expr::Sub(_, _)
        | parse::Expr::Ternary { .. }
        | parse::Expr::Call { .. } => Err(Refusal::ExpectedBool { at }),
    }
}

pub fn run(program: &parse::Program) -> Result<CheckedProgram, Refusal> {
    if program.funcs.is_empty() && program.stmts.is_empty() {
        return Err(Refusal::EmptyProgram);
    }

    let mut func_table: PrimaryMap<FuncId, ()> = PrimaryMap::new();
    let mut func_names: BTreeMap<String, FuncId> = BTreeMap::new();
    for f in &program.funcs {
        if func_names.contains_key(&f.name) {
            return Err(Refusal::DuplicateFunction {
                name: f.name.clone(),
                at: f.name_at,
            });
        }
        let id = func_table.push(());
        func_names.insert(f.name.clone(), id);
    }

    let empty_globals = BTreeMap::new();
    let mut checked_funcs = Vec::with_capacity(program.funcs.len());
    for f in &program.funcs {
        let mut locals: PrimaryMap<LocalId, ()> = PrimaryMap::new();
        let param_id = locals.push(());
        let scope = Scope {
            funcs: &func_names,
            globals: &empty_globals,
            param: Some((&f.param, param_id)),
        };
        let body = check_int(&f.body, &scope)?;
        checked_funcs.push(FuncDef {
            param: param_id,
            body,
        });
    }

    let mut global_table: PrimaryMap<GlobalId, ()> = PrimaryMap::new();
    let mut global_names: BTreeMap<String, GlobalId> = BTreeMap::new();
    let mut global_mutability: BTreeMap<String, Mutability> = BTreeMap::new();
    let stmts = check_stmts(
        &program.stmts,
        &func_names,
        &mut global_table,
        &mut global_names,
        &mut global_mutability,
    )?;

    Ok(CheckedProgram {
        global_count: global_table.len(),
        funcs: checked_funcs,
        stmts,
    })
}

fn bind_global(
    name: &str,
    name_at: Position,
    value: &parse::Expr,
    mutability: Mutability,
    func_names: &BTreeMap<String, FuncId>,
    global_table: &mut PrimaryMap<GlobalId, ()>,
    global_names: &mut BTreeMap<String, GlobalId>,
    global_mutability: &mut BTreeMap<String, Mutability>,
) -> Result<Stmt, Refusal> {
    if global_names.contains_key(name) {
        return Err(Refusal::DuplicateGlobal {
            name: name.to_owned(),
            at: name_at,
        });
    }
    let scope = Scope {
        funcs: func_names,
        globals: global_names,
        param: None,
    };
    let checked = check_int(value, &scope)?;
    let id = global_table.push(());
    global_names.insert(name.to_owned(), id);
    global_mutability.insert(name.to_owned(), mutability);
    Ok(Stmt::Bind(id, checked))
}

fn check_stmts(
    stmts_in: &[parse::Stmt],
    func_names: &BTreeMap<String, FuncId>,
    global_table: &mut PrimaryMap<GlobalId, ()>,
    global_names: &mut BTreeMap<String, GlobalId>,
    global_mutability: &mut BTreeMap<String, Mutability>,
) -> Result<Vec<Stmt>, Refusal> {
    let mut out = Vec::with_capacity(stmts_in.len());
    for stmt in stmts_in {
        match stmt {
            parse::Stmt::ConstI64 {
                name,
                name_at,
                value,
            } => {
                let bound = bind_global(
                    name,
                    *name_at,
                    value,
                    Mutability::Const,
                    func_names,
                    global_table,
                    global_names,
                    global_mutability,
                )?;
                out.push(bound);
            }
            parse::Stmt::LetI64 {
                name,
                name_at,
                value,
            } => {
                let bound = bind_global(
                    name,
                    *name_at,
                    value,
                    Mutability::Let,
                    func_names,
                    global_table,
                    global_names,
                    global_mutability,
                )?;
                out.push(bound);
            }
            parse::Stmt::Assign {
                name,
                name_at,
                value,
            } => {
                let id = global_names
                    .get(name)
                    .copied()
                    .ok_or_else(|| Refusal::UnknownName {
                        name: name.clone(),
                        at: *name_at,
                    })?;
                if global_mutability.get(name) == Some(&Mutability::Const) {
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
                let checked = check_int(value, &scope)?;
                out.push(Stmt::Assign(id, checked));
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
                let mut inner_mut = global_mutability.clone();
                let checked_body = check_stmts(
                    body,
                    func_names,
                    global_table,
                    &mut inner_names,
                    &mut inner_mut,
                )?;
                out.push(Stmt::While {
                    cond: checked_cond,
                    body: checked_body,
                });
            }
            parse::Stmt::PrintLine { value } => {
                let scope = Scope {
                    funcs: func_names,
                    globals: global_names,
                    param: None,
                };
                let checked = check_int(value, &scope)?;
                out.push(Stmt::PrintLine(checked));
            }
        }
    }
    Ok(out)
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
            Refusal::ExpectedI64 {
                at: Position { line: 2, column: 18 }
            }
        );
    }
}
