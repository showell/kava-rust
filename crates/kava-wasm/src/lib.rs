#![deny(dead_code, unused, unreachable_patterns)]

mod arith;
mod f64_print;
mod leb;
mod module;
mod routines;
mod stmt;

use kava_lower::LowerProgram;

pub fn emit(program: &LowerProgram) -> Vec<u8> {
    module::emit(program)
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
            global_types: vec![],
            array_count: 0,
            funcs: vec![],
            main_value_types: vec![],
            stmts: vec![],
        };
        let bytes = emit(&prog);
        assert_eq!(&bytes[0..8], &leb::WASM_MAGIC);
    }

    #[test]
    fn large_expect_data_pool_does_not_collide_with_f64_or_array_headers() {
        use kava_lower::{IntValue, Op, Stmt};
        use kava_vocab::{Id, IntegerType, Relation, ScalarType};
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let mut stmts = vec![Stmt::Def(IntValue::from_index(0), Op::ConstBits(1))];
        for line in 1..=800 {
            stmts.push(Stmt::Expect {
                rel: Relation::Equal,
                ty: i64_ty,
                left: IntValue::from_index(0),
                right: IntValue::from_index(0),
                line,
                column: 1,
            });
        }
        let prog = LowerProgram {
            global_types: vec![],
            array_count: 2,
            funcs: vec![],
            main_value_types: vec![i64_ty],
            stmts,
        };
        let bytes = emit(&prog);
        assert_eq!(&bytes[0..8], &leb::WASM_MAGIC);
    }
}
