---
id: "4214"
title: "A new worktree's first builds start warm, whoever made it"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4262"]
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

**The trim misses more than that folder.** Measured on 2026-12-22 under
`.claude/worktrees/`, as file lengths (about half that on a compressed
disk):

| Folder in `target/` | GiB | Worktrees | What it is |
| --- | --- | --- | --- |
| `api-semver` | 39.0 | 13 | `cargo xtask api`'s semver builds (`api.rs`) |
| `api-base-target` | 22.2 | 13 | its builds of the base |
| `debug/.shuyi-running` | 13.8 | 37 | programs `shuyi mcp` moved aside (`crates/cli/src/mcp/aside.rs`), swept only when another server starts in that worktree |

The first two are made again for each new base, so they are no edit loop.
`target/exercises-build` (`crates/xtask/src/exercises.rs`) is missed too:
it isn't in `ENGINE_ROOTS` (`crates/xtask/src/trim.rs:16`) nor in the
folders' table, and its builds keep the incremental cache that 2074 turned
off for the other one-off builds, as it costs more disk than it saves.

**The light build's seed needs equal flags (4262, the blocker).** The main
checkout's `target/process` is useless as a donor because of the flags, not
its age. `.cargo/config.toml:48` writes `rustflags` as an array, and cargo
joins it with the parent checkout's in every worktree nested in the main
checkout, so the flags are there twice and no unit's hash matches. Measured
on 2026-12-22: it holds 0 of the 3,957 third-party units of 45 worktrees,
and, with the flags left out of the comparison, all 90 to 93 in each of
eight of them. 4262 gives nested worktrees the flags once.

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

**Either order with 4208:** if 4208 is done, the seed and the trim are in
the light crate it moved them to: change them there; if not, change
`crates/cli/src/worktrees/` and 4208 moves the change with the modules.

Amended 2026-12-22 (audit): the trim also empties the API check's builds
and the servers' old programs, and the seed's criterion counts compiled
crates, not what the main checkout happens to hold.

## Nick input

None.

## Scope

**In:**
- The trim deletes `target/process/debug/incremental/` too, with the
  other folders' rules (idle days, no cargo running, never this
  worktree), and `target/exercises-build`'s. `exercises::cargo` sets
  `CARGO_INCREMENTAL=0`.
- **It empties three folders whole**, by the same rules:
  `target/api-semver`, `target/api-base-target` and
  `target/debug/.shuyi-running`. `Options` gets a second list, `whole`,
  beside `roots`; a game's trim leaves it empty. A program still running
  refuses its delete, and is left and counted, as any file in use.
  `target/api-base` stays out: it is a git worktree, which `api.rs` removes
  itself.
- The seed seeds `target/process/debug/` from the main checkout's, as it
  seeds `target/debug/`, when the main checkout has one; the outcome
  line in `target/.shuyi-seed` says so.
- `reference/build-folders.md`'s table gains a row for each of these
  folders.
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
- Moving the modules out of `shuyi-cli` (4208 does it).
- The linker flags of a nested worktree (4262 does it), and a second donor
  for the seed or units the main checkout never builds, such as clippy's
  (4278 does it).

**Estimated size:** about 520 lines (scripts and hooks 120, code 140,
tests 190, docs 70).

## Implementation steps

1. `ENGINE_ROOTS` gains `process` and `exercises-build`, and
   `worktrees::trim` the `whole` list; tests on a scratch worktree. Then
   the guard's list of target folders, and `exercises::cargo`.
2. `worktrees::seed`: seed `target/process/debug` beside `target/debug`,
   skipping it when the donor has none; a test.
3. The script, the `SessionStart` hook and the order check, tried in a
   session the app opens.
4. `shuyi-crew` optional, and the test's longer list. Then the warning.
5. The build folders' table and `work-ticket` §2. ADR-0121 says that only
   `incremental/` folders go by default: amend it for the three whole
   folders (the `write-adr` skill).

## Acceptance criteria

- [ ] An idle worktree's `target/process/debug/incremental/` is deleted
      by `trim-targets` (a test).
- [ ] In an idle worktree, `trim-targets` empties the three whole folders,
      and in one built within the idle days it leaves them; a held file in
      `.shuyi-running` is left and counted (tests).
- [ ] **Guard:** a test fails when a target folder that an xtask module
      builds in (`exercises`, `tries`, `skills`, `api`, `compile_times`,
      `compile_messages`, `docs_rs`, `eval`, the `templates` gate's and
      `process`) is in neither of the trim's lists nor in a list of the ones
      left alone, each with its reason.
- [ ] After a build of the light xtask in the main checkout, a new worktree
      nested in it and seeded compiles no third-party crate in its first
      `cargo xtask-process`. The notes give that run's time.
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

- Unit: the trim's folders include `target/process`'s and
  `target/exercises-build`'s; the whole folders, idle and not; the guard;
  the seed of a donor with and without `target/process`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
