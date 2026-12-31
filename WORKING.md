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
`browser-playground/`, `roc-benchmark-twins/`, `shale-testing-tools/`).

## 3. Architecture and Rust rules

The workspace is a strict dependency DAG mirroring the compiler pipeline:

| Crate | Lines | Depends on | Role |
|---|---:|---|---|
| `kava-vocab` | 751 | *(none)* | `Id`/`PrimaryMap`, `IntegerType` (checked `eval_binary`/`bits_to_i128`/bounds), `ScalarType::byte_shift`, `BinOp`, `F64Op`, `Relation` (+ `invert`), `Rounding`, `Trap`, `HEAP_BUDGET`/`STRING_HEADER_BYTES`, `I64_MIN_F64`/`I64_UPPER_F64`, `LINE_PREFIX`/`BACKGROUND_PREFIX`/`STROKE_PREFIX`, `FAILURE_STATUS`, `f64_text`/`LIMBS_OF_ANY_F64` |
| `kava-lex` | 690 | `kava-vocab` | Byte-level lexer (`Kind::Type(ScalarType)`, `Kind::{And,Or,Not,Enum,Match,StringType,StringLiteral}`, `Punctuation::FatArrow`, UTF-8, DEL, & escape validation) |
| `kava-parse` | 1,228 | `kava-lex`, `kava-vocab` | `ast.rs`, `parser.rs`, `lib.rs` (`TopItem::{Enum,Func,Stmt}`, `TypeName::{Scalar,String,Named}`, `Expr::{String,Member}`, `Stmt::Match`, `not` > cmp > `and` > `or`, `DoubleNot`/`DoubleNegation`, block rules) |
| `kava-check` | 2,864 | `kava-lex`, `kava-parse`, `kava-vocab` | `ir.rs` (`ValueType::{Scalar,Enum,String}`, `ScalarExpr::{StringConcat,StringLen,ToString}`, `BoolExpr`, exhaustive `Stmt::Match`), `refusal.rs`, `env.rs` (`Builtin`, `ExprEnv`), `expr.rs`, `stmt.rs` (`CheckCtx`), `check.rs`, `library.rs` (`math.kava`, `is_public_name`) |
| `kava-lower` | 5,383 | `kava-check`, `kava-vocab` | `ir.rs` (`ValueId`, `ValueFmt`, `LowerFunc::ret_ty`, `enum_tables`, interned `strings`, `Cond::StringEq`, `Op::{StringConcat,StringLen,ToString}`, `visit_stmts`, `collect_mutations`), `verify.rs` (SSA & dominance IR verifier), `LoopGuard::resolve_bounds`, short-circuit `BoolExpr` + `Match` lowering, post-inline proofs (`inline.rs`, `arrays.rs`, `facts.rs`, `range.rs`, `fold.rs`) |
| `kava-vm` | 2,145 | `kava-lower`, `kava-vocab` | Hardened `.kvm` v15 codec (`codec.rs` + `validate.rs`, `strings` table, exact string-handle & `ConstString`/enum/call validation) + reference executor (`Outcome::Broken` on invalid runtime handles, heap-charged dynamic strings, `opt-level = 2` in dev profile) |
| `kava-wasm` | 3,549 | `kava-lower`, `kava-vocab` | `stmt.rs` (coalesced `DataPool` + 8-B aligned `[len: u64][bytes...]` strings, `ValueFmt`), `module.rs` (`LocalLayout`), `arith.rs`, `routines.rs` (`FN_PRINT_STR`, `FN_STR_EQ`, `FN_ALLOC_STRING`, `FN_STR_CONCAT`, `FN_INT_TO_STR`, `FN_F64_TO_STR`), `f64_print.rs` (shared `FN_FORMAT_F64`) |
| `kava-x86` | 6,288 | `kava-lower`, `kava-vocab` | Explicit-`dst` CFG (`ir.rs`, `loops.rs` RPO, `facts.rs` / `opt.rs`), typed `Gpr`/`XmmReg`/`Cc` (`encode.rs`), `BlockState` + pre-interned `DataBlobs` (`emit.rs`), `print_str`/`str_eq`/`alloc_str`/`str_concat`/`int_to_str`/`f64_to_str` (`routines.rs`), unified BSS (`elf.rs`), shared `format_f64` (`f64_print.rs`), GPR + XMM coloring |
| `kava-pascal` | 702 | `kava-lower`, `kava-vocab` | Free Pascal emitter (`ValueFmt::Enum` `case` dispatch, chunked `pascal_string` literals, static enum `to_string` table) + `runtime/kava_runtime.pas` |
| `kava-cli` | 131 | all pipeline crates | `tokens`, `vm`, `wasm`, `x86`, `pascal`, `run-vm` |
| `kava-playground` | 165 | `kava-vocab`..`kava-pascal` | Zero-dependency `cdylib` (`wasm32-unknown-unknown`) exporting `run_vm`, `compile_wasm`, `compile_pascal` for `browser-playground/` |

Total as of playground milestone: **23,896 lines** across 11 crates (108 commits).

### Type and code conventions

- **Strict compiler lints on every crate:**
  `#![deny(dead_code, unused, unreachable_patterns)]`.
- **Typed entity IDs from day one:** `GlobalId`, `FuncId`, `LocalId`,
  `ArrayGlobalId`, `ArrayParamId`, `ValueId` are `Copy` `u32` newtypes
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
cd ~/showell_repos/kava-rust && shale browser-playground/build.shale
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

Current measured timings (Column 3B, 2-core box, **448 programs / 1,624 runs / 8.9 s warm**, 0 `fpc` builds):
- `cargo build --offline`: 124 ms
- `cargo test --offline --lib`: 104 ms
- `tokens=4ms refused=635ms vm=2619ms wasm=2758ms x86=1889ms pascal=833ms`

### Optional helper scripts (`shale-testing-tools/`)

- `shale shale-testing-tools/stats.shale` — dated line/commit counts.
- `shale shale-testing-tools/kava_remaining.shale` — checklist of
  program names in `../kava/kava_programs/` not yet in `kava-programs/`
  (**416 of 416** covered: 0 `.out`, 0 `.trap`, 0 `.refused` left; plus
  3 `kava-rust`-authored adversarial regression tests).
- `shale shale-testing-tools/bench_fib.shale [k=10000]` — timing
  harness for `fibonacci_bignum`.
- `shale shale-testing-tools/race_fib_roc.shale` — manual interleaved
  CPU-1 race + Callgrind `Ir`/`Bc`/`Bcm` comparison against `kava-rust`'s
  own fair Roc twin (`roc-benchmark-twins/fibonacci_bignum.roc`, `--opt=speed`)
  and optional OCaml `kava` x86.
- `shale shale-testing-tools/race_rocco_roc.shale` — manual interleaved
  CPU-1 `rocco` race (60,000 rounds, checksum `-42564921633626`) +
  Callgrind comparison against `roc-benchmark-twins/rocco.roc` (fair
  capability-equivalent twin) and optional OCaml `kava` x86.
- `shale shale-testing-tools/race_wasm_and_micro.shale` — Wasm (`wasmtime`
  and V8 via `shale-testing-tools/wasm_under_node.mjs`) + micro-benchmark
  (`cross_scratch_arrays`, `range_loop_two_arrays`) comparison against
  `roc-benchmark-twins/cross_scratch_arrays.roc` and optional OCaml `kava`.
- `shale tools/rust-ast/build.shale` — builds `target/rust-ast/rust-ast`
  against the installed `rustc-dev` component (`rustc_parse` + `rustc_ast`,
  zero external crates), emitting Shale's `--flat` v1 tree format (~150 ms
  across all 51 `.rs` files in `kava-rust`).
- `shale shale-testing-tools/rust_survey_symptoms.shale [group=1] [save=F] [baseline=F] [self_test=1]` —
  AST-driven census of seam symptoms (`guard_arm`, `ir_wildcard`,
  `raw_int_table`, `id_escape`, `partial_unwrap`, `param_bloat`).
- `shale shale-testing-tools/rust_find_seams.shale path=FILE [impl=Type] [flat=1] [self_test=1]` —
  AST-driven intra-file (or `impl`-level) dependency graph, hub detector,
  lowest-crossing cut profile, and caller-hub grouping.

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

Phase 7 (`race_rocco_roc.shale`, 60,000 rounds / exact checksum `-42564921633626`, CPU 1 with `0%` steal; Callgrind exact counts at 200 rounds):

| Step | 60k wall | 200-rd `Ir` | 200-rd `Bc` | 200-rd `Bcm` |
|---|---:|---:|---:|---:|
| Baseline (`92e022c`, settled) | 10,391 ms | 343,928,757 | 33,171,912 | 15,622 |
| Step 1–2: typed `ScalarType` + XMM (`xmm2`–`xmm15`) + direct SSE2 | 9,939 ms | 273,186,924 | 33,171,912 | 15,875 |
| Step 3: bottom-up acyclic inlining (`inline.rs`) | 6,303 ms | 177,142,738 | 31,249,688 | 228,596 |
| Step 4: fixed-array folding, store-to-load forwarding, dead scratch stores (`arrays.rs`) | 2,973 ms | 81,274,417 | 13,444,324 | 17,310 |
| **Step 5: interval range proofs, `const_guards`, const div/rem reduction (`98fa0db`, settled)** | **1,545 ms** (`1,457 ms` cpu) | **54,600,453** | **2,874,124** | **15,872** |
| Reference: Roc (`--opt=speed`, settled) | 2,971 ms (`2,967 ms` cpu) | 76,762,706 | 12,933,754 | 214,789 |
| Reference: OCaml `kava` x86 (settled) | 3,293 ms (`3,217 ms` cpu) | 73,197,219 | 6,208,689 | 3,146 |

At `98fa0db`: **6.73×** faster than baseline `10,391 ms`, **2.13×** faster than OCaml `kava` x86 (**25.4% fewer `Ir`**, **53.7% fewer `Bc`**), and **1.92×** faster wall (**2.04×** CPU) than Roc (**28.9% fewer `Ir`**, **77.8% fewer `Bc`**, **13.5× fewer mispredicts**).

Phase 8 (`race_wasm_and_micro.shale`, `576a32a`, CPU 1 medians):

| Workload | `kava-rust-x86` | `kava-rust-wasm` (wasmtime) | `kava-rust-wasm` (V8) | `kava-ocaml-x86` | `kava-ocaml-wasm` (wt / V8) | `roc` |
|---|---:|---:|---:|---:|---:|---:|
| `rocco` (60k rds) | **1,545 ms** | **2,076 ms** *(was 5,073)* | **1,567 ms** *(was 3,806)* | 3,293 ms | 3,452 / 3,263 ms | 2,971 ms |
| `fibonacci_bignum` `F(300k)` | **1,780 ms** | **3,852 ms** *(was 15,158)* | **3,482 ms** *(was 12,770)* | 2,346 ms | 4,665 / 3,684 ms | 6,638 ms |
| `cross_scratch_arrays` (600k rds) | **2,506 ms** | **2,381 ms** *(was 11,692)* | **2,421 ms** *(was 7,776)* | 2,752 ms | 6,464 / 5,525 ms | 2,706 ms |
| `range_loop_two_arrays` (300k swps) | **205 ms** | 526–688 ms *(was 929)* | **482 ms** *(was 1,048)* | 212 ms | 600–637 / 476 ms | — |

**Roc benchmark fairness audit (Roc `0.1.0_RC1`, `--opt=speed`, CPU-1 medians + Callgrind):**

Auditing the three `.roc` twins from `../kava` uncovered real fairness penalties stacked against Roc in both `rocco.roc` and `fibonacci_bignum.roc` (and confirmed why `cross_scratch_arrays` converges near the FP latency floor). All variants below match the exact bit-for-bit oracle checksums/outputs:

| Benchmark & Contestant | Callgrind `Ir` | Callgrind `Bc` | CPU-1 Wall | vs `kava-rust x86` |
|---|---:|---:|---:|---|
| **`rocco` (1k `Ir` / 60k wall, checksum `-42564921633626`)** | | | | |
| `kava-rust x86` (parallel `f64[]`, const `NODES=63`) | 266.66M | 13.93M | **1,387 ms** | 1.00× |
| `roc` as-raced (`rocco.roc`: no records, 1 list, `${place.to_str()}` crash, CLI `nodes/points`) | 383.14M | 64.57M | 2,905 ms | 2.09× slower |
| `roc` no-records + plain `crash "oob"` (unblocks `vector_cross` inlining) | 244.26M | 48.12M | 2,058 ms | 1.48× slower |
| `roc` no-records + plain crash + const `nodes=63, points=1000` (eliminates `div`) | 236.22M | 39.92M | 1,514 ms | 1.09× slower |
| `roc` idiomatic records (`00b3881`, CLI `nodes/points`) | 64.28M | 3.86M | **1,124 ms** | **1.23× faster** |
| `roc` idiomatic records + const `nodes=63, points=1000` (matches `.kava` consts) | 75.08M | 3.86M | **687 ms** | **2.02× faster** |
| **`fibonacci_bignum` (`F(5k)` `Ir` / `F(740k)` wall, 154,651 digits)** | | | | |
| `kava-rust x86` (`u32[]` in-place `addInto`, 2-step `steps`) | 7.54M | 1.16M | **10,917 ms** | 1.00× |
| `roc` as-raced (`fibonacci_bignum.roc`: in-place `.set` with per-element RC/slice check) | 18.73M | 4.18M | 39,751 ms | 3.64× slower |
| `roc` 2-step loop (matches `.kava`'s `steps`, still `.set`) | 16.03M | 3.05M | 38,071 ms | 3.49× slower |
| `roc` idiomatic `List.with_capacity` + `.append` (hoists RC/slice check) | 9.00M | 1.99M | 21,089 ms | 1.93× slower |
| `roc` `List.with_capacity` + `.append` + 2-loop `common` split | 8.76M | 1.64M | **19,308 ms** | **1.77× slower** |
| **`cross_scratch_arrays` (3k `Ir` / 600k wall, checksum `-191249943749`)** | | | | |
| `kava-rust x86` (3 `f64[]`, scalarized scratch) | 138.49M | 3.06M | **2,379 ms** | 1.00× |
| `roc` as-raced (1 merged `List(F64)`) | 165.39M | 24.03M | 2,604 ms | 1.09× slower |
| `roc` 3 separate `List(F64)` (no records) | 117.34M | 21.03M | 2,723 ms | 1.14× slower |
| `roc` idiomatic `Vec3` record (no scratch list; FP `addsd` latency floor) | 51.09M | 1.51M | **2,311 ms** | **1.03× faster** |

Key audit takeaways:
1. **`rocco.roc` had three stacked penalties:** (a) intentionally removing records (`1410ea0`) and packing 24 arrays into one `List(F64)` cost ~2.2×; (b) string-interpolated `crash "no number at ${place.to_str()}"` in `at`/`put` inflated LLVM's inline-cost estimate, stopping `vector_cross` from inlining into `rotation_rotate` (+41% wall, +57% `Ir`, and also caused the bogus 214k/1.07M Callgrind BHT aliasing mispredicts on Loop D's back-edge); (c) passing `NODES=63`/`POINTS=1000` on argv forced a 64-bit hardware `div` on every point, while `kava-rust` baked `const NODES = 63` and strength-reduced `% 63` to multiply-shift (+36% on no-records, +64% on records). Keeping only `ROUNDS` as a CLI arg prevents Roc compile-time evaluation without hiding `NODES=63`.
2. **`fibonacci_bignum.roc` hit a Roc `List.set` codegen cliff:** in-place `.set` emitted a ~25-instruction seamless-slice + refcount check and carry stack-spill on *every* limb; writing idiomatic functional Roc (`List.with_capacity(addend_len + 1)` + `.append` with the same `0..common` split) cut Roc's time in half (**39.8 s → 19.3 s**). `kava-rust x86` still leads genuinely by **1.77×** (`10.9 s` vs `19.3 s`) thanks to true zero-allocation in-place mutation with proven bounds.
3. **`cross_scratch_arrays` is FP-latency-bound:** idiomatic `Vec3` Roc uses **2.7× fewer instructions** than `kava-rust x86` (51.1M vs 138.5M), yet both land at ~2.3 s because strict left-to-right `sum + x + y + z` is bottlenecked by 3 dependent `addsd`s per point (~12 cycles × 600M points).
4. **Toolchain flags (`--target=x64glibc` vs default `x64musl`, `U64` vs `U32`, `List.with_capacity` on `.set`):** negligible (`0–4%`).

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
- `math.kava` (`PI`, `abs`, `min`, `max`, `sin`, `cos`, `tan`, `atan`, `atan2`, `acos`, private `_`-prefixed names), `rocco`, `clock_face`, `clock_hands`, `limb_angles`, `math_tan_atan_min_max`
- `line(x1, y1, x2, y2)` (`line_argument_order`, `clock_face_drawing`)
- Shared 64 MiB `HEAP_BUDGET` (`trap_out_of_memory_past_the_heap_budget`)
- Short-circuit compound conditions (`and`, `or`, `not` in `if`/`while`/`?:`, NaN-safe `not`, no `bool` value type — **lean**, not a rigid rule; `logical_conditions`, `and_word`, `or_word`, `not_word`)
- Simple `enum`s (`Enum.Variant`, exhaustive `match`, `Enum[]`, `==`/`!=`, `print`/`print_line`, `expect`, `.kvm` v13; `enums`, `enum_expect_fail`, 8 refusal tests)
- Immutable `string`s + canvas builtins (`string`, `string[]`, `+` concat, `to_string(...)`, `.length`, `==`/`!=`, `print`/`print_line`/`expect`, `background(color)`, `stroke(color, width)`, shared `HEAP_BUDGET` `STRING_HEADER_BYTES + len` accounting, `.kvm` v15; `fractal_tree`, `turtle_spiral`, `strings`, `string_expect_fail`, `trap_string_out_of_memory`, 10 refusal tests)
- `xmas_card/v4` core geometry/camera/SAT suite (`xmas_limb_ik`, `xmas_spine_walk`, `xmas_camera_tripod`, `xmas_camera_projection`, `xmas_sat_cover_order`, `xmas_robot_wireframe`)
- **Stage 1 Immutable Value Records** (`record Name { field: Type, ... }`, flat & nested acyclic records up to 64 leaves, nominal literals, chained `.field` reads, `{ ...base, field: val }` functional updates, structural `==`/`!=`, scalarization in `kava-lower` + multi-value returns `ret_tys` / `CallMulti` across all 4 targets, `.kvm` v16; `records`, `xmas_records_camera`, 15 refusal tests)
- Full refusal corpus (**268 `.refused`** programs with `kava-rust` diagnostics)

Completed phases:
- **Phase 4 (`aad7ee2`):** basic-block CFG + typed `FrameSlot`/`FrameLayout` in `kava-x86`.
- **Phase 5 (`cbfcf10`..`bbf0160`):** `r12`–`r14` home regs, shared `BoundsCheck`/`OverflowCheck`/`LoopFacts`/`LoopBoundGuard`/`fold_const_globals`/`fold_select_arith` above backends, `facts.rs`/`opt.rs` seam + interference coloring (`r12`–`r14`, `r8`, `rsi`), loop array hoisting (Wasm + x86), native `u32` + scaled/direct SIB ops, CFG copy prop + dead-store/dead-`Select` elim + store fusion, branchless direct `cmov` select + `flags_cmp` reuse, `Imm32` operand folding, loop versioning, preheader-only 32B JCC/`jmp` alignment, and `rax_holds` alias tracking (`F(300,000)` `x86` **6,371 ms → 1,780 ms**, **24%** faster than OCaml `kava` x86 and **3.73×** faster than Roc).
- **Phase 6 (`bbf0160`..`937d49b`):** `math.kava`, `rocco`, `line(...)` (+ x86 `f64` `nl` across `syscall` fix), shared 64 MiB `HEAP_BUDGET`, all 9 remaining parser/checker refusal rules, all 208 remaining `.refused` programs (**416/416** coverage), `kava-lower` `facts.rs`/`fold.rs` split, `kava-wasm` `stmt.rs`/`module.rs` split, and `opt-level = 2` on `kava-vm` in dev profile (**7.7 s** full gate).
- **Phase 7 (`92e022c`..`266fd1c`):** `race_rocco_roc.shale`, typed `ScalarType` on `kava-check`/`kava-lower` locals/values/globals, `xmm2`–`xmm15` interference coloring + direct SSE2 ops in `kava-x86`, bottom-up acyclic inlining (`kava-lower/src/inline.rs`), fixed-array constant folding + store-to-load forwarding + dead scratch-store elimination (`kava-lower/src/arrays.rs`), interval range overflow proofs + `LoopConstGuard` versioning (`kava-lower/src/range.rs`), positive-const `i64` div/rem strength reduction, and `kava-x86` `emit.rs`/`routines.rs` split + `hoist_loop_arrays` helper (`rocco` 60k `x86` **10,391 ms → 1,545 ms**, **2.13×** faster than OCaml `kava` x86 and **1.92×** faster than Roc).
- **Phase 8 (`2d778d5`..`576a32a`):** Multi-scale 7-subagent code review (commit history, crate seams, `kava-lower`, `kava-x86`, `kava-wasm`/`kava-vm`, frontend, and 6/6 second-pass verification) + `kava-wasm` optimization pass (native `VAL_F64` locals/globals/signatures, `OverflowCheck::{Proven,NonNegDiv}`, branchless `select`, `LoopBoundGuard`/`LoopConstGuard`, cold `unreachable` trap hints) + fixes for every real bug found (nested-loop `GuardCollector` merge, `OverflowCheck::NonNegDiv` type enforcement, x86 `ArrayPush` `rsi` REX byte & `emit_load_rcx` XMM & `BranchArrayLenGe` unsigned `jb`, Wasm `DataPool`/`f64_print` memory-layout collision, `.kvm` decoder OOM/nesting/call hardening, and frontend `Magnitude::of_digits`/`library.rs` fixes) with 3 new adversarial `.kava` tests and unit tests.
- **Phase 9 (`871c91f`..`4f2ad0e`):** Seam-hardening arc from the multi-scale audit — renamed `IntValue`/`IntExpr` → `ValueId`/`ScalarExpr` (`871c91f`), preserved `Stmt::ForRange` in `kava-check` and unified all `BoundsCheck`/`OverflowCheck`/`RangeBound` proofs in `kava-lower` (`e9431a4`, -140 lines from `kava-check`), added explicit `dst` on `kava-x86::ir::Instr` (deleting `LoadSlot`/`StoreSlot` and `i+1` lookahead in `emit.rs`) plus typed `Gpr` encoding helpers with exhaustive `HomeReg`/`HoistReg` unit tests (`bd60ab0`), and preserved exact `ScalarType` tables in `.kvm` v12 (`4f2ad0e`).
- **Phase 10 (`6c35130`..`ebd62c3`):** Second-pass seam-cleaning arc from a 3-subagent cold audit across all 10 crates (zero oracle churn) — consolidated checked integer math, `byte_shift`, `I64_*_F64`, `LINE_PREFIX`, and `FAILURE_STATUS` into `kava-vocab` (`6c35130`); split `kava-lower/src/ir.rs` with pre-order `visit_stmts`, replaced `returns_value: bool` with `LowerFunc::ret_ty: Option<ScalarType>`, and unified `LoopGuard` (`54dc723`); fixed false back-edges in `kava-x86` versioned/branching loops by splitting `loops.rs` with RPO block placement and unified `Instr`/`Term` `visit_uses`/`rewrite_uses` (`8ff0787`); centralized `kava-x86` BSS offsets with compile-time non-overlap assertions, split `f64_print.rs`, made `f64.rs` 100% typed `XmmReg`, encapsulated `BlockState`, and added typed `Cc`/`mov_ri64` helpers (`40d20b1`); hardened `kava-vm`'s `.kvm` decoder against untrusted allocation DoS, duplicate `ParamSlot`s, and `ScalarType`/`ret_ty` mismatches (`efd18e3`); and centralized `kava-wasm`'s static linear-memory layout with compile-time non-overlap assertions, unified `LocalLayout` and `push_data_segment`, and marked OOM traps `unreachable` (`ebd62c3`).
- **Phase 11 (`99fbe4c`..`00cc90f`):** Frontend seam cleanup (-146 net lines) — shared `kava-vocab::{ScalarType, BinOp, Relation}` directly in `kava-lex` and `kava-parse`, deleting `TypeWord` and enum-to-enum converters (`99fbe4c`); introduced `CheckCtx` and `ExprEnv` in `kava-check`, removing both `#[allow(clippy::too_many_arguments)]` attributes (`7f6a9be`); and unified `Builtin` + `library::is_public_name`, changed `infer_scalar_type` to return `Result<Option<ScalarType>, Refusal>`, refused bare literals in `to_f64(42)`, removed dead `Refusal::ExpectedInt`, renamed `ArrayWhereInt` → `ArrayWhereScalar`, and updated 16 `.refused` goldens (`00cc90f`).
- **Phase 12 (`78af8dc`..`dbddc7a`):** `kava-lower` `ForRange` & post-inline `LoopFacts` seam — dropped synthetic `end: Var` from `kava-check::Stmt::ForRange` so `kava-lower` mints it (`78af8dc`, 24 `expected-pascal/*.pas` refreshed across 183 `fpc` builds), and replaced pre-inline `proven` threading + `Remap::loop_facts` + `refresh_loop_facts` with a single post-inline `facts::analyze_program` pass that proves `ForRange` bounds across const-global folding and inlined helpers (`dbddc7a`).
- **Phase 13 (`7ffe5d6`):** Column 1 — short-circuit compound conditions (`and`, `or`, `not`, `not` > cmp > `and` > `or`, `DoubleNot` refusal, NaN-safe `not` on `f64`, zero backend changes via `IfElse` lowering, **424 programs** across all 4 targets).
- **Phase 14 (`8703933`..`63a85f8`):** Column 2 (simple `enum`s & exhaustive `match`) + 2-subagent cold review & tidying arc — added top-level `enum` (<=256 variants), qualified `Enum.Variant` via `Expr::Member`, exhaustive `Stmt::Match`, `ValueType::{Scalar,Enum}`, `ValueFmt` + `enum_tables` across all 4 backends and `.kvm` v13 (`8703933`); then ran 2 cold reviewers across `6c35130..8703933` and fixed every real bug found: stopped `LoopGuard::ArrayLen` from eliding bounds checks in `While::cond_stmts` (+ `trap_while_cond_inlined_oob` regression test), coalesced/deduplicated Wasm `DataPool` (1 active segment) and x86 `DataBlobs`, shared `LoopGuard::resolve_bounds` (`55fe9d1`); split `kava-vm/src/validate.rs`, fixed reversed `check_call` return assignability, range-checked `Op::ConstBits`, and hardened `enum_tables` bounds (`5e868fc`); refined `EnumAsValue` / misspelled-base diagnostics in `kava-check` and shared `ir::collect_mutations` + pre-loop step constants in `kava-lower` (`63a85f8`).

- **Phase 15 (`03ea024`..):** Column 3A (`fractal_tree`: static immutable `string`s `[len: u64][utf8 bytes...]`, `background`, `stroke` across all 4 targets and `.kvm` v14) + hardening (`96434ed`: SSA/dominance IR verifier `kava-lower/src/verify.rs`, `InitArray` bounds invalidation, `kava-vm` `Outcome::Broken`, FPC >255-byte string chunking) + Column 3B (`ff95fdd`: `turtle_spiral`, heap-backed dynamic `string` `+`, `to_string(...)`, `.length` under shared `HEAP_BUDGET`, `.kvm` v15, factored `format_f64` across Wasm & x86) + **Browser Playground milestone** (`kava-playground` `wasm32-unknown-unknown` crate + `browser-playground/` zero-dep UI running VM, browser-hosted Wasm JIT, Pascal modal, and full canvas protocol, verified under Node.js).

Current language-design leans (not rigid rules):
- **Anti-bool lean:** prefer conditions (`and`/`or`/`not` on comparisons) + lightweight domain `enum`s over a first-class `bool` value type (subject to revision as we build more real programs).
- **Idiomatic Kava targets:** port waiting `playground_targets` to idiomatic Kava syntax rather than bending the compiler back toward JS.
- **Explicit animation state:** prefer an explicit state parameter/record for `frame(t)` over unrestricted mutable top-level `let`s inside functions.
- **Staged Records:** records of primitives → records of arrays ↔ arrays of records (discuss order when we get there).

Tracked queued items / deferred tech debt:
- `kava-pascal` currently ignores `BoundsCheck::Proven`, `OverflowCheck::{Proven,NonNegDiv}`, and `LoopFacts` (deferred intentionally to avoid unnecessary `expected-pascal/` churn).
- **Roc benchmark fairness audit (done):** documented in Section 4 above — when we add Records to Kava, race `rocco` against *both* `roc` no-records (plain crash + const `nodes`/`points`) and idiomatic `roc` with records (`687 ms`), and compare `fibonacci_bignum` against `roc` `List.with_capacity` + `.append` (`19.3 s`).

- **Phase 16 (Stage 1 Immutable Value Records):** added flat & nested acyclic immutable value `record`s (`record Name { ... }`, `{ ...base, ... }` functional updates, chained `.field` reads, structural `==`/`!=` with IEEE NaN safety, `MAX_RECORD_LEAVES = 64`), complete recursive scalarization in `kava-lower` + multi-value returns (`ret_tys`, `Stmt::CallMulti`, `Stmt::Return(Vec<ValueId>)`) across VM (`.kvm` v16), Wasm (native multi-value signatures), x86-64 (hidden `ret_ptr` pushed first + downward scratch buffer + multi-def/dead-def interference), and Pascal (`var r0..: Int64` procedures, 0 churn on existing `.pas` goldens), verified across **474 programs** including `records`, `xmas_records_camera`, and 15 refusal tests.

Next sequence:
1. Stage 2 Records (`Record[]` — SoA lowering in `kava-lower` vs AoS) and re-racing `rocco` with records against both fair Roc twins.
2. Porting larger `xmas_card/v4` animation modules cleanly with records.
