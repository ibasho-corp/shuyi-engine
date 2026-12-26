---
id: "3962"
title: "The command guard's hook answers from a prebuilt binary, with no `cargo run` per shell call, and falls back to the last good build"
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

# 3962 — The guard's hook runs a prebuilt binary

## Context

Every Bash and PowerShell call an agent makes in this repository first
runs the command guard, `shuyi-guard` (`crates/guard`, ticket 3741),
through `scripts/guard-hook.sh`. Each harness's hook runs it from
source, with `cargo run` on every call:

- `.claude/settings.json`: `sh "$CLAUDE_PROJECT_DIR/scripts/guard-hook.sh"
  cargo run -q --manifest-path "$CLAUDE_PROJECT_DIR/Cargo.toml" -p
  shuyi-guard`;
- `.codex/config.toml`: the same, with `$(git rev-parse
  --show-toplevel)`;
- `.cursor/hooks.json`: `sh scripts/guard-hook.sh cargo run -q -p
  shuyi-guard`.

`guard-hook.sh` sets `CARGO_TARGET_DIR` to `<root>/target/guard`, runs
the command under a watchdog of its own (240 s, `SHUYI_GUARD_SECONDS`),
and turns every exit but 0 and 2 into a refusal: a guard that doesn't
build (101) refuses every shell command until it is fixed with the
editor's tools (3741's notes, *For Nick*).

Measured on Nick's machine on 2026-12-14 (Windows 11, Git Bash; the
guard fresh in `D:\shuyi-engine\target\guard`, input `echo hi`), five
runs each:

| What runs | Time per call |
| --------- | ------------- |
| the built `shuyi-guard.exe` alone | 56–66 ms |
| `cargo run -q … -p shuyi-guard` (nothing to build) | 212–244 ms |
| `guard-hook.sh` with `cargo run`, as today | 309–327 ms |
| `guard-hook.sh` with the built binary | 123–139 ms |

So about 190 ms of each shell call is cargo deciding there is nothing
to build. The retro of PRs #838–#941 (2026-12-14, its 2.4) asked for a
prebuilt binary, rebuilt only when the guard's sources change, that
falls back to the last good binary when a change doesn't build.

**The watchdog costs the rest.** The table's last row is about 70 ms over
the binary alone. The script finds its root with `$(…)` and `dirname`,
starts the guard in the background, and starts a subshell that runs `sleep
1` in a loop, each a new process in Git Bash; the last `sleep` outlives the
guard by up to a second. The guard waits only on its input, git and `gh`,
so a thread inside it can hold the same limit with no process at all.

**A shell that dies lets the command run.** The script turns every ending
of the guard into 0 or 2, but not its own: a harness reads any other code
as a non-blocking error. The transcripts of 2026-12-14 to 12-20 hold 12
such errors of this hook (exit 66 four times, 1 four times, 45 three times,
126 once; counted by the audit of 2026-12-22). Some are `sh` itself failing
to start, which no change here mends; the cause of the 45s and 66s isn't
known. Fewer processes per call give fewer chances of it.

A shell-side fingerprint of the sources costs too much on Windows:
`find … | sort | xargs cat | cksum` over the guard's files took about
100 ms in Git Bash, half the saving, because each program is a new
process there. `[ "$file" -nt "$stamp" ]` is a test built into `sh`
(bash, dash), with no process, and git sets a file's time to the
checkout's whenever it writes the file, so a time comparison sees every
change a checkout, a merge or an edit makes.

This ticket changes only the engine's own mode of the hook. A game's
hook runs `sh scripts/guard-hook.sh shuyi-guard`, the program installed
from git (3765 gives its install line; crew#3719 writes the template's
hook), and that mode keeps working unchanged: neither needs anything
from this ticket, in either order.

**Either order with 4015:** if 4015 is done, reuse its direct exec of a fresh recorded executable (`run_in_game_program`); if not, 4015 may reuse this ticket's prebuilt-binary pattern.

**Either order with 4281:** if 4281 is done, keep its trap (every ending
but a decided 0 or 2 is 2), its end of the guard's children at the limit,
and their tests on every path of the rewritten script (on the fast path,
where the limit is the guard's own thread, that thread ends them); if not,
4281 adds them to whatever script it finds.

Amended 2026-12-22 (audit): on the fast path the script starts only the
guard, whose own thread holds the time limit; the false claim that the PR
hooks run only on PR steps is corrected; and Codex on Windows is checked
first.

## Nick input

None.

## Scope

**In:**
- **A mode for this repository**, chosen when the script's first two
  arguments are `cargo run`, as the three harness entries pass today: the
  guard built from `<root>` (the folder above the script, as today) and run
  as a binary. The rest of those arguments are ignored. With any other
  arguments the script runs them as the
  guard's command, as today (a game's `shuyi-guard`, the tests' fakes).
- **Where the good binary lives:** `<root>/target/guard/good/`. Each
  install is a copy under a new name, `shuyi-guard-<pid>[.exe]`, and the
  file `good/current` holds the name of the last one installed. Windows
  refuses to overwrite a running program, and parallel tool calls run
  several hooks at once, so a running copy is never overwritten: cargo
  builds into `target/guard/debug/`, which no hook runs. An install
  writes `current` through a temporary file and `mv`. It then deletes
  old copies as *Cleaning up* says, ignoring a copy it can't delete.
- **When it rebuilds:** when `good/current` is missing or names no file
  (tested with `[ -e ]`, not left to `-nt`), or when any of the guard's
  sources is newer than the copy `current` names. That copy's own time is
  the one stamp: *Installing* sets it to when its build began. The sources
  are the globs `crates/guard/src/*.rs`, `crates/guard/src/*/*.rs` and
  `crates/guard/Cargo.toml`, and the root's `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain.toml` and `.cargo/config.toml` (all four exist on
  2026-12-14). The comparison is a `for` loop of `[ "$f" -nt
  "$good" ]` over them, with no other program; a glob that matches
  nothing stays literal, and `-nt` on a missing file is false. The
  list lives once, in the script, and `sh guard-hook.sh --sources`
  prints the globs, one a line, for the test below.
- **A rebuild:** `"${CARGO:-cargo}" build -q --manifest-path
  <root>/Cargo.toml -p shuyi-guard`, its stdin `/dev/null` (the hook's
  input stays on the copy the script already keeps, fd 3, for the
  binary alone) and its output in `target/guard/build.$$.log`, never a
  fixed name under `$TEMP`, which parallel sessions share. On success
  the install above, then the new binary answers. Just before cargo
  starts, the script touches `good/started.$$`, and every ending deletes
  it. The new copy gets that file's time (`touch -r`), so a source edited
  while cargo builds is newer than the copy, and the next call builds
  again. The build and the run share the watchdog's one limit (240 s
  in all), so the harness's 300 s is never reached; a first build that
  runs out gets today's 124 message.
- **A build that fails:** the script prints the log's last 20 lines,
  and then "shuyi-guard: crates/guard doesn't build; answering with the
  last good build, from <its time>" on stderr (`date -r` of the binary,
  any readable form). The last good binary answers, and the script
  exits with its answer (0 or 2). With no good binary yet, it refuses
  with today's 101 message: the guard still fails closed. No copy
  is installed, so each call tries the build again until it passes.
- **Installing:** the suffix is `.exe` when the build left
  `target/guard/debug/shuyi-guard.exe`, none otherwise. The copy is made,
  then given its build's start time, and only then named: `current` is
  written as `current.$$`, then `mv`. So one `mv` publishes the copy and its
  time together, and no reader can pair an old copy with a newer time. A
  failed `mv` (another hook holding `current` open on Windows) loses
  nothing: this call answers with the copy it built, the old `current` still
  names a good binary with its own older time, and the next call builds and
  installs again.
- **Cleaning up:** an install deletes a copy only when `current` doesn't
  name it and it is older than 10 minutes, past the watchdog's 240 s. So a
  copy another hook has made but not named yet, or is running, is never
  deleted under it. `rm -f` errors are ignored (Windows refuses to delete a
  running program), and the old copies are found with `find good -name
  'shuyi-guard-*' -mmin +10` on the slow path only.
- **The fast path starts one program, the guard.** A fresh install answers
  with only `sh`'s own tests, `read` of `good/current`, and the binary:
  - the root comes from the shell's own expansion of `$0` (`${0%/*}/..`,
    and `..` when `$0` has no `/`), with no `$(…)` and no `dirname`. Only
    the slow path needs it absolute;
  - the binary runs in the foreground on the hook's own input: no
    background job, no subshell, no `sleep`, no stamp file;
  - never `exec`: the script keeps its `case` on the exit code, so a copy
    that can't start (126, 127) or a guard that crashes is still refused.
- **The time limit moves into the guard.** `main()` starts a thread that,
  after `SHUYI_GUARD_SECONDS` (240 by default), prints the script's
  message for 124 on stderr and exits 2. The shell's watchdog stays where
  the guard may be older or cargo runs: the slow path, and a game's mode.
- **The header says what is true:** the hook fails closed once `sh` has
  started. A shell that can't start is the harness's to handle, and the
  pre-push hook still refuses a forced push.
- **Worktrees:** `<root>` is the script's own checkout. Claude Code runs
  the main checkout's script for a session in any worktree
  (`$CLAUDE_PROJECT_DIR`; seen on 2026-12-21, a worktree with no
  `target/guard`), so one binary answers for them all there. Codex and
  Cursor run each worktree's own, which it builds once.
- **The guard's three harness entries stay as they are**
  (`.claude/settings.json`, `.codex/config.toml`, `.cursor/hooks.json`). A worktree's settings can be
  newer than the main checkout's script, which only a pull moves: an entry
  with a new flag would reach an old script, which would run the flag as a
  program and refuse every shell command. With today's words, an old script
  runs them with cargo, and a new one answers from the binary. One
  exception: if Codex on Windows doesn't run its command (step 1), its
  entry may gain one more key with a Windows command.
- The `run-gates` skill's `reference/hooks.md` sentence "which refuses the command too
  when the guard can't build or run" becomes that a guard that doesn't
  build answers with the last good build, and that with none the command
  is refused. The script's header comment and `.codex/config.toml`'s
  comment over its hook ("refuses too when the guard can't run") say
  the same; the header names both modes. On 2026-12-14 `grep -rln
  "guard-hook\|shuyi-guard"` outside `tickets/` found no other file that
  quotes the hook's command (`docs/adr/0210-…`,
  `scripts/git-hooks/forced-updates` and `crates/xtask/src/layers.rs`
  name the guard, not the command).

**Out (do not do):**
- A game's hook and its install line: 3765 and crew#3719.
- How the guard reads commands: 3956.
- The ten `pr-size --hook` and `pr-title --hook` entries of
  `.claude/settings.json`, which start `cargo xtask-process`. They run on
  more than PR steps: their `if` rules also fire on a command Claude Code
  can't analyze, such as one with a `$VAR` or a `$(…)` (`pr_step`'s doc
  comment, `crates/xtask/src/pr_size/command.rs`). So such a call may still
  start up to five of them, or two if the harness merges entries with the
  same command. How many start isn't measured, and joining them in one is
  a ticket of its own. What the audit found for that ticket (counted from
  transcripts): `git add && git commit && git push && gh pr create`
  matches three entries, and since 2026-12-16, 96 calls got 164 copies of
  the `pr-size` paragraph, 68 of them redundant. One run per call must
  give one answer, with a test that counts starts: 0 for `echo $HOME`, a
  here-doc and a loop, exactly 1 for the four-step line. Today the hook's
  own `cargo xtask-process` run is what keeps the main checkout's
  `target/process/debug/xtask` current. A hook that stops calling cargo
  must say who rebuilds it, since `pr-title` denies a command and an old
  binary could refuse a good title. It can't claim an end to the 180 s
  timeouts: all 43 recorded date from before 3963's light build.
- Teaching the check of hook commands a new Codex key, if step 1 adds
  one: add a line to 3971's ticket, whose check reads each `command` of
  `.codex/config.toml` as bash.

## Implementation steps

1. Find out whether the guard runs in Codex on Windows at all. Its command
   (`.codex/config.toml:29`) is POSIX text with `$(git rev-parse
   --show-toplevel)`, and which shell Codex runs it in on Windows isn't
   known. In a trusted Codex session on Windows, `git stash pop` must be
   refused. Write the shell and the result in the notes. If it isn't
   refused, add a Windows command under one more key (said to be
   `command_windows`: read Codex's documentation first). What goes
   unchecked without it: the stash rules, the hard reset, the forced
   clean and `--no-verify`; a plain forced push is still refused by
   `scripts/git-hooks/pre-push`.
2. `scripts/guard-hook.sh`: read the `cargo run` words and `--sources`; the
   source list; the freshness test; the fast path; the build, install and
   fallback, with the watchdog around both the build and the run there.
3. `crates/guard/src/main.rs`: the limit's thread. Nothing in the three
   harness entries but step 1's key, if needed.
4. `crates/guard/tests/hook.rs`: the tests below, each in a temporary
   root (`common::scratch`) holding a copy of `scripts/guard-hook.sh`,
   so no test writes the real `target/guard`. The fast-path and
   fallback tests install the test's own guard
   (`CARGO_BIN_EXE_shuyi-guard`) as the good binary by hand, and set
   `CARGO` to a script that writes a marker file and exits 1: the fast
   path passes when the marker is never written (no `PATH` surgery,
   which is fiddly with Git Bash). Mtimes are set with `touch -d`, two
   seconds apart. Only the rebuild test builds: a dependency-free,
   one-file crate named `shuyi-guard` in the temporary root's own
   workspace (no `rust-toolchain.toml` there), whose `main` exits 2 on
   input holding `REFUSE` and 0 otherwise, built with
   `CARGO_NET_OFFLINE=true`. The two-hooks test starts two hooks at
   once on a stale source, so both build and install while the other
   may be running a copy, and asserts both answer and `current` names
   an existing copy.
5. `run-gates`' `reference/hooks.md` and the script's header.
6. Measure the four rows of the Context's table again, on Nick's
   machine or the one the session runs on, with a fifth for the fast path
   as built, and write them in the completion notes with the machine. The
   audit's estimate for the fifth is 70–100 ms, not measured.

## Acceptance criteria

- [ ] With a fresh install and `CARGO` a script that records each call,
      the hook, called with `.claude/settings.json`'s words, answers 2 for
      `git stash drop` and 0 for `echo hi`, and cargo is never called.
- [ ] The script's fast path holds no `&` job, `$(…)`, `sleep` or
      `dirname` (read in the review, and said in the notes).
- [ ] On the fast path, each of these answers 2: a guard that hangs (its
      input held open, `SHUYI_GUARD_SECONDS=1`), within 10 seconds; a
      good copy that can't start; and a good copy that exits 3.
- [ ] After a source file is touched, the next call rebuilds and
      installs a new copy, and `good/current` names it.
- [ ] When the install can't replace `good/current`, the next call builds
      and installs again.
- [ ] The guard's harness entries are unchanged (but for Codex's Windows
      key, if step 1 needed one), and a test passes their words to the
      script as it was before this ticket (a kept copy) and as it is now:
      both answer 2 for `git stash drop` and 0 for `echo hi`.
- [ ] The notes say which shell Codex runs its hook in on Windows, and
      that `git stash pop` is refused there. A test takes Codex's command
      line from `.codex/config.toml` and runs it with a refused command.
- [ ] A source touched while cargo builds (a `CARGO` script that
      touches it, then copies the test's guard into
      `target/guard/debug/` and exits 0) is newer than the installed
      copy, and the next call builds again.
- [ ] With a source that doesn't compile and a good binary installed,
      the call is answered by the good binary (2 for `git stash drop`),
      and stderr says it is the last good build.
- [ ] With a source that doesn't compile and no good binary, the call
      is refused (exit 2), as today.
- [ ] Two hooks run at once while a copy is running both answer, on
      Windows too.
- [ ] Two installs interleaved as in *Installing* (hook A's build
      older than a source edit, hook B's newer, `current` written B
      then A): the next call sees the source newer than the copy
      `current` names and builds again.
- [ ] A copy younger than 10 minutes that `current` doesn't name (one
      another hook made and hasn't published) survives an install's
      cleanup, and so does the copy `current` names; an older,
      unnamed copy is deleted.
- [ ] Every workspace file in cargo's dep-info for the guard
      (`target/…/shuyi-guard.d`) is matched by a line of `guard-hook.sh
      --sources`: a new folder of sources fails the test until the list
      names it.
- [ ] The time per call is measured before and after and written in
      the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (`crates/guard/tests/hook.rs`): the fast path without
  cargo; its three refusals (a hang, a copy that can't start, a crash); a
  rebuild after a touch; a failed install, tried again; a source edited during the build; the fallback to the
  last good build;
  the refusal with none; two hooks at once; two installs interleaved
  (B's `current` then A's); the
  source list against the
  dep-info. The existing tests (`a_missing_guard_blocks_the_call`,
  `a_guard_that_fails_to_build_blocks_the_call`, the watchdog's) keep
  passing in the game's mode.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
