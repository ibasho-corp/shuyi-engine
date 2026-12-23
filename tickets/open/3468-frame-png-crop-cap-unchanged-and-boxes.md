---
id: "3468"
title: "The session's frame_png crops, caps its size, says unchanged for an identical frame, and lists what is where: the frame's pictures and hit areas in picture pixels"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3468 — frame_png crops, caps, says unchanged, and lists what is where

## Context

The session's `frame_png` (`crates/cli/src/mcp/host.rs`, `frame_png_of`)
answers the whole frame as a PNG at `scale` 1 to 8, with its size and
top screen. Nothing smaller, nothing cheaper, nothing about what is in
it.

- **bevy_mcp_harness** crops (`crop`), caps the served size
  (`max_dimension`) while the full frame stays on disk, answers
  `unchanged: true` for a pixel-identical poll, and lists the visible
  entities in screenshot pixels (name, centre, box, depth), nearest
  first (`entities_on_screen`).
- **Bevy's `bevy_brp_extras`** crops a screenshot to a named entity or UI
  node. **Arcane's `capture_frame`** scales, crops and downscales to stay
  under a size.
- Shuyi records what the agent needs already: each frame item has its
  pixels (`Item::visible` in `crates/ui/src/frame/glyph_buffer.rs`; a
  `Sprite` names its `image`, an `ImageId` that is the image's name), and
  each hit area its widget and item (`Hit` in
  `crates/ui/src/frame/hit.rs`, ADR-0134). None reaches the answer.

An image costs an agent far more than text. This ticket lets it ask for
less, skip a picture it has seen, and read where things are without
looking.

Amended 2026-12-22 (audit): a sheet too large to build is refused before
the game plays on.

## Nick input

None.

## Scope

**In:**
- **`crop`** on `FramePngInput`: a rectangle `{x, y, w, h}` in console
  pixels, clipped to the frame (an empty result is `SH0001`), applied
  before the scale. **Either order with 3446:** if 3446 is done, use its
  `frame_png::Crop`; if not, add `Crop` (`parse` for `x,y,w,h`, `apply`
  on an `Image`) in `crates/cli/src/frame_png.rs`, and 3446 uses it (its
  clause says so).
- **`crop_to`**: crop to a hit area's widget (`{"widget": 0}`, the union
  of that widget's hits) or, **either order with 3473:** if 3473 is
  done, to a thing (`{"thing": "hero"}`); if not, nothing to do (3473
  adds it). **Either order with 3416:** if 3416 is done and sources are
  recorded, to a source's file and pointer (`{"source": {"file": …,
  "pointer": …}}`); if not, nothing to do (3416 is told below). `margin`
  (console pixels, 0 to 64, 4 by default) around it. One of `crop` and
  `crop_to`, else `SH0001`; a `crop_to` that names nothing on the frame
  is `SH0005`, naming what is there.
- **`max_side`**: the longest side of the served picture in pixels, 16
  to 4,096. The picture is scaled down to fit by whole-pixel box
  averaging when it is larger (never up); `scale` still applies first.
  The answer's `width` and `height` are the served picture's, and
  `scaled_by` says the factor as a fraction (`{"num": 1, "den": 3}`),
  so boxes (below) are in served pixels.
- **Either order with 4508:** if 4508 is done, add `crop` and `max_side`
  to its `PictureInput` too, so a `step`'s or `start`'s picture is cut as
  `frame_png`'s is; if not, nothing to do (4508 takes them).
- **A sheet that would be too large is refused before the game plays
  on.** `frame_png_of` (`crates/cli/src/mcp/host.rs`, about lines
  660-672) idles and paints every frame, keeps every picture, and only
  then calls `sheet::build`, which checks `MAX_SIDE` (16,384,
  `crates/cli/src/frame_png/sheet.rs`). Read from the code: with a 320 x
  180 frame, `scale: 8` and `count: 64` the sheet would be 8 x 2,562 + 2
  = 20,498 pixels wide, so the call always fails, after holding 64
  pictures of 14.7 MB (944 MB). The session has then moved 63 x `every`
  frames, and the error doesn't say so, so the next `expect` is refused
  with `SH0009`. After the first picture is painted, cropped and capped
  by `max_side`, work out the sheet's layout from its size and refuse
  before any `idle`.
- **`if_changed: true`**: the host keeps a 64-bit hash
  (`shuyi_assets::fnv::Hasher`) of the last picture it served with its
  `crop`, `crop_to`, `scale` and `max_side`; when this one's is the same,
  the answer has `unchanged: true` and no image. Without `if_changed`
  an image is always served.
- **`boxes: true`**: the answer gains `boxes`, in served picture pixels,
  top first (last painted first): each picture (`Item::Sprite`, its
  `image` name, `flip_x`), each painted picture (`Item::Painted`, its
  name in the frame's `PaintedTable` if it has one), each solid
  rectangle over the glyphs (`Item::Rect`, its role if it has one), and
  each hit area (`widget`, `item`, or `area` for the widget's box), each
  with `x`, `y`, `w`, `h` and its `layer` (`under`, `over`). Items wholly
  outside the crop are left out; those cut by it are clipped. At most
  256, and `boxes_dropped` counts the rest. Gizmos are left out (the
  debug view's, ADR-0085). **Either order with 3473:** if 3473 is
  done, the game's things are boxes too (`thing`, its name); if not,
  nothing to do (3473 adds them).
- **A Session method:** `fn frame_items(&self) -> Option<FrameItems>`,
  defaulted to `None`, on `contract::session::Session`; `Headless`
  answers it from the Harness's last frame (the `Game`'s `buffer()`,
  `crates/ui/src/game.rs`; step 1 reads how the Harness reaches it).
  `FrameItems` is `#[non_exhaustive]` with a constructor (ADR-0039,
  kind 3). A session without items answers `boxes: []` and a limit.
- **The CLI's `frame-png`** takes `--crop`, `--max-side` and `--boxes
  <file.json>` (writes the boxes beside the PNG), so a person and CI get
  the same.
- **Over the link:** `crop` and `max_side` work on the window's picture
  (the client crops); `crop_to`, `boxes` and `if_changed` are refused
  with a limit naming why (the link sends no items).
- **Either order with 3472:** if 3472 is done, its `ClickHit` step names a
  hit area by the same `widget` and `item` that `boxes` answers: use one
  listing for both. If not, nothing to do (3472 uses `boxes`' listing
  when it lands).
- The schemas regenerated, `docs/contract.md`'s `frame_png` row, the
  `shuyi-test` skill (look at less: `crop_to`, `max_side`, `boxes`).

**Out (do not do):**
- A sheet over time (`every`, `count`) with `crop_to` or `boxes`: refused
  with `SH0001` for now; a sheet takes `crop` and `max_side`.
- Depth sorting by anything but paint order.
- The accessibility tree (2322 does it).
- Items over the link (they would need a link request; 3474's split
  names it).

**Estimated size:** about 1,000 lines (code 450, tests 400, docs 150).

**Split:** past 1,000 lines, split off `boxes` and `crop_to` (steps 4–5)
into a ticket of their own.

## Implementation steps

1. Read `crates/cli/src/mcp/host.rs` (`frame_png_of`), `mcp.rs`
   (`FramePngInput`, `FramePngOutput`), `frame_png.rs`, `codec.rs`
   (`encode_png`), `contract/session.rs` (`Headless`, `with_picture`),
   `crates/ui/src/frame/glyph_buffer.rs` (`Item`, `items`, `hits`),
   `frame/hit.rs`, and how a `Harness` reaches its game's buffer.
2. Add `Crop` (or use 3446's), `crop`, `max_side` and the downscale.
   Expose `sheet.rs`'s size check as a function of the cell's size, the
   count and the columns, call it in `frame_png_of` after the first
   picture, and in `build` too. Leave the rest of `build` alone: it takes
   the largest cell, so a later frame of another size must not be cut.
3. Add `if_changed` and the host's last hash.
4. Add `FrameItems`, `Session::frame_items` and `Headless`'s.
5. Add `boxes` and `crop_to`, mapping console pixels through the crop,
   the scale and `scaled_by`.
6. The CLI flags, the schemas, the docs and the skill.
7. Gates.

## Acceptance criteria

- [ ] On Hello, Grid's stage, `frame_png { boxes: true }` lists the hit
      areas of the open menu or the stage's sprites with boxes that lie
      inside the picture, and a box's pixels in the PNG are not the
      background colour (a test reads them back with `decode_png`).
- [ ] `crop_to: {widget: 0}` on the title menu answers a picture the
      size of the menu's hits plus the margin, scaled.
- [ ] `max_side: 64` on a 320×180 frame at scale 2 answers a picture
      whose longest side is 64 or less and `scaled_by` that says so.
- [ ] Two `frame_png { if_changed: true }` with no `step` between: the
      second answers `unchanged: true` and no image; after a `step` that
      moves something, an image again.
- [ ] A crop outside the frame is `SH0001`; a `crop_to` naming no widget
      is `SH0005` listing the widgets on the frame.
- [ ] `frame_png` with `count: 64, scale: 8` on a 320 x 180 session is
      `SH0001`, and the session's frame count is unchanged: a `step` with
      the last answer's `expect` still plays.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Crop` (inside, cut, outside, empty); the downscale (exact
  factors, odd sizes, never up); the box mapping through crop, scale and
  downscale.
- Integration: the criteria above in `crates/cli/tests/it/mcp.rs` and
  `examples/hello-grid/tests/it/contract.rs`.
- Snapshot: a boxes list of Hello, Grid's title (insta, JSON).

## Completion notes
