#![deny(dead_code, unused, unreachable_patterns)]

mod codec;
mod decode;
mod exec;
mod validate;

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

    fn header_v_current() -> Vec<u8> {
        let mut out = Vec::with_capacity(5);
        out.extend_from_slice(codec::MAGIC);
        out.push(codec::VERSION);
        out
    }

    #[test]
    fn rejects_untrusted_huge_counts_without_oom() {
        // MAGIC + current VERSION + enums=0 + strings=0 + globals=0 + arrays=0 + func_count=u32::MAX
        let mut bad = header_v_current();
        for _ in 0..4 {
            bad.extend_from_slice(&0u32.to_le_bytes());
        }
        bad.extend_from_slice(&u32::MAX.to_le_bytes());
        let err = execute(&bad, &mut |_| {}).unwrap_err();
        assert!(err.at_byte > 4, "must fail past version header, got {err:?}");
    }

    #[test]
    fn round_trips_scalar_types_without_fabrication() {
        use kava_lower::{LowerFunc, LowerProgram, Op, ParamSlot, Stmt, ValueId};
        use kava_vocab::{Id, ScalarType};

        let prog = LowerProgram {
            enum_tables: vec![],
            strings: vec!["#6b4226".to_owned()],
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
                ret_tys: vec![ScalarType::F64],
                value_types: vec![ScalarType::F64],
                body: vec![
                    Stmt::Def(ValueId::from_index(0), Op::ConstBits(1.5f64.to_bits())),
                    Stmt::Return(vec![ValueId::from_index(0)]),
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
        let mut huge_arrays = header_v_current();
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // enums = 0
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // strings = 0
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // globals = 0
        huge_arrays.extend_from_slice(&1_000_000u32.to_le_bytes()); // arrays = 1M
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // funcs = 0
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // main_values = 0
        huge_arrays.extend_from_slice(&0u32.to_le_bytes()); // stmts = 0
        let err = codec::decode(&huge_arrays).unwrap_err();
        assert!(err.at_byte > 4, "must fail past version header, got {err:?}");

        // 2. Return inside main -> rejected.
        let bad_ret = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![Stmt::Return(vec![])],
        };
        assert!(codec::decode(&emit(&bad_ret)).is_err());

        // 3. F64 value fed to i64 Print -> rejected by v14 type validator.
        let bad_ty = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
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
    fn rejects_narrowing_call_return_out_of_range_const_and_bad_enum_tables() {
        use kava_lower::{FuncId, LowerFunc, LowerProgram, Op, Stmt, ValueId};
        use kava_vocab::{Id, ScalarType};

        // 1. i64-returning call written into a u8 ValueId must be rejected (reversed check_call bug).
        let narrow_ret = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_tys: vec![ScalarType::Int(IntegerType::I64)],
                value_types: vec![ScalarType::Int(IntegerType::I64)],
                body: vec![
                    Stmt::Def(ValueId::from_index(0), Op::ConstBits((-1i64) as u64)),
                    Stmt::Return(vec![ValueId::from_index(0)]),
                ],
            }],
            main_value_types: vec![ScalarType::Int(IntegerType::U8)],
            stmts: vec![Stmt::Def(
                ValueId::from_index(0),
                Op::Call {
                    func: FuncId::from_index(0),
                    args: vec![],
                },
            )],
        };
        assert!(codec::decode(&emit(&narrow_ret)).is_err());

        // 2. Out-of-range ConstBits for u8 / i32 must be rejected.
        let bad_u8_const = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::U8)],
            stmts: vec![Stmt::Def(ValueId::from_index(0), Op::ConstBits(300))],
        };
        assert!(codec::decode(&emit(&bad_u8_const)).is_err());

        let bad_i32_const = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::I32)],
            stmts: vec![Stmt::Def(
                ValueId::from_index(0),
                Op::ConstBits(0x1_0000_0000),
            )],
        };
        assert!(codec::decode(&emit(&bad_i32_const)).is_err());

        // 3. Duplicate or empty variant name in enum_tables must be rejected.
        let dup_enum = LowerProgram {
            enum_tables: vec![vec!["E.A".to_owned(), "E.A".to_owned()]],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![],
        };
        assert!(codec::decode(&emit(&dup_enum)).is_err());

        let empty_variant = LowerProgram {
            enum_tables: vec![vec![String::new()]],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![],
        };
        assert!(codec::decode(&emit(&empty_variant)).is_err());

        // 4. Out-of-range ConstString index must be rejected.
        let bad_str = LowerProgram {
            enum_tables: vec![],
            strings: vec!["ok".to_owned()],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::U64)],
            stmts: vec![Stmt::Def(ValueId::from_index(0), Op::ConstString(1))],
        };
        assert!(codec::decode(&emit(&bad_str)).is_err());

        // 5. Ordered Expect on ValueFmt::String and non-u64 ConstString must be rejected.
        let bad_str_expect = LowerProgram {
            enum_tables: vec![],
            strings: vec!["a".to_owned()],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::U64)],
            stmts: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstString(0)),
                Stmt::Expect {
                    rel: kava_vocab::Relation::Less,
                    fmt: kava_lower::ValueFmt::String,
                    left: ValueId::from_index(0),
                    right: ValueId::from_index(0),
                    line: 1,
                    column: 1,
                },
            ],
        };
        assert!(codec::decode(&emit(&bad_str_expect)).is_err());

        // 6. Invalid UTF-8 in `.kvm` string table must be rejected.
        let mut bad_utf8 = header_v_current();
        bad_utf8.extend_from_slice(&0u32.to_le_bytes()); // enums = 0
        bad_utf8.extend_from_slice(&1u32.to_le_bytes()); // strings = 1
        bad_utf8.extend_from_slice(&2u32.to_le_bytes()); // len = 2
        bad_utf8.extend_from_slice(&[0xff, 0xfe]); // invalid utf-8
        bad_utf8.extend_from_slice(&0u32.to_le_bytes()); // globals = 0
        bad_utf8.extend_from_slice(&0u32.to_le_bytes()); // arrays = 0
        bad_utf8.extend_from_slice(&0u32.to_le_bytes()); // funcs = 0
        bad_utf8.extend_from_slice(&0u32.to_le_bytes()); // main_values = 0
        bad_utf8.extend_from_slice(&0u32.to_le_bytes()); // stmts = 0
        let err = codec::decode(&bad_utf8).unwrap_err();
        assert!(err.at_byte > 4, "must fail past version header, got {err:?}");

        // 7. v17 validator rejects Break/Continue outside loop, out-of-range ArrayPop/Clear, and <2-dst CallMulti.
        let bad_break = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![Stmt::Break],
        };
        assert!(codec::decode(&emit(&bad_break)).is_err());

        let bad_continue = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![Stmt::Continue],
        };
        assert!(codec::decode(&emit(&bad_continue)).is_err());

        let bad_pop = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![Stmt::ArrayPop {
                array: kava_lower::ArrayRef::Global(kava_lower::ArrayGlobalId::from_index(0)),
                elem_ty: ScalarType::Int(IntegerType::I64),
                bounds: kava_lower::BoundsCheck::Checked,
            }],
        };
        assert!(codec::decode(&emit(&bad_pop)).is_err());

        let bad_call_multi = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_tys: vec![ScalarType::F64],
                value_types: vec![ScalarType::F64],
                body: vec![
                    Stmt::Def(ValueId::from_index(0), Op::ConstBits(1.0f64.to_bits())),
                    Stmt::Return(vec![ValueId::from_index(0)]),
                ],
            }],
            main_value_types: vec![ScalarType::F64],
            stmts: vec![Stmt::CallMulti {
                dsts: vec![ValueId::from_index(0)],
                func: FuncId::from_index(0),
                args: vec![],
            }],
        };
        assert!(codec::decode(&emit(&bad_call_multi)).is_err());

        // 8. v18 validator rejects non-f64[] array in Stmt::Polygon and non-u64 Fill color.
        let bad_polygon_elem = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 2,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![
                Stmt::InitArray {
                    id: kava_lower::ArrayGlobalId::from_index(0),
                    elem_ty: ScalarType::Int(IntegerType::I64),
                    elements: vec![],
                },
                Stmt::InitArray {
                    id: kava_lower::ArrayGlobalId::from_index(1),
                    elem_ty: ScalarType::F64,
                    elements: vec![],
                },
                Stmt::Polygon {
                    xs: kava_lower::ArrayRef::Global(kava_lower::ArrayGlobalId::from_index(0)),
                    ys: kava_lower::ArrayRef::Global(kava_lower::ArrayGlobalId::from_index(1)),
                },
            ],
        };
        assert!(codec::decode(&emit(&bad_polygon_elem)).is_err());

        let bad_fill_ty = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::F64],
            stmts: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(0)),
                Stmt::Fill {
                    color: ValueId::from_index(0),
                },
            ],
        };
        assert!(codec::decode(&emit(&bad_fill_ty)).is_err());

        // 9. v19 validator rejects non-f64 ms in Stmt::Frame.
        let bad_frame_ty = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::I64)],
            stmts: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(40)),
                Stmt::Frame {
                    ms: ValueId::from_index(0),
                },
            ],
        };
        assert!(codec::decode(&emit(&bad_frame_ty)).is_err());
    }

    #[test]
    fn fails_broken_on_out_of_range_enum_tag_and_string_handle() {
        use kava_lower::{LowerProgram, Op, Stmt, ValueFmt, ValueId};
        use kava_vocab::{Id, ScalarType};

        let bad_enum_print = LowerProgram {
            enum_tables: vec![vec!["E.A".to_owned(), "E.B".to_owned()]],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::U8)],
            stmts: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(5)),
                Stmt::Print {
                    fmt: ValueFmt::Enum(0),
                    value: ValueId::from_index(0),
                    newline: true,
                },
            ],
        };
        let bytes = emit(&bad_enum_print);
        assert!(matches!(
            execute(&bytes, &mut |_| {}),
            Ok(Outcome::Broken(_))
        ));

        let bad_str_print = LowerProgram {
            enum_tables: vec![],
            strings: vec!["only".to_owned()],
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::U64)],
            stmts: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(99)),
                Stmt::Print {
                    fmt: kava_lower::ValueFmt::String,
                    value: ValueId::from_index(0),
                    newline: true,
                },
            ],
        };
        let bytes = emit(&bad_str_print);
        assert!(matches!(
            execute(&bytes, &mut |_| {}),
            Ok(Outcome::Broken(_))
        ));

        // Crafted `.kvm` with a non-void function falling off its body without Return must be Broken.
        let falloff_single = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            funcs: vec![kava_lower::LowerFunc {
                params: vec![],
                local_types: vec![],
                array_param_count: 0,
                ret_tys: vec![ScalarType::Int(IntegerType::I64)],
                value_types: vec![],
                body: vec![],
            }],
            main_value_types: vec![ScalarType::Int(IntegerType::I64)],
            stmts: vec![Stmt::Def(
                ValueId::from_index(0),
                Op::Call {
                    func: kava_lower::FuncId::from_index(0),
                    args: vec![],
                },
            )],
        };
        assert!(matches!(
            execute(&emit(&falloff_single), &mut |_| {}),
            Ok(Outcome::Broken(_))
        ));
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
