#![deny(dead_code, unused, unreachable_patterns)]

mod arith;
mod f64_print;
mod io;
mod leb;
mod locals;
mod loops;
mod module;
mod op;
mod routines;
mod slot_routines;
mod stmt;
mod string_routines;

use kava_lower::LowerProgram;

pub use module::{FuncWasmStats, WasmStats};

pub fn emit(program: &LowerProgram) -> Vec<u8> {
    module::emit_with_stats(program).0
}

pub fn emit_with_stats(program: &LowerProgram) -> (Vec<u8>, WasmStats) {
    module::emit_with_stats(program)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_wasm_header_and_leb128() {
        let mut buf = Vec::new();
        leb::leb_i64(&mut buf, -1);
        assert_eq!(buf, vec![0x7f]);
        let prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![],
            exports: vec![],
            main_value_types: vec![],
            stmts: vec![],
        };
        let bytes = emit(&prog);
        assert_eq!(&bytes[0..8], &leb::WASM_MAGIC);
    }

    #[test]
    fn large_expect_data_pool_does_not_collide_with_f64_or_array_headers() {
        use kava_lower::{Op, Stmt, ValueFmt, ValueId};
        use kava_vocab::{Id, IntegerType, Relation, ScalarType};
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let mut stmts = vec![Stmt::Def(ValueId::from_index(0), Op::ConstBits(1))];
        for line in 1..=800 {
            stmts.push(Stmt::Expect {
                rel: Relation::Equal,
                fmt: ValueFmt::Scalar(i64_ty),
                left: ValueId::from_index(0),
                right: ValueId::from_index(0),
                line,
                column: 1,
            });
        }
        let prog = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 2,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![],
            exports: vec![],
            main_value_types: vec![i64_ty],
            stmts,
        };
        let bytes = emit(&prog);
        assert_eq!(&bytes[0..8], &leb::WASM_MAGIC);
    }

    #[test]
    fn trap_messages_fit_within_trap_stride() {
        for trap in kava_vocab::Trap::ALL {
            assert!(
                trap.text().len() <= routines::TRAP_STRIDE as usize,
                "trap {:?} text exceeds TRAP_STRIDE",
                trap
            );
        }
    }
}
