#![deny(dead_code, unused, unreachable_patterns)]

mod ast_facts;
mod ast_facts_json;
mod fmt;
mod fmt_markers;
mod lint;
mod stats;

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
    let _ = io::stderr().write_all(
        b"usage: kava-rust tokens FILE | ast-facts FILE... | fmt [--check|--write] FILE... | [--module-dir DIR] [--max-errors N] (check [--lint] | vm | wasm [--stats] | x86 | pascal) FILE [OUT] | run-vm FILE\n",
    );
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

fn count_lines(source: &[u8]) -> usize {
    source.iter().filter(|&&b| b == b'\n').count()
        + usize::from(!source.is_empty() && source.last() != Some(&b'\n'))
}

fn load_module_from(
    base_dir: &Path,
    extra_dir: Option<&Path>,
    name: &str,
) -> kava_check::ModuleLoad {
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

fn check_for_cli(
    path: &str,
    extra_module_dir: Option<&Path>,
    max_errors: usize,
    allow_library: bool,
) -> (kava_parse::Program, usize) {
    let source = read_bytes(path);
    let total_lines = count_lines(&source);
    let tokens = kava_lex::run(&source).unwrap_or_else(|r| refuse(&r.text()));
    let program = kava_parse::run(&tokens).unwrap_or_else(|r| refuse(&r.text()));
    let base_dir = Path::new(path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    match kava_check::run_with_loader_collecting(
        &program,
        &mut |name| load_module_from(base_dir, extra_module_dir, name),
        max_errors,
    ) {
        Ok(_) => (program, total_lines),
        Err(rs) => {
            if allow_library
                && rs.len() == 1
                && matches!(rs[0], kava_check::Refusal::NothingRuns)
            {
                (program, total_lines)
            } else {
                refuse_many(&rs)
            }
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

fn write_stdout_all(bytes: &[u8]) {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    if let Err(err) = out.write_all(bytes).and_then(|()| out.flush()) {
        let _ = writeln!(io::stderr(), "kava-rust: stdout write failed: {err}");
        process::exit(USAGE_STATUS);
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum FmtMode {
    Stdout,
    Check,
    Write,
}

fn run_fmt(args: &[String]) {
    let mut mode = FmtMode::Stdout;
    let mut paths: Vec<&str> = Vec::new();
    for a in args {
        match a.as_str() {
            "--check" => {
                if mode != FmtMode::Stdout {
                    usage();
                }
                mode = FmtMode::Check;
            }
            "--write" => {
                if mode != FmtMode::Stdout {
                    usage();
                }
                mode = FmtMode::Write;
            }
            other => {
                if other.starts_with("--") {
                    usage();
                }
                paths.push(other);
            }
        }
    }
    if paths.is_empty() || (mode == FmtMode::Stdout && paths.len() != 1) {
        usage();
    }

    match mode {
        FmtMode::Stdout => {
            let source = read_bytes(paths[0]);
            let formatted = fmt::format_source(&source).unwrap_or_else(|msg| refuse(&msg));
            write_stdout_all(formatted.as_bytes());
        }
        FmtMode::Check => {
            let mut failed = false;
            let mut err = io::stderr().lock();
            for path in paths {
                let source = read_bytes(path);
                match fmt::format_source(&source) {
                    Err(msg) => {
                        let _ = writeln!(err, "kava-rust fmt: {path}:");
                        let _ = err.write_all(msg.as_bytes());
                        failed = true;
                    }
                    Ok(formatted) => {
                        if formatted.as_bytes() != source.as_slice() {
                            let _ = writeln!(err, "kava-rust fmt: {path} is not formatted");
                            failed = true;
                        }
                    }
                }
            }
            if failed {
                process::exit(REFUSED_STATUS);
            }
        }
        FmtMode::Write => {
            let mut updates: Vec<(&str, String)> = Vec::new();
            let mut failed = false;
            let mut err = io::stderr().lock();
            for path in paths {
                let source = read_bytes(path);
                match fmt::format_source(&source) {
                    Err(msg) => {
                        let _ = writeln!(err, "kava-rust fmt: {path}:");
                        let _ = err.write_all(msg.as_bytes());
                        failed = true;
                    }
                    Ok(formatted) => {
                        if formatted.as_bytes() != source.as_slice() {
                            updates.push((path, formatted));
                        }
                    }
                }
            }
            drop(err);
            if failed {
                process::exit(REFUSED_STATUS);
            }
            for (path, formatted) in updates {
                write_output(path, formatted.as_bytes(), false);
            }
        }
    }
}

struct CompileOpts<'a> {
    extra_module_dir: Option<&'a Path>,
    max_errors: Option<usize>,
    lint: bool,
    stats: bool,
}

fn parse_positive_usize(s: &str) -> usize {
    if let Ok(n) = s.parse::<usize>() {
        if n > 0 {
            return n;
        }
    }
    usage()
}

fn parse_compile_flags<'a>(
    args: &'a [String],
    allow_lint: bool,
    allow_stats: bool,
    opts: &mut CompileOpts<'a>,
) -> Vec<&'a str> {
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--module-dir" => {
                if i + 1 >= args.len() {
                    usage();
                }
                opts.extra_module_dir = Some(Path::new(args[i + 1].as_str()));
                i += 2;
            }
            "--max-errors" => {
                if i + 1 >= args.len() {
                    usage();
                }
                opts.max_errors = Some(parse_positive_usize(&args[i + 1]));
                i += 2;
            }
            "--lint" => {
                if !allow_lint {
                    usage();
                }
                opts.lint = true;
                i += 1;
            }
            "--stats" => {
                if !allow_stats {
                    usage();
                }
                opts.stats = true;
                i += 1;
            }
            other => {
                if other.starts_with("--") {
                    usage();
                }
                positional.push(other);
                i += 1;
            }
        }
    }
    positional
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut opts = CompileOpts {
        extra_module_dir: None,
        max_errors: None,
        lint: false,
        stats: false,
    };
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--module-dir" => {
                if i + 1 >= args.len() {
                    usage();
                }
                opts.extra_module_dir = Some(Path::new(args[i + 1].as_str()));
                i += 2;
            }
            "--max-errors" => {
                if i + 1 >= args.len() {
                    usage();
                }
                opts.max_errors = Some(parse_positive_usize(&args[i + 1]));
                i += 2;
            }
            "--lint" => {
                opts.lint = true;
                i += 1;
            }
            "--stats" => {
                opts.stats = true;
                i += 1;
            }
            _ => break,
        }
    }
    let Some(cmd) = args.get(i).map(String::as_str) else {
        usage();
    };
    let rest = &args[i + 1..];
    let has_pre_flags =
        opts.extra_module_dir.is_some() || opts.max_errors.is_some() || opts.lint || opts.stats;

    match cmd {
        "ast-facts" => {
            if rest.is_empty() || has_pre_flags {
                usage();
            }
            let mut payload = String::from("[");
            for (idx, path) in rest.iter().enumerate() {
                if idx > 0 {
                    payload.push_str(",\n");
                }
                let source = read_bytes(path);
                let total_lines = count_lines(&source);
                let tokens = kava_lex::run(&source).unwrap_or_else(|r| refuse(&r.text()));
                let program = kava_parse::run(&tokens).unwrap_or_else(|r| refuse(&r.text()));
                payload.push_str(&ast_facts_json::emit_program_json(path, &program, total_lines));
            }
            payload.push_str("]\n");
            write_stdout_all(payload.as_bytes());
        }
        "fmt" => {
            if has_pre_flags {
                usage();
            }
            run_fmt(rest);
        }
        "tokens" => {
            if rest.len() != 1 || has_pre_flags {
                usage();
            }
            let source = read_bytes(&rest[0]);
            match kava_lex::run(&source) {
                Err(refusal) => refuse(&refusal.text()),
                Ok(tokens) => {
                    let stdout = io::stdout();
                    let mut out = io::BufWriter::new(stdout.lock());
                    for tok in tokens.tokens {
                        if let Err(err) =
                            writeln!(out, "{}:{} {}", tok.at.line, tok.at.column, tok.kind.text())
                        {
                            let _ = writeln!(io::stderr(), "kava-rust: stdout write failed: {err}");
                            process::exit(USAGE_STATUS);
                        }
                    }
                }
            }
        }
        "check" => {
            if opts.stats {
                usage();
            }
            let pos = parse_compile_flags(rest, true, false, &mut opts);
            let [path] = pos.as_slice() else {
                usage();
            };
            let max_errors = opts.max_errors.unwrap_or(kava_check::DEFAULT_MAX_ERRORS);
            let (program, total_lines) =
                check_for_cli(path, opts.extra_module_dir, max_errors, opts.lint);
            if opts.lint {
                let findings = lint::lint_program(&program, total_lines);
                if !findings.is_empty() {
                    let mut err = io::stderr().lock();
                    for f in &findings {
                        let _ = writeln!(err, "{path}:{}: lint: {}: {}", f.line, f.kind, f.detail);
                    }
                    process::exit(REFUSED_STATUS);
                }
            }
        }
        "vm" | "wasm" | "x86" | "pascal" => {
            if opts.lint || (opts.stats && cmd != "wasm") {
                usage();
            }
            let pos = parse_compile_flags(rest, false, cmd == "wasm", &mut opts);
            let [path, out_path] = pos.as_slice() else {
                usage();
            };
            let checked = compile_checked(
                path,
                opts.extra_module_dir,
                opts.max_errors.unwrap_or(1),
            );
            if cmd == "wasm" && opts.stats {
                let (lowered, func_names) =
                    kava_lower::run_with_names(&checked).unwrap_or_else(|r| refuse(&r.text()));
                let (bytes, wasm_stats) = kava_wasm::emit_with_stats(&lowered);
                write_output(out_path, &bytes, false);
                stats::print_wasm_stats(&checked, &func_names, &wasm_stats);
                return;
            }
            let lowered = kava_lower::run(&checked).unwrap_or_else(|r| refuse(&r.text()));
            match cmd {
                "vm" => write_output(out_path, &kava_vm::emit(&lowered), false),
                "wasm" => write_output(out_path, &kava_wasm::emit(&lowered), false),
                "x86" => write_output(out_path, &kava_x86::emit(&lowered), true),
                "pascal" => write_output(out_path, kava_pascal::emit(&lowered).as_bytes(), false),
                _ => usage(),
            }
        }
        "run-vm" => {
            if rest.len() != 1 || has_pre_flags {
                usage();
            }
            let path = &rest[0];
            let bytes = read_bytes(path);
            let stdout = io::stdout();
            let mut out = stdout.lock();
            match kava_vm::execute(&bytes, &mut |piece| {
                if let Err(err) = out.write_all(piece).and_then(|()| out.flush()) {
                    let _ = writeln!(io::stderr(), "kava-rust: stdout write failed: {err}");
                    process::exit(USAGE_STATUS);
                }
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
