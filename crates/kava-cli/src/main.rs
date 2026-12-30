#![deny(dead_code, unused, unreachable_patterns)]

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process;

const REFUSED_STATUS: i32 = 1;
const USAGE_STATUS: i32 = 2;

fn usage() -> ! {
    let _ = io::stderr().write_all(b"usage: kava-rust tokens FILE\n");
    process::exit(USAGE_STATUS);
}

fn refuse(text: &str) -> ! {
    let _ = io::stderr().write_all(text.as_bytes());
    process::exit(REFUSED_STATUS);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.as_slice() {
        [_, cmd, path] if cmd == "tokens" => {
            let source = fs::read(path).unwrap_or_else(|err| {
                let _ = writeln!(io::stderr(), "kava-rust: cannot read {path}: {err}");
                process::exit(USAGE_STATUS);
            });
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
        _ => usage(),
    }
}
