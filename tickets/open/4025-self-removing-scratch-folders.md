---
id: "4025"
title: "No test of shuyi-cli or xtask leaves a folder behind, passing or failing: one self-removing Scratch and a tree writer replace about 776 hand-written teardowns"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4025 — No test of `shuyi-cli` or xtask leaves a folder behind: one self-removing `Scratch`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

3546 found 25 files with their own scratch-folder helper and about 180
trailing teardowns, and left them to this ticket. The real count is about
four times that:

- `grep -rn remove_dir_all` in the test code of `crates/cli`,
  `crates/xtask`, `crates/guard` and `crates/embed`: 776 hits.
  `crates/cli` alone has 668.
- `crates/xtask` has 251 `let _ = fs::remove_dir_all` and 101
  `temp_dir()` calls.
- 30 files in `crates/cli` and `crates/xtask` write their own
  `impl Drop for` a scratch guard.
- The setups write their trees by hand: 364 `fs::write` and 207
  `create_dir_all` calls in those tests, and 5 tree writers of their
  own already exist.

Folders are left in two ways:

- A trailing `let _ = fs::remove_dir_all(&dir);` is skipped when the test
  panics.
- Some helpers remove the folder only before use, and no test removes it
  after. Its name holds the process id, so the next run never finds the
  old one, and **every passing run leaves it**. In `crates/cli/src`:
  the tests of `worktrees/trim`, `worktrees/trim/stale`,
  `worktrees/layout`, `contract/voice`, `contract/attach`,
  `contract/attach/serve`, `export/recipient/ledger` and most of `reveal`;
  also `crates/cli/tests/it/blender.rs`, `crates/embed/src/tests.rs`, and
  xtask's `context` and `eval/agent_run_tests.rs`. The audit's file search
  of Nick's `%TEMP%` on 2026-12-22 found 195 git repositories left by
  `worktrees/trim`'s tests and 145 projects left by `blender.rs`.

Two xtask fixtures also use a fixed folder name, so two checkouts testing
at once delete them under each other: `xtask-tickets-docs-{name}`
(`crates/xtask/src/tickets/docs.rs:78`) and `xtask-outline-test`
(`crates/xtask/src/outline/tests.rs:102`).

**Where `Scratch` lives.** Not in `shuyi_cli`: xtask's tests build without
`shuyi-cli` too (`crates/xtask/Cargo.toml`'s `engine` feature, ADR-0236),
and `shuyi-embed` is below it. A crate that only `[dev-dependencies]` name
serves all three. `check-publish` allows a path-only dev-dependency on an
unpublished member (`crates/xtask/src/publish.rs:269`). The crate is named
without the `shuyi-` prefix, which would make it a published engine crate
(`layers::is_shipped`).

Amended 2026-12-22 (audit): passing tests leak too, so CI now checks that nothing is left, and `Scratch` moved to a dev-only crate that xtask's light build can use.

## Nick input

None.

## Scope

**In:**
- `crates/testkit` (package `testkit`, `publish = false` of its own, std
  only, no dependency), named only in `[dev-dependencies]`. Its `Scratch`
  derefs to `Path`, removes its folder on drop (a panic too), has `keep()`
  for a test that reads the folder after a failure, and
  `Scratch::with(prefix, &[(path, text)])`, which writes a tree of files.
  Its folder names are unique for each process, and the two fixed-name
  fixtures of the Context move onto it.
  `repos::host::TempDir` stays, as `shuyi-cli`'s production type.
- `crates/cli`'s scratch helpers, their trailing teardowns and their
  multi-file setups move onto it; `crates/embed`'s one helper too.
- `crates/xtask`'s 101 `temp_dir` sites, 11 Drop guards, 13 helpers and
  251 teardowns move onto it.
- **CI holds the end state:** the Linux legs of `ci.yml`'s `test` and
  `xtask-tests` jobs run their tests with `TMPDIR` set to a new empty
  folder, and a step after them fails, listing the names, on anything left
  in it. Folders of crates out of scope are an allowed list, each with
  why.
- **From 4743 (done):** two calls of one helper with one name shared a
  folder within a process, so a `Scratch`'s name is its own for each call,
  not only for each process (a counter beside the process id). The four
  helpers 4743 gave a counter move onto `Scratch` like the others.
- **Either order with 3546:** if 3546 is done, convert what it left (it
  builds no `Scratch`); if not, nothing more to do (3546 does argv, git
  and its runners only).
- **Either order with 4087:** if 4087 is done, `Scratch`'s drop takes over
  the retry of `test_exe::remove_ran_folder` (Windows holds a program just
  run for a moment), and 4087's guard stays; if not, nothing to do (4087
  adds the retry to `Scratch`'s drop). `testkit` depends on nothing, so
  the retry's loop is written in `testkit` itself.
- **Either order with 4712:** if 4712 is done, `crates/cli`'s
  `temp_dir()` guard is a `Rule` of `crates/cli/src/test_sources.rs`, and
  xtask's scan reads through the same file, included with `#[path]`; if
  not, write the two scans as tests of their own.
- **Behaviour:** none. Only tests change.

**Out (do not do):**
- argv, git and process runners: 3546.
- Production users of `temp_dir()` (`eval/grade.rs`, `compress.rs`,
  `conflict_report/replay.rs`, `ids.rs`, ...): they stay.
- The helpers of `crates/guard` and the examples (`snake` and `trails`
  leave theirs too): on the allowed list. `shuyi-app` uses `tempfile`.
- Moving `test_exe.rs` and `test_port.rs`, which other crates include with
  `#[path]`, into `testkit`.

**Estimated size:** about 2,000 lines changed (about 1,400 removed, 600
added), counted from the steps and doubled.

**Split:** past 900 lines, stop after `crates/cli` and `crates/embed`
(steps 1–4) and move step 5 (`crates/xtask` and its CI leg) into a new
ticket, `blocked_by` this one.

### Before and after

Before (one of about 600 such tests):

```rust
let dir = std::env::temp_dir().join(format!("shuyi-x-{}", std::process::id()));
let _ = fs::remove_dir_all(&dir);
fs::create_dir_all(dir.join("src")).unwrap();
fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
... assertions ...
let _ = fs::remove_dir_all(&dir);
```

After:

```rust
let dir = Scratch::with("x", &[("src/main.rs", "fn main() {}")]);
... assertions ...
```

## Implementation steps

1. Write `crates/testkit` with `Scratch` and its unit tests, an ADR for
   the crate (`write-adr`), and its docs where the docs map puts a
   crate's (the `document` skill).
2. Set `TMPDIR` in `test`'s Linux leg and add the step after it. See it
   fail first, and copy the names it lists into the notes.
3. Convert `crates/cli` and `crates/embed`: helpers, teardowns, then
   multi-file setups. Delete the 5 tree writers in favour of
   `Scratch::with`.
   - Bind the `Scratch` before joining to it:
     `let dir = Scratch::new("x"); let target = dir.join("target");`. In
     `scratch("x").join("target")` it is dropped at the end of the
     statement; a later `create_dir_all` makes the folder again, so the
     test passes and still leaks. 16 sites do this today: nine in
     `worktrees/trim/tests.rs`, two in `mcp/aside/tests.rs`, one each in
     `reveal/tests.rs`, `tests/it/binary.rs` and `tests/it/mcp.rs`, and
     xtask's `eval/tests.rs:434` and `script/tests.rs:208`.
   - A helper that returned a `PathBuf` returns the `Scratch`.
4. Add `crates/cli`'s source guard.
5. Convert `crates/xtask` the same way, with its guard and its CI leg.

## Acceptance criteria

- [ ] `Scratch` is removed on drop and on panic, and kept by `keep()`.
- [ ] Guard (AGENTS.md rule 14): after the tests of `test`'s and
      `xtask-tests`' Linux legs, their `TMPDIR` holds nothing but the
      allowed names; the step fails on a planted leak (its output in the
      notes).
- [ ] Guard: a test in each of `crates/cli` and `crates/xtask` scans its
      test sources and fails on `temp_dir()`, with an allowlist of the
      production users named above.
- [ ] `grep -rn "remove_dir_all" crates/cli/src crates/xtask/src`, in
      test code, is under 100 (from 776 across the four crates); the
      completion notes give the before and after counts.
- [ ] `cargo test -p xtask --no-default-features` builds and passes, and
      `cargo xtask check-publish` and `check-layers` pass (the light test
      is run by hand: CI only builds the light xtask).
- [ ] `cargo test -p shuyi-cli -- --list` and `cargo test -p xtask --
      --list` name the same tests before and after, but for the new ones
      (recorded in the PR).
- [ ] The completion notes count the lines removed (about 1,000 net
      expected), and give Nick one PowerShell line that deletes the old
      folders by the tests' own prefixes, never every `shuyi-*`, for him
      to run while no test runs. No agent runs it unasked.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Scratch` removed on drop, removed after a caught panic
  (`std::panic::catch_unwind`), kept with `keep()`, `with` writing
  nested files.
- The two `temp_dir()` guards.
- Every converted test passes unchanged in what it asserts.

## Completion notes

*(Filled in by the session that completes the ticket.)*
