---
id: "3931"
title: "Tests write the programs they run from a child process, so no fork holds one open (Text file busy)"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3931 — Tests write the programs they run from a child process, so no fork holds one open (Text file busy)

## Context

CI run 48740371120, job 149831176834 (`test (ubuntu-latest)`, 2026-12-11,
on PR #855's head `e048fdb5`, ticket 3571, which touches no launcher
code) failed one test of 1,489:
`export::launcher::tests::run::with_every_library_found_it_is_the_program`
panicked at `start()`'s `command.output().unwrap()`
(`crates/cli/src/export/launcher/tests.rs`) with `ExecutableFileBusy`,
"Text file busy" (`ETXTBSY`).

The cause is a race of the whole test process, not of the launcher.
Linux refuses to `execve` a file that any process holds open for
writing. A test writes a script with `fs::write` (the file is open for
writing in this process for a moment), and in that moment another test
thread spawns a program: its `fork` copies every open file of the
process, the script's included, and the copy stays open until that
child's `exec` closes it (`O_CLOEXEC`). If the first test runs its
script before that child has exec'd, `execve` fails with `ETXTBSY`.
Closing the file first doesn't help, and neither does writing it under
another name and renaming it into place: the child holds the same
inode, whatever its name. Only a file this process never opens for
writing is safe.

No ticket in `tickets/done` names `ETXTBSY`, "Text file busy" or
`ExecutableFileBusy`, nor does `git log --all --grep`: this is the
first time it is fixed. `tools/flaky.ron` has no entry for it.

**The class** (AGENTS.md rule 14): every test that makes a file
executable in its own process, and then runs it or has a program run it.
A search of `crates/`, `examples/`, `templates/` and `fuzz/` for
`from_mode(`, `set_mode(`, `.mode(0o` and `fs::copy` of a program finds
seven writers:

- `crates/cli/src/export/launcher/tests.rs`: `run::script` (each stub:
  `ld.so`, `game.bin`, `bin/zenity`, and the launcher, rewritten after it
  is made executable by `run::game`), and
  `the_real_loader_names_a_real_missing_library`'s two programs and two
  launchers;
- `crates/cli/src/export/tests.rs`: the Linux package's program, made
  `0o750` (not run, but written the same way);
- `crates/cli/src/refs/tests.rs`: `Remote::pre_receive` and the
  `pre-push` hook of `a_pre_push_hook_does_not_run_for_a_ref`, which
  `git` runs (or, there, must not);
- `crates/xtask/src/ids/git_tests.rs`: `Remote::pre_receive`, which `git`
  runs;
- `crates/cli/tests/it/binary.rs`: two copies of the `shuyi` binary
  (`fs::copy(env!("CARGO_BIN_EXE_shuyi"), …)`), which a server then runs.

The ones `git` or `sh` runs fail the same way (as a hook that can't
start, or a stub `sh` can't exec), with nothing to retry: a retry of the
direct spawn alone would leave them.

## Nick input

None.

## Scope

**In:**
- One helper for the class, `crates/cli/src/test_exe.rs`, compiled
  only in tests: one function, `write_executable(path, bytes, mode)`
  (a copy of a program is `write_executable(to, &fs::read(from)?, …)`,
  so each includer uses all of it and none needs an `allow`). On Unix it
  writes the file from a child process (`sh -c 'cat > "$1" && chmod "$2"
  "$1"'`, the bytes on its standard input), and waits for it: no process
  holds the file open for writing once it returns, and this process
  never did. Elsewhere, `fs::write` (Windows has no `ETXTBSY`).
- Every writer listed in the Context goes through it. `shuyi-cli`'s unit
  tests reach it as `crate::test_exe`; its integration tests
  (`tests/it`) and `xtask` include the same file with `#[path]`.
- A guard, `crates/cli/src/test_exe_guard.rs`: a test that reads every
  Rust file under `crates/`, `examples/`, `templates/` and `fuzz/`, and
  fails on a mode literal with an execute bit (`from_mode(0o7…)`,
  `set_mode(…)`, `.mode(…)`) or a `fs::copy` of `CARGO_BIN_EXE_…` in test
  code (a file named `tests.rs` or `*_tests.rs`, a file under a `tests/`
  folder, a module a file declares under `#[cfg(test)]` (`#[cfg(test)]
  mod name;`, whose own file names no test), or what follows a file's
  first `#[cfg(test)]`), outside
  `test_exe.rs`. It names the file, the line and the helper to use.

**Out (do not do):**
- No retry of a spawn on `ETXTBSY`: the child-process write closes the
  race for every runner, `git` and `sh` included.
- No change to the code a game ships (`export::desktop` copies a
  program's mode from its metadata, and runs nothing it wrote).
- No `tools/flaky.ron` entry: the race is fixed, not tolerated.

## Implementation steps

1. Add `crates/cli/src/test_exe.rs` as above, with no nested module (the
   `#[path]` includes would look for it beside the including file), and
   declare it in `crates/cli/src/lib.rs` as `#[cfg(test)] pub(crate) mod
   test_exe;`. It panics on a failure, as a test's helper does (no
   `Result`): it takes the child's standard input, writes the bytes,
   drops the pipe, then waits for `sh`, and passes the mode to `chmod` as
   `format!("{mode:o}")`. On Windows `mode` is unused (`let _ = mode;`).
2. In `crates/cli/src/export/launcher/tests.rs`, make `run::script` call
   `write_executable`, and write the launcher once, with its trace
   environment taken out, through it; write
   `the_real_loader_names_a_real_missing_library`'s four files through
   it.
3. In `crates/cli/src/export/tests.rs`, write the Linux package's
   program with `write_executable(…, 0o750)`.
4. In `crates/cli/src/refs/tests.rs` and
   `crates/xtask/src/ids/git_tests.rs`, write each hook with
   `write_executable(…, 0o755)`; `xtask` includes the helper from
   `crates/xtask/src/main.rs` with `#[cfg(test)] #[path =
   "../../cli/src/test_exe.rs"]`.
5. In `crates/cli/tests/it/binary.rs`, copy the `shuyi` binary with
   `write_executable(…, &fs::read(env!("CARGO_BIN_EXE_shuyi"))…, 0o755)`;
   `tests/it/main.rs` includes the helper with
   `#[path = "../../src/test_exe.rs"]`.
6. Add the guard (`crates/cli/src/test_exe_guard.rs`, declared
   `#[cfg(test)] mod test_exe_guard;`), with a test of its reader on
   lines that must and must not be found. It reads from the repository's
   root (`CARGO_MANIFEST_DIR/../..`), line by line, skips `target/` and
   hidden folders, leaves out `test_exe.rs` and itself (its own tests
   hold the lines it finds), and checks that the walk reached the
   writers this ticket moved. A mode literal without an execute bit
   (`0o644`) passes.

## Acceptance criteria

- [x] No Rust file of the workspace's tests sets an execute bit or
      copies a program in its own process, but `test_exe.rs`.
- [x] The launcher's, the hooks' and the binary's tests pass on Linux
      and macOS in CI, and on Windows.
- [x] The guard test fails on a test file that sets `0o755` with
      `fs::set_permissions`, or copies `CARGO_BIN_EXE_shuyi` with
      `fs::copy`, and passes on one that sets `0o644`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard's reader, on lines it must and must not find.
- The guard itself, over the workspace.
- The existing tests of each writer, unchanged in what they assert.

## Completion notes

Done as the steps say: `crates/cli/src/test_exe.rs` holds the one
helper, `write_executable(path, bytes, mode)`, which on Unix writes the
file from `sh -c 'cat > "$1" && chmod "$2" "$1"'` with the bytes on its
standard input, so this process never opens the program for writing and
no fork of it can hold it open. Every writer the Context lists goes
through it: the launcher's stubs and launchers, the Linux package's
program, the two `refs` hooks, `xtask`'s `pre-receive` hook, and the two
copies of the `shuyi` binary (`write_executable(to, &fs::read(from)…)`).
`tests/it` and `xtask` include the file with `#[path]`.

The guard was checked against `main`'s launcher tests and `binary.rs`
copied back into the tree: it named all five old writes (three
`from_mode(0o755)` lines, two copies of `CARGO_BIN_EXE_shuyi`), and
passes on this branch.

Deviation: the guard's first version read only test files by name and
what follows a file's first `#[cfg(test)]`. Ticket 3927's #874 showed the
gap: `crates/xtask/src/pr_title_rerun.rs` is a module `main.rs` declares
under `#[cfg(test)]`, and writes a stub `gh` with `from_mode(0o700)` in
a file that never says `cfg(test)`. The guard now follows each
`#[cfg(test)] mod name;` (and its `#[path]`) to the module's file and
folder, and was checked against #874's file: it names line 351.

After CodeRabbit's review on #880, the guard also reads a call spread
over up to four lines (`fs::copy(` on one line, `env!("CARGO_BIN_EXE_…")`
on the next; `from_mode(` and `0o755` apart), reporting it on the line
it starts, and fails on a folder or an entry it can't read instead of
skipping it. The two modules' rustdoc no longer names the ticket
(`check-links`, docs/README.md rule 4): a plain comment does.

The first draft of the scope had a second
function, `copy_executable`; one function keeps each includer
using all of the file, so none needs an `allow(dead_code)`.

The Unix half of the helper runs only on Linux and macOS, which CI's
`test` jobs run. Locally it was checked by `cargo clippy --target
x86_64-unknown-linux-gnu` (which found two `expect` calls the integration
tests' include doesn't exempt), and its shell line was run by hand in Git
Bash (a file written, `0o755`, and run).

Guard: `test_exe_guard::no_test_writes_a_program_in_its_own_process` reads every Rust file under `crates/`, `examples/`, `templates/` and `fuzz/`, and fails on a mode literal with an execute bit or a `fs::copy` of `CARGO_BIN_EXE_…` in test code outside `test_exe.rs`
Book: none, a helper of the engine's own tests: nothing a game uses changes.
Skills: none, no schema, template, format or problem code changes.
Follow-ups: none
Coordinated: 3927 (#874's stub `gh` in `crates/xtask/src/pr_title_rerun.rs` is of this class; whichever lands second moves it onto `test_exe::write_executable(path, bytes, 0o700)`, which this guard then demands)
Coordinated: 3925 (#872 moves CI's `test` job to nextest, a process per test, where this race can't happen; local `cargo test` and the jobs still on cargo can, so the guard stays the class's check)
Coordinated: 3923 (#873 adds `mod workflows;` after `mod tutorial_steps;` in `crates/xtask/src/main.rs`, where this ticket adds `mod test_exe;`: whichever lands second keeps both)
