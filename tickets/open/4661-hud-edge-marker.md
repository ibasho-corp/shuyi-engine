---
id: "4661"
title: "A HUD edge marker: an arrow at the frame's edge toward a point off screen, with its distance"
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

# 4661 — A HUD edge marker

## Context

Split off 4102, the HUD kit, by its size valve. The kit's elements are in
`crates/ui/src/widgets/hud.rs` and `hud/`: a state the screen keeps, a
`view` that is plain data and serializes, and that view's `Widget`, which
takes no input. `hud::paint` pins one to a `shuyi_ui::layout::Anchor`.

## Nick input

`None.`

## Scope

**In:**
- `EdgeMarker` in `crates/ui/src/widgets/hud/`: a point in the frame's
  pixels, which may lie off the frame, and an optional distance, a
  number the game gives (the kit knows no unit).
- Its view: the place on the frame's edge where the line from the
  frame's centre to the point crosses it, the nearest of eight
  directions, and the distance's text. Integer math alone. A point on
  the frame has no marker at the edge.
- Glyphs for the eight arrows that the template's font has, and a
  game's own picture for one through `HudIcon`.
- It places itself: `hud::paint` takes an anchor, so the marker has its
  own paint function that keeps an inset from the edge.
- **Either order with 1120:** if 1120 is done, the marker takes a world
  point through its `Camera` (a function from world pixels to frame
  pixels, tested at a zoom of 2); if not, 1120 adds it.
- Its type in `shuyi::prelude::hud`, its row in
  `skills/shuyi-screen/references/hud.md`, and its name in the book's
  *The engine's own screens and widgets*.

**Out (do not do):**
- A minimap. Keeping several markers from covering each other.

## Implementation steps

1. The view's integer geometry, with its tests.
2. The painter, in both looks, and the marker in the pictures of
   `crates/cli/tests/it/hud.rs`.
3. The prelude, the skill and the book.

## Acceptance criteria

- [ ] A point off each side and each corner gets the right arrow, whole inside the frame.
- [ ] A point on the frame has no marker at the edge.
- [ ] The view's values are in the scene.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the eight directions, a point on the edge, one at the centre.
- Property: for any point, the marker is whole inside the frame.
- Snapshot: the frame-png pictures in both looks.

## Completion notes

*(Filled in by the session that completes the ticket.)*
