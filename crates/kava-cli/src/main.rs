#![deny(dead_code, unused, unreachable_patterns)]

mod ast_facts;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process;

const REFUSED_STATUS: i32 = kava_vocab::FAILURE_STATUS;
const UNDECODABLE_STATUS: i32 = 2;
const USAGE_STATUS: i32 = 2;

fn usage() -> ! {
    let _ = io::stderr().write_all(b"usage: kava-rust tokens FILE | ast-facts FILE... | [--module-dir DIR] [--max-errors N] (check|vm|wasm|x86|pascal) FILE [OUT] | run-vm FILE\n");
    process::exit(USAGE_STATUS);
}

fn refuse(text: &str) -> ! {
    let _ = io::stderr().write_all(text.as_bytes());
    process::exit(REFUSED_STATUS);
}

fn refuse_many(refusals: &[kava_check::Refusal]) -> ! {
    let mut err = io::stderr().lock();
    for r in refusals {
        let _ = err.write_all(r.text().as_bytes());
    }
    process::exit(REFUSED_STATUS);
}

fn read_path_bytes(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|err| {
        let _ = writeln!(io::stderr(), "kava-rust: cannot read {}: {err}", path.display());
        process::exit(USAGE_STATUS);
    })
}

fn read_bytes(path: &str) -> Vec<u8> {
    read_path_bytes(Path::new(path))
}

fn load_module_from(base_dir: &Path, extra_dir: Option<&Path>, name: &str) -> kava_check::ModuleLoad {
    assert!(
        !name.contains('/') && !name.contains('\\') && !name.contains(".."),
        "invalid module name reached loader: {name}"
    );
    let file_name = format!("{name}.kava");
    let direct_path = base_dir.join(&file_name);
    let modules_path = base_dir.join("modules").join(&file_name);
    let has_direct = direct_path.is_file();
    let has_modules = modules_path.is_file();
    match (has_direct, has_modules) {
        (true, true) => kava_check::ModuleLoad::Ambiguous {
            direct: file_name.clone(),
            modules_dir: format!("modules/{file_name}"),
        },
        (true, false) => kava_check::ModuleLoad::Loaded(read_path_bytes(&direct_path)),
        (false, true) => kava_check::ModuleLoad::Loaded(read_path_bytes(&modules_path)),
        (false, false) => {
            if let Some(dir) = extra_dir {
                let extra_path = dir.join(&file_name);
                if extra_path.is_file() {
                    return kava_check::ModuleLoad::Loaded(read_path_bytes(&extra_path));
                }
            }
            kava_check::ModuleLoad::NotFound
        }
    }
}

fn compile_checked(
    path: &str,
    extra_module_dir: Option<&Path>,
    max_errors: usize,
) -> kava_check::CheckedProgram {
    let source = read_bytes(path);
    let tokens = kava_lex::run(&source).unwrap_or_else(|r| refuse(&r.text()));
    let program = kava_parse::run(&tokens).unwrap_or_else(|r| refuse(&r.text()));
    let base_dir = Path::new(path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    kava_check::run_with_loader_collecting(
        &program,
        &mut |name| load_module_from(base_dir, extra_module_dir, name),
        max_errors,
    )
    .unwrap_or_else(|rs| refuse_many(&rs))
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
    let mut extra_module_dir: Option<&Path> = None;
    let mut max_errors_opt: Option<usize> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--module-dir" {
            if i + 1 >= args.len() {
                usage();
            }
            extra_module_dir = Some(Path::new(args[i + 1].as_str()));
            i += 2;
        } else if args[i] == "--max-errors" {
            if i + 1 >= args.len() {
                usage();
            }
            let Ok(n) = args[i + 1].parse::<usize>() else {
                usage();
            };
            max_errors_opt = Some(n.max(1));
            i += 2;
        } else {
            break;
        }
    }
    let rest: &[String] = &args[i..];
    let has_compile_flags = extra_module_dir.is_some() || max_errors_opt.is_some();
    match rest {
        [cmd, paths @ ..] if cmd == "ast-facts" && !paths.is_empty() && !has_compile_flags => {
            let mut payload = String::from("[");
            for (i, path) in paths.iter().enumerate() {
                if i > 0 {
                    payload.push_str(",\n");
                }
                let source = read_bytes(path);
                let total_lines = source.iter().filter(|&&b| b == b'\n').count()
                    + usize::from(!source.is_empty() && source.last() != Some(&b'\n'));
                let tokens = kava_lex::run(&source).unwrap_or_else(|r| refuse(&r.text()));
                let program = kava_parse::run(&tokens).unwrap_or_else(|r| refuse(&r.text()));
                payload.push_str(&ast_facts::emit_program_json(path, &program, total_lines));
            }
            payload.push_str("]\n");
            let stdout = io::stdout();
            let mut out = stdout.lock();
            if let Err(err) = out.write_all(payload.as_bytes()).and_then(|()| out.flush()) {
                let _ = writeln!(io::stderr(), "kava-rust: stdout write failed: {err}");
                process::exit(USAGE_STATUS);
            }
        }
        [cmd, path] if cmd == "tokens" && !has_compile_flags => {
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
        [cmd, path] if cmd == "check" => {
            let max_errors = max_errors_opt.unwrap_or(kava_check::DEFAULT_MAX_ERRORS);
            let _ = compile_checked(path, extra_module_dir, max_errors);
        }
        [cmd, path, out_path] if cmd == "vm" => {
            let checked = compile_checked(path, extra_module_dir, max_errors_opt.unwrap_or(1));
            let lowered = kava_lower::run(&checked).unwrap_or_else(|r| refuse(&r.text()));
            let bytes = kava_vm::emit(&lowered);
            write_output(out_path, &bytes, false);
        }
        [cmd, path, out_path] if cmd == "wasm" => {
            let checked = compile_checked(path, extra_module_dir, max_errors_opt.unwrap_or(1));
            let lowered = kava_lower::run(&checked).unwrap_or_else(|r| refuse(&r.text()));
            let bytes = kava_wasm::emit(&lowered);
            write_output(out_path, &bytes, false);
        }
        [cmd, path, out_path] if cmd == "x86" => {
            let checked = compile_checked(path, extra_module_dir, max_errors_opt.unwrap_or(1));
            let lowered = kava_lower::run(&checked).unwrap_or_else(|r| refuse(&r.text()));
            let bytes = kava_x86::emit(&lowered);
            write_output(out_path, &bytes, true);
        }
        [cmd, path, out_path] if cmd == "pascal" => {
            let checked = compile_checked(path, extra_module_dir, max_errors_opt.unwrap_or(1));
            let lowered = kava_lower::run(&checked).unwrap_or_else(|r| refuse(&r.text()));
            let text = kava_pascal::emit(&lowered);
            write_output(out_path, text.as_bytes(), false);
        }
        [cmd, path] if cmd == "run-vm" && !has_compile_flags => {
            let bytes = read_bytes(path);
            let stdout = io::stdout();
            let mut out = stdout.lock();
            match kava_vm::execute(&bytes, &mut |piece| {
                out.write_all(piece).expect("stdout write");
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
