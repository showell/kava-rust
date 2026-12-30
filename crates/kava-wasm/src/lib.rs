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
}
