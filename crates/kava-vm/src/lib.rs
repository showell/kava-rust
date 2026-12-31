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
        // MAGIC + VERSION(13) + enums=0 + globals=0 + arrays=0 + func_count=u32::MAX
        let bad = b"KRVM\x0d\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xff\xff\xff\xff";
        assert!(execute(bad, &mut |_| {}).is_err());
    }

    #[test]
    fn round_trips_scalar_types_without_fabrication() {
        use kava_lower::{LowerFunc, LowerProgram, Op, ParamSlot, Stmt, ValueId};
        use kava_vocab::{Id, ScalarType};

        let prog = LowerProgram {
            enum_tables: vec![],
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
                ret_ty: Some(ScalarType::F64),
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
    fn rejects_array_dos_return_in_main_and_f64_int_type_mismatch() {
        use kava_lower::{LowerProgram, Op, Stmt, ValueFmt, ValueId};
        use kava_vocab::{Id, ScalarType};

        // 1. Tiny input claiming 1,000,000 global arrays -> rejected without allocating 24 MB.
        let mut huge_arrays = Vec::new();
        huge_arrays.extend_from_slice(b"KRVM\x0d");
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // enums = 0
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // globals = 0
        huge_arrays.extend_from_slice(&1_000_000u32.to_le_bytes()); // arrays = 1M
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // funcs = 0
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // main_values = 0
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // stmts = 0
        assert!(codec::decode(&huge_arrays).is_err());

        // 2. Return inside main -> rejected.
        let bad_ret = LowerProgram {
            enum_tables: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![Stmt::Return(None)],
        };
        assert!(codec::decode(&emit(&bad_ret)).is_err());

        // 3. F64 value fed to i64 Print -> rejected by v13 type validator.
        let bad_ty = LowerProgram {
            enum_tables: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::F64],
            stmts: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(1.0f64.to_bits())),
                Stmt::Print {
                    fmt: ValueFmt::Scalar(ScalarType::Int(IntegerType::I64)),
                    value: ValueId::from_index(0),
                    newline: true,
                },
            ],
        };
        assert!(codec::decode(&emit(&bad_ty)).is_err());
    }

    #[test]
    fn handles_signed_least_rem_and_div_by_zero() {
        assert_eq!(
            IntegerType::I64.eval_binary(BinOp::Rem, i64::MIN as u64, (-1i64) as u64),
            Ok(0)
        );
        assert_eq!(
            IntegerType::I64.eval_binary(BinOp::Div, i64::MIN as u64, (-1i64) as u64),
            Err(Trap::Overflow(IntegerType::I64))
        );
        assert_eq!(
            IntegerType::I32.eval_binary(BinOp::Div, i64::MIN as u64, (-1i64) as u64),
            Err(Trap::Overflow(IntegerType::I32))
        );
        assert_eq!(
            IntegerType::U64.eval_binary(BinOp::Div, 7, 0),
            Err(Trap::DivisionByZero)
        );
    }
}
