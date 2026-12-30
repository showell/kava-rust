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

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Expr {
    I64(i64),
    Global(GlobalId),
    Add(Box<Expr>, Box<Expr>),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Bind(GlobalId, Expr),
    PrintLine(Expr),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct CheckedProgram {
    pub global_count: usize,
    pub stmts: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    EmptyProgram,
    DuplicateGlobal { name: String, at: Position },
    UnknownName { name: String, at: Position },
    I64OutOfRange { at: Position },
}

impl Refusal {
    pub fn text(&self) -> String {
        match self {
            Refusal::EmptyProgram => "kava: refused: the program is empty\n".to_owned(),
            Refusal::DuplicateGlobal { name, at } => format!(
                "kava: refused: `{name}` is already defined (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::UnknownName { name, at } => format!(
                "kava: refused: unknown name `{name}` (line {}, column {})\n",
                at.line, at.column
            ),
            Refusal::I64OutOfRange { at } => format!(
                "kava: refused: integer literal does not fit in i64 (line {}, column {})\n",
                at.line, at.column
            ),
        }
    }
}

fn check_expr(
    expr: &parse::Expr,
    globals: &BTreeMap<String, GlobalId>,
) -> Result<Expr, Refusal> {
    match expr {
        parse::Expr::Integer(mag, at) => {
            let value = i64::try_from(mag.bits()).map_err(|_| Refusal::I64OutOfRange { at: *at })?;
            Ok(Expr::I64(value))
        }
        parse::Expr::Name(name, at) => {
            let id = globals
                .get(name)
                .copied()
                .ok_or_else(|| Refusal::UnknownName {
                    name: name.clone(),
                    at: *at,
                })?;
            Ok(Expr::Global(id))
        }
        parse::Expr::Add(left, right) => Ok(Expr::Add(
            Box::new(check_expr(left, globals)?),
            Box::new(check_expr(right, globals)?),
        )),
    }
}

pub fn run(program: &parse::Program) -> Result<CheckedProgram, Refusal> {
    if program.stmts.is_empty() {
        return Err(Refusal::EmptyProgram);
    }
    let mut table: PrimaryMap<GlobalId, ()> = PrimaryMap::new();
    let mut names: BTreeMap<String, GlobalId> = BTreeMap::new();
    let mut stmts = Vec::with_capacity(program.stmts.len());

    for stmt in &program.stmts {
        match stmt {
            parse::Stmt::ConstI64 {
                name,
                name_at,
                value,
            } => {
                if names.contains_key(name) {
                    return Err(Refusal::DuplicateGlobal {
                        name: name.clone(),
                        at: *name_at,
                    });
                }
                let checked = check_expr(value, &names)?;
                let id = table.push(());
                names.insert(name.clone(), id);
                stmts.push(Stmt::Bind(id, checked));
            }
            parse::Stmt::PrintLine { value } => {
                let checked = check_expr(value, &names)?;
                stmts.push(Stmt::PrintLine(checked));
            }
        }
    }

    Ok(CheckedProgram {
        global_count: table.len(),
        stmts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_j11_i64_and_rejects_unknown_name() {
        let src = b"const i: i64 = 1;\nconst ten: i64 = 10;\nconst j: i64 = ten + i;\nprint_line(j);\n";
        let checked = run(&parse::run(&kava_lex::run(src).unwrap()).unwrap()).unwrap();
        assert_eq!(checked.global_count, 3);
        assert_eq!(checked.stmts.len(), 4);

        let bad = b"print_line(missing);\n";
        let err = run(&parse::run(&kava_lex::run(bad).unwrap()).unwrap()).unwrap_err();
        assert!(matches!(err, Refusal::UnknownName { .. }));
    }
}
