---
id: "4022"
title: "Prove rust_lines against proc_macro2 with a differential property, fix its misreads, and move workspace_builds' and no_std's lexers onto it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4022 — Prove rust_lines against proc_macro2, and fold two more lexers into it

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

Three hand-written Rust lexers decide what is code and what is a string
or a comment:

- `shuyi_cli::rust_lines` (`crates/cli/src/rust_lines.rs`, 284 lines,
  `lex` at line 85), under `shuyi lint`'s check-keys and check-text;
- `crates/xtask/src/workspace_builds.rs`'s `raw_string` (line 202);
- `crates/xtask/src/no_std.rs`'s `code_of` (line 100).

They disagree. `workspace_builds`' `raw_string` (lines 201-213) accepts
a `b` or `c` prefix; `rust_lines.rs:190` starts a raw string only for
`r` with an optional `b` before it. So `cr"\"` lexes differently in the
two. None has a property; each was fixed by example (3978's cases;
`crates/cli/src/check_keys.rs:806-850`'s five lexer regressions). A
wrong lex hides a finding: a key name inside what the lexer thinks is a
comment is never checked.

`proc-macro2` is already in `Cargo.lock` (line 114), MIT OR
Apache-2.0, and its `TokenStream::from_str` is a full Rust tokenizer to
test against. The finder also suspected `\u{41}` escapes and CRLF line
continuations; those weren't re-run, so the property confirms or
clears them.

## Nick input

None.

## Scope

**In:**
- `proc-macro2` as a `shuyi-cli` dev-dependency (license checked by
  `cargo deny`).
- A differential property: `rust_lines::lex`'s literals and code mask
  match the oracle's.
- The fixes it finds (the `c` prefix at least).
- `workspace_builds` and `no_std`'s `code_of` moved onto `rust_lines`,
  deleting their own lexing (about 200 lines).
- **Either order with 3911:** if 3911 is done, `docs.rs` is already on
  `rust_lines`, so the property covers it too; if not, nothing to do
  (3911 moves `docs.rs`, and this property already holds the lexer it
  moves onto).

**Out (do not do):**
- `docs.rs` (3911 moves it).
- check-keys' sentence reading (4019).
- Any behaviour of check-keys or check-text beyond what a fixed lex
  changes.

## Implementation steps

1. Add `proc-macro2` to `crates/cli/Cargo.toml`'s `[dev-dependencies]`.
2. In `crates/cli/src/rust_lines.rs`'s tests, write a generator of Rust
   source fragments: identifiers ending in `r`, `b` or `c` placed before
   quotes; strings with escapes and `\u{..}`; raw, byte and C strings
   with 0..3 hashes; char and byte literals; lifetimes; nested block
   comments; line comments; CRLF and LF line ends; line continuations.
3. Property: for each fragment `TokenStream::from_str` accepts, the
   spans `rust_lines::lex` marks as literals and as code match the
   literals and the rest of the oracle's tokens.
4. Fix what it finds in `lex`, starting with the `c` prefix.
5. Move `workspace_builds.rs`'s string handling and `no_std.rs`'s
   `code_of` onto `shuyi_cli::rust_lines::lex`, and delete their own
   lexing. Their tests stay and pass.
6. Keep as fixed cases: 3978's cases; the five lexer regressions at
   `check_keys.rs:806-850`; `cr"\"`.

## Acceptance criteria

- [ ] The differential property holds over 2,048 cases.
- [ ] `cr"\"` lexes as a C raw string in `rust_lines`.
- [ ] `workspace_builds.rs` and `no_std.rs` have no lexer of their own,
      and about 200 lines are gone; their tests pass unchanged.
- [ ] Guard (AGENTS.md rule 14): the differential property and the
      fixed cases.
- [ ] `cargo deny check licenses` passes with the new dev-dependency.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the differential lexer property (steps 2 and 3).
- Unit: the fixed cases (step 6); `workspace_builds`' and `no_std`'s
  existing tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
