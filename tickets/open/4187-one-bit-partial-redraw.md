---
id: "4187"
title: "The one-bit partial redraw is right after a language change, and a frame that changed all over is drawn as one region, not fifteen"
type: bug
milestone: "Engine: Playdate"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4187 — The one-bit partial redraw, right and cheap

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

`shuyi_ui::frame::onebit::render_changed` (`crates/ui/src/frame/onebit.rs:486`)
is how the Playdate draws every frame after the first
(`crates/playdate/src/display.rs:279`). It marks the 8 × 16 pixel tiles
where the old and the new frame differ and draws only those. Two faults,
both in this one function and its helpers. Found by the audit of
2026-12-22 by reading the code; nothing was run on a device.

**1. A wrong picture: old glyph shapes stay after a language change.**
A wide glyph's shape depends on the buffer's `widths().wide_font()`:
`Font::cell_rows` (`onebit.rs:224-241`) looks it up in that set first, so
one Han character may have a Japanese and a Chinese shape.
`render_changed` draws the whole screen only when the spec, the veil or
the shake changed (`:494`), and otherwise compares cells and items. When
the player switches from a pack with `wide_font: "ja"` to one with
`"zh-Hans"`, `Game::redraw` sets the new widths
(`crates/ui/src/game.rs:1218`), the buffers differ (`CellWidths` is part
of their equality), `render_changed` runs, and a cell that holds the same
character in the same colours is not marked. It keeps the old shape, and
`Screen::draw` then records the new buffer as shown, so no later frame
repairs it until that cell changes. The reach is narrow: a one-bit game
whose atlas has two or more wide sets, and only characters that keep
their cell and colours over the switch (a language list in the options).

The tests miss it: `a_wide_glyph_draws_from_the_set_its_language_names_first`
(`onebit/tests.rs:260`) calls only `render`, and the property tests' `Edit`
(`onebit/speed_tests.rs:507`) never changes the widths, the veil or the
shake.

**2. Work done many times over when much of the screen changed.**
`Tiles::regions` (`:591`) joins marked tiles along a row, never down the
rows, and `render_changed` runs the whole `draw` once a region
(`:544-551`). When everything changed (a map scrolled, a screen opened)
that is at least 15 regions. Counted from the code, for each region:

- `draw_layers` walks all the frame's items three times (the `Under`
  items, the `Over` items, the flipping rectangles), so 45 walks where a
  plain `render` makes 3, and a rectangle's shade is looked up again in
  each;
- a sprite that crosses tile rows is set up again in each row;
- the cells of rows above and below are visited for their edges.
  `Reach::span` (`:779`) also starts one cell too early: a cell reaches
  pixel `lo` only when its start plus `reach` is past `lo`. With 16 pixel
  rows and a reach of 17, region row `r` visits rows `r-2` to `r+1`,
  though row `r-2` ends above it: 4 rows of lookups for each row drawn.

So a frame that changed all over costs more through `render_changed` than
through `render`, on the slowest target the engine has. How much more in
time is not measured. 3056 (done) made the sprites themselves fast; it
did not look at the regions.

## Nick input

None.

## Scope

**In:**
- `render_changed` draws the whole frame when
  `old.widths().wide_font() != new.widths().wide_font()`, beside the spec,
  the veil and the shake. Only the wide font, not the whole `CellWidths`:
  the rest decides what is printed, which the cells already show. The doc
  comment says so.
- `Tiles::regions` joins a run with the same run in the rows below it, so
  a screen marked all over is one region.
- A bound on the number of regions for a jagged change (a scrolled glyph
  map leaves some cells equal, so its runs differ from row to row): past
  `MOST_REGIONS` (*Tunable*, set by step 1's counts), draw the one
  rectangle round every marked tile. Drawing an unmarked tile again gives
  the same pixels, so this is always right.
- `Reach::span` starts at the first cell that can touch the clip:
  `(lo - origin - reach).div_euclid(size) + 1`, not below 0.

**Out (do not do):**
- Half-size backdrops (3290 does them).
- The copy of changed rows in `crates/playdate/src/display.rs`.
- Any change to what `render` draws, or to a public signature.

**Either order with 3394:** if 3394 is done, state the heaviest `playdate`
frame of each bench scenario before and after in the PR; if not, state the
counts of step 1 alone.

## Implementation steps

1. **Baseline first.** In `onebit/speed_tests.rs`, let `Counted` count
   `shape` too. Draw a 50 × 15 frame of 20 rectangles in `Layer::Over`
   whose every cell changed: today `shape` is asked 15 × 2 × 20 = 600
   times (each region asks once in `draw_items` and once for the flips).
   Then play Hello, Grid's scenarios
   (`examples/hello-grid/bench/*.bench.ron`) on its Playdate console and
   the toy's field scrolling, and print the regions of each changed frame.
   Write both down in the PR. If no real frame has more than a few regions,
   leave `MOST_REGIONS` out and say so.
2. The wide font check, and its tests (below), seen failing first.
3. `Tiles::regions`: work on the copied rows. Take a run of row `r`; while
   the next row has exactly that run (the same tiles, and neither
   neighbour marked), clear it there and grow `y1`. No allocation; the walk
   is over 15 rows of 64 bits, so it always ends.
4. `MOST_REGIONS`, if step 1 asked for it: count first, then draw the
   regions or the bounding rectangle.
5. `Reach::span`. Three starts in `a_cell_reaches_its_glyph_and_a_pixel_more`
   (`speed_tests.rs:917-919`) move by one, and its comment is wrong today
   (cell 1 covers pixels 15 to 28, not 30): `1..4` becomes `2..4`, `1..3`
   becomes `2..3`, `8..50` becomes `9..50`. In
   `tiles_gather_into_runs_along_their_rows` (`:719`) the first two regions
   become one, `clip(0, 0, 24, 32)`. Check each by hand against the rule
   above, never by pasting the new output.
6. A hand-run timing (`#[ignore = "a measurement, run by hand"]`, as
   `glyph_buffer/cut_tests/timing_tests.rs`) of `render_changed` against
   `render` on a frame that changed all over.

## Acceptance criteria

- [ ] From each wide set to each other one and to none, `render_changed`
      equals `render` for a cell whose character and colours stay the same.
- [ ] A frame that changed all over is one region, and `shape` is asked at
      most 2 × 20 = 40 times for step 1's frame (600 before). The test
      stays as the guard of the speed.
- [ ] The regions together cover exactly the marked tiles and don't
      overlap (a property over random marks), unless the bounding rectangle
      is drawn.
- [ ] The PR states the timing of step 6: `render_changed` on a frame that
      changed all over takes at most 1.2 times `render`.
- [ ] The property tests `redrawing_what_changed_gives_the_full_render`
      (with and without roles) have edits that change the language, the
      veil and the shake, each of low weight, since each forces a whole
      draw. They are the guard of fault 1 (`AGENTS.md` rule 14): every
      input the renderer reads has an edit.
- [ ] The completion notes have a `Guard:` line naming those tests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-ui`'s and `shuyi-playdate`'s clippy and tests pass locally.

## Tests required

- Unit: the language change over an atlas with two wide sets (extend the
  test at `onebit/tests.rs:260` through `render_changed`); one region for a
  full screen; the span's starts.
- Property: `render_changed` equals `render` with the three new edits
  (`test_font` in `speed_tests.rs` gets a second wide set with another
  shape for `田`); the regions' cover.
- Integration: `crates/playdate`'s driver tests pass unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
