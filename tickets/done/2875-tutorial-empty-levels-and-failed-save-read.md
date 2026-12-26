---
id: "2875"
title: "The tutorial refuses an empty level list, and keeps a save it couldn't read"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 2875 — The tutorial refuses an empty level list, and keeps a save it couldn't read

## Context

Found by CodeRabbit's review of #724 (ticket 3273), in tutorial code
that PR didn't change (the steps' patches only moved). Both are in the
box-pusher's steps (`site/tutorial/`, made from
`site/tutorial-steps/patches/`, ADR-0168), which the book teaches from,
so a reader copies them into their own game:

1. **An empty level list panics.** From step 06 on, `level::read_all`
   (`crates/game/src/level.rs`) returns `Ok(Vec::new())` when
   `files/levels.ron` is `[]`; `stages::own` takes it, and
   `stages::screens` then calls `Board::new(ctx, 0)`, which indexes the
   empty list and panics. `cargo shuyi check` should report it as the
   file's problem instead.
2. **A failed read of the save overwrites it.** From step 07 on,
   `progress::furthest` (`crates/game/src/progress.rs`) maps a failed
   `storage.read(KEY)` to 0, and `progress::reached` writes whenever the
   new level is past `furthest`. So after a read error (a busy file, a
   browser's storage refusing once), reaching level 1 replaces a saved
   level 4 with level 1.

No earlier ticket fixed either: `tickets/done` holds no ticket on an
empty level list or on a failed save read (searched for "levels.ron",
"empty", "furthest" and "read fails"); 2803 wrote the steps.

The classes: (1) every list a game's files give that a screen indexes
by position; (2) every place a failed `Storage::read` is taken for "no
save" before a write.

## Nick input

None.

## Scope

**In:**
- Steps 06–10: `read_all` returns a `ContentError` on `levels.ron` when
  the list is empty, beside the errors it already collects.
- Steps 07–10: `reached` reads the save itself and returns the read's
  `StorageError` before any write; it writes only when the read
  succeeded and found no save, or a lower level. `furthest` may still
  show 0 to the player on a failed read (the title's menu), but never
  decides a write.
- Grep the class in the steps, `templates/` and `examples/` (each
  `storage.read(` and each `[0]`/`Board::new(ctx, 0)`-like first-item
  index of a file's list) and fix each member, or name it in the notes.
- The book's step 6 and step 7 pages follow the code they show.
- The patches re-recorded with `cargo xtask tutorial-steps --record NN`.

**Out (do not do):**
- A change to the engine's `Storage` trait.
- New levels or a new save format.

## Implementation steps

1. Step 06's `level.rs`: in `read_all`, after the loop, push
   `ContentError::new(bundle.display_path("levels.ron"), "the level list is empty: name at least one level")`
   when `list.0` is empty. Record step 06 and carry it to 07–10.
2. Step 07's `progress.rs`: split the parse out of `furthest` into
   `fn saved(storage) -> Result<Option<usize>, StorageError>` (a missing
   or old save is `Ok(None)`); `furthest` is `saved(..).ok().flatten()
   .unwrap_or(0)`; `reached` matches `saved(..)?` and writes only past
   it. Record step 07 and carry it to 08–10.
3. The class grep (Scope); fix what it finds.
4. The book: `site/content/learn/book/box-pusher/06-levels.md` and
   `07-save.md`, where they show `read_all` and `reached`.

## Acceptance criteria

- [x] With `levels.ron` `[]`, step 06's and step 10's `cargo shuyi check`
      report a problem naming `levels.ron`, and the game doesn't panic.
- [x] A test in step 07 (and kept to 10): a storage whose `read` fails
      once leaves a saved level 4 at 4 after `reached(storage, 1)`, and
      `reached` returns the error.
- [x] A test in step 06 (kept to 10): `read_all` of a bundle whose
      `levels.ron` is `[]` is an `Err` naming that file.
- [x] The completion notes have a `Guard:` line naming those tests and
      what the class grep found.
- [x] `cargo xtask tutorial-steps --check` and `cargo xtask exercises`
      pass.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two tests above, in the steps' game crates.

## Completion notes

- Steps 06–10, `level::read_all`: an empty `levels.ron` list is a
  `ContentError` on that file, beside the levels' own problems. With
  `levels.ron` `[]`, `check` (the tool contract, as `cargo shuyi check`
  runs it) on steps 06 and 10 reported `files/levels.ron: the level list
  is empty: name at least one level`, and no screen is built.
- Steps 07–10, `progress.rs`: `saved(storage) -> Result<Option<usize>,
  StorageError>` reads the save (a missing, old or damaged save is
  `Ok(None)`); `furthest` is `saved(..).ok().flatten().unwrap_or(0)`, for
  the menu only; `reached` matches `saved(storage)?` and writes only past
  what it read, so a failed read returns its error and writes nothing.
- Patches 06–10 re-recorded (`cargo xtask tutorial-steps --record`);
  only 06's and 07's changed in content.
- Book: chapter 6 says why `read_all` refuses an empty list, with a
  check-yourself question; chapter 7 explains `saved` against `furthest`,
  rewrites the let-else and `map_or` notes for the new code, and adds a
  check-yourself question on a failed read.
- Deviation: a damaged save (unreadable text, or a current header whose
  body doesn't parse) is `Ok(None)` too, as the ticket's "missing or old"
  is: there is nothing to keep in it.

Guard: `level::tests::an_empty_level_list_is_an_error_naming_its_file`
(steps 06–10) and `progress::tests::a_save_that_couldnt_be_read_isnt_written_over`
(steps 07–10, a storage whose read fails once: level 4 stays, `reached`
returns the error); `cargo xtask tutorial-steps --check` keeps them in
every step. The class grep found no other member: in the steps, every
positional index of a file's list is on `own.levels` (`Board::new(ctx,
0)` in `stages::screens`, `levels[level]` in `board.rs`, the menu's
`len().saturating_sub(1)`), which `read_all` now keeps non-empty; the
steps' only `Storage::read` is `progress::saved`. `templates/` and
`examples/` read no storage in their game code (hello-grid's settings
are the engine's own) and index no file's list by position outside
tests.

Book: chapters 06-levels and 07-save updated.

Skills: none, no schema, template, format or problem code changed; the
tutorial's own error is a plain content error.

Follow-ups: none

