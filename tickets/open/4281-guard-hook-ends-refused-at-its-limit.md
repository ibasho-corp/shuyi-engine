---
id: "4281"
title: "The command guard's hook ends at its own limit and refuses when its shell fails, and its tests hold both"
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

# 4281 — The command guard's hook ends at its limit, and refused

## Context

From the audit of 2026-12-22. `scripts/guard-hook.sh` (ticket 3741, done)
runs the command guard before each shell command an agent runs. Its header
makes two promises. Only exit 0 lets a command run, and every run that gave
no answer exits 2. A guard that hangs is stopped at 240 s, before the
harness's 300 s limit would let the command run. Neither is held by a test,
and both were seen broken.

**1. It ended with another code.** CI run 51151813681 on `main` (2026-12-22,
`test (windows-latest, 2/2)`) failed at `crates/guard/tests/hook.rs:125`:
the hook's code wasn't 2 for a guard that exits 3. The assertion prints
neither the code nor stderr, so the cause isn't known. The audit also
counted 12 hook errors in this machine's session transcripts from
2026-12-14 to 12-20 with the codes 66 and 1 (four each), 45 (three) and 126
(one). A harness runs the command after any of them. In some of the 12, `sh`
itself couldn't start, which no change to the script can fix. The rest look
like a fork that failed on a loaded machine: that is a guess.

The script has no trap. When `"$@" … &` or the watchdog's subshell can't
start, the shell's own code is what the harness reads.

**2. It outlived its limit.** The watchdog runs `kill "$guard"` (line 48),
one process. A child of the guard keeps the hook's stdout and stderr open,
and whoever reads them to the end waits for the child. The repository's own
test shows it. `a_guard_that_takes_too_long_blocks_the_call` sets a limit of
1 s with the guard `sh -c 'sleep 30'`, and in CI's logs of 2026-12-22 it
took 30.0 s on Linux, against 1.1 s on macOS and 1.2 to 1.9 s on Windows
(Linux's `sh` probably starts `sleep` as a child; the others become it). It
passes, as it checks the code and the text and never the time.

In real use the guard's command is `cargo run`, whose children in a first
build are rustc and the linker. Whether one of them can hold the output past
300 s wasn't shown, so don't claim it. The script's comment "the hook ends
when the guard does" is wrong all the same.

The slow test costs about 29 s of the `coverage` job, which runs test
binaries one after another, and one test thread of the Linux `test` job for
the same time (measured from the logs).

**Either order with 3962:** if 3962 is done, put the trap and the end of the
guard's children on each path it kept (the build, a game's installed guard
and the fast path), and keep its fast path free of new processes; if not,
3962 keeps both and their tests when it rewrites the script.

## Nick input

None.

## Scope

**In:**
- **Every ending is a decision.** An `EXIT` trap at the top turns any code
  into 2, with the usual message, unless the script itself decided 0 or 2.
- **The limit ends the call.** At the limit the watchdog stops the guard and
  its descendants, so none holds the output. Find them only then (`ps -ef`
  and its parent column, on Linux, macOS and Git Bash alike), so a command
  that passes costs no new process. If a system can't list them, give the
  guard files for its output in the script's slow case, and say in the notes
  what a pass then costs.
- **The tests say what they saw.** Every assertion on a status in
  `crates/guard/tests/hook.rs` prints the code and stderr. The timeout's
  test asserts the time.
- The header and the comments say what holds: the hook fails closed once
  `sh` has started. A shell that can't start is the harness's to handle, and
  the pre-push hook still refuses a forced update.

**Out (do not do):**
- The prebuilt binary and the hook's speed: 3962.
- What the guard refuses: 3956.
- The harness entries (`.claude/settings.json`, `.codex/config.toml`,
  `.cursor/hooks.json`).

## Implementation steps

1. Read the log of run 51151813681's failed job for the hook's code, if
   GitHub still has it, and write it in the notes.
2. The tests first, seen failing: the timeout with a guard that starts a
   child on every system (`sh -c 'sleep 30 & wait'`) must return in under
   10 s; a hook whose guard can't be started must end in 2.
3. `scripts/guard-hook.sh`: the trap, with a variable set just before each
   decided `exit`; then the end of the descendants at the limit.
4. Run `hook.rs` 200 times on Windows with other builds going, and write the
   count of failures in the notes.
5. The header, and `run-gates`' `reference/hooks.md` if a sentence there is
   now wrong.

## Acceptance criteria

- [ ] A guard that starts a child and hangs is refused in under 10 s with a
      limit of 1 s, on Linux, macOS and Windows (CI's three legs).
- [ ] A hook whose shell fails before the guard answers exits 2 with why: a
      test that makes the start fail (a shell function in place of the
      background start, or a limit on processes where one exists).
- [ ] A guard killed by a signal is refused.
- [ ] No status assertion in `hook.rs` is without its code and stderr.
- [ ] A command that passes starts no process it didn't start before (the
      notes say how it was counted).
- [ ] The completion notes' `Guard:` line names the timed test and the
      failed start's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration (`crates/guard/tests/hook.rs`): the four cases above. The
  existing tests keep passing.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
