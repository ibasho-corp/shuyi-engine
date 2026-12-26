---
id: "3282"
title: "Draw order in the frame: sprites and overlays carry a sort key (z, y, order), and every painter draws each layer by it"
type: feature
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3282 — Draw order in the frame: sort keys on sprites and overlays

## Context

Nick, 2026-12-01 (`docs/decisions.md`, *what 1.0 is for*), asked
whether cameras, scrolling worlds and draw order join the first
release:

> "I think scrolling and zooming can be later, but Z-ordering should be
> mvp"

and asked whether 1.0 should leave room for cameras:

> "I would rather not account for them just so we have something to
> ship and we can break it later"

So 1120 is split. This ticket is its draw order, for 1.0. 1120 keeps
cameras, parallax, world pixels and viewports, at tier 2, and builds
its world layers on this ticket's sort key. Nothing here prepares the
frame for a camera: when cameras come, they may break the frame's API
(a breaking release, which Nick allows).

Today a frame's items (`crates/ui/src/frame/glyph_buffer.rs`) sit in
two layers, `Layer::Under` and `Layer::Over`, and are drawn in the
order a screen added them. A screen that wants "what is lower on screen
in front" (units and trees on a map, a party walking past a wall,
an isometric map's tiles) must add its items already sorted, and two
pieces of code that add items to the same layer can't agree on an
order. Every other 2D engine sorts: Godot's `z_index` and Y-sort,
Bevy's `Transform` z, Unity's sorting layer and order in layer.

3250 (the grid kit's piece painter) draws pieces by their feet's row by
adding them in that order. It does not need this ticket and does not
wait for it.

## Nick input

None. The decision above is the input.

## Scope

**In:**
- A `SortKey` in `shuyi_ui::frame`: `z` (a coarse band, such as ground,
  units, effects), then `y` (the console pixel row of the item's foot),
  then `order` (a tie-break the screen sets). Integers only. It follows
  ADR-0039 and ADR-0151 (a constructor that takes no two neighbouring
  numbers of the same type unnamed; `tools/constructors.ron` lists it).
- `Sprite` and `Overlay` carry a `sort: SortKey`. `Sprite::new` and
  `Overlay::new` keep their arguments and give the default key, so no
  game changes a line.
- A helper that sets `y` from a sprite's foot: the bottom row of
  `base` when it has one, else of `dest`.
- Every painter draws each layer's items by sort key, **stable**:
  items with equal keys keep the order they were added in. So a frame
  whose items all have the default key draws exactly as today. The
  painters are the raster (`shuyi_ui::frame::raster`, which `frame-png`
  uses), the renderer in `shuyi-app`, and any other painter of
  `GlyphBuffer` items the code has when the ticket starts. All of them
  call one sorting function, so they can't disagree.
- The sort runs once per frame, not once per painter.
- Snapshots: an item's line shows its sort key only when it isn't the
  default. So no snapshot in this repository or the game's changes.
- Whatever cuts and clips items (cells replacing items, `base`) keeps
  working on sorted items. Sorting changes only the order of drawing.
- **What is clicked is what is drawn on top.** `GlyphBuffer::hit_at`
  today picks the hit area registered last. Where a hit area belongs
  to a sorted item, it follows the item's draw order, so two items that
  overlap, added A then B but drawn B under A, give A's hit.

**Out (do not do):**
- cameras, scrolling, zoom between whole steps, parallax, world pixels
  and viewports: 1120, tier 2;
- leaving room in the frame for cameras (Nick, 2026-12-01): none;
- sorting across `Under` and `Over`. A layer stays a hard band: the
  key sorts inside one;
- sorting gizmos and the cells themselves: gizmos stay on top, cells
  stay between the two layers;
- the grid kit's piece painter and its clip mask (3250).

**Estimated size:** about 650 lines (code 200, tests 300, docs 150).

## Implementation steps

1. Add `SortKey`, the field on `Sprite` and `Overlay`, the helper, and
   their docs.
2. Write the one stable sort, and call it from every painter.
3. Add the sort key to snapshot lines, only when it isn't the default.
4. A test scene: twenty sprites added in a scrambled order, with keys
   from their feet, drawn by the raster and in `shuyi-app`; its snapshot
   and `frame-png` picture checked in.
5. Teach it in the book's chapter on the frame, and in the skill pack
   where it teaches sprites.

## Acceptance criteria

- [x] Sprites added in any order draw lower-on-screen in front when
      their keys come from their feet: the test scene's snapshot and
      `frame-png` picture match the checked-in files.
- [x] A frame whose items all have the default key draws exactly as
      before: no checked-in snapshot or picture changes.
- [x] `frame-png` and the window draw the same pixels: the test scene
      goes on the render card (`shuyi_ui::frame::raster::card`, 2392),
      and 2018's `render` CI job passes.
- [x] No break of the public API: CI's `api` job finds none.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the order of `z`, then `y`, then `order`; the foot helper with
  and without `base`; equal keys keep the order they were added in;
  `hit_at` over two overlapping items picks the one drawn on top.
- Property: for any list of items, the sort is a stable permutation,
  and the painters draw the same sequence.
- Snapshot: the test scene, and an unchanged older scene.

## Completion notes

What was done:

- `SortKey { z, y, order }` in `shuyi_ui::frame` (`frame/glyph_buffer/sort.rs`),
  a plain value (ADR-0039 kind 1) with `DEFAULT`, `band(z)`, `with_y`,
  `with_order` and `is_default`. `Sprite` and `Overlay` carry `sort`;
  `Sprite::new` and `Overlay::new` keep their arguments and give the
  default key. `Sprite::foot` (the bottom row of `base`, else of `dest`),
  `Sprite::sorted_by_foot`, and `with_sort` on both. `Item::sort` gives an
  item's key (the default for a painted picture, `None` for a gizmo).
- The frame keeps its items in draw order: every way an item comes in
  (`add_overlay`, `add_sprite`, `add_painted`, `add_gizmo`, `blit`) goes
  through one function, `sort::draw_position`, a stable insertion by key
  inside the item's layer, gizmos over the rest of `Over`. Cutting keeps a
  cut item's parts in its place. ADR-0196 records it.
- Hits: `Hit` gets `drawn: Option<(Layer, SortKey)>` and `Hit::drawn_as`;
  `GlyphBuffer::add_hit` places an item's hit as its item is drawn
  (`sort::hit_position`), so `hit_at` picks the item drawn on top. A hit of
  no item stays over everything recorded before it.
- Snapshot lines end with ` sort=z,y,order` only for a key not the default:
  no checked-in snapshot changed but the render card's, which gained the
  scene (hello-grid's, the toy's and all of `shuyi-ui`'s pass unchanged).
- The test scene: twenty sprites on the render card (`raster::card`,
  `sorted`), added in a scrambled order and keyed by their feet, some by a
  `base`, two in band 1. CI's `render` job holds the window to the raster
  over it, and `crates/cli/tests/it/draw_order.rs` checks in its
  `frame-png` picture (`it__draw_order__draw_order.snap.png`).
- Tests: `glyph_buffer/sort_tests.rs` (the key's order, the foot with and
  without a base, equal keys, layers apart, gizmos on top, `blit`,
  cutting, the hit on top, a hit of no item; properties: items are kept as
  a stable sort of what was added, and the raster draws keyed items added
  in any order as the same items added sorted), and a card test.
- Docs: the book's *What is drawn in front* (`frame-and-skins.md`), the
  `shuyi-screen` skill's sprites section, `tools/exhaustive.ron` (`SortKey`
  plain).

Deviations:

- Step 2 planned one stable sort called by every painter. The frame keeps
  its items sorted as they are added instead (ADR-0196 §2): the one
  function is `draw_position`, the painters (raster, `shuyi-app`'s
  renderer, the one-bit renderer and its reference) still draw `items()`
  in order and so draw one sequence by construction, and nothing sorts per
  frame or per painter. `items()`, the snapshot and the one-bit renderer's
  diff all read the draw order.
- `tools/constructors.ron` doesn't list `SortKey`: it is a plain value
  with named fields and one-number constructors, so nothing breaks
  ADR-0151's rule.
- Painted pictures (and so atlas sprites) keep the default key: the scope
  named sprites and rectangles. 3289 gives them a key.

Follow-ups: 3289

No break: `Sprite`, `Overlay` and `Hit` are `#[non_exhaustive]`, so a new
field breaks no game; `SortKey` is new. Searched the game
(`gh search code --repo ibasho-corp/visions-of-shuyi 'add_gizmo'`: none;
`'Sprite {'`: no literal of the engine's `Sprite`, which the game can't
build by literal).

Behaviour: shuyi-ui: a debug-view gizmo stays over an `Over` item added after it (it was drawn under one)
Behaviour: shuyi-ui: `GlyphBuffer::items()`, `sprites()`, `overlays()` and a snapshot's overlays section list an item with a key not the default where it is drawn, not where it was added

Book: `site/content/learn/book/frame-and-skins.md`, *What is drawn in front*.

Skills: `skills/shuyi-screen/SKILL.md`, *Sprites or a painted picture*.

Nick input: none.

Coordinated: 3287 (#831 shares `snapshot.rs`, the render card and the frame chapter; #822 lands first, #831 merges main after)
