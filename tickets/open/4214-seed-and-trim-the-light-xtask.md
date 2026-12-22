---
id: "4214"
title: "A new worktree's first builds start warm, whoever made it"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4214 — A new worktree's first builds start warm, whoever made it

## Context

From 3963 (done), [ADR-0236](../../docs/adr/0236-xtask-light-build-xtask-process.md):
the light xtask, `cargo xtask-process`, builds in a folder of its own,
`target/process` (`.cargo/config.toml`'s alias), as the two builds took
turns at `target/debug/xtask.exe` in `target/`. The hooks, Claude
Code's hooks and `shuyi-crew.ron` run it, so nearly every worktree gets
a `target/process`.

Two tools of the worktrees' build output don't know that folder
(ADR-0121, `shuyi_cli::worktrees`):

- **The seed** (`cargo xtask seed-target`, `worktrees::seed`, run by the
  post-checkout hook on Windows) hard-links the main checkout's
  third-party output of `target/debug/` into a new worktree. The light
  build's first run there compiles its third-party crates cold: 3963
  measured 67 units, about 105 s on Nick's machine, of which xtask
  itself is most.
- **The trim** (`cargo xtask trim-targets`, `worktrees::trim`, after a
  passing gates run) deletes the `incremental/` of each profile folder
  of `target/` and of `target/gates/games`, `target/tutorial` and
  `target/skill-examples*` in idle worktrees. `target/process/debug/` is
  no profile folder of `target/`, so its incremental cache is never
  trimmed (the run-gates skill's `reference/build-folders.md` lists the
  folders).

**Worktrees the desktop app makes get neither.** The post-checkout hook
(`scripts/git-hooks/post-checkout`) compresses `target/`, seeds it, and
writes `target/.shuyi-seed` on every outcome. On 2026-12-21, of 118
worktrees with a `target/`, 117 carry the app's marker
(`claude-desktop-worktree`), and one doesn't. The only `.shuyi-seed` is
in that one. So the hook never ran for the app's worktrees, and 3982's
saving almost never happens. `.claude/settings.json` has no
`SessionStart` hook that could do it instead.

**The light build isn't as light as it could be.** `crates/xtask/Cargo.toml`
(line 49) makes `shuyi-crew` a dependency of both builds. Its only use is
`use shuyi_crew as _` (`crates/xtask/src/crew.rs:32`), and it brings
`sysinfo` and `windows` into the light build.

**Either order with 4208:** if 4208 is done, the seed and the trim are
`shuyi-worktrees`'s: change them there; if not, change
`crates/cli/src/worktrees/` and 4208 moves the change with the modules.

## Nick input

None.

## Scope

**In:**
- The trim deletes `target/process/debug/incremental/` too, with the
  other folders' rules (idle days, no cargo running, never this
  worktree).
- The seed seeds `target/process/debug/` from the main checkout's, as it
  seeds `target/debug/`, when the main checkout has one; the outcome
  line in `target/.shuyi-seed` says so.
- `reference/build-folders.md`'s table gains the folder's row.
- **One script for both ways a worktree is made.** The post-checkout
  hook's body moves to a script. The git hook calls it, and so does a
  `SessionStart` hook in `.claude/settings.json`. It does nothing when
  `target/.shuyi-seed` exists, off Windows, or in the main checkout.
- **Before the MCP server's build.** Check first which starts sooner in a
  session the app opens: the `SessionStart` hook or `.mcp.json`'s
  `cargo run`. If the server's build takes cargo's lock first, start both
  from one command, so the seed is there before the build.
- **`shuyi-crew` becomes optional**, behind xtask's default `engine`
  feature. `the_light_build_depends_on_no_engine_crate`
  (`crates/xtask/src/usage/tests.rs:362`) also refuses `shuyi-crew`,
  `sysinfo` and `windows`.
- **A warning.** `gates --fast` says so when a worktree on Windows has no
  `target/.shuyi-seed`.
- `work-ticket` §2 and `build-folders.md` say which of the two ways runs
  when.

**Out (do not do):**
- Turning the light build's incremental cache off (a tool run by hooks,
  but also the edit loop of whoever works on xtask).
- Moving the modules into a crate of their own: 4208.

**Estimated size:** about 400 lines (scripts and hooks 120, code 100,
tests 120, docs 60).

## Implementation steps

1. `worktrees::trim`: its list of folders gains `target/process`'s
   profile folders; a test on a scratch worktree.
2. `worktrees::seed`: seed `target/process/debug` beside `target/debug`,
   skipping it when the donor has none; a test.
3. The script, the `SessionStart` hook and the order check, tried in a
   session the app opens.
4. `shuyi-crew` optional, and the test's longer list. Then the warning.
5. The build folders' table and `work-ticket` §2. ADR-0121's rule is
   unchanged (no ADR).

## Acceptance criteria

- [ ] An idle worktree's `target/process/debug/incremental/` is deleted
      by `trim-targets` (a test).
- [ ] A new worktree's first `cargo xtask-process` run after a seed
      compiles no third-party crate the main checkout's light build has
      (measured, in the completion notes).
- [ ] A real session opened by the desktop app in a new worktree shows
      `seeded` in `target/.shuyi-seed` and a compressed `target/`, and
      the notes give the first build's time before and after.
- [ ] The light build holds no `shuyi-crew`, `sysinfo` or `windows` (the
      test above), and `cargo xtask crew`, `crew-pin --check`,
      `check-siblings` and `cargo deny check` still pass.
- [ ] The script run twice does the work once, and does nothing off
      Windows (a test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the trim's folders include `target/process`'s; the seed of a
  donor with and without `target/process`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
