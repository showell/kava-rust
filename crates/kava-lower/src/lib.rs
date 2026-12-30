#![deny(dead_code, unused, unreachable_patterns)]

pub use kava_check::FuncId;
use kava_check::{BoolExpr, CheckedProgram, GlobalId, IntExpr, LocalId, Stmt as CheckedStmt};
use kava_vocab::{BinOp, Id, IntegerType, PrimaryMap, Relation};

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
    ConstBits(u64),
    LoadGlobal(GlobalId),
    LoadLocal(LocalId),
    Binary {
        op: BinOp,
        ty: IntegerType,
        left: IntValue,
        right: IntValue,
    },
    Call(FuncId, IntValue),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Cond {
    Compare {
        rel: Relation,
        ty: IntegerType,
        left: IntValue,
        right: IntValue,
    },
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
    IfStmt {
        cond: Cond,
        then_stmts: Vec<Stmt>,
        else_stmts: Vec<Stmt>,
    },
    Expect {
        rel: Relation,
        ty: IntegerType,
        left: IntValue,
        right: IntValue,
        line: usize,
        column: usize,
    },
    StoreGlobal(GlobalId, IntValue),
    Print {
        ty: IntegerType,
        value: IntValue,
    },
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

fn lower_cond(cond: &BoolExpr, values: &mut PrimaryMap<IntValue, ()>, out: &mut Vec<Stmt>) -> Cond {
    match cond {
        BoolExpr::Compare {
            rel,
            ty,
            left,
            right,
        } => Cond::Compare {
            rel: *rel,
            ty: *ty,
            left: lower_int(left, values, out),
            right: lower_int(right, values, out),
        },
    }
}

fn lower_int(
    expr: &IntExpr,
    values: &mut PrimaryMap<IntValue, ()>,
    out: &mut Vec<Stmt>,
) -> IntValue {
    match expr {
        IntExpr::Literal { ty: _, bits } => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::ConstBits(*bits)));
            id
        }
        IntExpr::Global { id: global, ty: _ } => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::LoadGlobal(*global)));
            id
        }
        IntExpr::Local { id: local, ty: _ } => {
            let id = values.push(());
            out.push(Stmt::Def(id, Op::LoadLocal(*local)));
            id
        }
        IntExpr::Binary {
            op,
            ty,
            left,
            right,
        } => {
            let l = lower_int(left, values, out);
            let r = lower_int(right, values, out);
            let id = values.push(());
            out.push(Stmt::Def(
                id,
                Op::Binary {
                    op: *op,
                    ty: *ty,
                    left: l,
                    right: r,
                },
            ));
            id
        }
        IntExpr::If {
            ty: _,
            cond,
            then_expr,
            else_expr,
        } => {
            let lowered_cond = lower_cond(cond, values, out);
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
        IntExpr::Call { func, ty: _, arg } => {
            let lowered_arg = lower_int(arg, values, out);
            let id = values.push(());
            out.push(Stmt::Def(id, Op::Call(*func, lowered_arg)));
            id
        }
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
                let lowered_cond = lower_cond(cond, values, &mut cond_stmts);
                let mut lowered_body = Vec::new();
                lower_stmts(body, values, &mut lowered_body);
                out.push(Stmt::While {
                    cond_stmts,
                    cond: lowered_cond,
                    body: lowered_body,
                });
            }
            CheckedStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let lowered_cond = lower_cond(cond, values, out);
                let mut then_stmts = Vec::new();
                lower_stmts(then_body, values, &mut then_stmts);
                let mut else_stmts = Vec::new();
                lower_stmts(else_body, values, &mut else_stmts);
                out.push(Stmt::IfStmt {
                    cond: lowered_cond,
                    then_stmts,
                    else_stmts,
                });
            }
            CheckedStmt::Expect {
                rel,
                ty,
                left,
                right,
                line,
                column,
            } => {
                let l = lower_int(left, values, out);
                let r = lower_int(right, values, out);
                out.push(Stmt::Expect {
                    rel: *rel,
                    ty: *ty,
                    left: l,
                    right: r,
                    line: *line,
                    column: *column,
                });
            }
            CheckedStmt::PrintLine(expr) => {
                let ty = expr.ty();
                let value = lower_int(expr, values, out);
                out.push(Stmt::Print { ty, value });
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowers_typed_arithmetic_and_expect() {
        let checked = CheckedProgram {
            global_count: 0,
            funcs: vec![],
            stmts: vec![CheckedStmt::Expect {
                rel: Relation::Equal,
                ty: IntegerType::U8,
                left: IntExpr::Literal { ty: IntegerType::U8, bits: 1 },
                right: IntExpr::Literal { ty: IntegerType::U8, bits: 1 },
                line: 1,
                column: 1,
            }],
        };
        let lowered = run(&checked);
        assert!(matches!(lowered.stmts.last(), Some(Stmt::Expect { ty: IntegerType::U8, .. })));
    }
}
