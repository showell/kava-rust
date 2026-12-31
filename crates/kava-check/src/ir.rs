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

/// Whether an array access still needs a runtime bounds check or has been
/// proven in range (`0 <= index < array.length`) by `kava-check`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum BoundsCheck {
    Checked,
    Proven,
}

/// Whether an integer operation still needs a runtime overflow/divisor check:
/// - `Checked`: emit full runtime trap checks.
/// - `Proven`: `Add`/`Sub`/`Mul` proven not to overflow its `IntegerType`.
/// - `NonNegDiv`: `Div`/`Rem` proven `lhs >= 0` and `rhs > 0` (cannot divide by
///   zero or overflow `MIN / -1`, and signed division equals unsigned division).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum OverflowCheck {
    Checked,
    Proven,
    NonNegDiv,
}

/// Records a proven range loop shape: `index` starts non-negative, is never
/// mutated by the loop body, and is bounded above by `limit.length`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct RangeBound {
    pub index: Var,
    pub limit: ArrayRef,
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
    Scalar(IntExpr),
    Array(ArrayExpr),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum IntExpr {
    Literal { ty: ScalarType, bits: u64 },
    Var { var: Var, ty: ScalarType },
    Binary {
        op: BinOp,
        ty: IntegerType,
        left: Box<IntExpr>,
        right: Box<IntExpr>,
        overflow: OverflowCheck,
    },
    F64Binary {
        op: F64Op,
        left: Box<IntExpr>,
        right: Box<IntExpr>,
    },
    F64Negate(Box<IntExpr>),
    Sqrt(Box<IntExpr>),
    ToF64 {
        from: IntegerType,
        value: Box<IntExpr>,
    },
    RoundToI64 {
        rounding: Rounding,
        value: Box<IntExpr>,
    },
    Widen {
        to: IntegerType,
        value: Box<IntExpr>,
    },
    If {
        ty: ScalarType,
        cond: BoolExpr,
        then_expr: Box<IntExpr>,
        else_expr: Box<IntExpr>,
    },
    Call {
        func: FuncId,
        ty: ScalarType,
        args: Vec<ArgExpr>,
    },
    ArrayGet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: Box<IntExpr>,
        bounds: BoundsCheck,
    },
    ArrayLen {
        array: ArrayRef,
    },
}

impl IntExpr {
    pub fn ty(&self) -> ScalarType {
        match self {
            IntExpr::Literal { ty, .. }
            | IntExpr::Var { ty, .. }
            | IntExpr::If { ty, .. }
            | IntExpr::Call { ty, .. } => *ty,
            IntExpr::Binary { ty, .. } | IntExpr::Widen { to: ty, .. } => ScalarType::Int(*ty),
            IntExpr::RoundToI64 { .. } => ScalarType::Int(IntegerType::I64),
            IntExpr::F64Binary { .. }
            | IntExpr::F64Negate(_)
            | IntExpr::Sqrt(_)
            | IntExpr::ToF64 { .. } => ScalarType::F64,
            IntExpr::ArrayGet { elem_ty, .. } => *elem_ty,
            IntExpr::ArrayLen { .. } => ScalarType::Int(IntegerType::I64),
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum BoolExpr {
    Compare {
        rel: Relation,
        ty: ScalarType,
        left: Box<IntExpr>,
        right: Box<IntExpr>,
    },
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
    Bind(Var, IntExpr),
    Assign(Var, IntExpr),
    InitArray {
        id: ArrayGlobalId,
        elem_ty: ScalarType,
        elements: Vec<IntExpr>,
    },
    ArraySet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: IntExpr,
        value: IntExpr,
        bounds: BoundsCheck,
    },
    ArrayPush {
        array: ArrayRef,
        elem_ty: ScalarType,
        value: IntExpr,
    },
    While {
        cond: BoolExpr,
        body: Vec<Stmt>,
        range_bound: Option<RangeBound>,
    },
    If {
        cond: BoolExpr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Expect {
        rel: Relation,
        ty: ScalarType,
        left: IntExpr,
        right: IntExpr,
        line: usize,
        column: usize,
    },
    Return(Option<IntExpr>),
    CallVoid {
        func: FuncId,
        args: Vec<ArgExpr>,
    },
    Print {
        value: IntExpr,
        newline: bool,
    },
    Line {
        x1: IntExpr,
        y1: IntExpr,
        x2: IntExpr,
        y2: IntExpr,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct CheckedProgram {
    pub global_types: Vec<ScalarType>,
    pub array_count: usize,
    pub funcs: Vec<FuncDef>,
    pub stmts: Vec<Stmt>,
}
