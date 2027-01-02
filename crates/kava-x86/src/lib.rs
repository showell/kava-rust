#![deny(dead_code, unused, unreachable_patterns)]

mod arith;
mod arrays;
mod elf;
mod emit;
mod emit_arrays;
mod emit_instr;
mod emit_slots;
mod encode;
mod f64;
mod f64_print;
mod facts;
mod ir;
mod loops;
mod opt;
mod regs;
mod routines;
mod select;

use kava_lower::LowerProgram;

pub fn emit(program: &LowerProgram) -> Vec<u8> {
    let cfg = select::select(program);
    let code = routines::encode(&cfg);
    elf::wrap_executable(&code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kava_lower::{Op, Stmt, ValueFmt, ValueId};
    use kava_vocab::{Id, IntegerType, ScalarType};

    #[test]
    fn emits_elf64_header() {
        let program = LowerProgram {
            enum_tables: vec![],
            strings: vec![],
            global_types: vec![],
            array_count: 0,
            slot_global_words: kava_vocab::PrimaryMap::new(),
            slot_array_layouts: kava_vocab::PrimaryMap::new(),
            funcs: vec![],
            exports: vec![],
            main_value_types: vec![ScalarType::Int(IntegerType::I64)],
            stmts: vec![
                Stmt::Def(ValueId::from_index(0), Op::ConstBits(11)),
                Stmt::Print {
                    fmt: ValueFmt::Scalar(ScalarType::Int(IntegerType::I64)),
                    value: ValueId::from_index(0),
                    newline: true,
                },
            ],
        };
        let bytes = emit(&program);
        assert_eq!(&bytes[0..4], b"\x7fELF");
        assert_eq!(bytes[4], 2);
        assert!(bytes.len() > 120);
    }
}
