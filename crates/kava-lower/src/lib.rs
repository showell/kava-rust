#![deny(dead_code, unused, unreachable_patterns)]

use kava_check::{CheckedProgram, Expr, GlobalId, Stmt as CheckedStmt};
use kava_vocab::{Id, PrimaryMap};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct IntValue(u32);

impl Id for IntValue {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("value id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Op {
    ConstI64(i64),
    LoadGlobal(GlobalId),
    AddI64(IntValue, IntValue),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Def(IntValue, Op),
    StoreGlobal(GlobalId, IntValue),
    PrintI64(IntValue),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerProgram {
    pub global_count: usize,
    pub value_count: usize,
    pub stmts: Vec<Stmt>,
}

fn lower_expr(expr: &Expr, values: &mut PrimaryMap<IntValue, ()>, out: &mut Vec<Stmt>) -> IntValue {
    match expr {
        Expr::I64(n) => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::ConstI64(*n)));
            id
        }
        Expr::Global(global) => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::LoadGlobal(*global)));
            id
        }
        Expr::Add(left, right) => {
            let l = lower_expr(left, values, out);
            let r = lower_expr(right, values, out);
            let id = values.push(());
            out.push(Stmt::Def(id, Op::AddI64(l, r)));
            id
        }
    }
}

pub fn run(program: &CheckedProgram) -> LowerProgram {
    let mut values: PrimaryMap<IntValue, ()> = PrimaryMap::new();
    let mut stmts = Vec::new();
    for stmt in &program.stmts {
        match stmt {
            CheckedStmt::Bind(global, expr) => {
                let value = lower_expr(expr, &mut values, &mut stmts);
                stmts.push(Stmt::StoreGlobal(*global, value));
            }
            CheckedStmt::PrintLine(expr) => {
                let value = lower_expr(expr, &mut values, &mut stmts);
                stmts.push(Stmt::PrintI64(value));
            }
        }
    }
    LowerProgram {
        global_count: program.global_count,
        value_count: values.len(),
        stmts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowers_j11_i64_in_evaluation_order() {
        let checked = CheckedProgram {
            global_count: 3,
            stmts: vec![
                CheckedStmt::Bind(GlobalId::from_index(0), Expr::I64(1)),
                CheckedStmt::Bind(GlobalId::from_index(1), Expr::I64(10)),
                CheckedStmt::Bind(
                    GlobalId::from_index(2),
                    Expr::Add(
                        Box::new(Expr::Global(GlobalId::from_index(1))),
                        Box::new(Expr::Global(GlobalId::from_index(0))),
                    ),
                ),
                CheckedStmt::PrintLine(Expr::Global(GlobalId::from_index(2))),
            ],
        };
        let lowered = run(&checked);
        assert_eq!(lowered.global_count, 3);
        assert_eq!(lowered.value_count, 6);
        assert_eq!(lowered.stmts.len(), 10);
    }
}
