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
| `kava-vocab` | 600 | *(none)* | `Id`/`PrimaryMap`, `IntegerType`, `ScalarType`, `BinOp`, `F64Op`, `Relation`, `Rounding`, `Trap`, `f64_text` |
| `kava-lex` | 614 | *(none)* | Byte-level lexer matching `lex.ml` verbatim |
| `kava-parse` | 949 | `kava-lex` | `ast.rs`, `parser.rs`, `lib.rs` (AST with source positions) |
| `kava-check` | 1,793 | `kava-lex`, `kava-parse`, `kava-vocab` | `ir.rs`, `refusal.rs`, `env.rs`, `expr.rs`, `stmt.rs`, `check.rs`, shared `BoundsCheck` proofs |
| `kava-lower` | 703 | `kava-check`, `kava-vocab` | Flat SSA-style `IntValue` defs, structured control flow, `LoopArrayUse` stability summaries |
| `kava-vm` | 1,199 | `kava-lower`, `kava-vocab` | Flat-IR `.kvm` codec (v11) + full-checking executor |
| `kava-wasm` | 2,415 | `kava-lower`, `kava-vocab` | Hand-encoded WASI preview1 module emitter + hoisted loop pointers + exact `f64` limb printer |
| `kava-x86` | 3,439 | `kava-lower`, `kava-vocab` | Basic-block CFG, liveness, copy/const prop, `r12`–`r14` homes, `r9`–`r11`/`rsi` hoists, `cmov` select, native `u32`, scaled `lea`, SSE2/SSE4.1 |
| `kava-pascal` | 490 | `kava-lower`, `kava-vocab` | Free Pascal emitter + `runtime/kava_runtime.pas` |
| `kava-cli` | 127 | all pipeline crates | `tokens`, `vm`, `wasm`, `x86`, `pascal`, `run-vm` |

Total as of `a49f031`: **12,329 lines** across 10 crates (36 commits).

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

Current measured timings (`a49f031`, 2-core box, **187 programs / 1,147 runs / 5.3 s dirty**, 0 `fpc` builds):
- `cargo build --offline`: 566 ms
- `cargo test --offline --lib`: 454 ms
- `tokens=4ms refused=64ms vm=1147ms wasm=1789ms x86=825ms pascal=470ms`

### Optional helper scripts (`shale-testing-tools/`)

- `shale shale-testing-tools/stats.shale` — dated line/commit counts.
- `shale shale-testing-tools/kava_remaining.shale` — checklist of
  program names in `../kava/kava_programs/` not yet in `kava-programs/`
  (**187 of 416** covered: 20 `.out`, 1 `.trap`, 208 `.refused` left).
- `shale shale-testing-tools/bench_fib.shale [k=10000]` — timing
  harness for `fibonacci_bignum`.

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

Completed phases:
- **Phase 4 (`aad7ee2`):** basic-block CFG + typed `FrameSlot`/`FrameLayout` in `kava-x86`.
- **Phase 5 (`cbfcf10`..`a49f031`):** `r12`–`r14` home regs, shared `BoundsCheck` range proofs, shared `LoopArrayUse` pointer/len hoisting (Wasm + x86), native `u32` ops + scaled `lea`, CFG copy prop + dead-store elim + store fusion, branchless `cmov` select, write-once const-global folding + `last_rax` caching, and `Imm32` operand folding (`x86` **944 ms → 166 ms**, **5.7×** faster, **−1,170 B**).

Next sequence:
1. **Optional Phase 5 tail:** small-function inlining (with typed `Id` renaming) and/or `r12`–`r14` priority tweaks for `end`/`s` if we want to push `F(50,000)` even further.
2. **Phase 6 (deferred):** 208 `.refused` tests, `math.kava` (`rocco`,
   trig tests), `line(x1, y1, x2, y2)`, JS playground.
