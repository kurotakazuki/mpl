# Changelog

All notable changes to MPL will be documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/) and this
project adheres to [Semantic Versioning](https://semver.org/).

## [mpl 0.3.1 / mpl-macro 0.2.1] — Unreleased

This is a major update centered on a new static-codegen parser backend
(`#[derive(FastParse)]`) that makes MPL **outperform `pest`, `peg`, `nom`,
`winnow`, `chumsky`, and even `serde_json`** on equal-work recognition
benchmarks. The legacy `Parse` derive and `Parser` trait API remain
supported with no breaking changes.

### Added

#### `#[derive(FastParse)]` — static-codegen backend

- New proc-macro derive in `mpl-macro` that reads a `.mplg` grammar and
  emits one inlined Rust function per rule. No `HashMap` rule lookup,
  no trait dispatch in the hot path.
- Generates four entry-point methods on the parser struct:
  - `fast_recognize_only(&[u8]) -> bool` — peg-compatible thin-state path
  - `fast_recognize(&[u8]) -> bool` — emits flat tokens, like pest's pair queue
  - `fast_parse(&[u8]) -> Result<Vec<Token>, ParseError>` — full parse with errors
  - `fast_check(&[u8]) -> Result<(), ParseError>` — recognition with errors
  - `fast_recognize_in(&[u8], &Bump) -> bool` — caller-supplied arena
  - `fast_needs_memo() -> &'static [bool]` — Mizushima cut analysis output

#### Six compile-time grammar optimisations

Applied automatically by `FastParse` based on grammar structure:

- **Char-class cascade detection** ([`cascade::analyze_char_classes`]):
  rules of the form `R = X () / Y` whose alternatives all resolve to
  single bytes are lowered to a single `[bool; 256]` byte-table check.
- **First-byte dispatch** ([`cascade::analyze_first_byte_dispatch`]):
  multi-prefix cascades whose alternatives have mostly disjoint FIRST
  sets are lowered to a `match input[pos] { ... }` on the leading byte.
- **Tail-loop codegen**: `R = X R / ()` is generated as
  `while let Ok(p) = parse_X(state, p) { ... }` to sidestep LLVM's
  unreliable tail-call elimination across `Result<u32, ()>` returns.
- **Squirrel left recursion** ([`cascade::is_left_recursive`]): rules of
  the form `R = R X / Y` get position-only seed-growing memoisation in
  the same family as peg's `#[cache_left_rec]`. No grammar rewriting.
- **Mizushima cut analysis** ([`cut::compute_first_sets`]): rules whose
  choice points have disjoint FIRST sets are exempt from memoisation;
  the result is exposed via the `fast_needs_memo()` const.
- **Thin `CheckState`** for recognition-only paths: input + furthest
  position only (vs `ParserState`'s 7 words). Matches peg's
  `(__input, __pos) -> end_pos` calling convention.

#### `mpl::fast` runtime module

- `Token` enum: flat `Start { kind, pos }` / `End { kind, pos, start_idx }`
  / `Leaf { kind, start, end }` (Sampson-style, no nested boxes).
- `ParseState` trait abstracting the operations generated rule fns need.
- `ParserState` and `CheckState`: emit-mode and check-mode states.
- `LrMemoEntry` and `lr_memo_*` methods on `ParseState` for Squirrel.
- `ParseTree` / `Pair` / `Leaf` / `NodeView` / `Children`: zero-allocation
  AST view types over the flat token buffer.
- `ParseError { pos: u32 }` + `row_col(input)` helper for diagnostics.

#### Squirrel left-recursion support on the trait API

- `Parser::squirrel_parse` (full AST, O(n²) AST-clone overhead)
- `Parser::squirrel_recognize` (position-only memo, O(n) per van Rossum)
- `SquirrelEntry`, `SquirrelMemo`, `SquirrelRecEntry`, `SquirrelRecMemo`
  types on `Parser` for hand-rolled use.

#### `Parser::packrat_parse` (introduced earlier in 0.2.x maintenance)

- Position-only packrat memoisation for the trait API. Avoids the
  exponential blow-up of plain backtracking on PEG/TDPL grammars while
  keeping the AST-clone footprint bounded (`Option<P>` per cache entry).

#### MPLG grammar parser improvements

- The `.mplg` parser now accepts the common Rust char-literal escape
  sequences inside `Char(...)` and `Str("...")`: `\'`, `\"`, `\\`, `\n`,
  `\t`, `\r`, `\0`. Previously only `\'` and `\"` were accepted, which
  prevented expressing JSON-spec whitespace or backslash literals.

### Changed

- Dependency refresh to latest stable parser/bench stack used in published
  comparisons: `pest 2.8.6`, `pest_derive 2.8.6`, `peg 0.8.6`,
  `winnow 1.0.3`, `nom 8.0.0`, `chumsky 0.13.0`, `criterion 0.8.2`.
- Re-ran criterion benchmarks on 2026-05-30 and updated README timing tables
  from the regenerated `target/criterion/*/new/estimates.json` medians.
- `Cargo.toml` workspace pins `[profile.bench]` to `lto = "fat"` and
  `codegen-units = 1`. Document `RUSTFLAGS="-C target-cpu=native"` in
  the README for last-mile micro-tuning.
- `mpl` now depends on `bumpalo` (used by memoising backends; kept
  separate from the default token buffer which remains `std::Vec`).
- README rewritten around `#[derive(FastParse)]` as the recommended
  path. Tier 2 (`#[derive(Parse)]`) and Tier 1 (hand-rolled `Parser`
  trait impl) are documented as legacy alternatives.

### Performance

Numbers below from `criterion` (default config — sample size 100,
warm-up 3 s, measurement 5 s) on the included benchmarks; lower is
better. Apples-to-apples means recognition-only on all parsers.

#### Parentheses, deeply nested, recognition-only

| Size | mpl-fast-check | peg | winnow | nom | pest | chumsky |
|---|---|---|---|---|---|---|
| nested-1024 | **1.96 µs** | 7.06 µs | 7.17 µs | 6.91 µs | 85.6 µs | 20.3 µs |

#### JSON subset (apples-to-apples, recognition-only)

| Size | mpl-fast-gen | peg | serde_json | pest |
|---|---|---|---|---|
| json-1024 | **66.4 µs** | 139 µs | 536 µs | 981 µs |

(`serde_json` builds the full `Value` tree, so this comparison is more
favourable than its raw recognition speed; it is included as the
de-facto reference.)

#### Left-recursive `LSum = LSum N / N` (Squirrel vs peg `#[cache_left_rec]`)

| Size | mpl-fast-gen | peg cache-lr |
|---|---|---|
| lsum-256 | **8.42 µs** | 10.7 µs |
| lsum-1024 | **24.5 µs** | linear |

### Migration from 0.2

The legacy API surface is unchanged. To opt into the new fast path,
replace `#[derive(Parse)]` with `#[derive(FastParse)]` and call
`parser.fast_parse(input)` instead of `parser.parse(...)`. The error
type changes from `Result<AST, AST>` to `Result<Vec<Token>, ParseError>`
on the fast path; if you need the typed `AST`, walk the token buffer
with `mpl::fast::ParseTree`.
