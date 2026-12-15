---
id: "2878"
title: "The tutorial keeps a save it can read but can't use, instead of writing over it"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2878 — The tutorial keeps a save it can read but can't use

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #766.

**Last fixed by 2875 (done, #766)**, "The tutorial refuses an empty level
list, and keeps a save it couldn't read". 2875 made a failed
`Storage::read` stop the write. Its completion notes list a deviation: "a
damaged save (unreadable text, or a current header whose body doesn't
parse) is `Ok(None)` too … there is nothing to keep in it". So the fix
covered the read that fails, and left the save that reads but can't be
used:

- `progress::saved` (`site/tutorial/07-save/crates/game/src/progress.rs`,
  the same in steps 08–10) returns `Ok(None)` for a text that isn't RON,
  for a header of another version (`!header.is_current()`, a save from a
  newer build the player went back from, or an older one), and for a
  current header whose body doesn't parse;
- `progress::reached` then writes the new level over it. A player whose
  save came from a newer build, or a hand-edited one, loses it the
  first time they finish a level.

That save isn't "nothing". A newer build's save holds the player's real
progress, and a damaged one is what a person would want to look at or
repair. The book (`site/content/learn/book/box-pusher/07-save.md`)
teaches this code, and readers copy it into their own games.

The storage layer doesn't cover it. `KeyFiles` (3259) falls back to the
`.bak` only for a main file that is empty, all zero bytes or not UTF-8
(`crates/ui/src/storage/key_files.rs`, `is_good`). Text that is UTF-8
but not this version's RON reaches the game as it is.

**The class:** every place in the tutorial's steps, `templates/` and
`examples/` where a stored value that was read but couldn't be used is
written over. 2875's class grep found only `progress::saved` in the
steps, and no game code in `templates/` or `examples/` that reads
storage. The engine's own settings, keymap and profiles
(`crates/ui/src/ctx.rs:1626`, `ctx.rs:1162`,
`crates/ui/src/profiles.rs:299`) fall back to defaults with a log
warning when they can't parse. They are out of scope (below).

## Nick input

None.

## Scope

**In:**
- Steps 07–10, `progress.rs`: `saved` tells three cases apart: no save,
  a level, and a kept text it can't use, as a small enum (`Kept::None`,
  `Kept::Level(usize)`, `Kept::Unusable(String)`).
- `reached` writes over `None` and a lower level as now. Over
  `Unusable` it first copies the text, unchanged, to a numbered key,
  `progress-unused-1` to `progress-unused-8` (keys `is_valid_key`
  accepts): the first that holds this same text already (copied
  before), else the first empty one. So no unusable save is ever
  written over, the first included, and a save copied once isn't
  copied again. Then it writes the new level. When all eight hold other
  texts, `reached` writes nothing and returns an error naming the keys,
  so the storage stays bounded and nothing is lost. A failed read or
  write of a copy key returns its error and writes nothing else.
- `furthest` shows 0 for `Unusable`, as now.
- The patches (`site/tutorial-steps/patches/07-save.patch` and the
  later ones, re-recorded with `cargo xtask tutorial-steps --record`) and
  the book's chapter 7 (`site/content/learn/book/box-pusher/07-save.md`):
  why a save the game can't use is kept aside, not written over. Its
  summary's "treating a bad save as no save" becomes "showing a save you
  can't use as none, and keeping it aside", and its first check-yourself
  question (a save of another version) gets an answer about what
  `reached` does with it.
- Grep the class again (each `storage.read(` and each `from_str` on
  what it returned, in `site/tutorial/`, `templates/`, `examples/`, and
  `skills/*/example/`) and fix any other member the same way.

**Out (do not do):**
- The engine's settings, keymap and profiles: they are preferences, not
  progress, they warn in the log, and changing them is the engine's
  storage design, not the tutorial's.
- Migrating an older save version: the tutorial has one version, and
  the chapter's *What is kept* section keeps saying a later build raises
  `SaveFormat::VERSION`.
- Any change to `KeyFiles` or `Storage`.

## Implementation steps

1. Change step 07's `progress.rs` in its patch: `Kept`, `saved`,
   `reached`, `furthest`, and the tests below.
2. Re-record the later steps' patches and check them with `cargo xtask
   tutorial-steps --check`.
3. Chapter 7 of the box-pusher book.
4. The class grep; fix and test each member found, or say in the
   completion notes that none was found.

## Acceptance criteria

- [ ] Guard: `progress::tests::a_save_it_cant_use_is_kept_aside` (steps
      07–10). A storage holding `progress` as text that isn't RON, as a
      header of version 2, and as a current header with a broken body:
      after `reached(…, 1)`, `progress-unused-1` holds the old text
      unchanged and `progress` holds level 1. `cargo xtask tutorial-steps
      --check` keeps it in every step.
- [ ] A second, different unusable save goes to `progress-unused-2`,
      and `progress-unused-1` keeps the first. The same unusable text
      met twice is copied once.
- [ ] With all eight copy keys holding other texts, `reached` returns an
      error, and `progress` and the eight keys are unchanged.
- [ ] A failed write of a copy writes nothing else and returns the
      error.
- [ ] 2875's `a_save_that_couldnt_be_read_isnt_written_over` still
      passes.
- [ ] The completion notes' `Guard:` line names the first test, and the
      class grep's result.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (steps 07–10, `progress.rs`): the three unusable texts; a second
  different unusable save; the same one met twice; all eight keys full;
  the failed copy write (a storage whose write of `progress-unused-1`
  fails); 2875's test unchanged.
- Snapshot / integration: `cargo xtask tutorial-steps --check`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
