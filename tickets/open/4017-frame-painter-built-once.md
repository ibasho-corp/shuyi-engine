---
id: "4017"
title: "The frame painter is built once per game, and tool-time PNG files encode at a fast level"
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

# 4017 — The frame painter is built once per game, and tool-time PNG files encode at a fast level

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

Each picture a tool paints decodes the game's images again:

- `crates/cli/src/basic.rs:351`: `BasicTools::picture` calls
  `Painter::new` per call.
- `crates/cli/src/frame_png.rs:786`: builds `raster::Painter::new` after
  decoding the font atlas and every `ImageTable` image.
- `crates/cli/src/codec.rs:15`: `encode_png` at `Compression::High`, for
  pictures an agent reads once over MCP.

So an N-frame clip decodes every image N times, and `frame_png` takes
2.0-5.3 ms to encode a picture where a fast level takes 0.2-0.9 ms (the
finder's measurement, 5-10x).

The game's own tools call `Painter::new` (visions-of-shuyi
`crates/tools/src/game_tools.rs`), so its signature stays.

**Either order with 3808:** if 3808 is done, the cache is keyed on the
formats its new `Painter` constructor takes, too; if not, 3808 adds the
formats to this ticket's cache key when it changes the constructor.

## Nick input

None.

## Scope

**In:**
- `BasicTools` and the headless tools keep one decoded `Painter`, keyed
  by the image table's and the bundle's revision; a reload that changes
  an image (ADR-0071's `change_file`) rebuilds it.
- `clip`, `compare` and the sheet tools share one painter per run.
- `encode_png_fast` in `codec.rs`: indexed colour when at most 256
  colours, `Compression::Fast` otherwise. MCP answers and tool pictures
  use it; files written to disk keep `High`.

**Out (do not do):**
- Changing `Painter::new`'s signature.
- Clip and GIF/APNG encoding: 4016.

## Implementation steps

1. `basic.rs`: a `painter: Option<(u64, Painter)>` (the revision as a number) field; `picture`
   builds it when missing or stale.
2. `frame_png.rs`: take a `&Painter` from the caller instead of building
   one; the callers (`clip`, `compare`, sheets) build one per run.
3. `codec.rs`: `encode_png_fast`; the MCP `frame_png` answer and the
   tools' in-memory pictures call it.

## Acceptance criteria

- [ ] **Guard:** a counting `read` closure test: painting 10 frames in one
      session decodes each image once; after a hot reload changes one
      image, that image is decoded again and the others are not.
- [ ] **Guard:** `encode_png_fast`'s PNG files decode to the same pixels as
      `encode_png`'s (a property test over random small pictures of up to
      300 colours).
- [ ] The time of 10 `frame_png` calls on the grid template, before and
      after, is in the completion notes (median of 5).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the counting closure, as the guard says.
- Property: fast and high PNG files decode equal.
- The existing `frame_png` snapshots unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
