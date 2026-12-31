# Working on kava-rust

Durable rules, architecture boundaries, and workflows for `kava-rust`.
Volatile counts, symbol inventories, and phase history belong in the code
and `git log`, not here.

## 1. What kava-rust is for

A fast, small, readable, multi-backend kava compiler written in Rust:

- **Targets:** kava's own flat-IR VM (`.kvm`), standalone WASI preview1
  WebAssembly (`.wasm`, executed via `wasmtime`), static ELF64 Linux
  x86-64 executables (`.x86`, no libc, no linker), and standalone Free
  Pascal source (`.pas` compiled via `fpc` with `kava_runtime.pas`).
- **Zero external dependencies.** Every crate depends only on `std` and
  upstream workspace crates.
- **Standalone repo and test suite.** `kava-programs/` holds programs
  owned outright by `kava-rust`. `../kava` is read-only reference material
  for language rules and oracles, never a dependency of `gate.shale`.

## 2. Core principles

- **Vertical columns, never horizontal layers.** Land a feature end to end
  across every layer and all four targets with byte-identical output and
  explicit `.refused` tests.
- **Four backends keep the IR honest.** All four backends consume
  `kava_lower::LowerProgram`. When a fact or lowering feels awkward in one
  backend, a shared helper usually belongs once in `kava-vocab`,
  `kava-check`, or `kava-lower`.
- **Structure before optimization.** Build clean IR bones (CFG, typed
  register roles, liveness, shared range/bounds proofs) before adding
  optimizations.
- **Build, reflect, refactor.** Pause regularly to measure, run AST seam
  checks, and split large modules.
- **Nothing speculative.** Add a layer, type, field, or pass only when a
  built column or measured benchmark forces it.
- **Clear, descriptive directory names.** Name folders specifically for
  what they hold (`kava-programs/`, `expected-pascal/`,
  `browser-playground/`, `roc-benchmark-twins/`, `shale-testing-tools/`).

## 3. Architecture and Rust conventions

The workspace is a strict dependency DAG mirroring the compiler pipeline:

| Crate | Depends on | Role |
|---|---|---|
| `kava-vocab` | *(none)* | Shared vocabulary: typed `Id`/`PrimaryMap`, integer/scalar types, ops, relations, traps, formatting, and shared runtime constants |
| `kava-lex` | `kava-vocab` | Byte-level lexer and UTF-8 / string-escape validation |
| `kava-parse` | `kava-lex`, `kava-vocab` | Recursive-descent parser and surface AST |
| `kava-check` | `kava-lex`, `kava-parse`, `kava-vocab` | Name/type checking, exhaustiveness, refusal diagnostics, and `math.kava` linking |
| `kava-lower` | `kava-check`, `kava-vocab` | Lowering to flat SSA IR (record/enum scalarization, SoA `Record[]`/`Enum[]`, tagged-union slot sharing, short-circuit conditions, `match`), post-inline optimization proofs, and always-on IR verifier |
| `kava-vm` | `kava-lower`, `kava-vocab` | Hardened `.kvm` binary codec, validator, and reference executor |
| `kava-wasm` | `kava-lower`, `kava-vocab` | Standalone WASI preview1 `.wasm` emitter |
| `kava-x86` | `kava-lower`, `kava-vocab` | CFG selector, dense-bitset register coloring, machine-code encoder, and static ELF64 x86-64 emitter |
| `kava-pascal` | `kava-lower`, `kava-vocab` | Standalone Free Pascal emitter + `runtime/kava_runtime.pas` |
| `kava-cli` | all pipeline crates | CLI subcommands: `tokens`, `vm`, `wasm`, `x86`, `pascal`, `run-vm` |
| `kava-playground` | `kava-vocab`..`kava-pascal` | Zero-dependency `wasm32-unknown-unknown` `cdylib` powering `browser-playground/` |

### Code and commit conventions

- **Strict compiler lints on every crate:**
  `#![deny(dead_code, unused, unreachable_patterns)]`.
- **Typed entity IDs everywhere:** `GlobalId`, `FuncId`, `LocalId`,
  `ArrayGlobalId`, `ArrayParamId`, `ValueId`, `EnumId`, `RecordId` are
  `Copy` `u32` newtypes implementing `kava_vocab::Id`, minted via
  `PrimaryMap::push`. Avoid raw `usize` maps/sets for entity IDs.
- **Deterministic collections only:** `Vec`-backed indexed maps and
  `BTreeMap`/`BTreeSet` (never `HashMap`/`HashSet`).
- **Small modules inside crates:** keep crate count stable and split
  modules along low-crossing seams inside crates.
- **Commit discipline:**
  - Keep commits small and single-purpose: never bundle a pure refactor
    with behavior fixes, and keep register-allocator or backend-codegen
    changes separate from language-feature commits.
  - Pure refactors that should not alter codegen should be checked
    byte-for-byte on emitted outputs (e.g., x86 ELF hashes and
    `expected-pascal/` goldens).
  - Always include a commit body recording *why* and the verification
    evidence (gate results, symptom deltas, byte-identity checks); avoid
    fragile LOC/file/test counts in commit messages.
  - Include a `Co-Authored-By:` trailer when an agent authors a commit so
    `git log` distinguishes agent commits from Steve's.
- **Post-review engineering guardrails:**
  - **Resource-boundary tests:** any feature touching a global limit
    (`HEAP_BUDGET`, `DEPTH_LIMIT`, `MAX_STMT_NESTING`, memory reclamation)
    must include a test crossing the boundary (`> 1.5x` budget under reuse,
    exact edge, and `LIMIT + 1` trap), never just a toy-scale smoke test.
  - **Single-source compiler limits:** every wire/runtime limit lives in
    `kava-vocab` and is checked by `kava-lower/verify.rs` (and refused cleanly
    in `kava-parse`/`kava-check` if user syntax can exceed it).
  - **Ceiling + composition tests for lowering:** any lowering pass generating
    control flow or expanding composite types must be tested at the type
    system's legal ceiling (e.g. 256 enum variants inside nested control flow)
    and under self-composition (e.g. nested large enums staying `O(N + M)`).
  - **Direct JS oracles & honest headers:** direct `xmas_card/v4` ports must
    verify against Node via `shale-testing-tools/verify_xmas_oracles.shale`
    before commit; standalone showcase scenes must say *inspired by* on line 1.
  - **Hard `assert!` & `.pas` diff check:** use `assert!` / `assert_eq!` (not
    `debug_assert!`) for machine-code encoding constraints and length equality
    before `.zip`; treat unexpected `expected-pascal/*.pas` inflation (`> 25%`
    on non-benchmark scenes) as a review stop signal.

## 4. Verification, Pascal goldens, and helper tools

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

`expected-pascal/` holds the golden `.pas` files and `runtime.sha256`. By
default, `gate.shale` compares emitted `.pas` byte-for-byte against
`expected-pascal/`; any new program, changed `.pas`, or changed
`kava_runtime.pas` automatically triggers `fpc` and executes the binary.

### Helper scripts (`shale-testing-tools/` and `tools/`)

- `shale shale-testing-tools/stats.shale` — current line/commit counts.
- `shale shale-testing-tools/kava_remaining.shale` — oracle coverage check
  against `../kava/kava_programs/`.
- `shale tools/rust-ast/build.shale` — builds `target/rust-ast/rust-ast`
  against `rustc-dev` (`rustc_parse` + `rustc_ast`, zero external crates),
  emitting Shale's `--flat` v1 tree format.
- `shale shale-testing-tools/rust_survey_symptoms.shale [group=1] [save=F] [baseline=F] [self_test=1]` —
  AST-driven census of seam symptoms (`guard_arm`, `ir_wildcard`,
  `raw_int_table`, `unit_primary_map`, `id_escape`, `partial_unwrap`,
  `param_bloat`).
- `shale shale-testing-tools/rust_find_seams.shale path=FILE [impl=Type] [flat=1] [self_test=1]` —
  AST-driven intra-file (or `impl`-level) dependency graph, hub detector,
  lowest-crossing cut profile, and caller-hub grouping.
- `shale shale-testing-tools/bench_fib.shale`, `race_fib_roc.shale`,
  `race_rocco_roc.shale`, `race_rocco_records_roc.shale`,
  `race_wasm_and_micro.shale` — interleaved wall/cpu and Callgrind harnesses
  against `roc-benchmark-twins/`.
- `shale shale-testing-tools/verify_xmas_oracles.shale` — manual Node oracle
  comparing direct-port `xmas_*` goldens against `../xmas_card/v4`.

## 5. Language-design leans and deferred debt

Design leans (not rigid rules):
- **Anti-bool lean:** prefer implicit boolean conditions (`and`/`or`/`not`
  on comparisons) + lightweight domain `enum`s over a first-class `bool`
  value type.
- **Idiomatic Kava targets:** port `xmas_card` and playground programs to
  idiomatic Kava rather than bending the compiler toward JS.
- **Explicit animation state:** prefer an explicit state parameter/record
  over unrestricted mutable top-level `let`s inside functions.
- **Value records & tagged unions:** immutable value records (Stage 1),
  arrays of records/enums via SoA lowering in `kava-lower` (Stage 2), and
  tagged unions (payload enums with per-`ScalarType` slot sharing and
  arm-scoped `const` bindings) are shipped; record mutability stays
  deferred unless motivated by real `xmas_card` needs.
- **Array `.pop()` / `.clear()` exemption:** `kava-rust` intentionally ships
  `arr.pop()` and `arr.clear()` (and `break`/`continue`) ahead of the OCaml
  `../kava` reference compiler to support `xmas_card` scratch buffers and
  convex-hull / polygon geometry stacks (approved by Steve).

Tracked deferred debt:
- `kava-pascal` intentionally ignores `BoundsCheck::Proven`,
  `OverflowCheck::{Proven,NonNegDiv}`, and `LoopFacts` to avoid
  unnecessary `expected-pascal/` golden churn.
- **Benchmark fairness rule:** when racing `rocco` with records against
  Roc, race against both the no-records twin (plain crash + const
  `nodes`/`points`) and the idiomatic records twin; for
  `fibonacci_bignum`, race against Roc's idiomatic `List.with_capacity` +
  `.append` twin rather than in-place `List.set`.
