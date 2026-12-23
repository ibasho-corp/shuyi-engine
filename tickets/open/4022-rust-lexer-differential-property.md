---
id: "4022"
title: "Prove the shared Rust scanner against proc_macro2 with a differential property, fix its misreads, and read workspace_builds and outline through it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4022 — Prove the shared Rust scanner against proc_macro2, and read two more scanners through it

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

Four hand-written scanners decide what is Rust code and what is a string
or a comment:

- `shuyi_cli::rust_lines` (`crates/cli/src/rust_lines.rs`, 284 lines,
  `lex` at line 85), under `shuyi lint`'s check-keys and check-text;
- `lex`, `raw_string` and `char_literal` of
  `crates/xtask/src/workspace_builds.rs` (lines 112-224), a test's scan;
- `Lexer` of `crates/xtask/src/outline.rs` (lines 219-394), under
  `cargo xtask outline`;
- `skip_text` of `crates/xtask/src/docs.rs` (line 328), under
  `check-docs`.

They disagree. `workspace_builds`' `raw_string` and `outline` take a `b`
or a `c` prefix; `rust_lines.rs:189` starts a raw string only for `r` with
an optional `b` before it. So `cr"\"` lexes differently. None has a
property; each was fixed by example (3978's cases; the lexer regressions
in `check_keys.rs`'s tests, lines 805-848). A wrong lex hides a finding: a
key name inside what the lexer thinks is a comment is never checked.

`rust_lines::lex` can't serve the xtask scanners as it is. It gives lines
with the strings' insides blanked, their escapes read and no offsets, and
those two work on byte ranges. Nor can xtask's light build
(`--no-default-features`, ADR-0236) call it: `outline` is in that build and
`shuyi-cli` isn't. `rust_lines.rs` imports nothing but std, and xtask
already includes a std-only file of `shuyi-cli`'s with `#[path]`
(`crates/xtask/src/main.rs:187`, `test_exe.rs`).

`proc-macro2` is already in `Cargo.lock`, MIT OR Apache-2.0, and its
`TokenStream::from_str` is a full Rust tokenizer to test against. The
finder also suspected `\u{41}` escapes and CRLF line continuations; those
weren't re-run, so the property confirms or clears them.

Amended 2026-12-22 (audit): the scanners share one reader of byte spans that xtask's light build can include, `outline.rs` and `docs.rs` came in, and `no_std.rs` went out.

## Nick input

None.

## Scope

**In:**
- `crates/cli/src/rust_spans.rs`, std-only: `spans(source)` gives, in
  order, each comment and each string, raw string and character literal,
  with its byte range (the prefix included), its inside's range and its
  kind. Everything between is code. `rust_lines::lex` is built on it and
  answers as today, on RON too.
- `proc-macro2` as a `shuyi-cli` dev-dependency (license checked by
  `cargo deny`), with no feature of it turned on.
- A differential property over `spans`, and the fixes it finds (the `c`
  prefix at least).
- `workspace_builds`' `lex` and `outline`'s reading of comments, strings
  and characters go through `spans`, which xtask includes with `#[path]`.
  `outline` keeps its tokens: the words and punctuation between the spans,
  its lifetimes and its raw identifiers. About 200 lines go (estimated:
  117 in `workspace_builds`, 80 to 100 in `outline`).
- `docs.rs`'s `skip_text` and `line_end` go: `read_root` and
  `bracket_end` skip the comments, strings and characters `spans` gives.
  Its tests pass unchanged, and `cargo xtask-process check-docs` still
  runs.
- **Either order with 4203:** if 4203 is done, `rust_spans.rs` goes beside
  `rust_lines` in `shuyi-cli-base`, and xtask calls it there; if not, xtask
  includes it with `#[path]`, and 4203 moves it with `rust_lines` and
  drops the include.
- **Either order with 3911:** if 3911 is done, its `docs_rs` reader calls
  this ticket's `rust_spans::spans`, and the differential property covers
  it; if not, nothing to do (3911 adds its own side).

**Out (do not do):**
- `no_std.rs`'s `code_of`: one line, a cut at `//`, no lexer. On
  `rust_lines`, whose code blanks strings, `cfg(feature = "std")` would
  never match.
- check-keys' sentence reading (4019).
- Any behaviour of check-keys or check-text beyond what a fixed lex
  changes.

## Implementation steps

1. Add `proc-macro2` to `crates/cli/Cargo.toml`'s `[dev-dependencies]`.
2. Write `rust_spans.rs` from `rust_lines`' scanner, and `lex` over it.
3. In its tests, write a generator of Rust source fragments: identifiers
   ending in `r`, `b` or `c` placed before quotes; strings with escapes
   and `\u{..}`; raw, byte and C strings with 0..3 hashes; char and byte
   literals; lifetimes; nested block comments; line comments (no doc
   comments, which the oracle reads as attributes); CRLF and LF line ends;
   line continuations.
4. Property: for each fragment `TokenStream::from_str` accepts, the source
   of each literal span equals the oracle's string and character literals'
   `to_string()`, in order, and the fragment with its comment spans
   blanked gives the oracle's same tokens.
5. Fix what it finds, starting with the `c` prefix.
6. Move `workspace_builds.rs`, `outline.rs` and `docs.rs` onto `spans`,
   and delete their own reading. Their tests stay and pass. `outline.rs`'s
   module doc
   says it has a scanner of its own: change it.
7. Keep as fixed cases: 3978's cases; the lexer regressions in
   `check_keys.rs`'s tests; `cr"\"`.

## Acceptance criteria

- [ ] The differential property holds over 2,048 cases.
- [ ] `cr"\"` lexes as a C raw string in `rust_lines`.
- [ ] `workspace_builds.rs`, `outline.rs` and `docs.rs` read no comment,
      string or character of their own; their tests pass unchanged, `cargo
      xtask-process check-docs` still runs, and `cargo xtask outline` over
      every tracked `.rs` file (their paths on stdin) prints the same
      before and after. The notes count the lines gone.
- [ ] `cargo test -p xtask` passes with and without
      `--no-default-features`, `the_light_build_depends_on_no_engine_crate`
      among them, and `cargo xtask-process outline crates/xtask/src` runs.
- [ ] Guard (AGENTS.md rule 14): the differential property and the
      fixed cases.
- [ ] `cargo deny check licenses` passes with the new dev-dependency.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the differential scanner property (steps 3 and 4).
- Unit: the fixed cases (step 7); `rust_lines`', `workspace_builds`' and
  `outline`'s existing tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
