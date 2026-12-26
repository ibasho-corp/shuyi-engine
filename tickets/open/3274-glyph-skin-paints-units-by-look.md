---
id: "3274"
title: "The glyph skin paints units by their look: a game says a unit's two glyphs and colour, and the engine's painter draws it, in every new grid game too"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3274 — Glyph units by their look

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
On the glyph skin a game paints its units with a `UnitPainter`
(`crates/ui/src/grid/skin.rs`). Four games write the same loop: for each
unit, its glyphs and a palette colour's name, the colour looked up with
the engine's text colour as fallback, the tile's cell from
`glyph::cell_of`, the cells set over the ground. Only the look is the
game's.

- the grid template's `Letters`
  (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid.rs`),
  which every game made with `--template grid` copies;
- Snake's `Glyphs` (`examples/snake/src/screens.rs`);
- Hello, Grid's `Letters` (`examples/hello-grid/src/map.rs`);
- the box pusher's `Pieces`, in every tutorial step from 02 to 10. The
  steps are generated: the painter comes in with
  `site/tutorial-steps/patches/02-board.patch`, and 03 and 08 change it.

The two `Letters` set one letter in the tile's left cell, which is the
look `[letter, ' ']`; the box pusher too skips a `' '` glyph.

**The unit itself is copied too.** The template's `Piece` and Snake's are
an id and a position, with an `impl MapUnit` that gives them back and
writes the letter and the tile as the unit's text.

**So is an empty lights field.** `Looks::new` needs a `&Lighting`
(`crates/ui/src/grid/skin.rs`, line 273), so the tutorial's steps 02 to
10 (`crates/game/src/stages.rs`) and the grid template
(`stages/top_down_grid.rs`, lines 82-84 and 109) each keep a `lights:
Lighting` field that is only ever the default, and Snake makes one in its
draw (`examples/snake/src/screens.rs`, line 317). About 5 lines a copy,
about 50 in all (estimated).

Amended 2026-12-22 (audit): the grid template, Hello, Grid and the tutorial's source move too, not Snake and the last step alone; the look is a function in the skin, not a trait; a ready unit replaces the two-field `Piece`; and `Looks::unlit` removes the empty lights fields.

## Nick input

None.

## Scope

**In:**
- **The painter**, in `crates/ui/src/grid/`: `GlyphUnits` (name to taste;
  `grep -rnw` it in `tickets/open` first) holds the palette and the look, a
  function from the game's unit to its two glyphs and a colour's name
  (`fn(&U) -> ([char; 2], &'static str)`), and implements
  `UnitPainter<U>`. A `' '` glyph leaves the ground's cell as it is. It is
  a function and not a trait, so the scene stays plain data (rule 9) and a
  unit with fields of its own needs nothing more.
- **A ready unit**, beside `MapUnit` in `scene.rs`: `Unit<I>`, an id and a
  position, for an id that is `Copy`, `PartialEq` and `Debug`. Its text is
  the id's `Debug` and its tile (`Hero (3,6)`), so a scene says a name.
  The id tells units apart (`MapScene::unit`), so what changes about a
  unit never goes in it.
- **`Looks::unlit(palette, terrains)`**, in `crates/ui/src/grid/skin.rs`,
  for a game with no lights: it borrows a private `static NO_LIGHTS:
  Lighting = Lighting::new(BTreeMap::new())` (`Lighting::new` is const,
  `crates/assets/src/lighting.rs`, line 146). `Looks::new` stays, and its
  doc says a game with lights uses it. Move the tutorial's steps, the
  grid template and Snake onto it in the draw code this ticket already
  edits, and drop the fields and imports. Also change the template's
  module doc (`top_down_grid.rs`, line 15), `docs/templates.md` (line
  490), `docs/contract.md` (line 2689) and
  `skills/shuyi-stage-grid/SKILL.md` (line 209), which name the lights as
  part of a stage. Leave Hello, Grid's `lights`
  (`examples/hello-grid/src/loading.rs`, line 153): it shows the long
  form. If `tools/eval-lines.ron` exists by then, lower its box-pushing
  and Snake rows.
- **The four users:**
  - the grid template and Snake: `Unit` and `GlyphUnits`;
  - the box pusher: `GlyphUnits` over its own `Piece`, which keeps `home`
    (a box that changed its id on a target would be another unit). Edit
    step 02 and record it (`cargo xtask tutorial-steps --record 02`), then
    03 and 08, whose patches touch the painter, and make the steps again
    (`--write`);
  - Hello, Grid: `GlyphUnits` in place of `Letters`. Its `Piece` and its
    sprite painter `Tiles` stay.
- The three scene-text assertions that change with `Unit`'s text: the
  template's `@ (3,6)` (`crates/game/tests/stage.rs`), Snake's `►► (6,7)`
  (`tests/it/contract.rs`), and any recorded scene text in the book.
- **The pages that name `Pieces`:** the box pusher's `02-board.md`,
  `04-push.md`, `09-test.md` (its exercise edits the `'@'` there) and
  `10-ship.md`; and *The screen* in the `shuyi-stage-grid` skill.
- One worked `UnitPainter` stays in the docs of `grid/skin.rs`, for a game
  that needs more.
- `plans.golden`, which a template edit changes.
- Public types per ADR-0039.

**Out (do not do):**
- The sprite skin's unit pictures.
- Animated unit frames (2359, parked).
- The engine's own toy (`crates/ui/src/toy/grid.rs`).

**Either order with 2787:** if 2787 is done, move its arcade part's unit
painter onto it too; if not, nothing to do (2787 writes its part over what
the engine has then).

## Implementation steps

1. Write the painter, the unit and `Looks::unlit`, with a doc example of
   the first two.
2. Snapshot test: units painted through it match a hand-written painter's
   picture, a `' '` glyph included.
3. Move the template, Snake and Hello, Grid; bless `plans.golden`.
4. Move the tutorial through its source, and its pages and the skill.

## Acceptance criteria

- [ ] No hand-written painter that only looks up a unit's glyphs and
      colour is left in `templates/`, `examples/` or `site/tutorial/`:
      `impl UnitPainter` finds only Hello, Grid's `Tiles` there.
- [ ] Every frame snapshot of the four passes unchanged; only scene text
      changes, in the template and Snake.
- [ ] `cargo xtask tutorial-steps --check` passes.
- [ ] A new grid game has no `impl MapUnit`.
- [ ] No `lights` field is left in `site/tutorial/` or the grid template,
      and their snapshots pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot: as step 2.
- Unit: a colour name the palette lacks paints in the engine's text
  colour; `Unit`'s id, position and text.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
