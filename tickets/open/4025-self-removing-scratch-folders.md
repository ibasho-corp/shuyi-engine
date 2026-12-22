---
id: "4025"
title: "One self-removing Scratch folder and a tree writer replace about 776 hand-written test teardowns in shuyi-cli and xtask"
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

# 4025 — One self-removing `Scratch` folder for the tests of `shuyi-cli` and xtask

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

3546 plans `shuyi_cli::scratch::Scratch`, promoted from
`repos::host::TempDir` (`tickets/open/3546-one-test-and-tool-helper-set.md`,
its Scope and step 1), and counts 25 helper files and about 180
trailing teardowns. The real count is about four times that:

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

Each trailing `let _ = fs::remove_dir_all(&dir);` is skipped when the
test panics, so a failing test leaves its folder in `%TEMP%`. xtask
depends on `shuyi-cli` (`crates/xtask/Cargo.toml:40`), so it can share
the type.

This ticket takes 3546's scratch step, in two PRs' worth of steps.

## Nick input

None.

## Scope

**In:**
- `shuyi_cli::scratch::Scratch`: derefs to `Path`, removes its folder
  on drop (a panic too), `keep()` for a test that reads the folder after
  a failure, and `Scratch::with(prefix, &[(path, text)])` that writes a
  tree of files.
- `crates/cli`'s scratch helpers, their trailing teardowns and their
  multi-file setups move onto it.
- `crates/xtask`'s 101 `temp_dir` sites, 11 Drop guards, 13 helpers and
  251 teardowns move onto it.
- **Either order with 3546:** if 3546 is done, `Scratch` exists: add
  `with` and `keep` if it lacks them, and convert what it left; if not,
  build `Scratch` here, and 3546 does argv, git and its runners only.
- **Either order with 4087:** if 4087 is done, `Scratch`'s drop takes over
  the retry of `test_exe::remove_ran_folder` (Windows holds a program just
  run for a moment), and 4087's guard stays; if not, nothing to do (4087
  adds the retry to `Scratch`'s drop).
- **Behaviour:** none. Only tests change.

**Out (do not do):**
- argv, git and process runners: 3546.
- Production users of `temp_dir()` (`eval/grade.rs`, `compress.rs`,
  `conflict_report/replay.rs`, `ids.rs`, ...): they stay.

**Estimated size:** about 2,000 lines changed (about 1,400 removed, 600
added), counted from the steps and doubled.

**Split:** past 900 lines, stop after `crates/cli` (steps 1–3) and move
step 4 (`crates/xtask`) into a new ticket, `blocked_by` this one.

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

1. Move `TempDir` from `crates/cli/src/repos/host.rs` to
   `crates/cli/src/scratch.rs` as `Scratch`, with `with` and `keep`.
2. Unit tests for `Scratch` (below).
3. Convert `crates/cli`: helpers, teardowns, then multi-file setups.
   Delete the 5 tree writers in favour of `Scratch::with`.
4. Convert `crates/xtask` the same way.
5. Add the guards.

## Acceptance criteria

- [ ] `Scratch` is removed on drop and on panic, and kept by `keep()`.
- [ ] Guard (AGENTS.md rule 14): a test in each of `crates/cli` and
      `crates/xtask` scans its test sources and fails on `temp_dir()`
      outside the `testing`/`scratch` module, with an allowlist of the
      production users named above.
- [ ] `grep -rn "remove_dir_all" crates/cli/src crates/xtask/src`, in
      test code, is under 100 (from 776 across the four crates); the
      completion notes give the before and after counts.
- [ ] `cargo test -p shuyi-cli -- --list` and `cargo test -p xtask --
      --list` name the same tests before and after (recorded in the PR).
- [ ] The completion notes count the lines removed (about 1,000 net
      expected).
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
