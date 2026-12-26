---
id: "4165"
title: Cells of one background are painted as one rectangle a run, and filled and copied a row at a time
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4165 — Cells of one background are painted as one rectangle a run, and filled and copied a row at a time

## Context

Found by the audit of 2026-12-22, by four finders independently.

`Renderer::draw_layers` (`crates/app/src/render.rs:452-456`) calls
`draw_rectangle` once for every solid cell whose background isn't the
clear colour. Neighbouring cells of a panel, a bar or a menu share one
colour, but they are never joined. Each quad is 4 vertices of 40 bytes
and 6 indices, built on the CPU and uploaded every frame.

Fills are most of a frame. Research 3034
(`docs/research/3034-replacing-macroquad.md`, *What the engine draws*)
counted the first game's busiest frames on its 80 × 40 console:

| Frame | Quads | Of them fills |
| ----- | ----: | ------------: |
| battle-attack, public art | 3,366 | 3,000 (89 %) |
| dialogue-portrait, public art | 3,551 | 2,472 (70 %) |
| options-menu, public art | 2,200 | 1,620 (74 %) |
| battle-idle, bought art | 1,963 | 900 (46 %) |

At 3 to 8 runs a row, 3,000 fills on 40 rows would be 120 to 320
rectangles, and the first frame 486 to 686 quads instead of 3,366. **The
runs a row are a guess**: nobody counted them, so step 1 does. The gain is
CPU time and upload, not GPU time: 3034 says no GPU it looked at minds
the vertices. Its only timing (7,400 quads in 10 draw calls, 4.3 ms a
frame) is a whole frame interval on a fast laptop, so it gives an upper
bound of 0.58 µs a quad and no more.

The raster (`crates/ui/src/frame/raster.rs:299-303`) fills the same cells
one at a time, and each pixel through a blend (`fill_as`, `mix`).

The buffer's own side is slow in the same way.
`GlyphBuffer::for_each_in` (`crates/ui/src/frame/glyph_buffer.rs:1608`)
clips the rectangle, then still calls `get_mut` for each cell: two
`u16::try_from`, two comparisons and a bounds check. `fill_rect`, `blit`,
`dim` and `blend_bg` go through it, and every frame starts with a fill of
the whole buffer (`Game::redraw`, `crates/ui/src/game.rs:1222`). The cells
are one row-major slice. Estimated: 10 to 12 instructions saved a cell,
so 12,000 to 14,000 of Hello, Grid's 394,501 in its heaviest frame (3 %;
its console is 48 × 24).

## Nick input

None.

## Scope

**In:**
- `GlyphBuffer::fills(&self, skip: Option<Rgb>)`: an iterator of a cell
  rectangle one row high and its colour, one for each run of neighbouring
  solid cells with the same background. A see-through cell ends a run, and
  so does one in the colour `skip`. A new public method, additive.
- `Renderer::draw_layers` and `raster::Painter::draw_layers` paint from
  it: `skip` is the clear colour, or `None` over a backdrop, where the
  clear colour must hide the scene.
- `fill_rect`, `blit`, `dim`, `blend_bg` and `copy_cells`
  (`glyph_buffer/copy.rs:226`) work on row slices.
- `FontAtlasDef::bold_strikes` (`crates/assets/src/font.rs:272`) returns
  at once for a glyph that isn't bold. Today it searches the bold map
  first. That matters only for an atlas with a bold face.

**Out (do not do):**
- How the raster writes a rectangle's pixels, a row at a time or not
  (4186 does it).
- Joining equal runs of neighbouring rows: a follow-up if step 1's count
  shows it would halve the rectangles again.
- Glyphs in one mesh, and any change to how a glyph or an item is drawn.
- The styles store and `clear_styles` (3221), and the item cut's scan
  (4122 measures it).
- The wgpu renderer (3325). `fills` is plain data in `shuyi-ui`, so its
  painter can take it as it is.

**Either order with 4186** (the raster visits only the pixels that land,
and fills by rows): if 4186 is done, its skip of a background that misses
the picture is done for a run's rectangle; if not, nothing to do (4186 cuts
whatever rectangle it is given).

**Either order with 3341:** if 3341 is done, its listed frames keep their
counts (none draws a fill); add a `fills` frame to
`render_stress.rs`, every cell filled and each row in 4 colours, and lower
Hello, Grid's `draws` budget to the new count. If not, 3341 builds that
frame.

## Implementation steps

1. **Count first.** With a present hook or a test, count fills and runs
   on Hello, Grid's bench scenarios and on the toy's lobby and menus. If
   the worker has the game's checkout, count its battle and options frames
   too. Put the table in the notes. If the runs are more than half of the
   fills everywhere, stop after step 5 and say so.
2. Add a private `rows_mut(rect)` that clips once and yields each row's
   `&mut [Cell]`, and a read-only `rows()`.
3. Move `fill_rect` (`slice::fill`), `blit` and `copy_cells`
   (`copy_from_slice` from the matching clipped row), `dim` and `blend_bg`
   onto it. Keep `unpair_rect`, `mend_edges`, `clear_styles` and
   `cut_items` in their present order: they decide what happens at an edge.
4. Remove `for_each_in`, and move its one other user
   (`glyph_buffer/cut_tests/timing_tests.rs:21`).
5. `bold_strikes`: test `bold` before the lookup.
6. Write `fills`, then both painters. Compute both ends of a rectangle
   from the column's index (`first × cell_w`, `(last + 1) × cell_w`), never
   by adding widths up, so no seam opens at a fractional DPI.
7. Give the bench's instruction count of Hello, Grid before and after in
   the PR (`docs/targets/desktop.md` says how it is taken).

## Acceptance criteria

- [ ] For any buffer, `fills` covers exactly the cells today's loop draws,
      each once, in its colour, and no two rectangles side by side in a
      row have the same colour.
- [ ] An 80 × 40 console filled in one colour is 40 rectangles; one of
      clear cells is none. (The check that keeps the gain.)
- [ ] `fill_rect`, `blit`, `dim`, `blend_bg` and `copy_from` equal a
      cell-by-cell model for random rectangles, in and out of the buffer.
- [ ] No snapshot and no raster picture changes, and the render card
      matches the raster in the `render` and `web-render` jobs, at every
      scale it captures.
- [ ] Hello, Grid's instruction count falls, and the PR gives both
      numbers.
- [ ] The notes have step 1's counts and the quads before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `fills` against a cell-by-cell painter, with see-through
  cells, a `skip` colour and none; the row-slice operations against the
  model. `fill_rect_only_touches_rect`, `blit_only_touches_dest` and
  `a_continuation_never_lacks_its_first_half` pass unchanged.
- Snapshot: the raster's existing pictures, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
