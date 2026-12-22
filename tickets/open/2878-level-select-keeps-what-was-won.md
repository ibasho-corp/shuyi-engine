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

Better early than late: the saved form is a file players keep. Visions
of Shuyi doesn't use this screen.

**The class:** every place in the engine's screens that reads a stored
value it can't use and then writes over it. The settings, the key
bindings and the profile list are 2110's.

## Nick input

None.

## Scope

**In:**
- **An unusable save is kept.** Text of another version, or damaged, is
  copied to the same key with `-refused` added (2110's rule) before the
  next write, with a warning in the log. If the copy fails, nothing is
  written. A save that can't be read at all still writes nothing.
- **The save holds the levels won.** Each is kept by an id the game gives,
  such as its file name, or by its index when the game gives none. A
  version 1 save still reads: every level before its `furthest` counts as
  won.
- **What is open:** a won level, the first level, and any level whose
  earlier neighbour in the list was won. So a level put in the middle
  closes nothing that was open.
- **An ending.** `LevelSelect` takes an optional screen to open when the
  last level is won. Without one it behaves as today.
- The view marks the won levels, and the painter shows it without colour
  alone.
- The box pusher gives its levels' file names as ids and shows a short
  ending. Its chapter 7 and the questions and exercise in it follow
  (`cargo xtask tutorial-steps`, ADR-0168).
- **Either order with 2110:** if 2110 is done, `LevelProgress` reads
  version 1 through `Migrate`, gets fixtures of both versions, and uses
  its code for the copy. If not, read version 1 by hand and write the copy
  here, and 2110 moves both onto its own.
- **Either order with 4316:** if 4316 is done, read and write the progress
  through its kept save, and call "start over" only after the copy. If
  not, 4316 moves it there.
- **Either order with 4107:** if 4107 is done, its scan of every
  `storage.read(` lists this file: keep its entry true. If not, nothing to
  do.

**Out (do not do):**
- Save slots and checkpoints: 3276 and 3611.
- A level's score, stars or best time.
- A cutscene that changed under a saved position in it: 2110's docs name
  it as a limit.

**Estimated size:** about 700 lines (code 250, tests 300, docs 150).

## Implementation steps

1. The saved form and its reader, with version 1 fixtures.
2. The copy, on every path that writes.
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
- [ ] With ids, putting a level second and swapping two others keeps every
      level open that was open.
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

- Unit: the guard, the failed copy, version 1, ids and indexes.
- Property: for any wins and any reordering or insertion of levels with
  ids, no level that was open closes.
- Snapshot: the select with won, open and closed levels, in the colour and
  the one-bit look.
- Integration: the box pusher from its first level to its ending.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*
