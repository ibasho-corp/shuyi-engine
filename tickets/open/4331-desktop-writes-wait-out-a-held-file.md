---
id: "4331"
title: "A desktop file another program holds for a moment costs the player no save and the run no log, and a failed export leaves no broken file"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/src/storage/native.rs", "crates/app/src/log_sink.rs", "crates/app/src/sessions/disk.rs", "crates/app/src/player_files/native.rs"]
---

# 4331 — A held file costs no save and no log

## Context

Found by the audit of 2026-12-22 (three auditors), by reading the code.

On Windows, a virus scanner, an indexer or a sync client that has a file
open can make a rename, a remove or an open of it fail for a moment with
OS error 5 or 32. This repository has met that three times, on its own
programs and tests: 2564, 2599 and 4087. The cure, `retrying` over
`BUSY = [5, 32]`, is private to `crates/cli/src/mcp/aside.rs:59-78`. It
fixed the instance that failed; the player's files have none of it.

**No failed save of a player is on record.** Every hold seen so far was
on a program file just written, and scanners treat those specially. What
is certain is the code's answer when it happens:

1. **The log (one refusal loses it for the run).** `LogFile::open_capped`
   runs `rotate(dir)?` first (`crates/app/src/log_sink.rs:410`). One
   refused rename or remove of an old `previous-N.log` returns early, and
   the run has no log file. Only stderr says so, which a release build on
   Windows doesn't show.
2. **A save.** `StdDisk` (`crates/app/src/storage/native.rs:251-268`)
   makes each call once, and the desktop uses `RenameFallback::Never`. One
   refusal fails `Storage::write`; the old value stays. The next autosave
   writes again, so the loss is the last save before a quit.
   `KeyFiles::write` also reads the old main file with `?`
   (`key_files.rs:184`), so a refused read fails the save too.
3. **A kept session.** `sessions/disk.rs:43-57` has one try.

Two more faults of the same files, which no other ticket has:

4. **An export cut short keeps its name.** `write_export`
   (`crates/app/src/player_files/native.rs:88-104`) makes the file under
   its final name, then writes and flushes with `?`. On a full disk the
   player is told it wasn't written, but a broken `farm.ron` stays, and
   the next export becomes `farm (2).ron`. Every save a player exports
   goes through this path.
5. **A crash report can take a save's file away.** The first write of
   each new `KeyFiles` removes every `.ron.tmp` in the folder
   (`key_files.rs:115-121`). The panic hook opens a new storage on the
   thread that panicked (`crates/app/src/crash.rs:354`,
   `crates/app/src/lib.rs:648`). When a sound thread panics while the game
   thread is between writing a `.tmp` and renaming it, that save fails.

## Nick input

None.

## Scope

**In:**
- `crates/app/src/storage/busy.rs`: `retry_busy(budget, step)`. On Windows
  it tries `step` again on raw OS errors 5, 32 and 33, 5 ms apart, while
  the budget lasts. Elsewhere it is one call.
- **One budget for a whole operation**, 100 ms, not for each call, since
  one save makes five or six calls on the game's thread. `FileStorage`
  sets it at the start of each `read`, `write`, `delete` and `list`, and
  `Folder` spends it. After an operation that used it all up, later ones
  get none until a call that was refused succeeds, so a folder that is
  truly read-only costs 100 ms once and not at every save. Hold it in an
  atomic: `FileStorage` stays `Send`, `Sync` and unwind safe (its test).
- One warning in the log when a retry was needed, with the file's name.
- `sessions/disk.rs::write` uses it for its rename and removes.
- **`rotate` never costs the log.** It retries, then skips a file it can't
  move and gives back why, and the new log says so in its second line. If
  `latest.log` itself can't be moved, the run appends to it, and the cap
  counts only this run's bytes.
- **`write_export`** closes the file and removes it when the write or the
  flush fails: `create_new` proves it is its own. It gives the first
  error, and says so if the removal failed too. A process that dies in
  the middle can still leave a short file: say so in the doc.
- **The crash hook's storage leaves `.tmp` files alone:** a
  `KeyFiles::leaving_tmp_files()` builder that starts as already swept,
  used by the storage `crash::install` is handed.

**Out (do not do):**
- `aside.rs` and the CLI's own renames: copy the ten lines, add no
  dependency from `shuyi-app` to `shuyi-cli`.
- What a store does after a read that failed for good (4107).
- The move to My Games (4329).

## Implementation steps

1. **Prove it first.** On Windows only, write a test that holds
   `slot.ron` open with `share_mode(1)` (reading allowed, replacing not)
   on a thread for 30 ms, as `crates/cli/src/mcp/aside/tests.rs` does, and
   saves over it. It must fail on today's code. If it passes, stop the
   retry part, say so in the notes, and do the rest.
2. Write `busy.rs` with its scripted tests, then use it in `Folder`'s
   calls.
3. Change `rotate` and `open_capped`.
4. Split `write_export`'s write into a function that takes the step to
   run on the open file, so a test can pass one that fails.
5. Add `leaving_tmp_files` and use it in `lib.rs` for `crash::install`.
6. Add a line on the retry to `docs/platform-backends.md`'s storage
   section.

## Acceptance criteria

- [ ] Step 1's test passes, and the key reads the new value.
- [ ] Scripted answers: busy twice then allowed gives `Ok`; busy to the
      end gives the error within the budget and keeps the old value; any
      other error is returned at once.
- [ ] A write whose every call is refused waits 100 ms in all, not for
      each call, and the next write waits nothing.
- [ ] With `previous-2.log` held on Windows, the run has a `latest.log`,
      and it names the file that wasn't moved.
- [ ] An export whose write fails leaves the folder empty, and the next
      export of the name gets the plain name.
- [ ] A crash storage's first write leaves another key's `.ron.tmp`
      there.
- [ ] **Guard:** a source scan in `crates/app`'s tests fails on a
      `fs::rename(` outside `busy.rs`, `native.rs`'s `StdDisk` and tests,
      naming the file and line.
- [ ] The completion notes have a `Behaviour:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `retry_busy`, the shared budget through a fake `Disk`, `rotate`
  with a refused move, `write_export` with a failing step,
  `leaving_tmp_files`.
- Integration, Windows only: a held main file, a held old log.

## Completion notes

*(Filled in by the session that completes the ticket.)*
