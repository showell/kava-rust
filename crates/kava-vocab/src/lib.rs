#![deny(dead_code, unused, unreachable_patterns)]

mod f64_text;

pub use f64_text::{f64_text, LIMBS_OF_ANY_F64};

use std::marker::PhantomData;

pub trait Id: Copy + Eq {
    fn from_index(index: usize) -> Self;
    fn index(self) -> usize;
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct PrimaryMap<K, V> {
    items: Vec<V>,
    _key: PhantomData<fn() -> K>,
}

impl<K: Id, V> PrimaryMap<K, V> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            _key: PhantomData,
        }
    }

    pub fn push(&mut self, value: V) -> K {
        let id = K::from_index(self.items.len());
        self.items.push(value);
        id
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn get(&self, key: K) -> &V {
        &self.items[key.index()]
    }

    pub fn as_slice(&self) -> &[V] {
        &self.items
    }

    pub fn get_mut(&mut self, key: K) -> &mut V {
        &mut self.items[key.index()]
    }

    pub fn iter(&self) -> impl Iterator<Item = (K, &V)> {
        self.items
            .iter()
            .enumerate()
            .map(|(i, v)| (K::from_index(i), v))
    }

    pub fn into_vec(self) -> Vec<V> {
        self.items
    }
}

impl<K: Id, V> Default for PrimaryMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// Shared logical heap budget (sum of every array's `length * elem_byte_size`
/// plus every heap-allocated string's `STRING_HEADER_BYTES + byte_len`),
/// enforced identically on all four backends.
pub const HEAP_BUDGET: u64 = 64 * 1024 * 1024;

/// Shared call-stack shadow buffer budget for `Slot(N)` aggregate locals (`4 MiB` = 524,288 words),
/// enforced identically across VM, Wasm, x86, and Pascal with `Trap::CallTooDeep`.
pub const SLOT_STACK_BYTES: u64 = 4 * 1024 * 1024;

/// Maximum structured statement nesting depth accepted by the IR verifier,
/// inliner, and `.kvm` decoder.
pub const MAX_STMT_NESTING: usize = 256;

/// Logical header bytes charged per heap-allocated string (`[len: u64][bytes...]`).
pub const STRING_HEADER_BYTES: u64 = 8;

/// Inclusive lower bound (`-2^63`) and exclusive upper bound (`+2^63`) for
/// `round_to_i64` / `truncate_to_i64` before `Trap::NoI64`.
pub const I64_MIN_F64: f64 = -9_223_372_036_854_775_808.0;
pub const I64_UPPER_F64: f64 = 9_223_372_036_854_775_808.0;

/// Inclusive bounds (`0.0..=255.0`) on the ties-to-even rounded `f64` for
/// `round_to_u8` before `Trap::NoU8`.
pub const U8_MIN_F64: f64 = 0.0;
pub const U8_MAX_F64: f64 = 255.0;

/// Scalar wire kind emitted by `write_u8`, `write_u32`, and `write_f32`.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum BinWriteKind {
    U8,
    U32,
    F32,
}

impl BinWriteKind {
    pub fn expected_scalar_type(self) -> ScalarType {
        match self {
            BinWriteKind::U8 => ScalarType::Int(IntegerType::U8),
            BinWriteKind::U32 => ScalarType::Int(IntegerType::U32),
            BinWriteKind::F32 => ScalarType::F64,
        }
    }

    pub fn byte_len(self) -> u32 {
        match self {
            BinWriteKind::U8 => 1,
            BinWriteKind::U32 | BinWriteKind::F32 => 4,
        }
    }

    pub fn tag(self) -> u8 {
        match self {
            BinWriteKind::U8 => 1,
            BinWriteKind::U32 => 2,
            BinWriteKind::F32 => 3,
        }
    }

    pub fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(BinWriteKind::U8),
            2 => Some(BinWriteKind::U32),
            3 => Some(BinWriteKind::F32),
            _ => None,
        }
    }
}

/// Prefix emitted by `line(x1, y1, x2, y2)` across every backend.
pub const LINE_PREFIX: &str = "line ";

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum IntegerType {
    U8,
    U32,
    I32,
    U64,
    I64,
}

impl IntegerType {
    pub const ALL: [IntegerType; 5] = [
        IntegerType::U8,
        IntegerType::U32,
        IntegerType::I32,
        IntegerType::U64,
        IntegerType::I64,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            IntegerType::U8 => "u8",
            IntegerType::U32 => "u32",
            IntegerType::I32 => "i32",
            IntegerType::U64 => "u64",
            IntegerType::I64 => "i64",
        }
    }

    pub fn is_signed(self) -> bool {
        match self {
            IntegerType::I32 | IntegerType::I64 => true,
            IntegerType::U8 | IntegerType::U32 | IntegerType::U64 => false,
        }
    }

    pub fn min_bits(self) -> u64 {
        match self {
            IntegerType::U8 | IntegerType::U32 | IntegerType::U64 => 0,
            IntegerType::I32 => i64::from(i32::MIN) as u64,
            IntegerType::I64 => i64::MIN as u64,
        }
    }

    pub fn max_unsigned(self) -> u64 {
        match self {
            IntegerType::U8 => u64::from(u8::MAX),
            IntegerType::U32 => u64::from(u32::MAX),
            IntegerType::I32 => u64::try_from(i32::MAX).expect("i32::MAX >= 0"),
            IntegerType::U64 => u64::MAX,
            IntegerType::I64 => u64::try_from(i64::MAX).expect("i64::MAX >= 0"),
        }
    }

    pub fn byte_size(self) -> u32 {
        match self {
            IntegerType::U8 => 1,
            IntegerType::U32 | IntegerType::I32 => 4,
            IntegerType::U64 | IntegerType::I64 => 8,
        }
    }

    pub fn bits_to_i128(self, bits: u64) -> i128 {
        match self {
            IntegerType::U8 | IntegerType::U32 | IntegerType::U64 => i128::from(bits),
            IntegerType::I32 => i128::from(bits as i32),
            IntegerType::I64 => i128::from(bits as i64),
        }
    }

    pub fn min_i128(self) -> i128 {
        if self.is_signed() {
            i128::from(self.min_bits() as i64)
        } else {
            0
        }
    }

    pub fn max_i128(self) -> i128 {
        i128::from(self.max_unsigned())
    }

    /// Evaluates a checked kava integer binary op, returning canonical 64-bit
    /// sign/zero-extended bits or the exact kava `Trap`.
    pub fn eval_binary(self, op: BinOp, l: u64, r: u64) -> Result<u64, Trap> {
        if self.is_signed() {
            // Canonical signed values are sign-extended in 64 bits; reading as `i64`
            // also prevents untrusted bytecode from silently truncating out-of-range I32 bits.
            let li = i128::from(l as i64);
            let ri = i128::from(r as i64);
            let res = match op {
                BinOp::Add => li + ri,
                BinOp::Sub => li - ri,
                BinOp::Mul => li * ri,
                BinOp::Div => {
                    if ri == 0 {
                        return Err(Trap::DivisionByZero);
                    }
                    li / ri
                }
                BinOp::Rem => {
                    if ri == 0 {
                        return Err(Trap::DivisionByZero);
                    }
                    if ri == -1 {
                        0
                    } else {
                        li % ri
                    }
                }
            };
            if res < self.min_i128() || res > self.max_i128() {
                return Err(Trap::Overflow(self));
            }
            Ok((res as i64) as u64)
        } else {
            let res = match op {
                BinOp::Add => l.checked_add(r).ok_or(Trap::Overflow(self))?,
                BinOp::Sub => l.checked_sub(r).ok_or(Trap::Overflow(self))?,
                BinOp::Mul => l.checked_mul(r).ok_or(Trap::Overflow(self))?,
                BinOp::Div => {
                    if r == 0 {
                        return Err(Trap::DivisionByZero);
                    }
                    l / r
                }
                BinOp::Rem => {
                    if r == 0 {
                        return Err(Trap::DivisionByZero);
                    }
                    l % r
                }
            };
            if res > self.max_unsigned() {
                return Err(Trap::Overflow(self));
            }
            Ok(res)
        }
    }

    pub fn fits_literal(self, bits: u64) -> bool {
        bits <= self.max_unsigned()
    }

    /// True when `self` strictly widens without loss into `to`.
    pub fn can_widen_to(self, to: IntegerType) -> bool {
        matches!(
            (self, to),
            (
                IntegerType::U8,
                IntegerType::U32 | IntegerType::U64 | IntegerType::I32 | IntegerType::I64
            ) | (IntegerType::U32, IntegerType::U64 | IntegerType::I64)
                | (IntegerType::I32, IntegerType::I64)
        )
    }

    pub fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(IntegerType::U8),
            2 => Some(IntegerType::U32),
            3 => Some(IntegerType::I32),
            4 => Some(IntegerType::U64),
            5 => Some(IntegerType::I64),
            _ => None,
        }
    }

    pub fn tag(self) -> u8 {
        match self {
            IntegerType::U8 => 1,
            IntegerType::U32 => 2,
            IntegerType::I32 => 3,
            IntegerType::U64 => 4,
            IntegerType::I64 => 5,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ScalarType {
    Int(IntegerType),
    F64,
}

impl ScalarType {
    pub const ALL: [ScalarType; 6] = [
        ScalarType::Int(IntegerType::U8),
        ScalarType::Int(IntegerType::U32),
        ScalarType::Int(IntegerType::I32),
        ScalarType::Int(IntegerType::U64),
        ScalarType::Int(IntegerType::I64),
        ScalarType::F64,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ScalarType::Int(ty) => ty.as_str(),
            ScalarType::F64 => "f64",
        }
    }

    pub fn is_f64(self) -> bool {
        matches!(self, ScalarType::F64)
    }

    /// Dense `0..ScalarType::ALL.len()` index matching `ScalarType::ALL`.
    pub fn bucket_index(self) -> usize {
        match self {
            ScalarType::Int(IntegerType::U8) => 0,
            ScalarType::Int(IntegerType::U32) => 1,
            ScalarType::Int(IntegerType::I32) => 2,
            ScalarType::Int(IntegerType::U64) => 3,
            ScalarType::Int(IntegerType::I64) => 4,
            ScalarType::F64 => 5,
        }
    }

    pub fn byte_size(self) -> u32 {
        match self {
            ScalarType::Int(ty) => ty.byte_size(),
            ScalarType::F64 => 8,
        }
    }

    /// Log2 of `byte_size` (`0` for 1B, `2` for 4B, `3` for 8B) for SIB/shift indexing.
    pub fn byte_shift(self) -> u32 {
        match self {
            ScalarType::Int(IntegerType::U8) => 0,
            ScalarType::Int(IntegerType::U32 | IntegerType::I32) => 2,
            ScalarType::Int(IntegerType::U64 | IntegerType::I64) | ScalarType::F64 => 3,
        }
    }

    /// True when a value of type `self` can flow directly into a slot of type `to`
    /// (exact match or lossless zero-cost integer widening).
    pub fn can_assign_to(self, to: ScalarType) -> bool {
        if self == to {
            return true;
        }
        matches!((self, to), (ScalarType::Int(a), ScalarType::Int(b)) if a.can_widen_to(b))
    }

    pub fn tag(self) -> u8 {
        match self {
            ScalarType::Int(ty) => ty.tag(),
            ScalarType::F64 => 6,
        }
    }

    pub fn from_tag(tag: u8) -> Option<Self> {
        if tag == 6 {
            Some(ScalarType::F64)
        } else {
            IntegerType::from_tag(tag).map(ScalarType::Int)
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl BinOp {
    pub fn tag(self) -> u8 {
        match self {
            BinOp::Add => 1,
            BinOp::Sub => 2,
            BinOp::Mul => 3,
            BinOp::Div => 4,
            BinOp::Rem => 5,
        }
    }

    pub fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(BinOp::Add),
            2 => Some(BinOp::Sub),
            3 => Some(BinOp::Mul),
            4 => Some(BinOp::Div),
            5 => Some(BinOp::Rem),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum F64Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl F64Op {
    pub fn tag(self) -> u8 {
        match self {
            F64Op::Add => 1,
            F64Op::Sub => 2,
            F64Op::Mul => 3,
            F64Op::Div => 4,
        }
    }

    pub fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(F64Op::Add),
            2 => Some(F64Op::Sub),
            3 => Some(F64Op::Mul),
            4 => Some(F64Op::Div),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Rounding {
    TiesToEven,
    TowardZero,
}

impl Rounding {
    pub fn tag(self) -> u8 {
        match self {
            Rounding::TiesToEven => 1,
            Rounding::TowardZero => 2,
        }
    }

    pub fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(Rounding::TiesToEven),
            2 => Some(Rounding::TowardZero),
            _ => None,
        }
    }
}

pub const DEPTH_LIMIT: u32 = 1000;
pub const FAILURE_STATUS: i32 = 1;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Trap {
    Overflow(IntegerType),
    DivisionByZero,
    CallTooDeep,
    IndexOutOfBounds,
    OutOfMemory,
    NoI64,
    NoU8,
}

impl Trap {
    pub const ALL: [Trap; 11] = [
        Trap::Overflow(IntegerType::U8),
        Trap::Overflow(IntegerType::U32),
        Trap::Overflow(IntegerType::I32),
        Trap::Overflow(IntegerType::U64),
        Trap::Overflow(IntegerType::I64),
        Trap::DivisionByZero,
        Trap::CallTooDeep,
        Trap::IndexOutOfBounds,
        Trap::OutOfMemory,
        Trap::NoI64,
        Trap::NoU8,
    ];

    pub fn text(self) -> &'static str {
        match self {
            Trap::Overflow(IntegerType::U8) => "kava: u8 overflow\n",
            Trap::Overflow(IntegerType::U32) => "kava: u32 overflow\n",
            Trap::Overflow(IntegerType::I32) => "kava: i32 overflow\n",
            Trap::Overflow(IntegerType::U64) => "kava: u64 overflow\n",
            Trap::Overflow(IntegerType::I64) => "kava: i64 overflow\n",
            Trap::DivisionByZero => "kava: division by zero\n",
            Trap::CallTooDeep => "kava: call stack too deep\n",
            Trap::IndexOutOfBounds => "kava: index out of bounds\n",
            Trap::OutOfMemory => "kava: out of memory\n",
            Trap::NoI64 => "kava: no i64 for nan, an infinity or a value past i64\n",
            Trap::NoU8 => "kava: no u8 for nan, an infinity or a value past u8\n",
        }
    }

    pub fn status(self) -> i32 {
        FAILURE_STATUS
    }

    pub fn index(self) -> usize {
        match self {
            Trap::Overflow(IntegerType::U8) => 0,
            Trap::Overflow(IntegerType::U32) => 1,
            Trap::Overflow(IntegerType::I32) => 2,
            Trap::Overflow(IntegerType::U64) => 3,
            Trap::Overflow(IntegerType::I64) => 4,
            Trap::DivisionByZero => 5,
            Trap::CallTooDeep => 6,
            Trap::IndexOutOfBounds => 7,
            Trap::OutOfMemory => 8,
            Trap::NoI64 => 9,
            Trap::NoU8 => 10,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Relation {
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Equal,
    NotEqual,
}

impl Relation {
    pub const ALL: [Relation; 6] = [
        Relation::Less,
        Relation::LessEqual,
        Relation::Greater,
        Relation::GreaterEqual,
        Relation::Equal,
        Relation::NotEqual,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Relation::Less => "<",
            Relation::LessEqual => "<=",
            Relation::Greater => ">",
            Relation::GreaterEqual => ">=",
            Relation::Equal => "==",
            Relation::NotEqual => "!=",
        }
    }

    pub fn tag(self) -> u8 {
        match self {
            Relation::Less => 1,
            Relation::LessEqual => 2,
            Relation::Greater => 3,
            Relation::GreaterEqual => 4,
            Relation::Equal => 5,
            Relation::NotEqual => 6,
        }
    }

    pub fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(Relation::Less),
            2 => Some(Relation::LessEqual),
            3 => Some(Relation::Greater),
            4 => Some(Relation::GreaterEqual),
            5 => Some(Relation::Equal),
            6 => Some(Relation::NotEqual),
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        usize::from(self.tag() - 1)
    }

    /// Logical inverse for total orders (integers only; never valid for IEEE
    /// `f64`, where `NaN` makes both `x < y` and `x >= y` false).
    pub fn invert(self) -> Self {
        match self {
            Relation::Less => Relation::GreaterEqual,
            Relation::LessEqual => Relation::Greater,
            Relation::Greater => Relation::LessEqual,
            Relation::GreaterEqual => Relation::Less,
            Relation::Equal => Relation::NotEqual,
            Relation::NotEqual => Relation::Equal,
        }
    }

    pub fn expect_middle(self) -> &'static str {
        match self {
            Relation::Less => ", expected < ",
            Relation::LessEqual => ", expected <= ",
            Relation::Greater => ", expected > ",
            Relation::GreaterEqual => ", expected >= ",
            Relation::Equal => ", expected == ",
            Relation::NotEqual => ", expected != ",
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum FailKind {
    Ensure,
    Fail,
}

impl FailKind {
    pub fn tag(self) -> u8 {
        match self {
            FailKind::Ensure => 1,
            FailKind::Fail => 2,
        }
    }

    pub fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(FailKind::Ensure),
            2 => Some(FailKind::Fail),
            _ => None,
        }
    }

    pub fn prefix(self, line: usize, column: usize) -> String {
        match self {
            FailKind::Ensure => ensure_prefix(line, column),
            FailKind::Fail => fail_prefix(line, column),
        }
    }
}

pub fn expect_prefix(line: usize, column: usize) -> String {
    format!("kava: expect failed (line {line}, column {column}): got ")
}

pub fn ensure_prefix(line: usize, column: usize) -> String {
    format!("kava: ensure failed (line {line}, column {column}): ")
}

pub fn fail_prefix(line: usize, column: usize) -> String {
    format!("kava: fail (line {line}, column {column}): ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    struct TestId(u32);

    impl Id for TestId {
        fn from_index(index: usize) -> Self {
            Self(u32::try_from(index).expect("id fits in u32"))
        }

        fn index(self) -> usize {
            self.0 as usize
        }
    }

    #[test]
    fn primary_map_mints_dense_ids() {
        let mut map: PrimaryMap<TestId, &str> = PrimaryMap::new();
        assert!(map.is_empty());
        let a = map.push("a");
        let b = map.push("b");
        assert_eq!(a.index(), 0);
        assert_eq!(b.index(), 1);
        assert_eq!(map.len(), 2);
        assert!(!map.is_empty());
    }

    #[test]
    fn integer_type_and_trap_tables_round_trip() {
        for ty in IntegerType::ALL {
            assert_eq!(IntegerType::from_tag(ty.tag()), Some(ty));
            if !ty.is_signed() {
                assert_eq!(ty.min_bits(), 0);
            }
        }
        for (i, s) in ScalarType::ALL.iter().enumerate() {
            assert_eq!(ScalarType::from_tag(s.tag()), Some(*s));
            assert_eq!(s.bucket_index(), i);
        }
        for (i, trap) in Trap::ALL.iter().enumerate() {
            assert_eq!(trap.index(), i);
        }
        for (i, rel) in Relation::ALL.iter().enumerate() {
            assert_eq!(Relation::from_tag(rel.tag()), Some(*rel));
            assert_eq!(rel.index(), i);
        }
    }

    #[test]
    fn eval_binary_checks_signed_and_unsigned_edges() {
        assert_eq!(
            IntegerType::I64.eval_binary(BinOp::Rem, i64::MIN as u64, (-1i64) as u64),
            Ok(0)
        );
        assert_eq!(
            IntegerType::I64.eval_binary(BinOp::Div, i64::MIN as u64, (-1i64) as u64),
            Err(Trap::Overflow(IntegerType::I64))
        );
        assert_eq!(
            IntegerType::I32.eval_binary(BinOp::Div, i64::from(i32::MIN) as u64, (-1i64) as u64),
            Err(Trap::Overflow(IntegerType::I32))
        );
        assert_eq!(
            IntegerType::U64.eval_binary(BinOp::Div, 7, 0),
            Err(Trap::DivisionByZero)
        );
        assert_eq!(
            IntegerType::U8.eval_binary(BinOp::Add, 255, 1),
            Err(Trap::Overflow(IntegerType::U8))
        );
        assert_eq!(
            IntegerType::U32.eval_binary(BinOp::Mul, 100_000, 100_000),
            Err(Trap::Overflow(IntegerType::U32))
        );
        assert_eq!(
            IntegerType::I32.eval_binary(BinOp::Add, (-5i64) as u64, 3),
            Ok((-2i64) as u64)
        );
    }
}
