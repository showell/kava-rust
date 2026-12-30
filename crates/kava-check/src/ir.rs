use kava_vocab::{BinOp, Id, IntegerType, Relation};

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

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Var {
    Global(GlobalId),
    Local(LocalId),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum IntExpr {
    Literal { ty: IntegerType, bits: u64 },
    Var { var: Var, ty: IntegerType },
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
        args: Vec<IntExpr>,
    },
}

impl IntExpr {
    pub fn ty(&self) -> IntegerType {
        match self {
            IntExpr::Literal { ty, .. }
            | IntExpr::Var { ty, .. }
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
    pub params: Vec<LocalId>,
    pub local_count: usize,
    pub ret_ty: Option<IntegerType>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Bind(Var, IntExpr),
    Assign(Var, IntExpr),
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
    Return(Option<IntExpr>),
    CallVoid {
        func: FuncId,
        args: Vec<IntExpr>,
    },
    PrintLine(IntExpr),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct CheckedProgram {
    pub global_count: usize,
    pub funcs: Vec<FuncDef>,
    pub stmts: Vec<Stmt>,
}
