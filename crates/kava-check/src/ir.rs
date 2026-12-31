use kava_vocab::{BinOp, F64Op, Id, IntegerType, Relation, Rounding, ScalarType};

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct GlobalId(u32);

impl Id for GlobalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("global id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct FuncId(u32);

impl Id for FuncId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("func id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct LocalId(u32);

impl Id for LocalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("local id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct ArrayGlobalId(u32);

impl Id for ArrayGlobalId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("array global id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct ArrayParamId(u32);

impl Id for ArrayParamId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("array param id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum Var {
    Global(GlobalId),
    Local(LocalId),
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum ArrayRef {
    Global(ArrayGlobalId),
    Param(ArrayParamId),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum ArrayExpr {
    Ref(ArrayRef),
    If {
        cond: BoolExpr,
        then_arr: Box<ArrayExpr>,
        else_arr: Box<ArrayExpr>,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum ArgExpr {
    Scalar(ScalarExpr),
    Array(ArrayExpr),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum ScalarExpr {
    Literal { ty: ScalarType, bits: u64 },
    Var { var: Var, ty: ScalarType },
    Binary {
        op: BinOp,
        ty: IntegerType,
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
    },
    F64Binary {
        op: F64Op,
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
    },
    F64Negate(Box<ScalarExpr>),
    Sqrt(Box<ScalarExpr>),
    ToF64 {
        from: IntegerType,
        value: Box<ScalarExpr>,
    },
    RoundToI64 {
        rounding: Rounding,
        value: Box<ScalarExpr>,
    },
    Widen {
        to: IntegerType,
        value: Box<ScalarExpr>,
    },
    If {
        ty: ScalarType,
        cond: BoolExpr,
        then_expr: Box<ScalarExpr>,
        else_expr: Box<ScalarExpr>,
    },
    Call {
        func: FuncId,
        ty: ScalarType,
        args: Vec<ArgExpr>,
    },
    ArrayGet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: Box<ScalarExpr>,
    },
    ArrayLen {
        array: ArrayRef,
    },
}

impl ScalarExpr {
    pub fn ty(&self) -> ScalarType {
        match self {
            ScalarExpr::Literal { ty, .. }
            | ScalarExpr::Var { ty, .. }
            | ScalarExpr::If { ty, .. }
            | ScalarExpr::Call { ty, .. } => *ty,
            ScalarExpr::Binary { ty, .. } | ScalarExpr::Widen { to: ty, .. } => ScalarType::Int(*ty),
            ScalarExpr::RoundToI64 { .. } => ScalarType::Int(IntegerType::I64),
            ScalarExpr::F64Binary { .. }
            | ScalarExpr::F64Negate(_)
            | ScalarExpr::Sqrt(_)
            | ScalarExpr::ToF64 { .. } => ScalarType::F64,
            ScalarExpr::ArrayGet { elem_ty, .. } => *elem_ty,
            ScalarExpr::ArrayLen { .. } => ScalarType::Int(IntegerType::I64),
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum BoolExpr {
    Compare {
        rel: Relation,
        ty: ScalarType,
        left: Box<ScalarExpr>,
        right: Box<ScalarExpr>,
    },
    Not(Box<BoolExpr>),
    And(Box<BoolExpr>, Box<BoolExpr>),
    Or(Box<BoolExpr>, Box<BoolExpr>),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ParamSlot {
    Scalar(LocalId),
    Array(ArrayParamId),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FuncDef {
    pub params: Vec<ParamSlot>,
    pub local_types: Vec<ScalarType>,
    pub array_param_count: usize,
    pub ret_ty: Option<ScalarType>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Bind(Var, ScalarExpr),
    Assign(Var, ScalarExpr),
    InitArray {
        id: ArrayGlobalId,
        elem_ty: ScalarType,
        elements: Vec<ScalarExpr>,
    },
    ArraySet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: ScalarExpr,
        value: ScalarExpr,
    },
    ArrayPush {
        array: ArrayRef,
        elem_ty: ScalarType,
        value: ScalarExpr,
    },
    While {
        cond: BoolExpr,
        body: Vec<Stmt>,
    },
    ForRange {
        index: Var,
        ty: IntegerType,
        lo: ScalarExpr,
        hi: ScalarExpr,
        body: Vec<Stmt>,
    },
    If {
        cond: BoolExpr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Expect {
        rel: Relation,
        ty: ScalarType,
        left: ScalarExpr,
        right: ScalarExpr,
        line: usize,
        column: usize,
    },
    Return(Option<ScalarExpr>),
    CallVoid {
        func: FuncId,
        args: Vec<ArgExpr>,
    },
    Print {
        value: ScalarExpr,
        newline: bool,
    },
    Line {
        x1: ScalarExpr,
        y1: ScalarExpr,
        x2: ScalarExpr,
        y2: ScalarExpr,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct CheckedProgram {
    pub global_types: Vec<ScalarType>,
    pub array_count: usize,
    pub funcs: Vec<FuncDef>,
    pub stmts: Vec<Stmt>,
}
