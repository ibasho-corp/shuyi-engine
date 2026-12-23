---
id: "4067"
title: "shuyi compare --reference: a frame of the game against a reference picture, a score per region and a picture of where they differ, for an agent matching a look"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/clip.rs", "crates/ui/src/frame/raster.rs", "crates/cli/src/mcp/outputs.rs", "docs/contract.md"]
---

# 4067 — shuyi compare --reference: a frame against a reference picture

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 16) found that Talos Engine gives its agent `view.compare`,
`material.compare` and `asset.fidelity`: a view of the game checked
against a reference image
(`https://docs.talosengine.ai/latest/api/tools/index.html`).

Shuyi has frame pictures in tests (snapshots, `frame_png`) and
`compare`, which plays one replay twice with one RON field changed and
writes the two clips side by side (`docs/contract.md` §compare). An
agent asked to make a screen look like a mock-up, or like it did before
a change, has no tool that says how far the frame is from the picture
and where.

The engine compares two pictures already: `shuyi_ui::frame::raster`'s
`compare` (`crates/ui/src/frame/raster.rs:606`), which `shuyi-app`'s
capture uses. Its `Comparison` has the count of pixels past a
`Tolerance`, the worst difference, the first such pixel and a picture of
the differences. What it lacks is a score per region.

Amended 2026-12-22 (audit): it builds on `raster::compare`, not
`diff.rs` (which patches JSON), and says how regions rank and what a
tolerance does.

## Nick input

None.

## Scope

**In:**
- `shuyi compare --reference <png> [steps] [--frame N] [--grid C,R]
  [--tolerance T] [--out <png>]`: plays the steps (as `clip` does), takes
  the frame at `--frame` (the last by default), and compares it with the
  reference picture.
- A pixel differs when a colour channel differs by more than
  `--tolerance` (0 to 255). It is 0 unless given, set explicitly, since
  `Tolerance::default()` is 2. Alpha is ignored, as `raster::compare`
  ignores it; a reference with a see-through pixel gets a limit saying so.
- The reference is scaled to the frame's size by nearest neighbour when
  the sizes are whole multiples; another size is refused (`SH0001`),
  never blurred.
- Answers: `same` (every pixel's colour equal, whatever the tolerance),
  `differing_pixels`, a score per region of a `--grid` (4×4 by default):
  the share of pixels that differ and the mean difference in each channel
  over the whole region, as integers per mille.
- The regions are ranked worst first: by the share, then by the mean
  difference summed over the channels, then by place. So a mock-up whose
  colours are all a little off still ranks its worst region first.
- `--out` writes a picture: the frame, the reference and
  `Comparison::diff` side by side.
- The MCP tool `compare` takes `reference` and returns the side-by-side
  picture as an image. `path_fields` (`crates/cli/src/mcp/outputs.rs`)
  classes `reference` as read and `out` as written.
- Everything integer, so the same frame and picture give the same
  answer on every target.

**Out (do not do):**
- Perceptual or learned similarity scores.
- Comparing 3D materials or meshes.
- Changing what `compare` does without `--reference`.

## Implementation steps

1. Read `crates/cli/src/contract/clip.rs` (`compare`, `side_by_side`) for
   how the pictures are made, and `raster::compare`, `Comparison` and
   `Tolerance`.
2. Add the `--reference` path: play, take the frame, load the PNG
   (`shuyi_cli::codec::decode_png`), scale it.
3. The per-region scores, in a function beside `raster::compare` that
   shares its test of one pixel (no second pixel comparison), and the
   ranking.
4. The side-by-side picture, with `side_by_side`.
5. Input, output (`#[non_exhaustive]` answer type with a constructor,
   ADR-0039), text form, MCP.
6. `docs/contract.md`'s `compare` section.

## Acceptance criteria

- [ ] A frame against a PNG of itself answers `same: true`.
- [ ] A reference with one changed 8×8 block ranks that block's region
  first, with the exact count of differing pixels.
- [ ] A reference with every pixel 3 levels brighter and one 8×8 block
  changed fully ranks that block's region first, at `--tolerance 0` and at
  `--tolerance 3`; at 3 only the block's pixels are counted.
- [ ] A reference at twice the frame's size compares as equal when it
  is the frame doubled; a size not a whole multiple is refused with
  `SH0001`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the scores over small hand-made pictures.
- Integration: `compare --reference` on an example game.

## Completion notes
