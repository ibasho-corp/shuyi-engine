---
id: "2880"
title: "The README's crate table has a row for every crate, and a check fails one that is missing"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2880 — The README's crate table has a row for every crate, and a check fails one that is missing

## Context

Found by the retro of PRs #838–#941 (2026-12-14, report 4.1). The
README's *The crates* table (`README.md`, lines 140–156) is the home of
"What the engine is, its crates" in the docs map (`docs/README.md`, the
row "What the engine is, its crates, and where to start", updated "on a
change that adds a crate, or changes what one is for"). Nothing checks
it, and three crates landed in two weeks without a row:

- `shuyi-procgen` (`crates/procgen`, 2118, #761, 2026-12-01);
- `shuyi-server` (`crates/server`, 2616, #796, 2026-12-02);
- `shuyi-ecs` (`crates/ecs`, 2107, #907, 2026-12-13).

`shuyi-embed-macros` (`crates/embed-macros`, 2215, #527) has no row of
its own either: the `shuyi-embed` row names it in passing. Those four are
all: of the 20 folders under `crates/`, the table has rows for 15, and
`xtask` is the twentieth (checked 2026-12-14).

A row that is there went stale the same way: `shuyi-net`'s (line 153)
says "the `Transport` trait … and `MemoryNetwork`", while the crate now
also holds `room` (a fixed-tick game online, 2614), `director` (quick
play over rooms, 2615) and `lockstep` (a turn game between peers, with
the `commit-reveal` feature's `lockstep::reveal`; 1140, #909, and its
byte form, 2644, #932):
`crates/net/src/lib.rs`, its crate doc, lines 1–87.

**The last time:** no earlier ticket fixed the table; each crate's own
ticket was to write its row (the docs map's rule), and a row lived only
in that prose. `cargo xtask check-docs` already holds the docs map's
first row for every workspace crate (`docs::crate_docs`,
`crates/xtask/src/docs.rs`, lines 90–135, ticket 3533), so the guard
goes there, beside it.

## Nick input

None.

## Scope

**In:**

- **The rows.** `README.md`'s *The crates* table gets a row for
  `shuyi-ecs`, `shuyi-procgen`, `shuyi-server` and
  `shuyi-embed-macros`, in the table's words and length (one or two
  sentences; say "A module:" for `shuyi-ecs` and `shuyi-procgen`, as
  `shuyi-script`'s and `shuyi-net`'s rows do, and that `shuyi-server` is
  a backend, the sockets and the clock around `shuyi-net`'s rooms). Each
  row's text comes from its crate doc (`//!` in `src/lib.rs`) and its
  `Cargo.toml` `description`. Place the modules beside `shuyi-script`
  and `shuyi-net`, `shuyi-server` after `shuyi-app` (the backends), and
  `shuyi-embed-macros` after `shuyi-embed`; `shuyi` stays last, and its
  row's "the crates above" stays true.
- **The `shuyi-net` row** names `room`, `director` and `lockstep`, in a
  sentence, as its crate doc does.
- **The check.** `cargo xtask check-docs` fails when the README's crate
  table and the workspace's crates differ:
  - every package whose folder is directly under `crates/` (a member of
    the root `Cargo.toml`'s `workspace.members` `crates/*`, read with
    `docs.rs`'s existing `workspace_members`) has a row whose first
    cell is its name in backticks and whose second cell is its folder
    (`` `crates/<dir>` ``), except `xtask`, the repository's own tool;
  - a row naming a crate that isn't one fails too (a crate renamed or
    removed);
  - each failure names the crate and says what to do, in the words of
    the other `check-docs` lines ("add a row to README.md's *The crates*
    (docs/README.md, the row of the engine's crates)").
  `crates/embed/fixture`, `examples/*` and `site/snippets` are members
  but not under `crates/<dir>` directly: they are left out by the rule
  above, not by a list. An entry of `crates/` that isn't a folder, or a
  folder with no `Cargo.toml`, is skipped; a `Cargo.toml` that doesn't
  read, or has no `[package] name`, is one failure naming it, never a
  panic.
- `crates/xtask/src/usage.txt`'s `check-docs` entry and `docs.rs`'s
  module doc say it checks the crate table too; the docs map's README
  row says `cargo xtask check-docs` checks it.

**Out (do not do):**

- `docs/modules.ron`'s statuses of lockstep and the server: another
  finding of the same retro, not this ticket's.
- Each crate's own `README.md` (ADR-0009 §4), and the crate docs.
- Rewriting the README beyond the table: 2843's.

**Either order with 2843:** if 2843 is done, the README is a front door
with "the crates in a short table": add the four rows in that table's
length, and point the check at that table (its heading may have
changed); if not, nothing to do for 2843 (its rewrite keeps the table,
and this check then holds it to a row a crate).

## Implementation steps

1. Read `crates/xtask/src/docs.rs` (`run`, `crate_docs`,
   `workspace_members`, the tests from line 393) and `check_docs` in
   `crates/xtask/src/main.rs` (about line 328).
2. Write the tests first (below) and see the real-repository one fail
   on today's README with the four missing crates named.
3. Add `pub fn readme_crates(repo_root: &Path) -> Vec<String>` to
   `docs.rs`: read `README.md`, find the table under the heading
   `## The crates` (its data rows: after its header row, `| Crate |
   Folder | Owns |`, and the `| ----- |` line under it, to the first
   line that isn't a table row), take each row's first and second cells, and
   compare with the crates read from the manifests (`[package] name` of
   each `crates/<dir>/Cargo.toml`, with the `toml` crate `docs.rs`
   already uses). A README with no such heading is one failure, naming
   the heading looked for. Call it from `check_docs` beside
   `crate_docs`.
4. Write the four rows and the `shuyi-net` row.
5. `usage.txt`, `docs.rs`'s module doc, and the docs map's README row.
6. Run the gates (`run-gates`): `cargo xtask check-docs` passes.

## Acceptance criteria

- [ ] `README.md`'s crate table has a row for `shuyi-ecs`,
      `shuyi-procgen`, `shuyi-server` and `shuyi-embed-macros`, and the
      `shuyi-net` row names its rooms, director and lockstep.
- [ ] `cargo xtask check-docs` fails, naming the crate, when a crate
      under `crates/` (but `xtask`) has no row, when a row's folder
      isn't its crate's, and when a row names no crate; it passes on the
      new README (tests, and the run in the completion notes).
- [ ] The completion notes have a `Guard:` line naming the check.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/docs.rs`'s tests, on a temporary folder as
  its other tests are written): a table matching the crates passes; a
  crate with no row fails naming it; a row with the wrong folder fails;
  a row for a crate that isn't there fails; `xtask` needs no row; a
  README without the heading fails once.
- The real repository: `readme_crates` on the checkout returns nothing.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
