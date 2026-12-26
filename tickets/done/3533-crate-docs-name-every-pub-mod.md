---
id: "3533"
title: "Each crate's doc names every pub mod, checked by cargo xtask check-docs"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3533 — Each crate's doc names every `pub mod`, checked by `cargo xtask check-docs`

## Context

Found by the docs audit of 2026-11-25. The docs map's first row
(`docs/README.md`) says what a crate, a module or a public item does
lives in rustdoc, and "the crate doc (`//!` in each crate's
`src/lib.rs`) names every `pub mod`". Nothing checks it, and it has
drifted:

- from the last 60 PRs: `shuyi-app`'s `log_sink` (3041, 3324) and
  `shuyi-cli`'s `rust_lines` (2512);
- older: `shuyi-assets`' `fnv`, `import_settings` and `message`;
  `shuyi-cli`'s `codec`, `toy` and `watch`; `shuyi-core`'s `path` and
  `rng` (spoken of only as "the seeded RNG", though 2114 grew it);
  `shuyi-platform`'s `dropped` and `text_input`; `shuyi-playdate`'s
  `heap` and `text`.

`shuyi-app`'s crate doc has two more slips: it names the keyboard
(`keys`) and controllers (`pads`) but not the mouse and touches it reads
since 2413, and it points at `run_game_checked` and `page::page_check`
(about lines 34–36), which 2098 made `#[doc(hidden)]`.

## Nick input

None.

## Scope

**In:**

- **The check**, in `cargo xtask check-docs` (`crates/xtask/src/docs.rs`):
  for each workspace crate's `src/lib.rs`, every `pub mod <name>` not
  marked `#[doc(hidden)]` is named in the crate's `//!` doc, as an
  intra-doc link (`[`name`]`) or in backticks. A miss names the crate,
  the module and the file. It reads the files as text, as the other docs
  checks do; no `syn` dependency unless the xtask already has it.
- **The crate docs**: each missing module named in a line of its crate
  doc, in the doc's own order and voice; `shuyi-app`'s pointer input and
  its two hidden items fixed.
- The map's first row names the check.

**Out (do not do):**

- naming every public item, or `pub use` re-exports;
- a module's own `//!` doc (a module without one is clippy's
  `missing_docs`, already on).

## Implementation steps

1. Read `crates/xtask/src/docs.rs` and how `check-docs` reports.
2. Write the check and its tests; run it and list what it finds (the
   list above, or more).
3. Fix each crate doc.
4. `cargo doc` with the gates' flags, so each new link resolves.
5. Run the gates.

## Acceptance criteria

- [x] `cargo xtask check-docs` fails a crate whose doc misses a
      `pub mod`, and passes a `#[doc(hidden)]` one.
- [x] Every crate passes it.
- [x] `shuyi-app`'s doc names its pointer input and no hidden item.
- [x] `docs/README.md`'s first row names the check.
- [x] All gates in the `run-gates` skill pass (locally `gates --fast` and the touched crates' clippy, tests and docs; the rest is CI's, ADR-0166).

## Tests required

- Unit: the check on a crate doc that names a module, one that misses
  it, one with `#[doc(hidden)]`, and a `pub mod` inside a `cfg`.

## Completion notes

`docs::crate_docs` (`crates/xtask/src/docs.rs`), run by `cargo xtask
check-docs`, reads each workspace member's `src/lib.rs` as text (the
root `Cargo.toml`'s `members`, `dir/*` read as each folder): every
top-level `pub mod` not marked `#[doc(hidden)]`, whatever its `cfg`, is
named in the crate's doc in backticks, alone (`` `name` ``, which an
intra-doc link holds) or as a path's start (`` `name::Item` ``). The
crate's doc is its `//!` lines and the text of each inner attribute that
gives one (`#![cfg_attr(feature = "x", doc = "…")]`), as `shuyi-ui`
and `shuyi-core` name their feature kits' modules. Unit tests: a doc
that names its modules (a link, a path and a `cfg_attr` doc), one that
misses one, a `#[doc(hidden)]` module (one-line and multi-line
attribute, a comment between), a module behind a multi-line `cfg` and an
inline `pub mod prelude { … }`, and the real workspace. After
CodeRabbit's review: `members` is read as TOML (a comment between
entries); only unindented `//!` lines count (an inline module's own
`//!` is not the crate's); a `#[cfg_attr(.., doc(hidden))]` module is
still asked for, being shown in other builds; and brackets inside an
attribute's strings, plain or raw, are text. Each has its unit test.
Its later rounds (a trailing `//` comment, an attribute and its module
on one line, a module in a `/* */` comment) showed the line-by-line
reading was the fault, so the check now reads the whole file once as
Rust does (`read_root`): comments, strings and character literals are
skipped as text and braces counted, and only top-level attributes and
`pub mod`s are read.

The check found 56 misses, more than the ticket's list: besides those
named, `shuyi-assets`' `nine_slice`; most of `shuyi-cli`'s command modules
(named by their command, `frame-png`, not their module) and its
`prelude`; `shuyi-core`'s `angle`, `character`, `fx`, `grid`, `hash`,
`history`, `text`, `turn` and `prelude`; `shuyi-platform`'s `app` and
`platform`; and the examples' crates (`hello-grid`, `snake`, `trails`),
which are workspace members too. Each is now named in a line of its crate
doc. `shuyi-app`'s doc names the mouse and touches and the log's sink,
and no longer points at the hidden `run_game_checked` and
`page::page_check`. A module behind a feature (`toy`, `tools`,
`hot_palette`) is named in plain backticks, as the docs already did for
`corners` and `sfx`, so the link doesn't break a build without it.

Deviations: none from the steps. The ticket's list was "or more", and
the examples are workspace crates, so the check covers them.

No break: only `//!` text changed; no item moved.

Book: none, no public item changed, only crate docs' text.

Skills: none, no schema, template, format or problem code changed.

Playdate: none, only the backend's crate doc names two more modules; nothing a game or the export does changed.

Coordinated: 2170 (adds `pub mod arena` to shuyi-core with its own `//!` paragraph naming it; neighbouring lines, the second to land merges `main` and keeps both)

Follow-ups: none
