---
id: "4329"
title: "A move of the saves to My Games that is cut off part way is finished at the next start, and never hides the old saves"
type: bug
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
touches: ["crates/app/src/storage/desktop.rs"]
---

# 4329 — A move of the saves to My Games that is cut off is finished at the next start

## Context

Found by the audit of 2026-12-22, by reading the code. Not reproduced on
a real machine.

A game that sets `DesktopFolder::MyGames` has its storage moved from
`%APPDATA%` to `Documents\My Games\<folder>` at the first launch that
uses it (3310, ADR-0109, asked for by game#0875 with "nothing ever lost
or written over"). `move_files`
(`crates/app/src/storage/desktop.rs:142-176`) copies each file straight
to its final name, flushes it, and removes the old files after the last
copy. A copy that **fails** is rolled back. A process that **dies** in
the middle is not. `settle` (lines 65-111) then judges the new folder by
`holds_keys`: one `.ron` or `.ron.bak` at its top means "use it as it
is". Three faults follow:

1. **Hidden saves.** The process ends after `settings.ron` is copied and
   before `slot-1.ron`. The next start finds a key and uses the partial
   folder for good. The player sees no save. The whole old folder still
   sits in AppData, and nothing is logged.
2. **A move that never works again.** The process ends while only files
   in `exports/`, `logs/` or `sessions/` are copied. The next start finds
   no key and tries again, but `copy_new` uses `create_new` and meets its
   own earlier copy, so the move fails at every launch from then on.
3. **A failed rollback.** `move_files` ignores an error of the rollback's
   own `remove_file` (line 158). A copy left behind causes fault 1 or 2.

The file being copied when the process dies can also be left short under
its final name.

**How far it reaches:** Windows only, only games that opt in, one launch
for each player. The old saves are hidden, not deleted. The move runs
before the window opens (`run_app`, `crates/app/src/lib.rs:595`), so a
player sees nothing meanwhile and may start the game a second time or end
it. 3310's tests cover a failed copy, never a cut or a second launch.
4110 is about `KeyFiles` and `recover()`, not this move.

## Nick input

None.

## Scope

**In:**
- **A marker file**, `storage-move.txt`, in the new folder, that says
  which state the move is in:
  - *copying*, with the relative path of every file this move will make,
    one a line. It is written and flushed before the first copy;
  - *done*, written over it and flushed once every copy is flushed. That
    write is the commit. Old files are removed only after it, then the
    marker.
- **`settle` reads the marker before `holds_keys`:**
  - *copying*, or a marker that can't be read whole: the game never ran on
    this folder. Remove the listed copies, nothing else, and start the
    move again. A marker cut short was written before any copy, so an
    incomplete one lists nothing to remove;
  - *done*: the new folder is whole. Remove the marker and use it. Never
    remove a copy in this state, since old files may be gone already.
    An old file still there is left, as today.
- **A file already in the new folder is never listed.** Look for one
  before the marker is written, and fail then as today: the old folder is
  used and the log says why.
- **Two launches at once.** The mover holds `File::lock` on the marker
  for the whole move. A second launch that finds a marker waits for that
  lock, then reads the folder again from the start. The system lets go of
  the lock when a process dies, so a dead move and a live one are told
  apart. A file system that can't lock (an error that isn't "locked")
  counts as not locked.
- **A warning for a folder an older build left partial.** When the new
  folder holds keys, there is no marker, and the old folder holds a key
  the new one lacks, log one warning that names both folders. Move
  nothing.
- ADR-0109 §4 and the module docs say the new order (the `write-adr`
  skill says whether that is an amendment or a new ADR).

**Out (do not do):**
- Merging a partial folder with the old one: neither can be told to be
  newer.
- A window or a message while the files move.
- Retrying a file another program holds (4331 does the storage's own
  calls; `copy_new` may use its helper if it is there).

## Implementation steps

1. Put the calls `move_files` and `settle` make (list, open, copy, flush,
   remove, make a folder) behind a small private trait in `desktop.rs`,
   with one implementation over `std::fs`. `FakeDisk` in
   `storage/native/fake_disk.rs` is the pattern.
2. Write the cut test below against today's order and see it fail.
3. Add the marker's two states, its reader and its writer. The name must
   not end in `.ron` or `.ron.bak`, or `holds_keys` counts it.
4. Change `settle` and `move_files` to the order in the Scope. Keep the
   handle that holds the lock for reading and writing the marker: on
   Windows a second handle can't read a locked file.
5. Add the warning for a partial folder without a marker.
6. Update ADR-0109 and `docs/platform-backends.md` if it states the
   order.

## Acceptance criteria

- [x] **Guard:** a test cuts the move after each of its operations in
      turn (every later call fails, the rollback's too), calls `settle`
      again with a working disk, and finds every old file with its bytes
      in the folder `settle` returns. It fails on today's code.
- [x] The same test with a file of the player's own in the new folder,
      and with an `exports/` file copied before the cut: the player's file
      is never changed or removed, and the move succeeds at the next
      start where nothing collides.
- [x] A cut after *done* removes no copy, whichever old files are gone.
- [x] A second `settle` on another thread, started while the first holds
      the marker, returns the new folder with every file, and no file is
      lost.
- [x] A partial folder with no marker logs one warning naming both
      folders; a finished move whose old file couldn't be removed logs
      none.
- [x] `the_first_launch_moves_every_file_and_the_second_finds_them_there`
      and the other tests of `desktop.rs` pass, with no marker left.
- [x] The completion notes have a `Behaviour:` line.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and `shuyi-app`'s clippy and tests pass locally.

## Tests required

- Bounded-exhaustive: the cut at every operation, over the old folder of
  `places()` plus a `logs/` and a `sessions/` file.
- Unit: the marker's two states and a marker cut short at every byte.
- Integration: two threads on one pair of real temporary folders.

## Completion notes

The move keeps a marker, `storage-move.txt`, in the new folder
(`storage/desktop/marker.rs`), and `settle` reads it before it looks for
keys. Its file calls go through a small trait (`storage/desktop/disk.rs`).
ADR-0339 amends ADR-0109 §4.

On the code as it was, the cut test failed at the first cut that left a
copy behind (after the ninth call: the next start stayed on the old folder
for good). Every test runs in a temporary folder of its own.

Deviations:

- *done* is added after the list, not written over it: a cut while
  writing over it would lose the list with every copy made.
- A listed copy whose old file is gone is not removed: it is the only one.
  An old file is removed only while its copy is there with its length.
- A marker cut short beside keys means the new folder is in use (a launch
  that lost a race wrote it), so nothing moves.
- A marker that can't be opened or read keeps the old folder for that
  launch, unless only the new one has anything: after a cut in the
  removal, the old folder may lack some saves for that one launch.
- The ADR is a new one, as an accepted one is never edited.

Unverified: a real power cut, and a Documents folder on OneDrive or on a
file system without locks. The tests stop the calls; the order of the
flushes is tested, not the disk's keeping of them.

Guard: `a_move_cut_off_at_any_call_is_finished_at_the_next_start` stops the move at every file call; `another_start_that_moves_everything_between_any_two_calls_loses_nothing` runs a second launch between any two
Behaviour: shuyi-app: a game with `DesktopFolder::MyGames` whose move was cut off finishes it at the next launch; while files move the new folder holds a `storage-move.txt`
Behaviour: shuyi-app: a launch whose My Games folder lacks a save the old folder has logs one `storage` warning that names both folders
Behaviour: shuyi-app: a second launch started while the first moves the files waits for it
Game: nothing to adopt, the game's `DesktopFolder::MyGames` line stays as it is; its next pin brings this
Book: no change, the book has no page on the folder's move, and no public item changed
Skills: no change, no schema, template, format a game writes or problem code changed
Coordinated: no peers told (the conductor's instruction)
Size: 1,664 counted lines, the marker, the order and the lock are one protocol whose tests cut it as a whole (half would lose saves), and about 180 of the lines are the old tests moved to their own file
Follow-ups: none
