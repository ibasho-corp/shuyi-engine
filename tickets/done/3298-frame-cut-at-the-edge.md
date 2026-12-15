---
id: "3298"
title: "A framed panel partly off the buffer is cut at its edge, not squeezed onto it"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
tier: 0
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3298 — A framed panel partly off the buffer is cut at its edge

## Context

1. The game ticket:
   [game#0885](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/0885-portraits-crossing-the-opening-are-cut-at-the-screens-edge.md).
   The game's opening slides framed portraits across the screen, partly
   off it as they come and go; each frame showed whole but squeezed into
   the part on screen, "like they are in frame for longer than they
   should be".
2. The job: a framed window sliding off the screen is cut by the
   screen's edge, as anything sliding off a screen is.
3. No friction review: a bug.
4. The generic shape: `GlyphBuffer::panel_border` fits a picture frame
   to the buffer whenever the panel touches it at all, a rule meant for
   a still panel at the edge whose `outset` would poke past it. A panel
   whose own cells go past the buffer gets its frame squeezed, corners
   and all, into the part on the buffer. The fit should apply only when
   the panel's own pixels lie wholly in the buffer; otherwise the frame
   is laid at its full size and cut by the buffer
   (`nine_slice_sprites`'s clip).
5. Another game: a farming game's shop window easing in from the side,
   or a platformer's sign card sliding off the screen.

`title_plate` and `nine_slice` don't fit themselves to the buffer: they
are already cut, so only `panel_border` changes.

## Nick input

None. Nick gave his OK for this engine change on 2026-12-15 (game 0885).

## Scope

**In:**
- `panel_border`: fit the widened frame to the buffer only when the
  panel's own pixel rectangle lies wholly inside it; otherwise lay it
  at its full size, cut by the buffer.
- Its doc comment says so.

**Out (do not do):**
- `title_plate`, `nine_slice` (already cut).
- Any API change.

## Implementation steps

1. In `crates/ui/src/frame/draw.rs`'s `panel_border`, replace the
   `on_screen` test (`outer` touches the buffer) with `outer` wholly in
   the buffer.
2. A test in `crates/ui/src/frame/draw/tests.rs`: a panel half past the
   right edge keeps its left corners where they'd be and has no right
   corner on the buffer.

## Acceptance criteria

- [x] A panel half past the buffer's right edge: its left corners where
      a whole frame's would be, no right corner on the buffer.
- [x] A still panel at the buffer's edge keeps its corners whole (the
      existing `a_frame_at_the_buffers_edge_keeps_its_corners_inside_it`).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a panel past the edge is cut; a panel at the edge keeps its
  corners (existing).

## Completion notes

`panel_border` now fits the widened frame to the buffer only when the
panel's own pixels lie wholly inside it (`outer.intersect(&bounds) ==
Some(outer)`); a panel partly off the buffer lays its frame at full size
and `nine_slice_sprites` cuts it. New test
`a_panel_half_past_the_edge_is_cut_not_squeezed`; the edge test
`a_frame_at_the_buffers_edge_keeps_its_corners_inside_it` and
`a_panel_off_the_buffer_keeps_its_frame_where_it_is` still pass.

- Book: `site/content/learn/book/frame-and-skins.md` says how a frame
  meets the buffer's edge.
- Skills: none, no schema, template, format or problem code changed.
- Guides: none, no new direction, module or move.
- Breaking: none, no API change.
- Guard: `a_panel_half_past_the_edge_is_cut_not_squeezed` fails on the old
  rule (checked), and game#0885's test of the sliding portraits.
- Game: game#0885 moves the pin and adds its test of the sliding portraits.
- Follow-ups: none.
