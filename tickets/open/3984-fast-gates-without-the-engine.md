---
id: "3984"
title: "`gates --fast` builds no engine crate on a push that changes no file the engine's gates read"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3963"]
nick_input: none
completed:
---

# 3984 — `gates --fast` without the engine when it isn't needed

## Context

Found by the session-memory survey of 2026-12-14 (see 3978's Context).

The pre-push hook runs `cargo xtask gates --fast`. `cargo xtask` builds
xtask with `shuyi-cli`, `shuyi-sound` and `shuyi-embed`
(`crates/xtask/Cargo.toml`). So every push compiles the engine's
heaviest crate in that worktree, even a push of tickets or docs:

- MEASURED: the `shuyi_cli` rustc peaks at 1.55–1.64 GB, `read_fonts`
  at about 1 GB, and the dependency phase runs up to 24 rustc at once
  for about 70 s (0.9–1.4 GB).
- MEASURED from git: at least 22% of merged PRs touch neither
  `crates/cli` nor what xtask builds from it (tickets, docs, retros,
  posts, research), and sessions that never open a PR are on top.

3963 (done) gives xtask a light build: a default `engine` feature, an
`xtask-process` alias for `--no-default-features`, and the hooks'
`pr-size`, `pr-title`, `mend-merges` and `check-merges` moved onto it.
It keeps `gates` an engine command, because gates "starts
`trim-targets` after a passing run" and its fast set runs `cargo
xtask check-imports` (`crates/xtask/src/gates.rs`, the `imports` gate,
`Fast::Yes`). This ticket finishes that: `gates` builds light, and runs
its engine steps as subprocesses only when the push needs them.

The gates are already subprocess steps (`gate(...).steps(&[...])`,
`gates.rs:306` on), and the engine lint already runs only on a `.rs`
change (`Fast::IfChanged(".rs")`, `gates.rs:317`). 3979 changes that
step to `--bin shuyi`.

3983 (done) builds no `shuyi` at a worktree session's start when the
worktree's build inputs are the running server's, so with this ticket a
session that changes no Rust code and calls no `shuyi` tool builds no
`shuyi-cli` at all (a tool call starts the worktree's server, which
builds it).

## Nick input

None.

## Scope

**In:**
- `gates` compiles without the `engine` feature. 3963's list of engine
  commands drops it, and `usage.txt`'s `gates` entry loses `| engine`.
- The steps that need the engine run through the full build, as
  subprocesses: `cargo xtask check-imports`, and `trim-targets` after a
  passing run (in the background, as today, ADR-0167).
- The `imports` gate runs in the fast set only when the push touches
  what `check-imports` reads: `Fast::IfTouches` with the paths of its
  inputs, in place of `Fast::Yes`. Read them from
  `crates/xtask/src/imports.rs`; on 2026-12-14 they are the rules file
  `tools/imports.ron` (`IMPORTS`), the `ROOTS` (`templates`,
  `examples`, `site/snippets`, `skills`), the `PAGES`
  (`site/content/learn/book`, `skills`), and each engine crate's
  `src/lib.rs`, which gives the preludes' names (`imports.rs:94`). The
  predicate is built from those constants, not a second list, so a new
  input can't be missed.
- **Book pages reach the imports gate.** The gate's filter is `CODE`
  (CI's `code` output), and `plan()` applies a gate's filter before its
  `Fast` condition (`crates/xtask/src/gates.rs:822-825`).
  `.github/workflows/changes.yml` classifies a `*.md` outside the code
  folders as `docs`, so a change to `site/content/learn/book/` alone
  skips `check-imports` today, locally and in CI (`ci.yml:215`, in a job
  that runs on `code`). Close that gap without making every book edit
  run the code jobs: give the imports gate a filter that is also true
  for a change under the `PAGES` folders (a new `Filter` variant, or
  `Filter::Always` with the `IfTouches` predicate deciding locally), and
  run `cargo xtask check-imports` in CI for such a change too (a step in
  a job that already runs on docs changes, with the `changes.yml` output
  it needs). Say which in the notes. A test of `plan()`: a change to a
  book page alone plans the imports gate to run.
- Every other fast step that runs `cargo xtask <command>` names a light
  command, or runs through `cargo xtask-process`. A test lists the fast
  set's steps and fails on one that would build the engine without an
  `IfChanged` or `IfTouches` condition, naming it.
- `scripts/git-hooks/pre-push` runs the light build
  (`cargo xtask-process gates --fast`).
- `trim-targets` after `--fast`, once a day (ADR-0167): when the light
  build ran it, it starts the full one only if that program is already
  built in this `target/`; otherwise it skips the trim that day.

**Out (do not do):**
- The full `gates` (CI's): it builds everything anyway.
- Changing what any gate checks.

**Estimated size:** about 650 lines (code 280, tests 320, docs 50).

## Implementation steps

1. After 3963: move `gates` out of the engine list; the `imports` gate's
   condition and filter, and CI's check for book-page changes; the
   trim's condition.
2. The pre-push hook's command.
3. The test of *Scope* over `GATES`.
4. Measure once, in a fresh worktree seeded as 3982 does, on a branch
   that changes only `tickets/`: `git push`'s pre-push peak private
   memory and time, before and after. Write both in the notes.

## Acceptance criteria

- [ ] On a branch that changes only `tickets/`, the pre-push hook
      compiles no `shuyi-*` crate but the ones the light xtask needs
      (`cargo build -v` output in the notes).
- [ ] On a branch that changes any `.rs` file, the engine lint still
      runs; on one that changes a file `check-imports` reads (an engine
      crate's `src/lib.rs`, `tools/imports.ron`, a book page, an
      example), the imports gate runs; on one that changes only, say,
      `crates/core/src/arena.rs`, the imports gate is skipped as not
      needed (each tested).
- [ ] The test fails on a fixture fast step that builds the engine with
      no condition.
- [ ] The peak and time before and after are in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the fast set's conditions (step 3); the existing
  `fast_runs_the_quick_gates_and_the_lint_only_on_rust` and
  `the_fast_set_runs_check_imports` tests changed to the new conditions.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
