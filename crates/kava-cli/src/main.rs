#![deny(dead_code, unused, unreachable_patterns)]

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process;

const REFUSED_STATUS: i32 = 1;
const UNDECODABLE_STATUS: i32 = 2;
const USAGE_STATUS: i32 = 2;

fn usage() -> ! {
    let _ = io::stderr().write_all(b"usage: kava-rust tokens FILE | vm FILE OUT | run-vm FILE\n");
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
            let source = read_bytes(path);
            let tokens = kava_lex::run(&source).unwrap_or_else(|r| refuse(&r.text()));
            let program = kava_parse::run(&tokens).unwrap_or_else(|r| refuse(&r.text()));
            let checked = kava_check::run(&program).unwrap_or_else(|r| refuse(&r.text()));
            let bytes = kava_vm::emit(&checked);
            fs::write(out_path, bytes).unwrap_or_else(|err| {
                let _ = writeln!(io::stderr(), "kava-rust: cannot write {out_path}: {err}");
                process::exit(USAGE_STATUS);
            });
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
            }
        }
        _ => usage(),
    }
}
