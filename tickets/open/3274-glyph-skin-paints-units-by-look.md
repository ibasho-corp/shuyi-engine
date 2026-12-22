---
id: "3274"
title: "The glyph skin paints units by their look: a unit says its two glyphs and colour, and the engine's painter draws it"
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
(`crates/ui/src/grid/skin.rs`, line 295). Snake's `Glyphs` (23 code lines,
`examples/snake/src/screens.rs`) and the tutorial's `Pieces` (29,
`site/tutorial/10-ship/crates/game/src/board.rs`) are the same loop: for
each unit, its two glyphs and a palette colour's name, the colour looked
up with the engine's text colour as fallback, the tile's cell from
`glyph::cell_of`, the two cells set over the ground (the tutorial skips a
`' '` glyph). Only the look is the game's.

## Nick input

None.

## Scope

**In:**
- A trait in `crates/ui/src/grid/` for a unit that says its glyph look,
  for example `GlyphLook { fn glyph_look(&self) -> ([char; 2], &str); }`
  (name to taste; `grep -rnw` it in `tickets/open` first), and a painter
  (`LookedUnits`, holding the palette) with `impl<U: MapUnit + GlyphLook>
  UnitPainter<U>`. A `' '` glyph leaves the ground's cell as it is.
- `examples/snake` and the tutorial's last step moved onto it.
- Public types per ADR-0039.

**Out (do not do):**
- The sprite skin's unit pictures.
- Animated unit frames (2359, parked).

**Either order with 2787:** if 2787 is done, move its arcade part's unit
painter onto it too; if not, nothing to do (2787 writes its part over what
the engine has then).

## Implementation steps

1. Write the trait and the painter, with a doc example.
2. Snapshot test: units painted through it match a hand-written painter's
   picture, a `' '` glyph included.
3. Move snake and the tutorial onto it; the book's chapter on skins
   follows.

## Acceptance criteria

- [ ] No `impl UnitPainter` left in `examples/snake` or
      `site/tutorial/10-ship`.
- [ ] Their snapshots pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot: as step 2.
- Unit: a colour name the palette lacks paints in the engine's text
  colour.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
