#![deny(dead_code, unused, unreachable_patterns)]

use std::env;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::process;

const REFUSED_STATUS: i32 = kava_vocab::FAILURE_STATUS;
const UNDECODABLE_STATUS: i32 = 2;
const USAGE_STATUS: i32 = 2;

fn usage() -> ! {
    let _ = io::stderr().write_all(b"usage: kava-rust tokens FILE | (vm|wasm|x86|pascal) FILE OUT | run-vm FILE\n");
    process::exit(USAGE_STATUS);
}

fn refuse(text: &str) -> ! {
    let _ = io::stderr().write_all(text.as_bytes());
    process::exit(REFUSED_STATUS);
}

fn read_bytes(path: &str) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|err| {
        let _ = writeln!(io::stderr(), "kava-rust: cannot read {path}: {err}");
        process::exit(USAGE_STATUS);
    })
}

fn compile_checked(path: &str) -> kava_check::CheckedProgram {
    let source = read_bytes(path);
    let tokens = kava_lex::run(&source).unwrap_or_else(|r| refuse(&r.text()));
    let program = kava_parse::run(&tokens).unwrap_or_else(|r| refuse(&r.text()));
    kava_check::run(&program).unwrap_or_else(|r| refuse(&r.text()))
}

fn write_output(path: &str, bytes: &[u8], executable: bool) {
    fs::write(path, bytes).unwrap_or_else(|err| {
        let _ = writeln!(io::stderr(), "kava-rust: cannot write {path}: {err}");
        process::exit(USAGE_STATUS);
    });
    if executable {
        let mut perms = fs::metadata(path)
            .unwrap_or_else(|err| {
                let _ = writeln!(io::stderr(), "kava-rust: cannot stat {path}: {err}");
                process::exit(USAGE_STATUS);
            })
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms).unwrap_or_else(|err| {
            let _ = writeln!(io::stderr(), "kava-rust: cannot chmod {path}: {err}");
            process::exit(USAGE_STATUS);
        });
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.as_slice() {
        [_, cmd, path] if cmd == "tokens" => {
            let source = read_bytes(path);
            match kava_lex::run(&source) {
                Err(refusal) => refuse(&refusal.text()),
                Ok(tokens) => {
                    let stdout = io::stdout();
                    let mut out = io::BufWriter::new(stdout.lock());
                    for tok in tokens.tokens {
                        writeln!(out, "{}:{} {}", tok.at.line, tok.at.column, tok.kind.text())
                            .expect("stdout write");
                    }
                }
            }
        }
        [_, cmd, path, out_path] if cmd == "vm" => {
            let checked = compile_checked(path);
            let lowered = kava_lower::run(&checked);
            let bytes = kava_vm::emit(&lowered);
            write_output(out_path, &bytes, false);
        }
        [_, cmd, path, out_path] if cmd == "wasm" => {
            let checked = compile_checked(path);
            let lowered = kava_lower::run(&checked);
            let bytes = kava_wasm::emit(&lowered);
            write_output(out_path, &bytes, false);
        }
        [_, cmd, path, out_path] if cmd == "x86" => {
            let checked = compile_checked(path);
            let lowered = kava_lower::run(&checked);
            let bytes = kava_x86::emit(&lowered);
            write_output(out_path, &bytes, true);
        }
        [_, cmd, path, out_path] if cmd == "pascal" => {
            let checked = compile_checked(path);
            let lowered = kava_lower::run(&checked);
            let text = kava_pascal::emit(&lowered);
            write_output(out_path, text.as_bytes(), false);
        }
        [_, cmd, path] if cmd == "run-vm" => {
            let bytes = read_bytes(path);
            let stdout = io::stdout();
            let mut out = stdout.lock();
            match kava_vm::execute(&bytes, &mut |piece| {
                out.write_all(piece.as_bytes()).expect("stdout write");
                out.flush().expect("stdout flush");
            }) {
                Err(err) => {
                    let _ = writeln!(
                        io::stderr(),
                        "kava-rust: {path} is not VM code (byte {})",
                        err.at_byte
                    );
                    process::exit(UNDECODABLE_STATUS);
                }
                Ok(kava_vm::Outcome::Finished) => {}
                Ok(kava_vm::Outcome::Trapped(trap)) => {
                    let _ = io::stderr().write_all(trap.text().as_bytes());
                    process::exit(trap.status());
                }
                Ok(kava_vm::Outcome::Failed(msg)) => {
                    let _ = io::stderr().write_all(msg.as_bytes());
                    process::exit(REFUSED_STATUS);
                }
                Ok(kava_vm::Outcome::Broken(msg)) => {
                    let _ = writeln!(io::stderr(), "kava-rust: {path}: {msg}");
                    process::exit(UNDECODABLE_STATUS);
                }
            }
        }
        _ => usage(),
    }
}
