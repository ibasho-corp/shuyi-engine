---
id: "3483"
title: "Frame lint: text hidden under a picture, interface pictures and text cut by the frame's edge, and text too faint on its background, found on any frame and on every screen 2353's walk reaches"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3483 — Frame lint

## Context

VibeGame runs a vision model (`vibegame vlm`) to check collider
positions, sprite scale, anchors and UI placement. A vision model in
CI costs money, and Nick ruled on 2026-11-28 that the engine runs no
service and pays for no runs on its users' behalf (`docs/decisions.md`). Much of what it
catches is deterministic in Shuyi, because the frame is data
(`GlyphBuffer`: cells with `fg`/`bg`, `items()` with `clip`, `dest`
and `layer`; `pixel_bounds()`). No check reads it for layout faults
today:
- 2353 (open) finds cut text and text not from a key, by the
  pseudo-language;
- `check --target` checks fit and text height per target.

What the buffer says, and doesn't (`crates/ui/src/frame/glyph_buffer.rs`):
- A sprite's `opacity` is its own multiplier, and "a pixel is as
  see-through as the image has it" (`Paint`'s docs). The buffer holds only
  the image's id, so it can't tell whether a unit or a cursor over a glyph
  hides it. The painter that holds the decoded pictures can.
- In a scrolling map the tiles at the edge and every unit walking off pass
  the frame's edge. That is no fault.
- Proportional text isn't in the cells. `add_text` draws each glyph as a
  sprite tagged `text: Some(TextRunId)`, and `texts()` holds the run: its
  words, `rect`, style and `cut` (`glyph_buffer/runs.rs`).

Amended 2026-12-22 (audit): the lint asks what a picture covers, reads
proportional text, and leaves a map's own edge tiles and units alone.

## Nick input

None.

## Scope

**In:**
- `shuyi_ui::frame::lint` (`crates/ui/src/frame/lint.rs`):
  `lint(buffer: &GlyphBuffer, solid: &dyn Fn(&Item, PxRect) -> bool) ->
  Vec<FrameProblem>`. `FrameProblem` is `#[non_exhaustive]` (ADR-0039):
  later lints add kinds to it. `solid` says whether a sprite's or a painted
  picture's own pixels are all opaque over that rectangle. **Text** is
  both a run of non-space glyphs in the cells and each of `texts()`.
  - `Hidden { x, y, text }`: neighbouring glyphs in the cells each wholly
    under an item drawn after them, or a proportional run's `rect` so: an
    `Over` item for text in the cells, a later one in draw order for a
    proportional run. An item hides only inside its `visible()`, with
    opacity 255, `Blend::Alpha`, for a sprite `Masking::Free` and no
    `text` tag of its own, and, for a picture, where `solid` says so.
    Gizmos never hide.
  - `Cut { what, edge }`: a proportional run whose `rect` passes the
    frame's `pixel_bounds()`, or a sprite in the interface's sort band
    (`SortKey::UI` and up) whose `dest` does. Anything in a lower band,
    the map's tiles and units, isn't reported.
  - `Faint { x, y, text, ratio }`: text whose contrast is below 3:1
    (WCAG's large-text floor) against what is behind it, computed in
    integers from a 256-entry table of linear values, the same on every
    target. A proportional run is judged by `style.color`, and passes if
    it reaches 3:1 against its background, its outline or its shadow.
    Only one plain colour is a background: the cell's `bg`, a solid
    rectangle, or the clear colour. Text over a picture, and a run with
    no colour of its own, isn't judged.
- **The pictures:** `raster::Painter` (`crates/ui/src/frame/raster.rs`)
  answers `solid` from its images and the buffer's painted pictures. A
  session has no way to its frame's buffer today, so `Session` gains a
  method that lints the frame, defaulted, which `Headless` answers;
  `BasicTools` gives it the painter it paints with. Without a painter only
  solid rectangles hide text.
- `run` and MCP `step` answer `frame_problems` when asked (`lint: true`,
  `--lint`). `frame-png --lint` prints them. The answer's limits say what
  wasn't looked at: pictures when there was no painter, text over a
  picture, a backdrop's own scene, and an interface picture drawn with
  the default sort key, which is the ground's band.
- **Either order with 2353:** if 2353 is done, `walk_text` also runs
  `lint` at each stop, and `TextProblem` gains a `Frame(FrameProblem)`
  case; if not, 2353 adds it when it lands.
- **From 3475 (done):** a `play.ron` scenario's expectations are
  `shuyi_cli::expect::Expect` (`crates/cli/src/expect.rs`), judged by
  `verify` on the `run` answer: add `NoFrameProblems` there, so a
  scenario may `expect: [NoFrameProblems]`.
- `skills/shuyi-screen` and `skills/shuyi-test`, and the book.

**Out (do not do):**
- A vision model (Q2).
- Colour-blind simulation (parked accessibility, 2322 family).

## Implementation steps

1. Read `glyph_buffer.rs` (`Item`, `Layer`, `pixel_bounds`, `Cell`),
   `glyph_buffer/runs.rs`, `glyph_buffer/sort.rs`, `raster.rs`
   (`Painter`), and `snapshot.rs` (how see-through cells are shown).
2. Write `lint.rs` with tests on hand-built buffers.
3. The painter's `solid`, and the session's method.
4. Add `--lint` to `run`, `step` and `frame-png`; schemas.

## Acceptance criteria

- [ ] A label under a sprite whose picture is solid there is `Hidden`; at
      opacity 128, or under a picture that is see-through there, it is not.
- [ ] A proportional line under a later solid rectangle is `Hidden`. Its
      own glyphs, outline and shadow never hide it.
- [ ] A map scrolled by half a tile, with a unit half off the frame, gives
      no `Cut`. An interface sprite half off the frame does.
- [ ] Grey `#777777` on `#666666` is `Faint` (ratio about 1.28), in the
      cells and as a proportional line; white on black is not.
- [ ] The screens of Hello, Grid, Snake and Trails give no problems, or
      each one they give is a real fault, fixed here or ticketed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each problem kind; the contrast table against known pairs.
- Integration: `run --lint` on Hello, Grid, Snake and Trails.

## Completion notes
