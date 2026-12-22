---
id: "4158"
title: "A screen or a buffer drawn later covers what is below it, whatever the sort keys"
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

# 4158 — A screen or a buffer drawn later covers what is below it

## Context

Sort keys (3282, ADR-0245) order the items of a frame by band: ground,
units, UI. The audit of 2026-12-21 found that they order too much. This
was read in the code and not seen on a screen.

**1. A stage's cursor shows through a menu.** `Game::redraw`
(`crates/ui/src/game.rs`) draws the whole stack of screens into one buffer
and puts its items in order once. So a key beats the stack. The grid kit
draws its cursor, its sprite UI and its threat tints at `SortKey::UI`
(`crates/ui/src/grid/glyph/cursor.rs:69`, `grid/sprite.rs:195`,
`grid/threat.rs:382`). A menu's panel has the lowest key
(`Overlay::new` in `crates/ui/src/widgets/menu/text.rs:139`, and
`TextStyle` has no field for one). A text menu opened over a grid stage
is therefore painted under the stage's cursor.

**2. A buffer must be sealed by hand.** `blit`
(`crates/ui/src/frame/glyph_buffer.rs:1895-1950`) and `set_backdrop`
(1138) read another buffer's `items()`, which is right only after
`seal()`. In a debug build a forgotten call panics. In a release build
the items come in the order they were added. The book tells the reader to
remember it (`site/content/learn/book/frame-and-skins.md:128-147`).

**3. `blit` forgets the hit areas.** It copies cells and items but not
the other buffer's hit areas, and its docs don't say so. A widget drawn
into a buffer of its own and copied over can be seen but not clicked, and
what it covers still can be.

## Nick input

None.

## Scope

**In:**
- **The stack comes first.** An item of a screen is drawn over every item
  of the screens below it. Sort keys order items within one screen. The
  mark is the engine's own, set by `Game::redraw` between screens, and a
  game never sets it.
- **An unsealed buffer is right.** `set_backdrop` and `blit` draw the
  other buffer in its draw order with no call by the game. `items()`,
  `overlays()`, `sprites()`, `painted_sprites()` and `gizmos()` answer in
  draw order, or are given another honest name, without a panic. How is
  this ticket's to choose: 4120 made the order cheap (ADR-0242), and
  that stays.
- **`blit` brings the hit areas,** moved and clipped as the cells are, and
  takes away those it covers.
- **The rule, written once:** ADR-0245 and the book's *What is drawn in
  front* say "a later screen covers an earlier one, then the key, then the
  order of the calls". The sentence about calling `seal()` goes.
- A `Behaviour:` line.
- **Either order with 4122** (a smaller `Item`): if 4122 is done, the mark
  must not make an item bigger (its size test holds it). If not, keep the
  mark out of `Item` where that is as simple, for example as the place in
  the list where each screen starts.

**Out (do not do):**
- World layers and cameras (1120), which add their own order inside a
  screen.
- A frame inside a frame (3264).
- New bands, or changing which band the grid kit uses.
- A sort key on `TextStyle`.

**Estimated size:** about 450 lines (code 170, tests 220, docs 60).

## Implementation steps

1. Write the failing test: the grid template's stage with a cursor and
   threat tints, and a text menu opened over it.
2. Give the order its first part, the screen, and sort within it.
3. Make `blit` and `set_backdrop` right for an unsealed buffer, and carry
   the hit areas.
4. Run the frame benches 4120 used. The numbers go in the notes.

## Acceptance criteria

- [ ] With a text menu over a grid stage, no item of the stage is drawn
      above the menu's panel, in color and in one bit.
- [ ] **Guard:** a property test draws two screens with random items and
      keys, and every item of the upper one comes after every item of the
      lower one.
- [ ] `set_backdrop` and `blit` of an unsealed buffer give the same pixels
      as of a sealed one, in debug and in release. No accessor panics.
- [ ] A button blitted from another buffer can be clicked where it shows.
      One under it can't. A part cut off by the edge can't be clicked.
- [ ] A frame costs no more than 2% more instructions in the frame
      benches, or the notes say why.
- [ ] No page tells a game to call `seal()`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the order over two and three screens. `blit` against a
  reference that adds the items one by one.
- Unit: hit areas through `blit` (moved, clipped, covering).
- Scenario: the menu over the grid stage, by the scene's items.

## Completion notes

*(Filled in by the session that completes the ticket.)*
