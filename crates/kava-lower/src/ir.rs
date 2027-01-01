use std::collections::BTreeSet;

use kava_vocab::{BinOp, F64Op, FailKind, Id, IntegerType, Relation, Rounding, ScalarType};

use crate::{ArrayGlobalId, ArrayRef, FuncId, LoopFacts, ParamSlot, Var};

/// Whether an array access still needs a runtime bounds check or has been
/// proven in range (`0 <= index < array.length`) by `kava-lower`.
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

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct ValueId(u32);

impl Id for ValueId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("value id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

/// Narrowed formatting descriptor for `Op::ToString`: only a plain scalar or
/// an enum tag (`u8`) can be converted to `string` (never an existing `string`).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ToStringFmt {
    Scalar(ScalarType),
    Enum(u32),
}

impl ToStringFmt {
    pub fn scalar_type(self) -> ScalarType {
        match self {
            ToStringFmt::Scalar(ty) => ty,
            ToStringFmt::Enum(_) => ScalarType::Int(IntegerType::U8),
        }
    }
}

/// Formatting/display descriptor for `Stmt::Print` and `Stmt::Expect`:
/// a plain `ScalarType`, an enum tag (`u8`) whose variant display names live
/// in `LowerProgram::enum_tables[idx]`, or an immutable `string` handle (`u64`).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ValueFmt {
    Scalar(ScalarType),
    Enum(u32),
    String,
}

impl ValueFmt {
    pub fn scalar_type(self) -> ScalarType {
        match self {
            ValueFmt::Scalar(ty) => ty,
            ValueFmt::Enum(_) => ScalarType::Int(IntegerType::U8),
            ValueFmt::String => ScalarType::Int(IntegerType::U64),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum LowerArg {
    Scalar(ValueId),
    ArrayHandle(ValueId),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Op {
    ConstBits(u64),
    ConstString(u32),
    StringConcat {
        left: ValueId,
        right: ValueId,
    },
    StringLen(ValueId),
    ToString {
        fmt: ToStringFmt,
        value: ValueId,
    },
    LoadVar(Var),
    Binary {
        op: BinOp,
        ty: IntegerType,
        left: ValueId,
        right: ValueId,
        overflow: OverflowCheck,
    },
    F64Binary {
        op: F64Op,
        left: ValueId,
        right: ValueId,
    },
    F64Negate(ValueId),
    Sqrt(ValueId),
    ToF64 {
        from: IntegerType,
        value: ValueId,
    },
    RoundToI64 {
        rounding: Rounding,
        value: ValueId,
    },
    RoundToU8 {
        value: ValueId,
    },
    ArrayGet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: ValueId,
        bounds: BoundsCheck,
    },
    ArrayLen(ArrayRef),
    ArrayHandle(ArrayRef),
    Call {
        func: FuncId,
        args: Vec<LowerArg>,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Cond {
    Compare {
        rel: Relation,
        ty: ScalarType,
        left: ValueId,
        right: ValueId,
    },
    StringEq {
        equal: bool,
        left: ValueId,
        right: ValueId,
    },
}

impl Cond {
    pub fn operands(&self) -> (ValueId, ValueId) {
        match *self {
            Cond::Compare { left, right, .. } | Cond::StringEq { left, right, .. } => (left, right),
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Def(ValueId, Op),
    InitArray {
        id: ArrayGlobalId,
        elem_ty: ScalarType,
        elements: Vec<ValueId>,
    },
    ArraySet {
        array: ArrayRef,
        elem_ty: ScalarType,
        index: ValueId,
        value: ValueId,
        bounds: BoundsCheck,
    },
    ArrayPush {
        array: ArrayRef,
        elem_ty: ScalarType,
        value: ValueId,
    },
    ArrayPop {
        array: ArrayRef,
        elem_ty: ScalarType,
        bounds: BoundsCheck,
    },
    ArrayClear {
        array: ArrayRef,
        elem_ty: ScalarType,
    },
    IfElse {
        cond: Cond,
        then_stmts: Vec<Stmt>,
        then_result: ValueId,
        else_stmts: Vec<Stmt>,
        else_result: ValueId,
        dst: ValueId,
    },
    IfStmt {
        cond: Cond,
        then_stmts: Vec<Stmt>,
        else_stmts: Vec<Stmt>,
    },
    While {
        cond_stmts: Vec<Stmt>,
        cond: Cond,
        body: Vec<Stmt>,
        facts: LoopFacts,
    },
    Expect {
        rel: Relation,
        fmt: ValueFmt,
        left: ValueId,
        right: ValueId,
        line: usize,
        column: usize,
    },
    Fail {
        kind: FailKind,
        msg: ValueId,
        line: usize,
        column: usize,
    },
    StoreVar(Var, ValueId),
    Return(Vec<ValueId>),
    Break,
    Continue,
    CallVoid {
        func: FuncId,
        args: Vec<LowerArg>,
    },
    CallMulti {
        dsts: Vec<ValueId>,
        func: FuncId,
        args: Vec<LowerArg>,
    },
    Print {
        fmt: ValueFmt,
        value: ValueId,
        newline: bool,
    },
    Line {
        x1: ValueId,
        y1: ValueId,
        x2: ValueId,
        y2: ValueId,
    },
    Background {
        color: ValueId,
    },
    Stroke {
        color: ValueId,
        width: ValueId,
    },
    Fill {
        color: ValueId,
    },
    Circle {
        cx: ValueId,
        cy: ValueId,
        r: ValueId,
    },
    Polygon {
        xs: ArrayRef,
        ys: ArrayRef,
    },
    Frame {
        ms: ValueId,
    },
    WriteBin {
        kind: kava_vocab::BinWriteKind,
        value: ValueId,
    },
    WriteFlush,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerFunc {
    pub params: Vec<ParamSlot>,
    pub local_types: Vec<ScalarType>,
    pub array_param_count: usize,
    pub ret_tys: Vec<ScalarType>,
    pub value_types: Vec<ScalarType>,
    pub body: Vec<Stmt>,
}

impl LowerFunc {
    pub fn local_count(&self) -> usize {
        self.local_types.len()
    }

    pub fn value_count(&self) -> usize {
        self.value_types.len()
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct LowerProgram {
    pub enum_tables: Vec<Vec<String>>,
    pub strings: Vec<String>,
    pub global_types: Vec<ScalarType>,
    pub array_count: usize,
    pub funcs: Vec<LowerFunc>,
    pub exports: Vec<(String, FuncId)>,
    pub main_value_types: Vec<ScalarType>,
    pub stmts: Vec<Stmt>,
}

impl LowerProgram {
    pub fn global_count(&self) -> usize {
        self.global_types.len()
    }

    pub fn main_value_count(&self) -> usize {
        self.main_value_types.len()
    }
}

/// Walks `stmts` and every nested `IfElse` / `IfStmt` / `While` body in
/// pre-order, invoking `f` on each statement.
pub fn visit_stmts(stmts: &[Stmt], f: &mut impl FnMut(&Stmt)) {
    for stmt in stmts {
        f(stmt);
        match stmt {
            Stmt::IfElse {
                then_stmts,
                else_stmts,
                ..
            }
            | Stmt::IfStmt {
                then_stmts,
                else_stmts,
                ..
            } => {
                visit_stmts(then_stmts, f);
                visit_stmts(else_stmts, f);
            }
            Stmt::While {
                cond_stmts, body, ..
            } => {
                visit_stmts(cond_stmts, f);
                visit_stmts(body, f);
            }
            Stmt::Def(_, _)
            | Stmt::InitArray { .. }
            | Stmt::ArraySet { .. }
            | Stmt::ArrayPush { .. }
            | Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Expect { .. }
            | Stmt::Fail { .. }
            | Stmt::StoreVar(_, _)
            | Stmt::Return(_)
            | Stmt::Break
            | Stmt::Continue
            | Stmt::CallVoid { .. }
            | Stmt::CallMulti { .. }
            | Stmt::Print { .. }
            | Stmt::Line { .. }
            | Stmt::Background { .. }
            | Stmt::Stroke { .. }
            | Stmt::Fill { .. }
            | Stmt::Circle { .. }
            | Stmt::Polygon { .. }
            | Stmt::Frame { .. }
        | Stmt::WriteBin { .. }
        | Stmt::WriteFlush => {}
        }
    }
}

/// Collects every `Var` written by `Stmt::StoreVar` anywhere inside `stmts`,
/// and sets `*has_call = true` if any `Op::Call`, `Stmt::CallVoid`, or `Stmt::CallMulti` appears.
pub(crate) fn collect_mutations(
    stmts: &[Stmt],
    mutated: &mut BTreeSet<Var>,
    has_call: &mut bool,
) {
    visit_stmts(stmts, &mut |stmt| match stmt {
        Stmt::StoreVar(v, _) => {
            mutated.insert(*v);
        }
        Stmt::Def(_, Op::Call { .. }) | Stmt::CallVoid { .. } | Stmt::CallMulti { .. } => {
            *has_call = true;
        }
        Stmt::Def(_, _)
        | Stmt::InitArray { .. }
        | Stmt::ArraySet { .. }
        | Stmt::ArrayPush { .. }
        | Stmt::ArrayPop { .. }
        | Stmt::ArrayClear { .. }
        | Stmt::IfElse { .. }
        | Stmt::IfStmt { .. }
        | Stmt::While { .. }
        | Stmt::Expect { .. }
        | Stmt::Fail { .. }
        | Stmt::Return(_)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Print { .. }
        | Stmt::Line { .. }
        | Stmt::Background { .. }
        | Stmt::Stroke { .. }
        | Stmt::Fill { .. }
        | Stmt::Circle { .. }
        | Stmt::Polygon { .. }
        | Stmt::Frame { .. }
        | Stmt::WriteBin { .. }
        | Stmt::WriteFlush => {}
    });
}
