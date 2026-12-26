---
id: "2565"
title: "frame-png reads grey PNG files: one PNG decoder for the tools, and one grey formula"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2565 — `frame-png` reads grey PNG files: one PNG decoder, and one grey formula

## Context

Found by an analysis of the engine for areas that do the same job twice
(2026-10-27). Two small copies, one of them with a bug:

- **Two PNG decoders that both promise RGBA8:**
  - `shuyi_assets::bitmap::convert::png_pixels`
    (`crates/assets/src/bitmap/convert.rs`, the `png` feature): turns
    every kind of PNG (palette, grey, grey with alpha, RGB, 16 bits a
    channel) into four bytes a pixel by hand. The image table reads
    pictures with it (`crates/assets/src/image.rs`), and so do some of
    the tools (`corners`, the bake's contact sheet).
  - `shuyi_cli::codec::decode_png` (`crates/cli/src/codec.rs`): asks the
    `png` crate for `EXPAND | ALPHA | STRIP_16` and trusts the result to
    be RGBA. It isn't for grey pictures: in `png` 0.18 those
    transformations turn `Grayscale` and `GrayscaleAlpha` into
    `GrayscaleAlpha`, two bytes a pixel (`png::Reader::output_color_type`).
    `frame-png` decodes every sprite's image with it
    (`frame_png::decode_image`, `crates/cli/src/frame_png.rs`), and the
    raster that paints it reads four bytes a pixel
    (`shuyi_ui::frame::raster::Image::texel`, from 2332, indexes
    `rgba[i..i + 4]`), so a grey PNG in a game's
    bundle is painted from the wrong bytes, and `frame-png` panics with
    an index out of bounds once a sprite reads a pixel in the picture's
    lower half. `glyph-tiles` has the same bug, found again on
    2026-10-28: `glyph_tiles::render_files`
    (`crates/cli/src/glyph_tiles.rs`) decodes the font's `atlas.png`
    with `decode_png` and reads each pixel's cover at `* 4 + 3`, so a
    grey atlas (one drawn or re-saved by hand) gives the wrong cover,
    silently: a byte past the end reads as 0, with no panic.
    `frame_png/kept.rs` (a kept shot) and `app_info.rs` (the icon and its
    drawn sizes) decode with it too. The tests only decode PNG files the
    tools wrote themselves, which are RGBA.

  Both functions have the same signature and error type, and `shuyi-cli`
  already builds `shuyi-assets` with `png` (`crates/cli/Cargo.toml`). So
  one body can call the other, which fixes every caller at once.
  `decode_png` stays: it is public, in the prelude, and more than 15
  files call it, Hello, Grid's tests among them. The cost is two names
  for one job, one of them a one-line forward.
- **The Rec. 601 grey written three times in floats:**
  `0.299 r + 0.587 g + 0.114 b` in `Light::apply`
  (`crates/assets/src/lighting.rs`), in the one-bit converter's
  lightness (`crates/assets/src/bitmap/convert.rs`) and in
  `Rgb::dimmed` (`crates/ui/src/frame/color.rs`). Lights, dimmed units
  and one-bit pictures should agree on what grey a colour is.

Amended 2026-12-22 (audit): `decode_png` calls `png_pixels` instead of
being deleted, so no caller changes and nothing breaks.

## Nick input

None.

## Scope

**In:**
- The body of `codec::decode_png` becomes
  `shuyi_assets::bitmap::convert::png_pixels(bytes)`, and its doc says it
  reads any kind of PNG (palette, grey, with or without alpha, 16 bits a
  channel) as RGBA8. No caller, test or prelude line changes.
  `decode_apng` stays as it is: it reads back only the RGBA8 APNGs
  `encode_apng` writes.
- `shuyi_assets::palette::grey(rgb: [u8; 3]) -> f32`: the Rec. 601
  grey, 0 to 255, documented once. `Light::apply`, the converter and
  `Rgb::dimmed` call it. Their results don't change (same sum, same
  order of operations: check each test still passes unchanged).
- **For the game:** no API breaks; `palette::grey` is additive. A
  `Behaviour:` line: the tools read grey PNG files with the right
  pixels.

**Out (do not do):**
- Deleting `decode_png` or moving its callers onto `png_pixels`.
- `roles::luminance` (`crates/ui/src/frame/onebit/roles.rs`): an
  integer form on purpose, so a one-bit frame is the same bits on every
  platform (ADR-0026).
- The private `wrap` in `crates/app/src/lib.rs`, beside
  `shuyi_assets::text::word_wrap`: it wraps error text for the log,
  keeps blank lines and never cuts a long word (a file path stays
  whole), where `word_wrap` drops blank lines and cuts words for text
  boxes. Different jobs; leave both.
- Painting a picture's pixels differently in any other way.

## Implementation steps

1. Write the three tests of grey PNG files below, and see them fail.
2. Make `decode_png` call `png_pixels`, and update its doc.
3. Add `palette::grey` with its test; call it from `lighting.rs`,
   `bitmap/convert.rs` and `frame/color.rs`.
4. Run the gates.

## Acceptance criteria

- [ ] `decode_png` gives four bytes a pixel, the right ones, for a grey
      PNG and for a grey PNG with alpha (a test in `codec.rs`).
- [ ] `frame-png` paints a sprite from a grey PNG and from a grey PNG
      with alpha with the right pixels (a test that writes both kinds
      with the `png` crate, lays them in the test bundle, and compares
      the painted pixels with the source's).
- [ ] `glyph-tiles` draws the same tileset from a font atlas saved as
      grey with alpha as from the same atlas saved as RGBA (a test that
      writes the atlas both ways with the `png` crate and runs
      `render_files` on each).
- [ ] `grep -rn "png::Transformations" crates` finds only
      `crates/assets/src/bitmap/convert.rs`.
- [ ] `grep -rn "0\.299 \*" crates examples templates` finds only
      `palette::grey`.
- [ ] Every existing test of lights, dimmed colours, one-bit conversion
      and `frame-png` passes unchanged.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`shuyi-assets`): `grey` of black, white and pure red, green and
  blue.
- Unit (`shuyi-cli`): the grey pixels in `crates/cli/src/codec.rs`; the
  grey sprite in `crates/cli/src/frame_png/tests.rs`; the grey atlas in
  `crates/cli/src/glyph_tiles/tests.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
