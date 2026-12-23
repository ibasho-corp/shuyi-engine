---
id: "4272"
title: "The background trim runs once a day, passes a trimmed worktree without reading its build, and holds cargo's locks while it deletes"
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

# 4272 — The background trim runs once a day, passes a trimmed worktree without reading its build, and holds cargo's locks while it deletes

## Context

From the audit of 2026-12-22. 3545 (done,
[ADR-0167](../../docs/adr/0167-the-trim-after-fast-gates-once-a-day-in-the-background.md))
starts `trim-targets` in the background after a passing `gates --fast`,
"at most once a day". Three things are wrong with it.

**1. It starts after every passing fast run on Windows.**
`start_daily` (`crates/xtask/src/trim.rs:98-123`) reads the stamp's
modification time and marks a start with `std::fs::write(&stamp, b"")`.
On Windows, writing no bytes over an empty file doesn't move its time.
Seen on Nick's machine on 2026-12-22:

- `.git/shuyi-trim/stamp` is 0 bytes and dated 2026-11-28 00:20, the day
  ADR-0167 landed;
- `xtask-trim.exe`, which the same function copies just before, is dated
  2026-12-22 20:52, and `last.log` 21:09, with `freed 0 MB in 97 idle
  worktree(s), left 104 alone`.

So since 2026-11-29 the trim has been due at every passing fast run. Each
start copies a program of about 100 MB, waits about 1.1 s for PowerShell
(ADR-0167) and walks every worktree in the background. The unit test
covers only `due()`, never the write. 3545's fix lived in the untested
half.

**2. With nothing to delete, it still reads every build.** ADR-0167
measured 43 s for a run with nothing to delete over 98 idle worktrees.
With the defaults it deletes only `incremental/` folders. Yet
`idle_target` (`crates/cli/src/worktrees/trim.rs:312-370`) first calls
`profile_dirs`, which lists `build/` and its packages, then `last_build`,
which lists every unit and opens every fingerprint file. Only then does
`trim_one` look for an `incremental/` folder. `layout.rs` adds to it:
`new_fingerprints` lists each package twice (`packages`, then `units`
again), and `subdirs` and `newest_file` call `fs::symlink_metadata` on
each path, which opens the file on Windows, where `DirEntry::metadata`
answers from the listing and doesn't follow links either.

**3. A build can start while it deletes.** `is_locked`
(`trim.rs:465-479`) takes each lock and releases it at once. The deletes
come after the walk, with nothing held.
[ADR-0121](../../docs/adr/0121-a-worktrees-build-output-kept-compressed-and-trimmed.md)
accepts that ("that build fails once, and the next one rebuilds"). The
seed does better already: `seed::lock` (`seed.rs:591-613`) returns the
held files, and a build started meanwhile waits.

## Nick input

None.

## Scope

**In:**
- **The stamp holds its time as text.** A small type in
  `crates/xtask/src/trim.rs`, `Stamp`, with `last()` and `mark(now)`: the
  file holds the start as seconds since the epoch, and its text is read,
  not its modification time. An empty, unreadable or future value counts
  as due, so today's empty stamp starts one trim and is then right.
- **The order:** marked after the program's copy succeeded and before
  `start_detached`; a start that fails removes the stamp, so the next run
  tries again.
- **The early answer.** With neither `merged` nor `stale_hashes`,
  `trim_one` lists the two levels under each root (`<root>/<profile>`,
  `<root>/<triple>/<profile>`) and looks for an `incremental/` folder. With
  none it says so and returns before `profile_dirs` and `last_build`. It
  is counted in a new `Report` field, `clean` (`Report` is
  `#[non_exhaustive]`), and the summary names it.
- **Cheaper reads in `layout.rs`:** `entry.metadata()` in place of
  `fs::symlink_metadata(entry.path())`, keeping `is_link`'s reparse-point
  test, and each package's units listed once.
- **The locks held.** `idle_target` takes the locks of `target/` and of
  each profile with `seed::lock(…, false)`, made `pub(super)`, and
  returns the files; `trim_one` drops them after the deletes. Any error
  from it means "locked, left alone", as an unopenable file does today.
  `is_locked` and `locked` go. `delete_tree` leaves the files named in
  `LOCKS` alone, or cargo would lock a new file while the trim holds the
  old one.
- ADR-0167 §2 (the stamp's text is the last start) and ADR-0121 §4
  ("released at once") and its consequence amended.

**Out (do not do):**
- More folders for the trim to empty (4214 does it).
- Moving the module out of `shuyi-cli` (4208 does it). Change the code
  where it is on the day.
- What the trim deletes, and its defaults.

**Estimated size:** about 380 lines (code 150, tests 190, docs 40).

## Implementation steps

1. Write the stamp's test first and see it fail on Windows with today's
   write: mark a stamp two days back, mark it now, ask whether it is due.
2. `Stamp`, and `start_daily` over it.
3. Time `cargo xtask trim-targets` twice in a row on Nick's machine (the
   second has nothing to delete): the baseline.
4. The early answer and `layout.rs`.
5. The locks, then `delete_tree`'s exception.
6. Time it again. The ADRs, and the run-gates skill's
   `reference/build-folders.md` where it describes the stamp.

## Acceptance criteria

- [ ] **Guard:** a test marks a stamp in the past and then now, and the
      stamp is not due. It fails with `fs::write(…, b"")` on Windows, and
      runs in CI's `xtask-tests` on Windows.
- [ ] An empty stamp file, as today's, is due once.
- [ ] A start that fails leaves the trim due (a test with a program that
      isn't there).
- [ ] A worktree with no `incremental/` is settled without its `build/`
      being read: a test whose `build/` holds a file that would make the
      walk give another answer, or a counter in the reads.
- [ ] A second run with nothing to delete takes under 5 s over Nick's
      worktrees (43 s on 2026-11-28 over 98 idle ones), both times in the
      notes.
- [ ] **Guard:** while a worktree is trimmed, `try_lock` on its
      `.cargo-lock` fails, and it succeeds afterwards; a `--merged` trim
      leaves the lock files (a test each).
- [ ] The existing tests of `trim.rs`, `layout.rs` and `seed.rs` pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Stamp` (missing, empty, text, future, marked twice); the early
  answer with and without `--merged` and `--stale-hashes`; the lock held
  and released; `delete_tree` beside a lock file.

## Completion notes

*(Filled in by the session that completes the ticket.)*
