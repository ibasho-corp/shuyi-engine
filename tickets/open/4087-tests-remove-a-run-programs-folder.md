---
id: "4087"
title: A test that ran a program from its scratch folder waits for Windows to let go of the folder before it fails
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

# 4087 — A test that ran a program from its scratch folder waits for Windows to let go of the folder before it fails

## Context

**What was seen, once.** While 3747 was worked (its PR, #1119, says so),
one local run of `cargo test -p shuyi-cli -p xtask --no-fail-fast` on
Nick's Windows machine, busy with other builds, failed one Windows-only
test:
`binary::a_running_server_moves_its_program_aside_so_a_build_can_write_a_fresh_one`
(`crates/cli/tests/it/binary.rs`). Its last line, the removal of its
scratch folder, answered OS error 32: the file is in use by another
process. That was line 829 then, and is line 836 on `main` since #1119.
The test passed alone, and in the next full run. It is a local sighting,
not a CI cell, so it has no `tools/flaky.ron` entry.

**What the test does** (read in the code). It writes a copy of `shuyi.exe`
into the folder, runs `shuyi mcp` from that copy with the folder as its
working directory, and writes a few bytes over both of the program's names
while the server runs from `.shuyi-running/`. Then:

```rust
server.kill().unwrap();
server.wait().unwrap();
fs::remove_dir_all(dir.parent().unwrap()).unwrap();
```

So the process had ended, by `wait`, and every assertion of the test had
passed. Only the cleanup failed, on its one try.

**What is only suspected.** Which file or folder was held, and by whom, is
not known: the error of `remove_dir_all` names no path.

- The likeliest holder is a scan (antivirus, indexer) of an `.exe` written
  or run a moment before. 2564 met error 32 in the neighbouring unit test
  under load, and it cleared in about 28 ms. It too says a scan "fits, but
  wasn't proved".
- Windows may also let go of an ended program's file a moment after `wait`
  returns.
- A child of the server that outlived it is unlikely: the test sends only
  `ping` and `initialize`, and neither starts a program
  (`crates/cli/src/mcp/server.rs`, `of_old`).

**Why it came back.** 2564
(`tickets/done/2564-the-move-aside-tests-fail-on-windows-under-load.md`)
fixed the same error for the steps of `put_aside` and for one test's
rewrite of a path, with `retrying` (`crates/cli/src/mcp/aside.rs`). It
left the tests' cleanups as they were, and nothing fails a new one.

**The class:** a test removes, in one try and with `unwrap`, a folder from
which a program ran or into which one was just written. Found by a search
of the test code for `remove_dir_all` in a function that also has
`.kill()`, `write_executable(`, `PING.EXE`, `mcp --ready`, `cargo run`,
`.launch(&project)` or `export(&project`. Only the first was seen to fail;
the risk in the others is read in the code:

| Test | State |
| ---- | ----- |
| `a_running_server_moves_its_program_aside_…` (`crates/cli/tests/it/binary.rs`) | the one seen |
| `a_running_program_is_put_aside_and_its_path_left_replaceable` (`crates/cli/src/mcp/aside/tests.rs`) | the same: kill, wait, one try |
| `mcp_ready_builds_what_the_server_needs_and_exits` (`binary.rs`) | no kill, but cargo linked a new `.exe` in the folder just before |
| `a_project_in_another_workspace_is_answered_by_its_own_server_…` (`binary.rs`) | waits by hand, up to 10 seconds, for the one `.exe`; then one try for the folder |
| `two_steps_whose_files_share_their_times_each_build_their_own_game` (`crates/xtask/src/exercises/tests.rs`) | can't fail (`let _ =`), but may leave its build folder behind |
| `a_dropped_program_ends_what_cargo_run_started` (`crates/cli/src/mcp/child/tests.rs`) | cargo links and runs a program in the folder, dropping the host kills it, then one try; a wait of 6 seconds between them hides it today |
| `two_editions_are_built_and_only_the_full_one_…` (`crates/cli/src/export/tests/editions.rs`) | runs each program it packaged in the folder, then one try |
| `a_demo_built_from_the_full_games_files_…` and `an_edition_ships_another_program_…` (`editions.rs`) | cargo links and runs a build script in the folder's `target`, then one try |

`ending_a_group_ends_what_its_process_started`
(`crates/cli/src/mcp/child/tests.rs`) kills and removes too, but is
Unix-only, where a held file is still removed.

Amended 2026-12-22 (audit): four more tests of the class are in the table, the guard sees programs cargo builds, and the 800 runs under load are dropped, as the fix doesn't depend on them.

## Nick input

None.

## Scope

**In:**
- One test helper, `remove_ran_folder(dir: &Path)`, in
  `crates/cli/src/test_exe.rs`, beside `write_executable`: the binary
  tests and xtask already include that file.
  - It tries `fs::remove_dir_all` again on Windows' errors 5 and 32
    (what `aside.rs` calls `BUSY`), every 50 ms, for 10 seconds at most.
  - Any other error fails at once.
  - A refusal that lasts panics with the error and the paths still in the
    folder, so the next sighting says what was held.
- The tests of the table use it.
- A guard test (below), so a new test of the class fails.
- **Either order with 4025:** if 4025 is done, its `Scratch` removes the
  folders: put the retry in `Scratch`'s drop, which must not panic, so a
  refusal that lasts is printed on stderr with the paths left; the guard
  then fails a `remove_dir_all` written beside a killed or written
  program, whatever it does with the answer. If not, build the helper as
  above, and 4025 moves its retry into `Scratch`.
- **Either order with 4712:** if 4712 made
  `crates/cli/src/test_sources.rs`, the guard is one more `Rule` there
  (needles `.kill()`, `write_executable(`, `.launch(&project)` and
  `export(&project`), not a walk of its own; if not, build it as step 3
  says, and 4712 moves it. A walk of its own would be a third one of the
  whole repository: the two there today took 5.5 and 6.4 s on Linux CI on
  2026-12-22.

**Out (do not do):**
- Ignoring the cleanup's error with `let _ =`: it would hide a server
  that outlives its test, and leave its folder in `%TEMP%`.
- `#[ignore]`, or a fixed sleep before the removal.
- A change to `put_aside`, `retrying` or the server: no evidence points
  at them.
- The other teardowns of `shuyi-cli` and xtask, whose folders hold no
  program: 4025.
- The process probe of `dropping_a_forwarded_server_ends_it`: 3409.

## Implementation steps

1. Add `remove_ran_folder` to `test_exe.rs`. Put its loop in a function
   that takes the removal as a closure and the time it may take, as
   `retrying` does, so the tests need no held file. The file declares no
   module of its own, so its tests go where `test_exe_guard.rs`'s do.
2. Use it in the tests of the table. In the forwarding test, keep the loop
   on `runs(&exe)`: it checks that the project's own server ended.
3. Add the guard, `crates/cli/src/test_ran_folder_guard.rs`, on the
   helpers `test_port_guard.rs` uses (`ROOTS`, `rust_files`,
   `test_lines`, `test_modules` of `test_exe_guard`). It fails a test
   function that has `.kill()`, `write_executable(`, `.launch(&project)`
   or `export(&project` and, after it, a `remove_dir_all(…)` whose answer
   is unwrapped, and names the helper. Its module comment says what
   escapes it: a program built or killed inside another function. Convert
   what else it finds, such as the tests of `child/tests.rs` that launch
   and link nothing, and the Unix-only ones: the helper costs them
   nothing.
4. See the guard fail: put the old line back in the test that was seen,
   run the guard, and copy its output into the notes. Then restore it.

## Acceptance criteria

- [ ] No test of the table removes its folder in a single unwrapped try.
- [ ] A removal refused with error 5 or 32 and then allowed passes; one
      refused for the whole time panics, naming the error and each path
      left; any other error fails on the first try.
- [ ] Guard (`AGENTS.md` rule 14): the guard test fails on the old last
      lines of the test that was seen, naming its file and line (the
      output in the notes), and passes on the tree.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the retry loop on scripted answers (busy then allowed; busy to
  the end; another error).
- Unit, Windows only: a file held open with `share_mode(1)` for 50 ms, as
  `a_copy_held_for_a_moment_is_waited_for_until_it_can_be_deleted` does,
  in a folder the helper then removes.
- Unit: the guard on source texts it must catch (the seen test's old
  lines, those of a test that launches and of one that exports, a call
  spread over lines) and must leave alone (the helper used, a folder with
  no program).
- The tests of the table, their assertions unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
