# Working on kava-rust

How `kava-rust` is built and evolved. This repo stands on its own as a
zero-dependency Rust implementation of kava, while cribbing language
semantics, test programs, and hand-written oracles from the sibling OCaml
repo (`../kava`).

## 1. What kava-rust is for

A fast, small, readable, multi-backend kava compiler written in Rust:

- **Targets:** kava's own typed-tree VM (`.kvm`), standalone WASI preview1
  WebAssembly (`.wasm`, executed via `wasmtime`), and static ELF64 Linux
  x86-64 executables (`.x86`, no libc, no linker).
- **Zero external dependencies.** Every crate depends only on `std` and
  upstream workspace crates. Minimizing dependencies keeps builds snappy
  and removes proc-macro compile-time overhead.
- **Standalone docs and workflow.** `../kava` is a quarry for language
  rules and oracle programs, never a runtime dependency of this repo.

## 2. Core principles

**Vertical columns, never horizontal layers.** A *column* is one
motivating program built end to end through every layer and all three
targets before the next column begins. Every column leaves behind a
coherent, working subset of kava.

**Build, reflect, refactor.** After every small run of commits, pause to
measure, look for smells, write a short retrospective note when warranted,
and do a small behavior-preserving tidy commit. The goal is that after
every few commits we have a coherent subset of kava that is about as clean
and tight as it can be for the features supported so far.

**Nothing speculative.** A layer, crate, type, field, or constructor is
added only when a built column needs it. (Don't add `SecondaryMap`,
serialized intermediate IR files, or extra passes until a column or a
measurement forces them.)

**Refuse what makes no sense.** When behavior is ambiguous, refuse with a
clear message carrying the real source `(line, column)` rather than
guessing.

**Data, semantics, and conventions stay separated.** Language meaning
(types, overflow rules, trap texts, exit codes, `expect` formatting,
`DEPTH_LIMIT`) lives once in `kava-vocab` or `kava-check`. Backend
conventions (stack frame layout, Wasm local numbering, x86 calling
convention, printing routines) live inside each backend.

**Defer serialization until builds hurt.** Layer isolation is enforced by
Cargo crate dependencies today. Introducing serialized layer boundaries
(such as an `ir-to-x86` binary) waits until compiles approach ~30 seconds
or we want cross-language backend comparisons.

## 3. Architecture and Rust rules

The workspace is a strict dependency DAG mirroring the compiler pipeline:

| Crate | Lines | Depends on | Role |
|---|---:|---|---|
| `kava-vocab` | 314 | *(none)* | `Id`/`PrimaryMap`, `IntegerType`, `BinOp`, `Relation`, `Trap`, `DEPTH_LIMIT` |
| `kava-lex` | 614 | *(none)* | Byte-level lexer matching `lex.ml` verbatim |
| `kava-parse` | 692 | `kava-lex` | Recursive-descent parser into AST with source positions |
| `kava-check` | 839 | `kava-lex`, `kava-parse`, `kava-vocab` | Type/scope/return checking, `GlobalId`/`FuncId`/`LocalId`, `Var` |
| `kava-lower` | 322 | `kava-check`, `kava-vocab` | Flat SSA-style `IntValue` defs + structured control flow |
| `kava-vm` | 825 | `kava-check`, `kava-vocab` | Recursive-descent typed-tree `.kvm` codec + direct executor |
| `kava-wasm` | 1,088 | `kava-lower`, `kava-vocab` | Hand-encoded WASI preview1 module emitter |
| `kava-x86` | 890 | `kava-lower`, `kava-vocab` | Multi-module static ELF64 x86-64 emitter |
| `kava-cli` | 120 | all pipeline crates | `tokens`, `vm`, `wasm`, `x86`, `run-vm` |

Total as of `77ac2b2`: **5,704 lines** across 9 crates (10 commits).

### Type and code conventions

- **Strict compiler lints on every crate:**
  `#![deny(dead_code, unused, unreachable_patterns)]`. Adding a new enum
  variant immediately lights up every downstream `match` that must decide.
- **Typed entity IDs from day one.** Every IR identity (`GlobalId`,
  `FuncId`, `LocalId`, `IntValue`) is a `Copy` `u32` newtype implementing
  `kava_vocab::Id`, minted only through `PrimaryMap::push`. No raw
  `usize` counters and no positional list lookups for identity.
- **Plain concrete types over simulated GADTs.** Split `IntExpr` and
  `BoolExpr` in `kava-check` so invalid expressions cannot be built; use
  uniform 64-bit zero/sign-extended slots for the five integer types
  (`u8`, `u32`, `i32`, `u64`, `i64`) with explicit bounds checks.
- **Deterministic collections only.** Never use `HashMap`/`HashSet` where
  iteration order can affect emitted code or diagnostics. Use
  `Vec`-backed indexed maps for IDs and `BTreeMap` for name tables.
- **Explicit integer conversions.** Use `try_from`, `checked_add`,
  `checked_sub`, `checked_mul`, and signed/unsigned helpers explicitly in
  encoders and evaluators rather than unchecked `as` truncations.
- **Small modules inside crates, stable crate count.** Every new crate
  adds a `rustc` pass and a test binary to link. Split *modules* inside a
  crate (aiming to keep files roughly under ~400–500 lines) rather than
  multiplying crates.
  - `kava-check`: `ir.rs`, `refusal.rs`, `check.rs`, `lib.rs`
  - `kava-vm`: `codec.rs`, `exec.rs`, `lib.rs`
  - `kava-wasm`: `leb.rs`, `routines.rs`, `arith.rs`, `emit.rs`, `lib.rs`
  - `kava-x86`: `elf.rs`, `encode.rs`, `ir.rs`, `select.rs`, `arith.rs`, `routines.rs`, `lib.rs`

## 4. Tests and speed discipline

We are fanatical about keeping tests and gates fast:

```sh
cd ~/showell_repos/kava-rust && shale gate.shale
```

`gate.shale` runs:
1. `cargo build --offline`
2. `cargo test --offline --lib` (skips empty doc-test runners — dropped
   warm test time from 338 ms to 124 ms)
3. Direct execution of `target/debug/kava-rust` (never `cargo run` per
   oracle) against `../kava/kava_programs/` hand-written oracles:
   - 2 `.tokens` oracles + 28 lexer `.refused` oracles
   - 8 column programs on VM, `wasmtime`, and native ELF64 x86-64
   - 22 trap programs (`out + trap`, exit code `1`) on all three targets
   - 1 inline `i64` add-overflow trap check on all three targets

Current measured timings (2-core box):
- **Dirty gate (`77ac2b2`):** **4.6 s** total (build 1.8 s, `test --lib`
  2.1 s, all 219 program/oracle runs **826 ms**)
- **Warm gate:** under ~1 s

Rules for keeping the gate fast:
- Always print separate wall-time lines for build, tests, and oracle runs
  so regressions show up immediately.
- Add unit tests beside the code for local invariants (error positions,
  bounds math, codec corruption, LEB128).
- When oracle process-spawn overhead eventually dominates (hundreds of
  `wasmtime` runs), batch independent checks rather than slowing the inner
  loop.

## 5. Toolchain and workflow

- **Rust on this box:** `rustc 1.98.0` / `cargo 1.98.0` via the `cargo:`
  and `rustup:` Shale mounts (`ro tools`), invoked as
  `cargo:bin/rustup run stable cargo` with `CARGO_HOME` and `RUSTUP_HOME`
  set. Installed targets: `x86_64-unknown-linux-gnu`,
  `x86_64-unknown-linux-musl` (`wasm32-unknown-unknown` not installed yet).
- **Commits and pushes:** Work directly on `main`. Commit each column and
  tidy pass once `gate.shale` is green, and push directly to
  `https://github.com/showell/kava-rust`.
- **Collaboration rhythm:** Keep console updates concise, ask one
  question at a time with a clear lean when a fork comes up, put longer
  retrospectives on the essay surface (`written by Gemini`) with the full
  URL, and evolve workflow habits here as we learn what works.
- **Keeping docs fresh:** Snapshot numbers (line counts, commit counts,
  gate timings) are always dated to a commit hash, never presented as
  live. Refresh the snapshot every ~10 commits (or during a tidy pause)
  with `shale scripts/stats.shale` — no forced doc churn on every column
  commit.

## 6. Current status and known simplifications

Built columns (all byte-for-byte on VM, `wasmtime`, and ELF64 x86-64):
- `j11_i64`, `j11_i32`
- `fib_recursive` (with `DEPTH_LIMIT = 1000` trap)
- `fib_iterative` (`let`, assignment, `while`)
- `integer_arithmetic` (`u8`, `u32`, `i32`, `u64`, `i64`, `+ - * / %`,
  `MIN % -1 == 0`, `MIN / -1` and div-by-zero traps, `expect ==`)
- `comparisons` (`<`, `<=`, `>`, `>=`, `==`, `!=`, `if`/`else`/`else if`,
  `expect` on every relation, top-level functions anywhere in file)
- `functions` and `void_functions` (0/multi-param mixed types, statement
  bodies, local shadowing, early `return`, `void` functions, 22 trap
  oracles)

Deliberate simplifications to revisit when a column or race motivates them:
- **`kava-x86` IR** still uses nested `IfElse`/`IfStmt`/`While` trees and
  stack-slot allocation (`rax`/`rcx` scratch). Flatten into basic blocks
  (`Block { body, term }`) and add a register allocator when optimizing
  passes begin.
- **No `let`-never-reassigned refusal yet.** Enforce it in `kava-check`
  when we want kava's strict Zig-style `const`/`let` rule.
- **No `SecondaryMap` yet.** Add it to `kava-vocab` only when a pass
  actually attaches side metadata per entity ID.
- **Module sizes to watch next:** `kava-lex/src/lib.rs` (614),
  `kava-parse/src/lib.rs` (580), `kava-check/src/check.rs` (486),
  `kava-vm/src/codec.rs` (443).
- **Not built yet:** `arrays` + `for..of range`, `f64` + math builtins,
  `wasm32-unknown-unknown` playground build, differential fuzzing against
  `../kava`, and optimization-invariant unit tests.
