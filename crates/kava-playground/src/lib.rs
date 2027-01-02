#![deny(dead_code, unused, unreachable_patterns)]

use std::cell::RefCell;
use std::collections::BTreeMap;

const REFUSED_STATUS: i32 = kava_vocab::FAILURE_STATUS;
const BROKEN_STATUS: i32 = 2;

thread_local! {
    static RESULT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static MODULES: RefCell<BTreeMap<String, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
}

fn store_result(bytes: Vec<u8>) {
    RESULT_BUF.with(|buf| {
        *buf.borrow_mut() = bytes;
    });
}

/// Clears all in-memory modules registered for static `import` resolution.
pub fn clear_registered_modules() {
    MODULES.with(|mods| mods.borrow_mut().clear());
}

/// Registers an in-memory module source for static `import <name>;` resolution.
pub fn register_module(name: &str, source: &[u8]) {
    MODULES.with(|mods| {
        mods.borrow_mut().insert(name.to_owned(), source.to_vec());
    });
}

fn compile_lowered(source: &[u8]) -> Result<kava_lower::LowerProgram, String> {
    let tokens = kava_lex::run(source).map_err(|r| r.text())?;
    let ast = kava_parse::run(&tokens).map_err(|r| r.text())?;
    let checked = kava_check::run_with_loader_collecting(
        &ast,
        &mut |name| {
            MODULES.with(|mods| match mods.borrow().get(name) {
                Some(bytes) => kava_check::ModuleLoad::Loaded(bytes.clone()),
                None => kava_check::ModuleLoad::NotFound,
            })
        },
        kava_check::DEFAULT_MAX_ERRORS,
    )
    .map_err(|rs| rs.iter().map(|r| r.text()).collect::<String>())?;
    kava_lower::run(&checked).map_err(|r| r.text())
}

/// Compiles `source` and runs it on `kava-vm`, returning `(exit_status, combined_output)`.
pub fn run_vm_source(source: &[u8]) -> (i32, Vec<u8>) {
    let lowered = match compile_lowered(source) {
        Ok(p) => p,
        Err(refusal) => return (REFUSED_STATUS, refusal.into_bytes()),
    };
    let kvm = kava_vm::emit(&lowered);
    let mut out = Vec::<u8>::new();
    match kava_vm::execute(&kvm, &mut |piece| out.extend_from_slice(piece)) {
        Ok(kava_vm::Outcome::Finished) => (0, out),
        Ok(kava_vm::Outcome::Trapped(trap)) => {
            out.extend_from_slice(trap.text().as_bytes());
            (trap.status(), out)
        }
        Ok(kava_vm::Outcome::Failed(msg)) => {
            out.extend_from_slice(msg.as_bytes());
            (REFUSED_STATUS, out)
        }
        Ok(kava_vm::Outcome::Broken(msg)) => {
            out.extend_from_slice(format!("kava-rust: {msg}\n").as_bytes());
            (BROKEN_STATUS, out)
        }
        Err(err) => (
            BROKEN_STATUS,
            format!("kava-rust: invalid VM code (byte {})\n", err.at_byte).into_bytes(),
        ),
    }
}

/// Compiles `source` to standalone WASI WebAssembly bytes (`status == 0`),
/// or returns `(1, refusal_utf8)` on a compile-time refusal.
pub fn compile_wasm_source(source: &[u8]) -> (i32, Vec<u8>) {
    match compile_lowered(source) {
        Ok(lowered) => (0, kava_wasm::emit(&lowered)),
        Err(refusal) => (REFUSED_STATUS, refusal.into_bytes()),
    }
}

/// Compiles `source` to Free Pascal source (`status == 0`),
/// or returns `(1, refusal_utf8)` on a compile-time refusal.
pub fn compile_pascal_source(source: &[u8]) -> (i32, Vec<u8>) {
    match compile_lowered(source) {
        Ok(lowered) => (0, kava_pascal::emit(&lowered).into_bytes()),
        Err(refusal) => (REFUSED_STATUS, refusal.into_bytes()),
    }
}

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// # Safety
/// `ptr` and `len` must match an earlier allocation returned by `alloc`.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    RESULT_BUF.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn result_len() -> usize {
    RESULT_BUF.with(|buf| buf.borrow().len())
}

unsafe fn slice_from_raw<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(ptr, len)
    }
}

#[no_mangle]
pub extern "C" fn clear_modules() {
    clear_registered_modules();
}

/// # Safety
/// `name_ptr`/`name_len` and `src_ptr`/`src_len` must be valid for reads.
#[no_mangle]
pub unsafe extern "C" fn set_module(
    name_ptr: *const u8,
    name_len: usize,
    src_ptr: *const u8,
    src_len: usize,
) {
    let name_bytes = slice_from_raw(name_ptr, name_len);
    if let Ok(name) = std::str::from_utf8(name_bytes) {
        register_module(name, slice_from_raw(src_ptr, src_len));
    }
}

/// # Safety
/// `src_ptr` must be valid for reads of `src_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn run_vm(src_ptr: *const u8, src_len: usize) -> i32 {
    let (status, out) = run_vm_source(slice_from_raw(src_ptr, src_len));
    store_result(out);
    status
}

/// # Safety
/// `src_ptr` must be valid for reads of `src_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn compile_wasm(src_ptr: *const u8, src_len: usize) -> i32 {
    let (status, out) = compile_wasm_source(slice_from_raw(src_ptr, src_len));
    store_result(out);
    status
}

/// # Safety
/// `src_ptr` must be valid for reads of `src_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn compile_pascal(src_ptr: *const u8, src_len: usize) -> i32 {
    let (status, out) = compile_pascal_source(slice_from_raw(src_ptr, src_len));
    store_result(out);
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_vm_and_compiles_wasm_and_pascal() {
        let src = br#"
            const x: i64 = 6;
            const y: i64 = 7;
            print_line("ans=" + to_string(x * y));
        "#;
        let (status, out) = run_vm_source(src);
        assert_eq!(status, 0);
        assert_eq!(String::from_utf8(out).unwrap(), "ans=42\n");

        let (wstatus, wasm) = compile_wasm_source(src);
        assert_eq!(wstatus, 0);
        assert_eq!(&wasm[0..4], b"\0asm");

        let (pstatus, pas) = compile_pascal_source(src);
        assert_eq!(pstatus, 0);
        assert!(String::from_utf8(pas).unwrap().contains("program kava_program;"));
    }

    #[test]
    fn reports_refusal_consistently() {
        let src = b"const s: string = \"a\" - \"b\";\n";
        let (status, out) = run_vm_source(src);
        assert_eq!(status, 1);
        assert!(String::from_utf8(out).unwrap().contains("kava: refused:"));
    }

    #[test]
    fn runs_vm_with_registered_modules() {
        clear_registered_modules();
        register_module(
            "helper",
            b"const K: i64 = 7;\nfunction mul(a: i64): i64 { return a * K; }\n",
        );
        let (status, out) = run_vm_source(b"import helper;\nprint_line(helper.mul(6));\n");
        clear_registered_modules();
        assert_eq!(status, 0);
        assert_eq!(String::from_utf8(out).unwrap(), "42\n");
    }
}
