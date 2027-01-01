---
id: "3277"
title: "Floating text for every game: a damage number or a word that rises from a cell or a point and fades over a few frames, drawn from the time alone, shortened under reduced motion"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 3277 — Floating text

## Context

Arcane ships floating damage numbers (`runtime/rendering/floatingtext.ts`,
`docs/research/2924-agentic-engines.md` (Part 1, Arcane) §1.6). Every tactics, RPG, roguelike and idle game shows
one. Shuyi's only planned one is inside the parked action-RPG HUD (2762). Its
tweens are drawn from the time alone (2109, done, `crates/core/src/ease`), so
floating text is a view over a start step, a place and a key.

Amended 2026-12-22 (audit): shown in Hello, Grid when the foe trips, with a test, and no longer "on a hit" in the grid template, whose rules have none.

## Nick input

None.

## Scope

**In:**
- `shuyi_ui::floating::FloatingTexts`: a list a screen keeps of `Floating {
  text: TextKey + args, at: Cell or pixel point, started: step, lasts: steps,
  rise: pixels, role: colour role }`; `push`, and `view(now)` answering frame
  text items with their offset from `shuyi_core::ease` (integer), dropping
  the finished ones;
- fading: with 2337's tints, the alpha steps down; without them (and on
  one-bit targets), the text blinks off in the last quarter;
- **From 2340 (done):** the player's `Settings::motion` at
  `Motion::Reduced` sets `rise` to 0 and keeps the time.
- **From 2337 (done):** fade by alpha.
- **Hello, Grid shows one** when the foe trips (`Event::Tripped`,
  `examples/hello-grid/src/rules.rs`): a word over the foe's tile, placed
  by the stage's `tile_px`, so it is right in both of its skins. The game
  has no hit or damage, and none is added.
- Scene data: each floating text is in the scene with its text and step.

**Out (do not do):** paths other than straight up; the ARPG HUD (2762); the
grid template, whose rules have no event for it but the catch that ends the
run (`Event::Caught`).

## Implementation steps

1. Read `crates/ui/src/frame.rs` text items, `crates/core/src/ease.rs`, 2340, 2337.
2. `crates/ui/src/floating.rs`; tests; Hello, Grid's use; docs and the
   `shuyi-animate` skill.

## Acceptance criteria

- [x] A text pushed at step 10 lasting 30 steps is at its start at step 10,
      `rise` pixels up at step 40, and gone at step 41.
- [x] The same steps give the same frame on every platform (golden scene).
- [x] In Hello, Grid, a foe that trips has a floating word over its tile,
      read from the scene, and it is gone when its time is up.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: positions at the ends and the middle; the drop.
- Snapshot: the scene with two texts at once.

## Completion notes

- **What shipped.** `shuyi_ui::floating`: `FloatingTexts`, `Floating` (a
  `Label`, a cell or a pixel and the start step; then `lasting`, `rising`
  and `colored`, else 60 steps, no rise and the highlight colour),
  `FloatingView` and `floating::paint`. A text is eased out (`Out(Quad)`)
  from the step alone.
- **Painted as glyphs**, moved off the cell grid to the pixel with each
  cell's `GlyphStyle`; no font or picture is needed. A sprite over the
  glyphs (a piece on the tile above, in Hello, Grid's tile look) still
  covers it.
- **Fading** is the glyphs' colour stepping toward the cell's background:
  whole, then two thirds from half way, a third in the last quarter. A
  one-bit screen blinks it in the last quarter instead.
- **Deviations.** `view(ctx, now)` reads the language, motion and screen
  from the context; `drop_finished(now)` forgets the finished ones, since
  `draw` holds the screen shared. The colour role is an `EngineColor`.
- **Hello, Grid** floats "Oops!" for 60 frames, 16 pixels, over a tripped
  foe's tile, and dumps it in the stage's scene (`floating`, left out when
  empty). The frames are a count the stage screen keeps; no rule reads it.
- Its golden rows "asset en.ron" and "fingerprint files" moved with the new
  English, and its golden session was remade.
- Golden scene: the `two_texts_at_once` snapshot in `crates/ui`.
- Not looked at in a real window: headless tests and snapshots cover it.
- Guides: none, this adds no direction, module or move.
- Book: none, the `floating` module's docs and `shuyi-animate` say how to
  use it; the Learn pages are at their size budget.
- Skills: `shuyi-animate` gets a *Floating text* bullet.
- Game: nothing to adopt, a game uses it when it wants it.

Breaking: hello-grid: tests/golden/hello-grid.ron "asset en.ron" and "fingerprint files": the example's English has the trip word; a game changes nothing.

Follow-ups: none
