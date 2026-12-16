---
id: "4016"
title: "Clips and GIF/APNG encode in time proportional to what changed: no SipHash per pixel, changed-rectangle frames by default, fast deflate"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4016 — Clips and GIF/APNG encode in time proportional to what changed: no SipHash per pixel, changed-rectangle frames by default, fast deflate

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`clip` and `frame-png --gif`/`--apng` (and the MCP `clip` tool) encode in
`crates/cli/src/codec.rs`, and the time goes to hashing and deflate:

- `codec.rs:164-165`: `scan_colours` inserts every pixel of every frame
  into a std `HashSet` (SipHash).
- `codec.rs:262`: a `HashMap<[u8; 3], u8>` built per frame to index it.
- `codec.rs:15` and `:32`: `png::Compression::High`.
- Every frame is written whole, though a game's frames mostly repeat.

The finder measured a 60-frame 768x768 clip at 870 ms, and 55 ms with
indexed pixels, changed-rectangle frames and fast deflate (15.8x), with
files 36x smaller (so fewer `max_bytes` retries). APNG gains 7.7x from the
deflate level alone.

**Either order with 3446:** if 3446 is done, reuse its changed-rectangle
encoder and keep `frame-png --gif`'s default bytes as 3446 requires; if
not, write the encoder here in `codec.rs` with an API 3446 can call, and
3446 adds its flags on top.

## Nick input

None.

## Scope

**In:**
- `scan_colours` and the per-frame index use a last-colour cache plus a
  256-entry table (linear or small open-addressed), no SipHash.
- `clip` and the MCP tools write frames after the first as changed
  rectangles (GIF: a frame's sub-image with its offset; APNG: `fcTL`
  offsets with `dispose_op` none and `blend_op` source).
- APNG uses indexed colour when at most 256 colours, and `Fast` or
  `Balanced` deflate with deltas.
- Output decodes to exactly the same pixels.

**Out (do not do):**
- `frame-png --gif`'s default bytes without a new flag: 3446 keeps them.
- A crop, a scale or new flags: 3446.
- Tool PNG files for single pictures: 4017.

## Implementation steps

1. `codec.rs`: `struct Palette { last: ([u8; 3], u8), table: Vec<[u8; 3]> }`
   with `index(&mut self, rgb) -> Option<u8>`; `scan_colours` and the
   frame indexer use it.
2. `fn changed_rect(prev: &[u8], next: &[u8], w, h) -> Option<Rect>`.
3. GIF writer: frames after the first as their changed rectangle (an
   unchanged frame extends the previous frame's delay).
4. APNG writer: the same with `fcTL` offsets; indexed colour when the
   palette fits; `Compression::Fast` for clips.
5. `clip` and the MCP `clip` tool use the delta writers; `frame-png
   --gif` keeps today's whole-frame writer unless 3446's flag asks.

## Acceptance criteria

- [ ] **Guard:** a property test: for random frame sequences (sizes up to
      64x64, up to 8 frames, a few colours, random changed rectangles),
      decoding the delta GIF and the delta APNG (with `decode_apng`, which
      exists) gives exactly the frames encoded.
- [ ] **Guard:** a mostly static 60-frame 256x256 clip encodes under a
      byte budget fixed in the test (set from the requirement: at most the
      first frame's size plus 2 KB per changed frame).
- [ ] `frame-png --gif` without flags writes the same bytes as before (a
      golden of a small clip).
- [ ] The 60-frame 768x768 clip's encode time and size, before and after,
      are in the completion notes (median of 5).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the decode round trip, with fixed cases for an all-equal
  sequence, a one-pixel change at each corner, and 257 colours (falls
  back to RGB in APNG and to the existing quantising path in GIF).
- Golden: `frame-png --gif` bytes unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
