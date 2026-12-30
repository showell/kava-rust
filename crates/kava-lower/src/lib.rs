#![deny(dead_code, unused, unreachable_patterns)]

pub use kava_check::FuncId;
use kava_check::{BoolExpr, CheckedProgram, GlobalId, IntExpr, LocalId, Stmt as CheckedStmt};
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
    LoadLocal(LocalId),
    AddI64(IntValue, IntValue),
    SubI64(IntValue, IntValue),
    Call(FuncId, IntValue),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Cond {
    LessI64(IntValue, IntValue),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Def(IntValue, Op),
    IfElse {
        cond: Cond,
        then_stmts: Vec<Stmt>,
        then_result: IntValue,
        else_stmts: Vec<Stmt>,
        else_result: IntValue,
        dst: IntValue,
    },
    While {
        cond_stmts: Vec<Stmt>,
        cond: Cond,
        body: Vec<Stmt>,
    },
    StoreGlobal(GlobalId, IntValue),
    PrintI64(IntValue),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerFunc {
    pub param: LocalId,
    pub value_count: usize,
    pub body: Vec<Stmt>,
    pub ret: IntValue,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerProgram {
    pub global_count: usize,
    pub funcs: Vec<LowerFunc>,
    pub main_value_count: usize,
    pub stmts: Vec<Stmt>,
}

fn lower_int(expr: &IntExpr, values: &mut PrimaryMap<IntValue, ()>, out: &mut Vec<Stmt>) -> IntValue {
    match expr {
        IntExpr::I64(n) => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::ConstI64(*n)));
            id
        }
        IntExpr::Global(global) => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::LoadGlobal(*global)));
            id
        }
        IntExpr::Local(local) => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::LoadLocal(*local)));
            id
        }
        IntExpr::Add(left, right) => {
            let l = lower_int(left, values, out);
            let r = lower_int(right, values, out);
            let id = values.push(());
            out.push(Stmt::Def(id, Op::AddI64(l, r)));
            id
        }
        IntExpr::Sub(left, right) => {
            let l = lower_int(left, values, out);
            let r = lower_int(right, values, out);
            let id = values.push(());
            out.push(Stmt::Def(id, Op::SubI64(l, r)));
            id
        }
        IntExpr::If {
            cond,
            then_expr,
            else_expr,
        } => {
            let lowered_cond = match cond {
                BoolExpr::Less(left, right) => {
                    let l = lower_int(left, values, out);
                    let r = lower_int(right, values, out);
                    Cond::LessI64(l, r)
                }
            };
            let mut then_stmts = Vec::new();
            let then_result = lower_int(then_expr, values, &mut then_stmts);
            let mut else_stmts = Vec::new();
            let else_result = lower_int(else_expr, values, &mut else_stmts);
            let dst = values.push(());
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
        IntExpr::Call { func, arg } => {
            let lowered_arg = lower_int(arg, values, out);
            let id = values.push(());
            out.push(Stmt::Def(id, Op::Call(*func, lowered_arg)));
            id
        }
    }
}

pub fn run(program: &CheckedProgram) -> LowerProgram {
    let mut funcs = Vec::with_capacity(program.funcs.len());
    for func in &program.funcs {
        let mut values: PrimaryMap<IntValue, ()> = PrimaryMap::new();
        let mut body = Vec::new();
        let ret = lower_int(&func.body, &mut values, &mut body);
        funcs.push(LowerFunc {
            param: func.param,
            value_count: values.len(),
            body,
            ret,
        });
    }

    let mut main_values: PrimaryMap<IntValue, ()> = PrimaryMap::new();
    let mut stmts = Vec::new();
    lower_stmts(&program.stmts, &mut main_values, &mut stmts);

    LowerProgram {
        global_count: program.global_count,
        funcs,
        main_value_count: main_values.len(),
        stmts,
    }
}

fn lower_stmts(
    stmts_in: &[CheckedStmt],
    values: &mut PrimaryMap<IntValue, ()>,
    out: &mut Vec<Stmt>,
) {
    for stmt in stmts_in {
        match stmt {
            CheckedStmt::Bind(global, expr) | CheckedStmt::Assign(global, expr) => {
                let value = lower_int(expr, values, out);
                out.push(Stmt::StoreGlobal(*global, value));
            }
            CheckedStmt::While { cond, body } => {
                let mut cond_stmts = Vec::new();
                let lowered_cond = match cond {
                    BoolExpr::Less(left, right) => {
                        let l = lower_int(left, values, &mut cond_stmts);
                        let r = lower_int(right, values, &mut cond_stmts);
                        Cond::LessI64(l, r)
                    }
                };
                let mut lowered_body = Vec::new();
                lower_stmts(body, values, &mut lowered_body);
                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                });
            }
            CheckedStmt::PrintLine(expr) => {
                let value = lower_int(expr, values, out);
                out.push(Stmt::PrintI64(value));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowers_fib_recursive_structure() {
        let checked = CheckedProgram {
            global_count: 0,
            funcs: vec![kava_check::FuncDef {
                param: LocalId::from_index(0),
                body: IntExpr::If {
                    cond: BoolExpr::Less(
                        Box::new(IntExpr::Local(LocalId::from_index(0))),
                        Box::new(IntExpr::I64(2)),
                    ),
                    then_expr: Box::new(IntExpr::Local(LocalId::from_index(0))),
                    else_expr: Box::new(IntExpr::I64(1)),
                },
            }],
            stmts: vec![],
        };
        let lowered = run(&checked);
        assert_eq!(lowered.funcs.len(), 1);
        assert!(matches!(lowered.funcs[0].body.last(), Some(Stmt::IfElse { .. })));
    }
}
