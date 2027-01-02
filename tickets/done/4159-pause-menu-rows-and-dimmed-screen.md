---
id: "4159"
title: "The engine's pause menu takes the game's own rows, such as Options, and the screen under it is darkened"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 4159 — The pause menu takes a game's own rows

## Context

Found by the audit of 2026-12-21, and in the notes of a game made with
the engine: Wurmvor Idle's `engine-notes.md` has a section named "The
engine's pause menu has no Options or Key bindings row". That game sends
its player back to the title to reach Options.

- `PauseMenu::new()` (`crates/ui/src/screens/run.rs`) builds two rows,
  Resume and back to the title, over a private menu. There is no way to
  add one, so a game that wants Options in its pause writes the whole
  screen again. The `shuyi-screen` skill tells it not to.
- The pause menu and `RunOver` are drawn on the run at full brightness.
  `run/glyph.rs` clears only its own box, so on a busy screen the box is
  hard to pick out. `GlyphBuffer::fade`
  (`crates/ui/src/frame/glyph_buffer.rs:1858`) already darkens cells,
  rectangles and sprites. No overlay of the engine calls it.

## Nick input

None.

## Scope

**In:**
- A builder on `PauseMenu` that adds a row between Resume and back to the
  title: a text key, and what it opens over the pause menu. Closing the
  opened screen comes back to the pause menu, with that row in focus.
- The rows show in `PauseMenuView`, and keys and the pointer both choose
  them. `PauseMenu::new()` alone behaves as today.
- A game that opens the pause on focus loss (`pause_on_focus_lost`) gets
  the same rows there. Today `App` pushes `PauseMenu::new()` itself
  (`crates/platform/src/app.rs`, the `FocusLost` arm), so the game says
  its rows in one place that both openings read.
- The screen under `PauseMenu` and `RunOver` is darkened with
  `GlyphBuffer::fade`, at one strength for both. A game can set the
  strength or turn it off. The one-bit look stays readable.
- Snake shows Options in its pause. The `shuyi-screen` skill and the
  book's *The engine's own screens and widgets* show the row and the
  strength.
- **Either order with 4103:** if 4103 is done, its look file may set the
  strength, and the new rows take its look. If not, 4103 reads the
  strength from here.
- **Either order with 3295:** if 3295 is done, the pause opens over a
  screen's type, and the rows go through that builder. If not, 3295 keeps
  the rows when it changes how the pause opens.
- **Either order with 4083:** if 4083 is done, add Options to the grid
  stage's pause. If not, 4083 does.

**Out (do not do):**
- Ready-made Options and Key bindings screens for a game: the game gives
  the screen each row opens.
- A look for these screens beyond the darkening: 4103.
- A "save and quit" row: 3276 and 3611.

**Estimated size:** about 400 lines (code 150, tests 170, docs 80).

## Implementation steps

1. The row builder and the view. `PauseMenu` derives `Clone`,
   `PartialEq` and `Eq`, so a row holds a plain function, as an
   `OptionRow` does.
2. The one place a game says its rows, read by `App` on focus loss.
3. The darkening in both painters, then the pictures it changes.
4. Snake, the skill and the book.

## Acceptance criteria

- [x] A pause menu with an Options row opens Options by a key and by a
      click. Cancel there comes back to the pause menu on that row.
- [x] `PauseMenu::new()` gives the view it gives today.
- [x] Losing focus in Snake opens a pause that has the Options row.
- [x] A cell and a sprite of the run are darker while either overlay is
      open, and unchanged with the strength turned off.
- [x] In the one-bit look, the overlay's text and box are as readable as
      before, by a snapshot.
- [x] The completion notes have a `Behaviour:` line: every game's pause and
      run end now darken what is under them.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: rows by key and pointer, the focus after coming back, the view
  with no rows and with two.
- Snapshot: both overlays over a busy screen, in the colour and the
  one-bit look.
- Integration: Snake's pause, opened by Cancel and by focus loss.

## Completion notes

- `PauseMenu::with_row(key, open)` adds a row between Resume and back to the
  title; `open` is a `fn(&mut Ctx<G>) -> Box<dyn Screen<G>>`, as
  `LevelSelect`'s is. `focused_row()` names a row in focus. The function is
  kept type-erased, so `PauseMenu` needs no type parameter and stays `Clone`,
  `Eq`, `Send` and `Sync`.
- The one place is a `fn() -> PauseMenu`, given to `Start::pause_menu`,
  `BasicGame::pause_menu` or `Harness::with_pause_menu`, and called by the
  game's stage.
- Both overlays darken by `OVERLAY_DARKENING` (half); `with_darkening(percent)`
  sets it. Deviation from step 3: the darkening is drawn by each screen's
  `draw` through `glyph::darken`, not inside `paint_pause` and `paint_over`,
  so the views are as they were. A skin of a game's own calls `darken` too.
- Snake's pause has Options.

Follow-ups: none

Behaviour: shuyi-ui: every game's pause menu and end of a run now darken the screen under them by half.

Coordinated: no peers told (the conductor's instruction)
