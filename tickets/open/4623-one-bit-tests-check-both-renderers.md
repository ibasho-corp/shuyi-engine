---
id: "4623"
title: "Every one-bit pixel test checks the fast renderer and the reference, through one shared drawing helper"
type: infra
milestone: "Engine: Playdate"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4623 — Every one-bit pixel test checks the fast renderer and the reference, through one shared drawing helper

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

The one-bit renderer that draws on the Playdate exists twice on purpose:
`onebit::render` is the fast one, and `onebit::reference::render` the
plain one it is checked against. The random tests of `speed_tests.rs`
compare the two. The tests drawn by hand mostly don't:

- `crates/ui/src/frame/onebit/tests.rs:43` `draw_with`, and `draw` over it,
  run only the fast renderer. Most of the file's pictures go through them.
  Six places also run the reference, each with its own copy of the same
  lines (`:282`, `:830`, `:952`, `:1131`, `:1268`, `:1336`), and one runs
  the reference alone (`:1033`).
- `painted_tests.rs:34` has its own `draw`, which does run both.

So a hand-drawn picture, the one place that says what the pixels should
be, doesn't say that the reference draws it. If both renderers drift
together, only these pictures can tell, and they look at one.

The helpers are also written again in each file:

- `test_font` in `tests.rs:19` and `speed_tests.rs:23`. The second holds
  every glyph of the first with the same bits, and three more.
- `text`, pixels to text, in `tests.rs:56` and `painted_tests.rs:47`, the
  same code.
- `fast`, `slow`, `fast_with_roles` and `slow_with_roles`
  (`speed_tests.rs:550-649`), which differ only in the renderer and the
  pattern map.
- `"first differs at {:?}"` with `first_difference`, 14 times in
  `speed_tests.rs`.
- Four raster test files build a `Painter` by hand
  (`raster/tests.rs:21-64`, `blend_tests.rs:18`, `half_tests.rs:24`,
  `mask_tests.rs:27`), three of them with the same test card.
- `images()`, the table of two pictures, is the same in
  `glyph_buffer/sprite_tests.rs:25` and `cut_tests.rs:97`.

## Nick input

None.

## Scope

**In:**
- In `onebit/test_map.rs`, already shared by the three files: the larger
  `test_font`, `text`, `first_difference`, and
  `both(buf, &font, images, shades) -> Box<Frame>`. It renders with both
  renderers, panics with the first pixel that differs, and returns the
  frame. `draw(buf)` and `draw_with(buf, images)` call it with the test
  font and `test_map()`.
- Every hand-drawn picture and every fast-against-reference comparison of
  the three files goes through `both`.
- `raster/test_painter.rs` (`#[cfg(test)]`): one builder of a `Painter`
  from the atlas's glyphs, the images and the clear colour, and one maker
  of the test card with its table. The four files use it.
- `images()` once, in a `#[cfg(test)]` module of `glyph_buffer`.
- The expected pictures stay as they are.

**Out (do not do):**
- `speed_tests/timing.rs`, which times one renderer.
- Tests of `render_changed` compare a redraw with a full render: they
  keep that comparison, and only make their first frame with `both`.
- `roles/tests.rs`, whose maps and font are its own.
- Fixing the renderers. If a picture shows that the two differ, write a
  bug ticket with the picture (`write-ticket`), and let that one test
  name the renderer it draws with and the bug's id.
- The pointer and sound probes of `shuyi-ui`'s tests (4115).

About 150 test lines fewer, an estimate from the blocks listed above.

## Implementation steps

1. Move the larger `test_font`, `text` and `first_difference` to
   `test_map.rs`, and write `both`. In a proptest a panic fails and
   shrinks the case as `prop_assert!` does.
2. `tests.rs`: its fonts sit in cells the larger font now uses (cell 5 is
   `#`, cells 6 and 7 are `田`). So in `wide_font` put its own `田` at
   cell 8 and `い` at cell 10 (`atlas.wide.insert` replaces the entry),
   grow the bits to `12 * 16`, and write the rows at `8 * 16` and
   `9 * 16`. The `zh` set's `田` goes to cells 12 and 13, the bits to
   `14 * 16`. Change the two assertions that cut the bits: `..6 * 16`
   (`:256`) to `..9 * 16`, one half of `田`, and `..79` (`:754`) to one
   byte short of the whole.
3. Point `draw` and `draw_with` at `both`. Run the tests before anything
   else changes: each failure is a place where the renderers differ
   (*Out*).
4. Replace the copied blocks in `tests.rs`. A test with its own font or
   its own shades (`:217-223`, `:245`, `:269`, `:1017-1033`) calls `both`
   with them.
5. `speed_tests.rs`: `fast` and `slow` pairs become `both(&buf, &font,
   &TestImages, &map)`; `painted_tests.rs`: its `draw` calls `both` with
   the empty font.
6. The raster builder and `images()`. `half_tests.rs`'s atlas has `A` and
   no fallback glyph, and `mask_tests.rs` has two images of 1 × 1, so the
   builder takes the glyphs and the images; it assumes neither.
7. Break the reference by hand (skip one overlay), see the hand-drawn
   tests fail, and put it back.

## Acceptance criteria

- [ ] In the three files, `reference::render` is called only by `both`
      and by a test that names why.
- [ ] `rg -n "fn (test_font|text|first_difference)\(" crates/ui/src/frame/onebit`
      finds one of each.
- [ ] Every expected picture is unchanged: the diff touches no string of
      `#` and `.` and no snapshot.
- [ ] Guard: with an overlay skipped in `reference.rs`, tests of
      `onebit/tests.rs` fail that passed before this ticket (step 7; the
      notes name three).
- [ ] The notes say how many hand-drawn tests now check both renderers,
      what differed, and the lines removed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- The existing tests, through the shared helpers, with the same expected
  pixels.
- Unit: `both` names the first pixel that differs, through
  `first_difference` on two frames one bit apart.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
