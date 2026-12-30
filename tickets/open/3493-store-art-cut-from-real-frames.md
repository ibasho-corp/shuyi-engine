---
id: "3493"
title: "Store art cut from real frames: cargo shuyi store-art makes Steam capsules and itch covers from approved frame-png shots and the game's own logo, never inventing a pixel, and adds them to the reveal kit"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3493 — Store art cut from real frames

## Context

A game going on a store page needs about ten images at fixed sizes.
Competitors and our own pieces:

- **Wanaka**'s publish step makes a cover automatically (`github.com/Belendali/wanaka-game-cover-skill`). It takes an editor-scene shot, a gameplay shot and an "intent brief" from the chat, and an image model makes a 2:1 cover. Its rule is "transform, don't invent": the cover shows nothing that isn't in the game.
- **Shuyi** has `frame_png` (shots, sheets, APNG and GIF; 2514, 2589, 2811, 2813) and the reveal kit (2816, done). The kit's `Capture { what, original, encodes, args }` (`crates/cli/src/reveal/kit.rs`) holds approved captures and "each platform's re-encode", and its manifest is hashed.
- A game already names its pictures: `shuyi.ron`'s `shots` part maps a name to `frame-png` arguments (`Config::shots`, `Shot { args }` in `crates/cli/src/project.rs`), and `frame_png::kept` makes them and checks them.
- Nothing makes the store sizes. 3321 (Steam publishing) uploads builds, not images. 2864 makes the engine's own itch page by hand.

This ticket keeps Wanaka's rule with no model at all. Every output pixel is
a pixel of an approved shot or of the game's own logo, cropped and scaled
by whole numbers.

Amended 2026-12-22 (audit): the scale is the smallest whole number that covers a size, not the largest; `store_art` uses the existing `shots`; a crop that keeps little of a shot warns.

## Nick input

None.

## Scope

**In:**
- **`store_art` in `shuyi.ron`** (a new part of `Config` in `crates/cli/src/project.rs`, `deny_unknown_fields`):
  - `logo: Option<String>`: a PNG with clear pixels, the game's own;
  - `shots`: a map from the name of a shot of the `shots` part to `(focus: Option<(u32, u32)>)`, the point a crop keeps in view (the shot's middle without one). A name `shots` lacks is an error naming the shots there are. The arguments stay in `shots`, in one place.
- **`cargo shuyi store-art [--sizes steam,itch] [--out <dir>] [--kit <reveal dir>]`** (`crates/cli/src/store_art.rs`):
  - makes each shot from its arguments (`frame_png::kept::shot_options`) at `--scale 1`, so the scale below is the only one;
  - for each size, scales a shot by the smallest whole number that covers the size in both directions (nearest neighbour, 1 or more), picks the shot that then keeps the most of its frame, crops round its focus, and lays the logo over it, scaled by a whole number to at most 60 % of the width, centred, or in a corner for wide sizes;
  - **warns** when a size keeps less than half of the shot's width or height, naming the size, the shot and both shares. Nothing scales below 1, so a frame larger than a size is only cropped;
  - writes one PNG per size and `store-art.ron`: for each output, its source shot, its scale, its crop rectangle, the share kept and the logo's place;
  - with `--kit`, adds each output to the reveal kit as an `encode` of its capture, so `reveal verify` covers it.
- **The sizes** are a table in code. Check each on the day against Steam's and itch.io's docs and note the date beside the table:
  - Steam: header capsule 920 × 430, small capsule 462 × 174, main capsule 1232 × 706, vertical capsule 748 × 896, library capsule 600 × 900, library hero 3840 × 1240, library logo 1280 × 720 (logo only, clear), page background 1438 × 810;
  - itch.io: cover 630 × 500, and screenshots at the shot's own size.
- **No invention**, enforced. A test walks every output pixel back to its source pixel through `store-art.ron`'s crop and scale: a shot's pixel, the logo's, or, only where the logo is clear, the shot's pixel under it.
- An MCP op `store_art` whose answer has a contact sheet of every output, as an image block.

**Out (do not do):**
- Drawing text: a title is the game's logo picture. Text drawn from the font atlas is 3887, which follows this ticket (2580, done, made `glyph_tiles::stamp_glyphs` public).
- Uploading to a store (3321, 3322, 3323; 2864's steps).
- Any image model. Trailers and GIFs (frame-png already makes GIFs).
- Scaling a shot down by a fraction: it would mix pixels.

**Estimated size:** about 1,000 lines (code 500, tests 350, docs 150).

**Split:** past 900 lines, split off `--kit` and the MCP op into a new ticket.

## Implementation steps

1. Read `crates/cli/src/frame_png.rs`, `frame_png/kept.rs` and `frame_png/sheet.rs`, `reveal/kit.rs` (`prepare`, `Capture`, `Kept`), `project.rs` (`Config`, `Shot`), `codec.rs`, and 2864.
2. `StoreArt` in `Config`; `store_art.rs`: the shots, the scale, the crop choice and its warning, the logo, `store-art.ron`.
3. `--kit`: encodes added and the manifest's hashes updated through the kit's own code.
4. The op and its sheet.
5. Docs: `skills/shuyi-ship/SKILL.md` *Store art*, the book's shipping chapter, `docs/contract.md`.

## Acceptance criteria

- [ ] For a fixture game with two shots and a logo, every Steam and itch size is written at exactly its size.
- [ ] The provenance test maps every output pixel to a source pixel; a changed pixel in an output fails it.
- [ ] A shot 320 × 180 at the 920 × 430 header uses a scale of 3 and a crop that keeps `focus` inside.
- [ ] A shot 1280 × 720 at the 462 × 174 small capsule uses a scale of 1 and warns that it keeps 36 % of the width and 24 % of the height.
- [ ] A `store_art` shot that `shots` doesn't name is refused by name.
- [ ] With `--kit`, `cargo shuyi reveal verify` passes, and fails after one output byte changes.
- [ ] Running twice gives byte-equal files.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: crop choice, whole-number scale, the shares kept, logo placement per size class.
- Property: provenance (every pixel traced); determinism.
- Snapshot / integration: the fixture game end to end; `reveal verify` with the kit.

## Completion notes
