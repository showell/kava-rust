#![deny(dead_code, unused, unreachable_patterns)]

mod arith;
mod arrays;
mod elf;
mod encode;
mod f64;
mod facts;
mod ir;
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
    use kava_lower::{IntValue, Op, Stmt};
    use kava_vocab::{Id, IntegerType, ScalarType};

    #[test]
    fn emits_elf64_header() {
        let program = LowerProgram {
            global_count: 0,
            array_count: 0,
            funcs: vec![],
            main_value_count: 1,
            stmts: vec![
                Stmt::Def(IntValue::from_index(0), Op::ConstBits(11)),
                Stmt::Print {
                    ty: ScalarType::Int(IntegerType::I64),
                    value: IntValue::from_index(0),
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
