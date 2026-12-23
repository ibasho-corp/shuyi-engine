---
id: "4189"
title: "A plain range tint gets stronger as its percent rises, a tile about to change gets no outline in either skin, and a slab casts no shadow on itself"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4189 — Three faults in how a range shows

## Context

`RangeShow` (`crates/ui/src/grid/ranges.rs`) says how a grid skin shows a
move or an attack range: a tint, and maybe a wave, an outline and relief.
The audit of 2026-12-22 found three faults by reading; none was run.

1. **Asked for a stronger tint, it gives a weaker one.** `is_tint`
   (`:168`) compares the whole struct, `strength_percent` included, and
   `blend` (`:195`) picks `OVERLAY_BLEND` (0.75) only when it holds. So
   `RangeShow::TINT.with_strength(110)` falls to `SHOWN_BLEND` (0.6):

   | Percent | Strength today | By the field's doc |
   | ------- | -------------- | ------------------ |
   | 100 | 0.75 | 0.75 |
   | 110 | 0.66 | 0.825 |
   | 125 | 0.75 | 0.9375 |
   | 150 | 0.90 | 1 (capped) |

   The doc of the field says "in percent of the look's own strength". 3243
   (done) added it, and its test uses only a spreading, outlined look, so
   it never met the plain one.

2. **The two skins disagree on a tile about to change.**
   `TileView::becomes` promises that the tile "reads as terrain, not as a
   target" (`grid/scene.rs:208`). The sprite skin's ground skips the
   overlays for such a tile (`grid/sprite/ground.rs:321`). The glyph skin
   adds the outline, the raised edges and the shadow whatever `becomes`
   says and then draws only the cells again
   (`grid/glyph/style.rs:241-259`), so the outline stays on it. The
   sprite skin without terrain tiles draws through the same code.

3. **A slab's shadow falls on the slab.** The shadow below a tile is as
   wide as the tile and pushed right by `depth` (`ranges.rs:287`). With
   (0,0), (1,0) and (1,1) in a range and (0,1) out of it, 16-pixel tiles
   and a line of 1, the shadow of (0,0) covers x 2 to 18, y 16 to 18: 2 × 2
   dark pixels on (1,1). The shadow to the right does the same when (0,1)
   and (1,1) are in and (1,0) is out. A diamond's edge has one at each
   step. Minor: in the sprite skin the neighbour's wash is painted later
   and partly covers it.

## Nick input

None.

## Scope

**In:**
- `blend` gives `OVERLAY_BLEND` to every look with no spread, wave, outline
  or relief, whatever its `strength_percent`. `is_tint` keeps meaning
  "exactly `TINT`", as its doc says; `blend` stops using it.
- `RangeShow::overlays` returns nothing for a tile whose `becomes` is set,
  and the guard in `ground.rs` goes: one rule, in one place, for both
  skins. A neighbour's outline toward such a tile stays as it is today
  (none, since both are in a range).
- Each of the two shadows is shorter by `depth` when the tile at
  (dx + 1, dy + 1) is in a range: it is the only tile either can reach
  into.
- No public signature changes.

**Out (do not do):**
- The tint of a tile whose `becomes` names a terrain the game lacks: the
  glyph skin keeps it, as its test pins.
- `RangeLook::Fill` (one-bit fills), which draws no overlay.
- New looks, and the constants marked *Tunable*.

**Either order with 3203:** if 3203 is done, its range outline skips a tile
about to change too, by the same rule; if not, nothing to do (3203 does it).

## Implementation steps

1. Write the three failing tests (below).
2. `blend`: a private `fn is_flat(&self) -> bool` over the four fields.
3. `overlays`: return early on `scene.tile_at(at.0, at.1)` with `becomes`;
   take the guard out of `Ground::paint_tints`.
4. The shadows: read `none(1, 1)` and shorten both rectangles.
5. Look at a frame of the toy's reach with the slab look before and after,
   and put both in the PR.

## Acceptance criteria

- [ ] `TINT.with_strength(p)` is `0.75 × p / 100`, at most 1, at 50, 100,
      110, 125 and 150.
- [ ] For every look (each wave, each relief, spread and outline on and
      off), a tile's strength never falls as the percent rises (property).
- [ ] A tile with `becomes` set has no overlay in the glyph skin, in the
      sprite skin with tiles, and in it without.
- [ ] No shadow rectangle meets a tile that is in a range, for any scene
      (property, over `any_scene`).
- [ ] The looks with a wave, a spread, an outline or relief keep their
      strengths: the existing strength tests pass unchanged. Any snapshot
      that moves moves only by fault 2 or 3, and the PR names it.
- [ ] The completion notes have a `Guard:` line naming the two properties,
      and a `Behaviour:` line: a plain tint above 100% is stronger than it
      was (one at 150% goes from 0.9 to 1; 120 keeps the old look), and a
      slab's edge loses its dark notches. The worker searches the game for
      `with_strength` and `Relief::Slab` and says what it finds.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit (`grid/ranges/tests.rs`): the strengths; the shadow of an L of three
  tiles, below and to the right; a becoming tile's overlays. In
  `grid/glyph/style/tests.rs` and `grid/sprite/ground.rs`: a becoming tile
  under an outlined look.
- Property: the two above, beside
  `a_strength_is_a_fraction_and_the_overlays_lie_inside_the_clip`, which
  gains the percent.

## Completion notes

*(Filled in by the session that completes the ticket.)*
