---
id: "3277"
title: "Floating text for every game: a damage number or a word that rises from a cell or a point and fades over a few frames, drawn from the time alone, shortened under reduced motion"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] A text pushed at step 10 lasting 30 steps is at its start at step 10,
      `rise` pixels up at step 40, and gone at step 41.
- [ ] The same steps give the same frame on every platform (golden scene).
- [ ] In Hello, Grid, a foe that trips has a floating word over its tile,
      read from the scene, and it is gone when its time is up.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: positions at the ends and the middle; the drop.
- Snapshot: the scene with two texts at once.

## Completion notes
