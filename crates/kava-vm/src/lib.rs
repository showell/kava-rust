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
        // MAGIC + VERSION(12) + globals=0 + arrays=0 + func_count=u32::MAX
        let bad = b"KRVM\x0c\x00\x00\x00\x00\x00\x00\x00\x00\xff\xff\xff\xff";
        assert!(execute(bad, &mut |_| {}).is_err());
    }

    #[test]
    fn round_trips_scalar_types_without_fabrication() {
        use kava_lower::{LowerFunc, LowerProgram, Op, ParamSlot, Stmt, ValueId};
        use kava_vocab::{Id, ScalarType};

        let prog = LowerProgram {
            global_types: vec![
                ScalarType::Int(IntegerType::U8),
                ScalarType::F64,
                ScalarType::Int(IntegerType::U32),
            ],
            array_count: 1,
            funcs: vec![LowerFunc {
                params: vec![ParamSlot::Scalar(kava_lower::LocalId::from_index(0))],
                local_types: vec![ScalarType::F64, ScalarType::Int(IntegerType::I32)],
                array_param_count: 0,
                returns_value: true,
                value_types: vec![ScalarType::F64],
                body: vec![
                    Stmt::Def(ValueId::from_index(0), Op::ConstBits(1.5f64.to_bits())),
                    Stmt::Return(Some(ValueId::from_index(0))),
                ],
            }],
            main_value_types: vec![ScalarType::Int(IntegerType::U64)],
            stmts: vec![Stmt::Def(ValueId::from_index(0), Op::ConstBits(42))],
        };
        let bytes = emit(&prog);
        let decoded = codec::decode(&bytes).expect("round-trip decode succeeds");
        assert_eq!(decoded.global_types, prog.global_types);
        assert_eq!(decoded.funcs[0].local_types, prog.funcs[0].local_types);
        assert_eq!(decoded.funcs[0].value_types, prog.funcs[0].value_types);
        assert_eq!(decoded.main_value_types, prog.main_value_types);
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
