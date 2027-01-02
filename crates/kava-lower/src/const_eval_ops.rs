use kava_vocab::{f64_text, IntegerType, Relation, ScalarType, Trap};

use crate::{ArrayGlobalId, SlotArrayGlobalId, ToStringFmt};

pub(crate) const CONST_EVAL_STEP_BUDGET: u64 = 10_000_000;
pub(crate) const MAX_FOLDED_STRING_BYTES: usize = 256;

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Refusal {
    pub module: Option<String>,
    pub name: String,
    pub line: usize,
    pub column: usize,
    pub reason: String,
}

impl Refusal {
    pub fn text(&self) -> String {
        match &self.module {
            Some(m) => format!(
                "kava: refused: in module `{m}`: compile-time evaluation of `{}` failed: {} (line {}, column {})\n",
                self.name, self.reason, self.line, self.column
            ),
            None => format!(
                "kava: refused: compile-time evaluation of `{}` failed: {} (line {}, column {})\n",
                self.name, self.reason, self.line, self.column
            ),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum EvalVal {
    Bits(u64),
    Str(u32),
    Array(ArrayGlobalId),
    SlotArray(SlotArrayGlobalId),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) struct SlotWord {
    pub(crate) val: EvalVal,
    pub(crate) is_f64: bool,
}

impl SlotWord {
    pub(crate) const ZERO: Self = Self {
        val: EvalVal::Bits(0),
        is_f64: false,
    };
}

pub(crate) enum EvalAbort {
    Impure(&'static str),
    Trapped(Trap),
    Failed(String),
    StepBudget,
    NanOutput,
    StringTooLarge,
}

impl EvalAbort {
    pub(crate) fn reason(&self) -> String {
        match self {
            EvalAbort::Impure(msg) => (*msg).to_owned(),
            EvalAbort::Trapped(trap) => trap
                .text()
                .trim()
                .strip_prefix("kava: ")
                .unwrap_or(trap.text().trim())
                .to_owned(),
            EvalAbort::Failed(msg) => msg.clone(),
            EvalAbort::StepBudget => format!(
                "step budget ({CONST_EVAL_STEP_BUDGET} steps) exceeded (possible infinite loop)"
            ),
            EvalAbort::NanOutput => "result is NaN".to_owned(),
            EvalAbort::StringTooLarge => {
                format!("string exceeds compile-time fold limit ({MAX_FOLDED_STRING_BYTES} bytes)")
            }
        }
    }
}

pub(crate) fn eval_compare(rel: Relation, ty: ScalarType, l: u64, r: u64) -> bool {
    match ty {
        ScalarType::F64 => {
            let a = f64::from_bits(l);
            let b = f64::from_bits(r);
            match rel {
                Relation::Less => a < b,
                Relation::LessEqual => a <= b,
                Relation::Greater => a > b,
                Relation::GreaterEqual => a >= b,
                Relation::Equal => a == b,
                Relation::NotEqual => a != b,
            }
        }
        ScalarType::Int(IntegerType::I32) => {
            let a = l as i32;
            let b = r as i32;
            match rel {
                Relation::Less => a < b,
                Relation::LessEqual => a <= b,
                Relation::Greater => a > b,
                Relation::GreaterEqual => a >= b,
                Relation::Equal => a == b,
                Relation::NotEqual => a != b,
            }
        }
        ScalarType::Int(IntegerType::I64) => {
            let a = l as i64;
            let b = r as i64;
            match rel {
                Relation::Less => a < b,
                Relation::LessEqual => a <= b,
                Relation::Greater => a > b,
                Relation::GreaterEqual => a >= b,
                Relation::Equal => a == b,
                Relation::NotEqual => a != b,
            }
        }
        ScalarType::Int(IntegerType::U8 | IntegerType::U32 | IntegerType::U64) => match rel {
            Relation::Less => l < r,
            Relation::LessEqual => l <= r,
            Relation::Greater => l > r,
            Relation::GreaterEqual => l >= r,
            Relation::Equal => l == r,
            Relation::NotEqual => l != r,
        },
    }
}

pub(crate) fn format_to_string(
    fmt: ToStringFmt,
    bits: u64,
    enum_tables: &[Vec<String>],
) -> Result<String, EvalAbort> {
    match fmt {
        ToStringFmt::Scalar(ScalarType::F64) => Ok(f64_text(bits)),
        ToStringFmt::Scalar(ScalarType::Int(IntegerType::U8)) => Ok(format!("{}", bits as u8)),
        ToStringFmt::Scalar(ScalarType::Int(IntegerType::U32)) => Ok(format!("{}", bits as u32)),
        ToStringFmt::Scalar(ScalarType::Int(IntegerType::U64)) => Ok(format!("{bits}")),
        ToStringFmt::Scalar(ScalarType::Int(IntegerType::I32)) => Ok(format!("{}", bits as i32)),
        ToStringFmt::Scalar(ScalarType::Int(IntegerType::I64)) => Ok(format!("{}", bits as i64)),
        ToStringFmt::Enum(idx) => enum_tables
            .get(idx as usize)
            .and_then(|t| t.get(bits as usize))
            .cloned()
            .ok_or(EvalAbort::Impure("invalid enum tag in to_string")),
    }
}

pub(crate) fn check_output_foldable(
    ty: ScalarType,
    val: EvalVal,
    strings: &[String],
) -> Result<(), EvalAbort> {
    match val {
        EvalVal::Bits(bits) => {
            if ty == ScalarType::F64 && f64::from_bits(bits).is_nan() {
                return Err(EvalAbort::NanOutput);
            }
            Ok(())
        }
        EvalVal::Str(idx) => {
            let s = strings
                .get(idx as usize)
                .ok_or(EvalAbort::Impure("invalid string index in const output"))?;
            if s.len() > MAX_FOLDED_STRING_BYTES {
                return Err(EvalAbort::StringTooLarge);
            }
            Ok(())
        }
        EvalVal::Array(_) | EvalVal::SlotArray(_) => {
            Err(EvalAbort::Impure("array handle as scalar constant"))
        }
    }
}

pub(crate) fn check_slot_word_foldable(w: SlotWord, strings: &[String]) -> Result<(), EvalAbort> {
    let ty = if w.is_f64 {
        ScalarType::F64
    } else {
        ScalarType::Int(IntegerType::U64)
    };
    check_output_foldable(ty, w.val, strings)
}
