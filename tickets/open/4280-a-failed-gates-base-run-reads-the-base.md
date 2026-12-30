---
id: "4280"
title: "A failed gate is run again on `origin/main`'s own files, so `the base fails too` is never said of a failure the branch caused"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4280 — A failed gate is run again on `origin/main`'s own files

## Context

From the audit of 2026-12-22. Read from the code, not run: step 1 shows it
failing first.

When a local gate fails, `claims_of` (`crates/xtask/src/gates.rs:1325`)
calls `base_keys` (`:1348`). That adds a worktree of `origin/main` and runs
the same gate there. When both runs give the same key,
`fix::gate_lines` (`crates/xtask/src/fix.rs:1329`) ends the line with
`; the base fails too`. The `run-gates` skill
(`reference/shared-failures.md:17-19`) tells the agent what that means: "it
is not your change's".

For a step that is a `cargo xtask` command, the second run reads the wrong
files:

- `spawn` (`gates.rs:1380`) runs it as `current_exe()`, with only the
  current folder changed to the worktree;
- `main` takes its root from `repo_root()` (`crates/xtask/src/main.rs:284`
  and `:749`), which is `env!("CARGO_MANIFEST_DIR")`, fixed when the
  branch's xtask was compiled;
- so every command that uses the root `main` hands it reads the branch
  again, fails the same way, and gives the same key.

Example: a branch renames a type that a book page imports. `check-imports`
fails naming the page, which the branch didn't change. The base run fails
too, and the agent claims or waits on a failure of its own.

9 of the 13 fast gates have such a step: ticket-lint, imports, tutorial
steps, lint copy, sound budget, siblings, no bpy, lld and crew pin. So do
most checks of a full run. `fmt`, `typos`, the skill loaders and the engine
lint follow the current folder, and are right. The ticket lint's branch
checks are right too: the base run passes no `--pr-branch`.

3755 (done) wrote the base run. Its notes record a check by hand with `fmt`
alone, and its test (`a_failed_gates_lines_name_its_key_and_the_base`,
`gates.rs:2411`) uses a `git` step, so neither could see this.

The base run also wastes work on Windows. `git worktree add` starts the
post-checkout hook, which compresses and seeds a `target/` nobody uses
(about 4 s by the hook's own comment, not measured here), as the run builds
into the branch's.

## Nick input

None.

## Scope

**In:**
- **The root at run time.** `repo_root()` walks up from the working folder
  to the nearest folder that holds `crates/xtask/Cargo.toml`, and stops the
  program with one line when there is none. The base run already starts
  each step in its worktree, so it then reads the worktree's files. Tests
  keep their compile-time path. (4273 builds on this: it runs one copy of
  the program for every worktree.)
- When the branch changed a file under `crates/xtask/`, the line says the
  base was judged by this branch's checker: `; the base fails too (by this
  branch's xtask)`. Main's files under main's checker might pass.
- The base's worktree is added with the hooks off, so nothing is seeded:
  `git -c core.hooksPath=<an empty folder> worktree add …`, for that one
  command.

**Out (do not do):**
- Skipping the base run when the failure names a file the branch changed:
  3594 does it. It hides part of this bug and leaves the rest.
- The runner's move into Shuyi Crew (`D-2026-12-30.1`), and running the fast gates at
  the same time (4209).
- Building main's own xtask for the base run: a build per failure.

## Implementation steps

1. A test in `crates/xtask/tests/cli.rs`, before the fix: the built program
   (`CARGO_BIN_EXE_xtask`) runs `check-bpy` in a scratch git repository
   that holds `crates/xtask/Cargo.toml` and a script importing the module.
   It must fail, naming that script. Today it passes, because it reads this
   repository.
2. `main.rs`: `repo_root()` walks up. `main` reports a folder with no
   checkout above it before any command runs.
3. `gates.rs`: check that every step of a base run starts in the base's
   worktree, a step with a folder of its own included.
4. `claims_of` passes on whether the branch changed `crates/xtask/`, and
   `gate_lines` words the ending.
5. The hooks off for the worktree's `git` call.
6. `reference/shared-failures.md`: one sentence on the ending with the
   branch's xtask.

On 2026-12-22 `main.rs:750` was the only use of `CARGO_MANIFEST_DIR` in
`crates/xtask/src` outside tests that finds the root. Check that again, and
that no command finds it another way.

## Acceptance criteria

- [ ] Started in a scratch repository, or in a folder under it, `check-bpy`
      answers for that repository; in a folder with no `crates/xtask` above
      it, it fails with one line that says so (tests of the built program).
- [ ] A unit test holds that a base run's steps start in the base's
      worktree and a normal run's in the checkout.
- [ ] By hand, in the notes: a branch that breaks a check only through a
      file it doesn't name gets no `the base fails too`; the same break
      planted on the scratch clone's `origin/main` gets it.
- [ ] The base's worktree has no `target/.shuyi-seed` (checked on Windows,
      in the notes).
- [ ] The completion notes' `Guard:` line names the two tests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration (`crates/xtask/tests/cli.rs`): the root from the working
  folder, from one under it, and with none.
- Unit (`gates.rs`): the steps' folder in a base run and a normal one;
  the ending's two wordings. The existing test stays.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
