---
id: "4121"
title: "An outlined text run looks each glyph up once, not once a pass"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4121 — An outlined text run looks each glyph up once, not once a pass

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

## Open questions

- Q1 [fact] Does the engine have a font page's pixels when it loads the font, to build the
  outline page then? | default: no | settled by doc: crates/assets/src/font/table.rs:81
  (`FontTable::insert` reads only the `ImageTable`'s sizes); 4128 makes it at tool time
- Q2 [fact] Can a page be dilated in place, each glyph's outline its rect grown by one? |
  default: no | settled by doc: crates/cli/src/text_font.rs:202 (glyphs one pixel apart from
  `(0, 0)`); 4128 lays them out two apart
- Q3 [technical] (needs Q1, Q2) Land the outline page here, or split it off? | default: split
  | settled by agent: the ticket's `Split:` line; the outline page is 4128
- Q4 [technical] Where does the timed loop run? | default: an integration test | settled by
  agent: crates/ui/tests/it/text_speed.rs, as a unit test's build checks each sprite's place
  over every item (completion notes)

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

- [ ] ~~**Guard:** a pixel-equality test: the raster reference of today's
      8-pass draw equals the dilated draw, over property-generated binary
      glyph masks, colours and clips.~~ (not done: moved to 4128)
- [ ] ~~**Guard:** an outlined run on a binary-alpha font adds exactly 3
      sprites a glyph; on a font with partial alpha, 10.~~ (not done: moved to 4128)
- [x] Every snapshot is unchanged.
- [x] `add_text` for the 434-character outlined paragraph, before and
      after each step, is in the completion notes (a timed test loop,
      median of 100).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: dilated equals 8-pass on binary masks; fixed cases for a
  1-pixel glyph, a glyph touching its cell's edge, and a clip through the
  outline.
- Unit: binary-alpha detection; the sprite counts.

## Completion notes

Split at the ticket's `Split:` line: this PR is steps 1-2; steps 3-6, the
outline page, are 4128, which says what this ticket found about them
(Q1, Q2).

- `add_text_in` (`crates/ui/src/frame/glyph_buffer/runs.rs`) resolves
  each placed glyph's page and source rectangle once, into one vector
  the passes read: `face.font.get` and the page lookup run once a glyph,
  not once a glyph a pass (10 times for an outlined, shadowed run). Its
  sprites, their order and the run's record are as before.
- The measure: `crates/ui/tests/it/text_speed.rs`, ignored, run by hand
  (`cargo test -p shuyi-ui --release --test it text_speed -- --ignored
  --nocapture`): 434 characters, outlined, shadowed, wrapped at 200
  pixels, median of 100 adds. Two release builds, before and after, run
  alternately 8 times each on Nick's PC: before 72.4-87.8 us (6 of 8
  between 75.3 and 77.7), after 64.0-68.0 us (6 of 8 between 65.9 and
  67.6), about 13% less. The finder's 363-396 us was another build or
  machine; this ticket measured both sides here.
- Deviation: the timed loop is an integration test, not a unit test. A
  unit test's build checks the sort tails over every item at each
  `place` (`#[cfg(test)]` in `GlyphBuffer::place`), which made the same
  loop take 35 ms. No ticket: the check is test-only, and is what keeps
  the tails honest.

Follow-ups: 4128
Coordinated: 4119 (4119 owns runs.rs's hand-written Clone for TextRun and Runs and lands first; this ticket changes only add_text_in and adds no field to them)
Coordinated: 4120 (both under glyph_buffer/; this ticket touches only add_text_in in runs.rs, not sort.rs or place)
Book: none, no public item changed: the run's sprites and record are as before.
Skills: none, no schema, template, format or problem code changed.
No break.
