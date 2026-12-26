---
id: "4205"
title: "The golden-table helper moves to a leaf crate, and sound-out drops an unused dev-dependency on shuyi-assets"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: setup
completed:
---

# 4205 — The golden-table helper moves to a leaf crate, and sound-out drops an unused dev-dependency on shuyi-assets

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

Five crates compile the whole of `shuyi-assets` (79k lines) for their
tests only to read one 307-line helper:

- `crates/assets/src/golden.rs` uses only `crate::prelude`,
  `alloc::collections::BTreeMap` and `::ron` (lines 73-97, 285); the
  `golden!` macro uses `$crate` (`:297-299`).
- `crates/core/Cargo.toml:51`, `crates/sound/Cargo.toml:48`,
  `crates/script/Cargo.toml:56`, `crates/procgen/Cargo.toml:45` and
  `crates/sound-out/Cargo.toml:58` dev-depend on `shuyi-assets` with only
  the `golden` feature.
- Other uses in those crates: none in core, sound or script;
  `crates/procgen/src/noise/tests.rs:287` uses `shuyi_assets::ron`.
- `crates/sound-out` uses `shuyi_assets` nowhere: its
  `tests/null_golden.rs` reads the table with `include_str!` and
  `.lines().find(...)` (`:15`, `:189`). Its dev-dependency is dead, and
  `cargo machete` in CI (`ci.yml:63`) didn't catch it.

So `cargo test -p shuyi-sound` compiles shuyi-core and shuyi-assets
(about 108k lines) first, core's and procgen's tests compile assets
(about 20 s at opt-level 0, measured by the finder), and each crate's
feature set adds one more `shuyi-assets` build per worktree target.

The game never names `shuyi_assets::golden` (`gh search code --repo
ibasho-corp/visions-of-shuyi 'shuyi_assets::golden'`: no hit), so the
re-export is for the examples and xtask.

4211, which counts the engine crates' feature variants, is blocked by
this ticket: removing the golden-only dev-dependencies cuts three
`shuyi-assets` variants first.

## Nick input

**Setup:** hold the new crate's name, `shuyi-golden`, on crates.io as an
empty 0.0.0 placeholder before this PR merges: CI's `check-publish --index`
fails an engine crate whose name isn't held (as 2616 did for
`shuyi-server`). Ask with the `ask-nick` skill when the PR opens.

## Scope

**In:**
1. Delete `crates/sound-out/Cargo.toml:58`.
2. A new crate `crates/golden` (`shuyi-golden`), no_std + alloc, with
   `ron` and `serde` only, holding `golden.rs` (moved with `git mv`), its
   tests and `golden!`. `shuyi_assets::golden` re-exports it behind the
   same `golden` feature.
3. core, sound, script and procgen dev-depend on `shuyi-golden`;
   procgen's `shuyi_assets::ron` becomes `ron` (a direct dev-dependency).
4. `tools/layers.ron` gains `shuyi-golden`'s line (pure); the crate is
   published with the workspace (`publish.workspace = true`), and an ADR
   (`write-adr`) records the new crate.

**Out (do not do):**
- Counting and cutting other feature variants: 4211.
- Changing a golden table or its format.

## Implementation steps

1. Remove sound-out's dev-dependency; run its tests.
2. `crates/golden/Cargo.toml`, `src/lib.rs` (the moved `golden.rs`, with
   `$crate` paths now pointing at `shuyi_golden`).
3. `crates/assets/src/lib.rs`: `#[cfg(feature = "golden")] pub use
   shuyi_golden as golden;` (the macro re-exported at the same path).
4. The four crates' `Cargo.toml` and their `use` lines.
5. `tools/layers.ron`, the ADR.

## Acceptance criteria

- [ ] `cargo tree -p shuyi-sound -e dev` and `-p shuyi-script -e dev`
      list no `shuyi-assets`; `cargo tree -p shuyi-sound-out -e dev` lists
      no `shuyi-assets`.
- [ ] **Guard:** an xtask check (in `check-layers`, or a test over
      `cargo metadata`) fails when a crate dev-depends on `shuyi-assets`
      with `golden` as its only feature, and when a dev-dependency's crate
      name appears in none of the crate's tests, benches or examples (the
      class machete missed); fixture tests for both.
- [ ] **Guard:** `check-layers` fails if `shuyi-golden` gains a `shuyi-*`
      dependency.
- [ ] Every golden table test passes unchanged, on the host and in CI's
      `determinism` job on wasm32.
- [ ] Lines: the completion notes count the dev-dependency lines removed,
      and the time of `cargo test -p shuyi-core --no-run` from a clean
      `target` before and after (median of 3).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The moved golden tests, unchanged.
- Fixture tests of the new check.

## Completion notes

*(Filled in by the session that completes the ticket.)*
