---
id: "2878"
title: "The level select keeps which levels were won, never writes over a save it can't use, and can show an ending"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2878 — The level select keeps which levels were won

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #766, which
worked 2875 ("The tutorial refuses an empty level list, and keeps a save
it couldn't read"). This ticket was about the tutorial's own
`progress.rs`. That file is gone: 4123 (done) moved the level select and
its progress into the engine, `crates/ui/src/screens/levels.rs`. The
audit of 2026-12-21 found the fault moved with it, beside two more:

- **It writes over a save it can't use.** `LevelProgress::read` gives
  `Ok(None)` for a save of another version and for a damaged one.
  `LevelProgress::reached` takes that as level 0 and writes over it. A
  player who goes back to an older build of a game loses their progress
  the first time they win a level. 2875 fixed only the read that fails.
- **It remembers a position, not a level.** The saved form is `version`
  and `furthest`, an index into the list. When an update puts a level in
  the middle, "furthest" points at another one. The box pusher's chapter
  tells the reader so
  (`site/content/learn/book/box-pusher/07-save.md`: "a level you reached
  may now be a different one").
- **The last level's win is lost.** `uncovered` limits the next level to
  the last one, and nothing records that the last was won. It always
  answers `Transition::None`, so a game can't show an ending.
- **It keeps one player's progress after a switch to another.** The
  select reads the storage once and holds what it read
  (`LevelSelect::place`). `ProfilesScreen::switch` changes the profile and
  pops back. A game whose options open the profiles then shows the second
  player the first one's levels, and a win there is written into the
  second one's save. No example in the repository joins the two screens,
  so this was found by reading.

Better early than late: the saved form is a file players keep. Visions
of Shuyi doesn't use this screen.

**The class:** every place in the engine's screens that reads a stored
value it can't use and then writes over it. The settings, the key
bindings and the profile list are 4344's.

Amended 2026-12-22 (audit): the save holds the opened levels beside the won ones, since the won ones alone close a level when an update puts one before it, and a profile switch reads the progress again.

## Nick input

None.

## Scope

**In:**
- **An unusable save is kept.** Text of another version, or damaged, is
  copied to the same key with `-refused` added (4344's rule) before the
  next write, with a warning in the log. If the copy fails, nothing is
  written. A save that can't be read at all still writes nothing.
- **The save holds two sets, the levels won and the levels opened.** Each
  level is kept by an id the game gives, such as its file name, or by its
  index when the game gives none. *Opened* is every level that is open in
  the list of that day, written whenever the save is. An id that is no
  longer in the list stays in the save and is ignored, so a level that
  comes back is still won. A version 1 save still reads: every level
  before its `furthest` counts as won, and the one at `furthest` as
  opened.
- **What is open:** the first level, a level in either set, and any level
  whose earlier neighbour in the list was won. The second set is what
  makes an update safe. With A won in the list A, B, C, B is open. An
  update makes the list A, X, B, C: B isn't won and neither is its
  neighbour X, so the won set alone would close B.
- **A select shown with progress it can read writes what is open**, if
  the save doesn't hold it yet. So two updates with no win between them
  close nothing either, nor does a new first level after the select was
  shown once.
- **The progress belongs to a profile.** What was read is held with the
  profile it was read for, and read again when `ctx.profiles().current()`
  is another. The focus follows the new profile's progress.
- **An ending.** `LevelSelect` takes an optional screen to open when the
  last level is won. Without one it behaves as today.
- The view marks the won levels, and the painter shows it without colour
  alone.
- The box pusher gives its levels' file names as ids and shows a short
  ending. Its chapter 7 and the questions and exercise in it follow
  (`cargo xtask tutorial-steps`, ADR-0168).
- **From 2110 (done):** `LevelProgress` reads version 1 through
  `SaveFormat::upgrade` (`crates/core/src/save.rs`), with fixtures of both
  versions run through `check_saved_forms`.
- **Either order with 4344:** if 4344 is done, use its code for the copy.
  If not, write the copy here, and 4344 moves it onto its own.
- **From 4316 (done):** read and write the progress through a
  `KeptSave<LevelProgress>` (`crates/ui/src/storage/kept.rs`), kept in the
  screen from the read to the writes, and call its `allow_overwrite` only
  after the copy of a refused text. 4316 left `LevelProgress::read` as it
  was: another version and a damaged text are still "none" there.
- **From 4107 (done):** its scan of every read of a storage lists this
  file (`READS` in `crates/ui/src/ctx/tests/storage_reads.rs`, as waiting
  on this ticket): make its entry true, by adding the progress to the
  model beside it (`failed_reads.rs`) or by saying why a failed read loses
  nothing.

**Out (do not do):**
- Save slots and checkpoints: 3276 and 3611.
- A level's score, stars or best time.
- A cutscene that changed under a saved position in it: `shuyi_core::save`'s
  docs name it as a limit.

**Estimated size:** about 800 lines (code 280, tests 370, docs 150).

## Implementation steps

1. The saved form and its reader, with version 1 fixtures, and the
   profile it was read for.
2. The copy, on every path that writes, the select's first showing among
   them.
3. The ids, what is open, the mark in the view, the ending.
4. The box pusher, its chapter, and the `shuyi-screen` skill.

## Acceptance criteria

- [ ] **Guard:** one table test over every text the reader refuses (not
      RON, a newer version, a current header with a broken body). After a
      win, `progress-refused` holds the old text and `progress` holds the
      win.
- [ ] With a storage whose write of `progress-refused` fails, `progress` is
      unchanged and the log says why.
- [ ] A version 1 save with `furthest: 3` opens levels 1 to 4 and marks 1
      to 3 as won.
- [ ] With ids, every level open when the save was last written stays open
      in three named cases: A, B, C with A won becomes A, X, B, C; two
      such updates in a row with no win between them; and a new first
      level.
- [ ] Two profiles in one storage: a select updated under the first, then
      `switch_profile`, shows the second's open levels and focus, and a
      win writes only the second's progress.
- [ ] Winning the last level opens the ending, and after a restart it
      shows as won.
- [ ] 2875's test that a save that couldn't be read isn't written over
      still passes.
- [ ] The box pusher shows its ending, and `cargo xtask tutorial-steps --check` passes.
- [ ] A changed public item has a `Breaking:` line with its migration block.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard, the failed copy, version 1, ids and indexes, the three
  updates, an id gone from the list and back, and the profile switch.
- Property: for any wins, and any reordering or insertion of levels with
  ids, no level that was open when the save was last written closes.
- Snapshot: the select with won, open and closed levels, in the colour and
  the one-bit look.
- Integration: the box pusher from its first level to its ending.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*
