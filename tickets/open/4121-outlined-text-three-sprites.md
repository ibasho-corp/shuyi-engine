---
id: "4121"
title: "An outlined text run draws 3 sprites a glyph, not 10, and looks each glyph up once"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4121 — An outlined text run draws 3 sprites a glyph, not 10, and looks each glyph up once

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`crates/ui/src/frame/glyph_buffer/runs.rs`: `add_text_in` (`:138`) builds
`passes` with the 8 offsets of `AROUND` (`:51`, `:156`) plus the shadow
and the glyph, so an outlined glyph is 10 sprite items. It calls
`face.font.get` once per pass per glyph, lays the text out again every
frame, and copies it (`text.to_owned()`).

The finder measured `add_text` for a 434-character outlined paragraph at
363-396 us, and every painter draws 10 quads a glyph.

A mask dilated by one pixel equals the 8 shifted tinted copies only for
binary-alpha glyphs (pixel fonts). A font with partial alpha would differ
where the copies overlap, so such a font keeps the 8 passes.

## Nick input

None.

## Scope

**In:**
1. Each glyph's page and source rectangle are resolved once, before the
   passes (a small first PR).
2. An outline page per font page: the glyph mask dilated by one pixel,
   built at load, or by the `text-font` tool at tool time. An outlined
   run on a binary-alpha font adds shadow + outline + glyph: 3 sprites a
   glyph. A font with any partial alpha keeps the 8 passes.

**Out (do not do):**
- Changing how an outline looks on a pixel font.
- Caching layouts across frames.

**Estimated size:** about 1,200 lines (code 650, tests 450, docs 100).

**Split:** past 900 lines, split off steps 3-6 (the outline page) into a
new ticket; steps 1-2 land first as their own PR.

## Implementation steps

1. `runs.rs`: resolve `(page, src)` per glyph into a small reused buffer
   before the passes; the passes read it.
2. Measure and land (first PR).
3. `crates/ui/src/text` (or wherever the font's pages are built): detect
   binary alpha per page; build an outline page by dilating the mask by
   one pixel (8-neighbourhood) for binary pages.
4. The font holds `outline: Option<PageId>` per page; `add_text_in` uses
   it for an outlined run when present.
5. `text-font` (the tool) can bake the outline page into the font's
   files, so the load does no work.
6. The raster painter and the app's painter draw the outline page like
   any page.

## Acceptance criteria

- [ ] **Guard:** a pixel-equality test: the raster reference of today's
      8-pass draw equals the dilated draw, over property-generated binary
      glyph masks, colours and clips.
- [ ] **Guard:** an outlined run on a binary-alpha font adds exactly 3
      sprites a glyph; on a font with partial alpha, 10.
- [ ] Every snapshot is unchanged.
- [ ] `add_text` for the 434-character outlined paragraph, before and
      after each step, is in the completion notes (a timed test loop,
      median of 100).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: dilated equals 8-pass on binary masks; fixed cases for a
  1-pixel glyph, a glyph touching its cell's edge, and a clip through the
  outline.
- Unit: binary-alpha detection; the sprite counts.

## Completion notes

*(Filled in by the session that completes the ticket.)*
