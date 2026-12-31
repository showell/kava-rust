#![deny(dead_code, unused, unreachable_patterns)]

mod codec;
mod exec;

pub use codec::DecodeError;
pub use exec::Outcome;

pub fn emit(program: &kava_lower::LowerProgram) -> Vec<u8> {
    codec::emit(program)
}

pub fn execute(bytes: &[u8], emit: &mut dyn FnMut(&str)) -> Result<Outcome, DecodeError> {
    exec::execute(bytes, emit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_vocab::{BinOp, IntegerType, Trap};

    #[test]
    fn rejects_corrupt_header() {
        assert_eq!(execute(b"NOPE", &mut |_| {}), Err(DecodeError { at_byte: 0 }));
    }

    #[test]
    fn rejects_untrusted_huge_counts_without_oom() {
        // MAGIC + VERSION(11) + globals=0 + arrays=0 + func_count=u32::MAX
        let bad = b"KRVM\x0b\x00\x00\x00\x00\x00\x00\x00\x00\xff\xff\xff\xff";
        assert!(execute(bad, &mut |_| {}).is_err());
    }

    #[test]
    fn handles_signed_least_rem_and_div_by_zero() {
        assert_eq!(
            exec::eval_binary(BinOp::Rem, IntegerType::I64, i64::MIN as u64, (-1i64) as u64),
            Ok(0)
        );
        assert_eq!(
            exec::eval_binary(BinOp::Div, IntegerType::I64, i64::MIN as u64, (-1i64) as u64),
            Err(Trap::Overflow(IntegerType::I64))
        );
        assert_eq!(
            exec::eval_binary(BinOp::Div, IntegerType::I32, i64::MIN as u64, (-1i64) as u64),
            Err(Trap::Overflow(IntegerType::I32))
        );
        assert_eq!(
            exec::eval_binary(BinOp::Div, IntegerType::U64, 7, 0),
            Err(Trap::DivisionByZero)
        );
    }
}
