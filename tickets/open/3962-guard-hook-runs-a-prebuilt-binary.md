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

## Nick input

None.

## Scope

**In:**
- **`guard-hook.sh --engine`**, a mode for this repository: the guard
  built from `<root>` (the folder above the script, as today) and run
  as a binary. With any other arguments the script runs them as the
  guard's command, as today (a game's `shuyi-guard`, the tests' fakes).
- **Where the good binary lives:** `<root>/target/guard/good/`. Each
  install is a copy under a new name, `shuyi-guard-<pid>[.exe]`, and the
  file `good/current` holds the name of the last one installed. Windows
  refuses to overwrite a running program, and parallel tool calls run
  several hooks at once, so a running copy is never overwritten: cargo
  builds into `target/guard/debug/`, which no hook runs. An install
  writes `current` through a temporary file and `mv`. It then deletes
  old copies as *Cleaning up* says, ignoring a copy it can't delete.
- **When it rebuilds:** when `good/current` or `good/stamp` is missing
  or names no file (tested with `[ -e ]`, not left to `-nt`), or when
  any of the guard's sources is newer than `good/stamp`. The sources
  are the globs `crates/guard/src/*.rs`, `crates/guard/src/*/*.rs` and
  `crates/guard/Cargo.toml`, and the root's `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain.toml` and `.cargo/config.toml` (all four exist on
  2026-12-14). The comparison is a `for` loop of `[ "$f" -nt
  "$stamp" ]` over them, with no other program; a glob that matches
  nothing stays literal, and `-nt` on a missing file is false. The
  list lives once, in the script, and `sh guard-hook.sh --sources`
  prints the globs, one a line, for the test below.
- **A rebuild:** `"${CARGO:-cargo}" build -q --manifest-path
  <root>/Cargo.toml -p shuyi-guard`, its stdin `/dev/null` (the hook's
  input stays on the copy the script already keeps, fd 3, for the
  binary alone) and its output in `target/guard/build.$$.log`, never a
  fixed name under `$TEMP`, which parallel sessions share. On success
  the install above, then the new binary answers. Just before cargo
  starts, the script touches `good/stamp.$$`, so it holds the build's
  start time; it becomes `good/stamp` only once `current` names the new
  copy (*Installing*), and every other ending deletes it. A source
  edited while cargo builds is then newer than the stamp, and the next
  call builds again. The build and the run share the watchdog's one limit (240 s
  in all), so the harness's 300 s is never reached; a first build that
  runs out gets today's 124 message.
- **A build that fails:** the script prints the log's last 20 lines,
  and then "shuyi-guard: crates/guard doesn't build; answering with the
  last good build, from <its time>" on stderr (`date -r` of the binary,
  any readable form). The last good binary answers, and the script
  exits with its answer (0 or 2). With no good binary yet, it refuses
  with today's 101 message: the guard still fails closed. The stamp is
  not touched, so each call tries the build again until it passes.
- **Installing:** the suffix is `.exe` when the build left
  `target/guard/debug/shuyi-guard.exe`, none otherwise. `current` is
  written as `current.$$`, then `mv`. Only when the `mv` succeeds is
  `good/stamp.$$` moved to `good/stamp` (`mv` keeps its time; never a
  `touch` after the install). A failed `mv` (another hook holding `current`
  open on Windows) leaves the stamp alone: this call answers with the
  new copy it built, the old `current` still names a good binary, and
  the next call sees a source newer than the stamp, so it builds (cargo
  finds nothing to do) and tries the install again. A stamp touched
  over a failed install would let later calls run the old guard's rules
  with no rebuild. Two installs at once must not pair an older copy
  with a newer stamp: hook A (an old build) and hook B (a new one)
  could move `current` B then A, and their stamps A then B, leaving A's
  copy under B's later time, so a source edited between their builds
  is never seen. So a copy and its stamp are published in one step:
  each copy has its own stamp, `shuyi-guard-<pid>.stamp` (the build's
  `good/stamp.$$`, moved beside its copy), and a reader takes the stamp
  through the name in `current`, so the one `mv` of `current` publishes
  both and no reader sees an old copy with a newer stamp. That per-copy
  stamp is what `good/stamp` means everywhere above. Serializing only
  the writers is not enough: a reader between their two `mv`s would see
  a mismatched pair.
- **Cleaning up:** an install deletes a copy and its stamp only when
  `current` doesn't name it and it is older than 10 minutes, past the
  watchdog's 240 s, by which time the hook that made it has published
  it or ended. So a copy another hook has made but not yet published,
  or is running, is never deleted under it. `rm -f` errors are ignored
  (Windows refuses to delete a running program), and the old copies are
  found with `find good -name 'shuyi-guard-*' -mmin +10` on the slow
  path only.
- **The fast path runs no cargo:** a fresh install answers with only
  `sh`'s own tests, `read` of `good/current`, and the binary.
- **Worktrees:** `<root>` is the script's own checkout, so each
  worktree builds its own guard once, on its first shell call, as
  today's `cargo run` does.
- The three harness entries (`.claude/settings.json`,
  `.codex/config.toml`, `.cursor/hooks.json`) call `guard-hook.sh
  --engine`.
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
- Making the watchdog cheaper. Its subshell is most of the 130 ms
  left, and a guard that hangs must still be stopped before the
  harness's timeout lets the command run.
- `cargo xtask pr-size --hook` and `pr-title --hook`, which also run
  through cargo: they run only on `git commit`, `git push` and `gh pr`
  calls, not on every call.

## Implementation steps

1. `scripts/guard-hook.sh`: parse `--engine` and `--sources`; the
   source list; the freshness test; the build, install and fallback;
   keep the watchdog around both the build and the run.
2. The three harness entries.
3. `crates/guard/tests/hook.rs`: the tests below, each in a temporary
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
4. `AGENTS.md` and the script's header.
5. Measure the four rows of the Context's table again, on Nick's
   machine or the one the session runs on, and write them in the
   completion notes with the machine.

## Acceptance criteria

- [ ] With a fresh install and `CARGO` a script that records each call,
      `guard-hook.sh --engine` answers 2 for `git stash drop` and 0 for
      `echo hi`, and cargo is never called.
- [ ] After a source file is touched, the next call rebuilds and
      installs a new copy, and `good/current` names it.
- [ ] When the install can't replace `good/current`, `good/stamp` is not
      touched, and the next call builds and installs again.
- [ ] A source touched while cargo builds (a `CARGO` script that
      touches it, then copies the test's guard into
      `target/guard/debug/` and exits 0) is newer than the installed
      `good/stamp`, and the next call builds again.
- [ ] With a source that doesn't compile and a good binary installed,
      the call is answered by the good binary (2 for `git stash drop`),
      and stderr says it is the last good build.
- [ ] With a source that doesn't compile and no good binary, the call
      is refused (exit 2), as today.
- [ ] Two hooks run at once while a copy is running both answer, on
      Windows too.
- [ ] Two installs interleaved as in *Installing* (hook A's build
      older than a source edit, hook B's newer, `current` written B
      then A): the next call sees the source newer than the stamp
      paired with `current`'s copy and builds again.
- [ ] A copy younger than 10 minutes that `current` doesn't name (one
      another hook made and hasn't published) survives an install's
      cleanup, and so does the copy `current` names; an older,
      unnamed copy and its stamp are deleted.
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
  cargo; a rebuild after a touch; a failed install that leaves the
  stamp alone; a source edited during the build; the fallback to the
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
