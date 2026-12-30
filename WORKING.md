# Working on kava-rust

How `kava-rust` is built and evolved. This repo stands on its own as a
zero-dependency Rust implementation of kava, while cribbing language
semantics, test programs, and hand-written oracles from the sibling OCaml
repo (`../kava`).

## 1. What kava-rust is for

A fast, small, readable, multi-backend kava compiler written in Rust:

- **Targets:** kava's own flat-IR VM (`.kvm`), standalone WASI preview1
  WebAssembly (`.wasm`, executed via `wasmtime`), static ELF64 Linux
  x86-64 executables (`.x86`, no libc, no linker), and standalone Free
  Pascal source (`.pas` compiled via `fpc` with `kava_runtime.pas`).
- **Zero external dependencies.** Every crate depends only on `std` and
  upstream workspace crates. Minimizing dependencies keeps builds snappy
  and removes proc-macro compile-time overhead.
- **Standalone repo and test suite.** `kava-programs/` holds programs
  owned outright by `kava-rust`. `../kava` is a quarry for language rules
  and oracle programs, never a dependency of `gate.shale`.

## 2. Core principles

**Vertical columns, never horizontal layers.** A *column* is one
motivating program built end to end through every layer and all four
targets before the next column begins. Every column leaves behind a
coherent, working subset of kava.

**Four backends keep the IR honest.** All four backends (`kava-vm`,
`kava-wasm`, `kava-x86`, `kava-pascal`) consume `kava_lower::LowerProgram`.
When a feature feels awkward in one backend, it usually means a semantic
helper belongs once in `kava-vocab`, `kava-check`, or `kava-lower`.

**Build, reflect, refactor.** After every small run of commits, pause to
measure, look for smells, write a short retrospective note when warranted,
and do a small behavior-preserving tidy commit.

**Nothing speculative.** A layer, crate, type, field, or constructor is
added only when a built column needs it.

**Refuse what makes no sense.** When behavior is ambiguous, refuse with a
clear message carrying the real source `(line, column)` rather than
guessing.

**Clear, descriptive directory names.** This repo holds Rust compiler
crates, kava test programs, Shale tooling, and eventually JS playground
code. Name new folders specifically for what they hold (e.g.,
`kava-programs/`, not `programs/`).

**Defer serialization until builds hurt.** Layer isolation is enforced by
Cargo crate dependencies today. Serialized layer boundaries wait until
compiles approach ~30 seconds or we want cross-language backend
comparisons.

## 3. Architecture and Rust rules

The workspace is a strict dependency DAG mirroring the compiler pipeline:

| Crate | Lines | Depends on | Role |
|---|---:|---|---|
| `kava-vocab` | 341 | *(none)* | `Id`/`PrimaryMap`, `IntegerType`, `BinOp`, `Relation`, `Trap`, `DEPTH_LIMIT` |
| `kava-lex` | 614 | *(none)* | Byte-level lexer matching `lex.ml` verbatim |
| `kava-parse` | 898 | `kava-lex` | Recursive-descent parser into AST with source positions |
| `kava-check` | 1,202 | `kava-lex`, `kava-parse`, `kava-vocab` | Type/scope/return checking, `range_loop` desugaring, entity IDs |
| `kava-lower` | 431 | `kava-check`, `kava-vocab` | Flat SSA-style `IntValue` defs + structured control flow |
| `kava-vm` | 1,051 | `kava-lower`, `kava-vocab` | Flat-IR `.kvm` codec (v8) + executor |
| `kava-wasm` | 1,464 | `kava-lower`, `kava-vocab` | Hand-encoded WASI preview1 module emitter |
| `kava-x86` | 1,286 | `kava-lower`, `kava-vocab` | Multi-module static ELF64 x86-64 emitter |
| `kava-pascal` | 448 | `kava-lower`, `kava-vocab` | Free Pascal emitter + `runtime/kava_runtime.pas` |
| `kava-cli` | 127 | all pipeline crates | `tokens`, `vm`, `wasm`, `x86`, `pascal`, `run-vm` |

Total as of `920e5ab`: **7,862 lines** across 10 crates (18 commits).

### Type and code conventions

- **Strict compiler lints on every crate:**
  `#![deny(dead_code, unused, unreachable_patterns)]`. Adding a new enum
  variant immediately lights up every downstream `match` that must decide.
- **Typed entity IDs from day one.** Every IR identity (`GlobalId`,
  `FuncId`, `LocalId`, `ArrayGlobalId`, `ArrayParamId`, `IntValue`) is a
  `Copy` `u32` newtype implementing `kava_vocab::Id`, minted only through
  `PrimaryMap::push`.
- **Plain concrete types over simulated GADTs.** Split value and boolean
  expressions in `kava-check` so invalid expressions cannot be built; use
  uniform 64-bit zero/sign-extended slots for the five integer types
  (`u8`, `u32`, `i32`, `u64`, `i64`) with explicit bounds checks, and
  exact-width loads/stores for arrays in Wasm and x86.
- **Deterministic collections only.** Never use `HashMap`/`HashSet` where
  iteration order can affect emitted code or diagnostics. Use
  `Vec`-backed indexed maps for IDs and `BTreeMap` for name tables.
- **Small modules inside crates, stable crate count.** Split *modules*
  inside a crate (aiming roughly under ~400–500 lines) rather than
  multiplying crates.
  - `kava-check`: `ir.rs`, `refusal.rs`, `check.rs`, `lib.rs`
  - `kava-vm`: `codec.rs`, `exec.rs`, `lib.rs`
  - `kava-wasm`: `leb.rs`, `routines.rs`, `arith.rs`, `emit.rs`, `lib.rs`
  - `kava-x86`: `elf.rs`, `encode.rs`, `ir.rs`, `select.rs`, `arith.rs`, `arrays.rs`, `routines.rs`, `lib.rs`

## 4. Tests and speed discipline

```sh
cd ~/showell_repos/kava-rust && shale gate.shale
```

`kava-programs/` is flat; file extensions are the contract:
- `name.kava` + `name.out`: runs cleanly (exit `0`) on all four targets.
- `name.kava` + `name.out` + `name.trap`: traps (exit `1`, combined
  `.out` + `.trap`) on all four targets.
- `name.kava` + `name.refused`: refused by `lex → parse → check` (exit
  `1`, exact stderr match).
- `+ name.tokens` (optional): also checked by `kava-rust tokens`.

Every file in `kava-programs/` must pass right now — no skip lists, no
`LOCAL_ONLY` lists, no drift checks against `../kava`. To see which
program names from `../kava` have not been pulled in yet (optional, not
part of the gate):

```sh
cd ~/showell_repos/kava-rust && shale shale-testing-tools/kava_remaining.shale
```

Current measured timings (`920e5ab`, 2-core box, **348 runs / 2.8 s warm**):
- `cargo build --offline`: 83 ms
- `cargo test --offline --lib`: 80 ms
- `tokens=1ms refused=42ms vm=168ms wasm=346ms x86=122ms pascal=1988ms`

## 5. Toolchain and workflow

- **Rust:** `rustc 1.98.0` / `cargo 1.98.0` via `cargo:` and `rustup:`
  Shale mounts (`ro tools`).
- **Pascal:** `/usr/bin/fpc` (runtime unit precompiled once per gate run).
- **Wasm:** `wasmtime` on `PATH`.
- **Commits and pushes:** Work directly on `main`. Commit each column and
  tidy pass once `gate.shale` is green.
- **Keeping docs fresh:** Snapshot numbers (line counts, commit counts,
  gate timings) are always dated to a commit hash. Refresh every ~10
  commits (or during a tidy pause) with `shale shale-testing-tools/stats.shale`.

## 6. Current status and known simplifications

Built columns (all byte-for-byte on VM, `wasmtime`, ELF64 x86-64, and `fpc`):
- `j11_i64`, `j11_i32`
- `fib_recursive` (`DEPTH_LIMIT = 1000` trap)
- `fib_iterative` (`let`, assignment, `while`)
- `integer_arithmetic` (`u8`, `u32`, `i32`, `u64`, `i64`, `+ - * / %`,
  `MIN % -1 == 0`, `MIN / -1` and div-by-zero traps, `expect ==`)
- `comparisons` (`<`, `<=`, `>`, `>=`, `==`, `!=`, `if`/`else`/`else if`,
  `expect` on every relation, top-level functions anywhere in file)
- `functions` and `void_functions` (0/multi-param mixed types, statement
  bodies, local shadowing, early `return`, `void` functions)
- `arrays` and `arrays_of_each_type` (`T[]`, literal, index, store,
  `push`, `.length`, array params by reference, bounds & OOM traps)
- `range_loop` (`for (const i of range(lo, hi))`, desugared in
  `kava-check`, signed/unsigned, no overflow at `i64::MAX`)

Deliberate simplifications to revisit when a column or race motivates them:
- **`kava-x86` IR** still uses nested `IfElse`/`IfStmt`/`While` trees and
  stack-slot allocation (`rax`/`rcx` scratch). Flatten into basic blocks
  and add a register allocator when optimizing passes begin.
- **No `let`-never-reassigned refusal yet.**
- **No `SecondaryMap` yet.**
- **Module sizes to watch:** `kava-parse/src/lib.rs` (898),
  `kava-check/src/check.rs` (790), `kava-lex/src/lib.rs` (614),
  `kava-vm/src/codec.rs` (599).
- **Not built yet:** `f64` + math builtins, `wasm32-unknown-unknown`
  playground build, differential fuzzing, benchmark freezing/timing.
