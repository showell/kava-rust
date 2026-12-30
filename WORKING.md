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
  upstream workspace crates.
- **Standalone repo and test suite.** `kava-programs/` holds programs
  owned outright by `kava-rust`. `../kava` is a quarry for language rules
  and oracle programs, never a dependency of `gate.shale`.

## 2. Core principles

**Vertical columns, never horizontal layers.** Build one motivating
program end to end through every layer and all four targets before moving
on.

**Four backends keep the IR honest.** All four backends (`kava-vm`,
`kava-wasm`, `kava-x86`, `kava-pascal`) consume `kava_lower::LowerProgram`.
When a feature feels awkward in one backend, a shared helper usually
belongs once in `kava-vocab`, `kava-check`, or `kava-lower`.

**Structure before optimization.** Build clean IR bones (basic-block CFG,
typed register roles, liveness, shared range proofs) *before* adding
optimizations so we never repeat `../kava`'s late-stage retrofits.

**Build, reflect, refactor.** Pause after small runs of commits to
measure, tidy, and split large modules.

**Nothing speculative.** Add a layer, type, field, or pass only when a
built column or measured benchmark forces it.

**Clear, descriptive directory names.** Name folders specifically for
what they hold (`kava-programs/`, `expected-pascal/`,
`shale-testing-tools/`).

## 3. Architecture and Rust rules

The workspace is a strict dependency DAG mirroring the compiler pipeline:

| Crate | Lines | Depends on | Role |
|---|---:|---|---|
| `kava-vocab` | 604 | *(none)* | `Id`/`PrimaryMap`, `IntegerType`, `ScalarType`, `BinOp`, `F64Op`, `Relation`, `Rounding`, `Trap`, `HEAP_BUDGET`, `f64_text` |
| `kava-lex` | 614 | *(none)* | Byte-level lexer matching `lex.ml` verbatim |
| `kava-parse` | 1,027 | `kava-lex` | `ast.rs`, `parser.rs`, `lib.rs` (`TopItem` order, block/const/let/minus rules) |
| `kava-check` | 2,433 | `kava-lex`, `kava-parse`, `kava-vocab` | `ir.rs`, `refusal.rs`, `env.rs`, `expr.rs`, `stmt.rs`, `check.rs`, `library.rs` (`math.kava`), shared `BoundsCheck`/`OverflowCheck`/`RangeBound` proofs |
| `kava-lower` | 1,351 | `kava-check`, `kava-vocab` | Flat SSA-style `IntValue` defs, structured control flow, `facts.rs` (`LoopFacts`/`LoopBoundGuard`) + `fold.rs` (`fold_const_globals`/`fold_select_arith`) |
| `kava-vm` | 1,234 | `kava-lower`, `kava-vocab` | Flat-IR `.kvm` codec (v11) + full-checking executor (`opt-level = 2` in dev profile) |
| `kava-wasm` | 2,495 | `kava-lower`, `kava-vocab` | `stmt.rs`, `module.rs`, `arith.rs`, `routines.rs`, `f64_print.rs` — standalone WASI preview1 emitter |
| `kava-x86` | 4,518 | `kava-lower`, `kava-vocab` | CFG (`facts.rs` / `opt.rs` seam), interference coloring (`r12`–`r14`, `r8`, `rsi`), `r9`–`r11`/`rsi` hoists, loop versioning, direct register ops/`Select`, `flags_cmp` reuse, preheader 32B JCC/`jmp` alignment, SSE2/SSE4.1 |
| `kava-pascal` | 502 | `kava-lower`, `kava-vocab` | Free Pascal emitter + `runtime/kava_runtime.pas` |
| `kava-cli` | 127 | all pipeline crates | `tokens`, `vm`, `wasm`, `x86`, `pascal`, `run-vm` |

Total as of `937d49b`: **14,905 lines** across 10 crates (58 commits).

### Type and code conventions

- **Strict compiler lints on every crate:**
  `#![deny(dead_code, unused, unreachable_patterns)]`.
- **Typed entity IDs from day one:** `GlobalId`, `FuncId`, `LocalId`,
  `ArrayGlobalId`, `ArrayParamId`, `IntValue` are `Copy` `u32` newtypes
  implementing `kava_vocab::Id`, minted via `PrimaryMap::push`.
- **Deterministic collections only:** `Vec`-backed indexed maps and
  `BTreeMap`/`BTreeSet` (never `HashMap`/`HashSet`).
- **Small modules inside crates:** keep crate count stable and split
  modules inside crates.

## 4. Tests, Pascal goldens, and speed discipline

```sh
cd ~/showell_repos/kava-rust && shale gate.shale
cd ~/showell_repos/kava-rust && shale gate.shale pascal=full
cd ~/showell_repos/kava-rust && shale gate.shale pascal=update
```

`kava-programs/` is flat; file extensions are the contract:
- `name.kava` + `name.out`: runs cleanly (exit `0`) on all four targets.
- `name.kava` + `name.out` + `name.trap`: traps (exit `1`, combined
  `.out` + `.trap`) on all four targets.
- `name.kava` + `name.refused`: refused by `lex → parse → check` (exit
  `1`, exact stderr match).
- `+ name.tokens` (optional): also checked by `kava-rust tokens`.

`expected-pascal/` holds the golden `.pas` files and
`runtime.sha256`. By default, `gate.shale` runs `kava-rust pascal` and
compares emitted `.pas` byte-for-byte against `expected-pascal/`; any new
program, changed `.pas`, or changed `kava_runtime.pas` automatically
triggers `fpc` and executes the binary.

Current measured timings (`937d49b`, 2-core box, **416 programs / 1,502 runs / 7.7 s dirty**, 0 `fpc` builds):
- `cargo build --offline`: 636 ms
- `cargo test --offline --lib`: 549 ms
- `tokens=4ms refused=480ms vm=2167ms wasm=2060ms x86=1245ms pascal=571ms`

### Optional helper scripts (`shale-testing-tools/`)

- `shale shale-testing-tools/stats.shale` — dated line/commit counts.
- `shale shale-testing-tools/kava_remaining.shale` — checklist of
  program names in `../kava/kava_programs/` not yet in `kava-programs/`
  (**416 of 416** covered: 0 `.out`, 0 `.trap`, 0 `.refused` left).
- `shale shale-testing-tools/bench_fib.shale [k=10000]` — timing
  harness for `fibonacci_bignum`.
- `shale shale-testing-tools/race_fib_roc.shale` — manual interleaved
  CPU-1 race + Callgrind `Ir`/`Bc`/`Bcm` comparison against Roc
  (`--opt=speed`) and OCaml `kava` x86 (only manual script that reads
  `../kava`; `gate.shale` stays standalone).

Phase 4–5 `bench_fib.shale` progression at `F(50,000)` (1,493 limbs):

| Step | `x86` | `x86` size | `wasm` (`wasmtime`) | `pascal` (`fpc`) |
|---|---:|---:|---:|---:|
| Baseline CFG (`aad7ee2`) | 944 ms | 5,237 B | 566 ms (4,012 B) | 2,987 ms |
| 5a: liveness + `r12`–`r14` (`cbfcf10`) | 849 ms | 5,141 B | 605 ms | 3,008 ms |
| 5b: range-loop bounds proofs (`cc7026a`) | 838 ms | 5,111 B | 541 ms (3,967 B) | 3,002 ms |
| 5c: loop array ptr/len hoist (`b195012`) | 834 ms | 5,113 B | 396 ms (3,977 B) | 3,057 ms |
| 5d: native `u32` + scaled `lea` (`c41895e`) | 757 ms | 5,002 B | 354 ms | 3,035 ms |
| 5e: copy prop + dead-store elim (`8fbfd61`) | 534 ms | 4,478 B | 378 ms | 3,039 ms |
| 5f: branchless `cmov` select (`e3d8e4e`) | 294 ms | 4,458 B | 384 ms | 2,991 ms |
| 5g: const globals + `last_rax` (`cd65032`) | 237 ms | 4,373 B | 372 ms | 2,988 ms |
| **5h: `Imm32` operand folding (`a49f031`)** | **166 ms** | **4,067 B** | **432 ms (3,977 B)** | **3,008 ms** |

At `F(10,000)` (299 limbs): `x86=16 ms` (`4,067 B`), `wasm=50 ms`, `pascal=207 ms`.

Phase 5i (`race_fib_roc.shale`, `F(300,000)` / 62,696 digits settled wall time on CPU 1 with `0%` steal; Callgrind exact counts at `F(5,000)`):

| Step | `F(300,000)` wall | `F(5,000)` `Ir` | `F(5,000)` `Bc` |
|---|---:|---:|---:|
| Baseline (`f3e657c`) | 6,371 ms | 17,996,501 | 2,662,981 |
| Step A+B: `OverflowCheck::Proven` + coloring (`r12`–`r14`, `r8`, `rsi`) | 6,316 ms | 17,620,816 | 2,287,612 |
| Step B2: direct register loads/stores/add/sub/cmp | 4,383 ms | 10,090,007 | 2,287,612 |
| Step C: shared `LoopBoundGuard` + loop versioning | 3,982 ms | 9,364,562 | 1,917,391 |
| In-loop JCC 32B padding (replaced by Step D) | 2,835 ms | 10,505,371 | 1,917,391 |
| Step D: preheader JCC 32B align + `rax_holds` (`540531f`) | 2,341 ms | 9,019,199 | 1,917,391 |
| Step E1+E2: `fold_select_arith` + proven `Select` + dead-`Select` elim | 2,218 ms | 9,004,495 | 1,166,653 |
| **Step E3: direct `Select`, `flags_cmp` reuse, `Term::Jump` 32B align (`bbf0160`)** | **1,780 ms** | **7,132,800** | **1,166,653** |
| Reference: OCaml `kava` x86 | 2,346 ms | 8,955,189 | 1,915,320 |
| Reference: Roc (`--opt=speed`) | 6,638 ms | 18,732,285 | 4,177,312 |

At `bbf0160`: **3.58×** faster than baseline `6,371 ms`, **3.73×** faster than Roc `6,638 ms`, and **24% faster wall time** (**20.4% fewer `Ir`**, **39.1% fewer `Bc`**) than OCaml `kava` x86.

## 5. Toolchain and workflow

- **Rust:** `rustc 1.98.0` / `cargo 1.98.0` via `cargo:` and `rustup:`
  Shale mounts (`ro tools`).
- **Pascal:** `/usr/bin/fpc` (runtime unit compiled only when needed).
- **Wasm:** `wasmtime` on `PATH`.
- **Keeping docs fresh:** Snapshot numbers are always dated to a commit
  hash and refreshed every ~10 commits or during a tidy pause.

## 6. Current status and next sequence

Built columns (all byte-for-byte on VM, `wasmtime`, ELF64 x86-64, and `fpc`):
- `j11_i64`, `j11_i32`, `fib_recursive`, `fib_iterative`
- `integer_arithmetic`, `comparisons`, `functions`, `void_functions`
- `arrays`, `arrays_of_each_type`, `range_loop`, `array-ternary`
- `f64` (IEEE arithmetic, unary `-`, `sqrt`, `to_f64`, exact limb printer,
  `f64[]`, params/returns, comparisons/NaN, `expect`, `while`, `?:`)
- Numeric conversions (`to_u32`/`to_u64`/`to_i32`/`to_i64`,
  `round_to_i64`, `truncate_to_i64`, `Trap::NoI64`)
- `print(x)` (no newline), parenthesized expressions, top-level `const`
  visible inside functions, `fibonacci_bignum`, `deepest`
- `math.kava` (`PI`, `abs`, `sin`, `cos`, `atan2`, `acos`, private `_`-prefixed names), `rocco`, `clock_face`, `clock_hands`, `limb_angles`
- `line(x1, y1, x2, y2)` (`line_argument_order`, `clock_face_drawing`)
- Shared 64 MiB `HEAP_BUDGET` (`trap_out_of_memory_past_the_heap_budget`)
- Full refusal corpus (**236 `.refused`** programs with `kava-rust` diagnostics)

Completed phases:
- **Phase 4 (`aad7ee2`):** basic-block CFG + typed `FrameSlot`/`FrameLayout` in `kava-x86`.
- **Phase 5 (`cbfcf10`..`bbf0160`):** `r12`–`r14` home regs, shared `BoundsCheck`/`OverflowCheck`/`LoopFacts`/`LoopBoundGuard`/`fold_const_globals`/`fold_select_arith` above backends, `facts.rs`/`opt.rs` seam + interference coloring (`r12`–`r14`, `r8`, `rsi`), loop array hoisting (Wasm + x86), native `u32` + scaled/direct SIB ops, CFG copy prop + dead-store/dead-`Select` elim + store fusion, branchless direct `cmov` select + `flags_cmp` reuse, `Imm32` operand folding, loop versioning, preheader-only 32B JCC/`jmp` alignment, and `rax_holds` alias tracking (`F(300,000)` `x86` **6,371 ms → 1,780 ms**, **24%** faster than OCaml `kava` x86 and **3.73×** faster than Roc).
- **Phase 6 (`bbf0160`..`937d49b`):** `math.kava`, `rocco`, `line(...)` (+ x86 `f64` `nl` across `syscall` fix), shared 64 MiB `HEAP_BUDGET`, all 9 remaining parser/checker refusal rules, all 208 remaining `.refused` programs (**416/416** coverage), `kava-lower` `facts.rs`/`fold.rs` split, `kava-wasm` `stmt.rs`/`module.rs` split, and `opt-level = 2` on `kava-vm` in dev profile (**7.7 s** full gate).

Tracked deferred tech debt:
- `kava-pascal` currently ignores `BoundsCheck::Proven`, `OverflowCheck::Proven`, and `LoopFacts` (deferred intentionally to avoid unnecessary `expected-pascal/` churn).
- `kava-wasm` currently ignores `OverflowCheck::Proven` and `LoopBoundGuard` (uses `BoundsCheck::Proven`, `LoopArrayUse` hoisting, and `fold_select_arith`).

Next sequence:
1. Optional `rocco` benchmark race against OCaml `kava` and Roc (`rocco.roc`), and/or `wasm32` JS playground shell.
