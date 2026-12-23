---
id: "2417"
title: "Hit areas in any shape: a painted picture's opaque pixels or a polygon as a hit, so the pointer picks cut-out pictures and irregular regions, with the point inside the hit"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2417 — Hit areas in any shape

## Context

Painters record hit areas in the frame as they paint (ADR-0134,
`crates/ui/src/frame/hit.rs`), and `GlyphBuffer::hit_at` answers what
is under the pointer. Every hit is a rectangle. The Bevy coverage audit
of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game coverage*) found the
games this leaves out: board games with irregular territories (a
Risk-like map), hidden-object and point-and-click scenes, and card or
piece games with cut-out sprites, where a click on a transparent corner
must fall through to what lies behind. Bevy picks sprites by an alpha
threshold and reports the point hit
(`crates/bevy_sprite/src/picking_backend.rs`;
`examples/picking/sprite_picking.rs`, `custom_hit_data.rs`). Polygon
hotspots are planned only inside the detective ticket's own module
(2728).

The frame already holds what an opacity test needs for one of its two
picture kinds. `atlas::show` puts each atlas page's pixels in the
buffer's `PaintedTable`, a `PaintedSprite` carries its `picture`, `src`,
`dest` and `clip`, and `Painted::rgba_at` gives one pixel's alpha, so no
mask is built or stored. An `Item::Sprite` names an `ImageId`, whose
pixels are not in the buffer.

Amended 2026-12-22 (audit): opacity is read from the frame in place of
masks built at load, and sprites named by an `ImageId` move to a
follow-up.

## Nick input

None.

## Scope

**In:**
- A hit gains a shape: a rectangle (today's), a painted picture's opaque
  pixels, or a polygon.
  - **Opaque:** `hit_at` maps the point through the `PaintedSprite`'s
    `dest`, `src` and `clip` in integers, as the raster paints it, and
    reads `Painted::rgba_at`: an alpha of 128 or more is a hit. An
    `Indexed` picture is opaque everywhere, so only an `Rgba` one and a
    `OneBit` one with a mask can be missed through.
  - **Polygon:** 3 to 32 integer points (2728's hotspots record them),
    tested by crossing count in `i64` with a half-open rule per edge, as
    a rectangle is half-open, so a point on an edge two polygons share
    is in at most one.
- **One polygon test:** a public integer function over a slice of points
  in `shuyi-core`, with that rule (the rule of 2336's fill).
- **`Hit` stays `Copy`, `Eq`, `Hash` and small:** `PointerInput` keeps
  several copies of it each frame. The shapes and the polygons' points
  live in a side table of the buffer's `Hits`, and a `Hit` names its
  shape there by a small index.
- `GlyphBuffer::hit_painted(sprite, widget, item)` records an opaque hit
  as the skin paints a `PaintedSprite`, with
  `Hit::drawn_as(sprite.layer, sprite.sort)`, so a sorted picture's hit is
  on top as the picture is. The shape stays the look's own and views stay
  plain data.
- `hit_at` tests the rectangle first, then the pixel or the polygon; a
  miss falls through to the hit beneath.
- `Hit::inside(at)` gives the point in the hit's own pixels: `at` less
  its rectangle's corner, with no new field.
- New types follow ADR-0039; today's `Hit` constructors keep working.

**Out (do not do):**
- opaque hits on an `Item::Sprite`, a flipped one's among them: write a
  follow-up ticket (`write-ticket`) that first settles where an
  `ImageId`'s pixels come from; until then its hit is a rectangle or a
  polygon;
- hits on rotated sprites: 2335 rotates sprites, and its rotated hits
  are a follow-up of it;
- picking in 3D (3122, parked);
- 2728's hotspots, which are blocked by this ticket and record these
  hits.

## Implementation steps

1. Read ADR-0134, ADR-0196, `crates/ui/src/frame/hit.rs`, `painted.rs`,
   `atlas.rs` and `glyph_buffer.rs` (`Hits`, `add_hit`, `hit_at`).
2. Write the polygon test in `shuyi-core` with its property test.
3. Add the shapes and `hit_painted`; update `hit_at`.
4. Add `Hit::inside`.
5. Write the docs page: a map of irregular regions.
6. Write the follow-up ticket for `Item::Sprite`.

## Acceptance criteria

- [ ] A click on a transparent corner of a round painted picture misses
  it and hits the widget behind.
- [ ] A click inside a concave polygon's notch misses it.
- [ ] Of two sorted pictures that overlap, the one drawn in front is hit
  where it is opaque, and the one behind where it is clear, whichever hit
  was recorded last.
- [ ] A picture drawn at twice its size and clipped is tested at the
  source pixel the raster paints there.
- [ ] `Hit::inside` for a click at the picture's top-left pixel is
  (0, 0).
- [ ] `Hit` is still `Copy`, and grows by 8 bytes at most (a test on its
  size).
- [ ] Every existing hit test passes unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the opacity test on each `PaintedKind`, the crossing test,
  fall-through.
- Property: the polygon test against a brute-force pixel fill of the
  polygon by 2336's rule, or by a plain reference in the tests.
- Property: a point is in a rectangle exactly when it is in the same
  rectangle written as a 4-point polygon; for two polygons that share an
  edge, no point is in both; `PointerInput::clicked` needs both the press
  and the release inside the polygon.
- Snapshot / integration: a Harness run clicking a map of regions.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
