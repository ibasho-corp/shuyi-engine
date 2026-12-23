---
id: "4625"
title: "A picture not drawn for a while gives its texture back when textures pass a budget, instead of every picture ever drawn staying on the GPU"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/src/image_textures.rs", "crates/app/src/render.rs"]
---

# 4625 — Pictures' textures have a budget

## Context

Found by the audit of 2026-12-22, by reading.

`ImageTextures::texture` (`crates/app/src/image_textures.rs:57`) makes a
picture's texture the first frame it is drawn, and nothing removes it. The
file each came from is kept beside it (`sources`), which is a copy of its own
when the pack is read file by file, as on the web. So GPU memory grows with
every picture a session has **seen**, not with what is on screen:

| A game that has shown | Texture memory (width × height × 4) |
| --------------------- | ----------------------------------- |
| 5,000 pictures of 256 × 256 | 1.31 GB |
| 300 backgrounds of 1280 × 720 | 1.1 GB |

ADR-0128 §5 chose this on purpose, with a trigger in §7: textures over a
quarter of the heap budget, 128 MB on desktop or 64 MB on the web. That is
488 or 244 pictures of 256 × 256. It says "crossed: no, ticket: none", and
that was right: the first game's pictures take 3.8 MB. **No game crosses it
today.** But nothing would tell anyone when one does: `shuyi bench` runs no
renderer, and nothing counts textures' bytes. The player of such a game sees
memory grow for hours, then a stall or a lost context.

**The ADR's own plan doesn't work on the short path.** It frees a texture
"when its image leaves the frame's `ImageTable`". `BasicData` builds one table
of every picture at load, so none ever leaves it.

macroquad 0.4.16 frees a texture when its last `Texture2D` drops (3228 checked
it).

## Nick input

None.

## Scope

**In:**
- **A budget.** `TEXTURE_BUDGET`, a constant of `shuyi-app`: 128 MiB, and
  64 MiB on `wasm32`, from ADR-0128 §7. No setting.
- **`ImageTextures<T>`** keeps, for each entry, its texture's bytes (width ×
  height × 4) and the frame it was last drawn in, and their sum. A new
  `end_frame(budget)`, called when the renderer has drawn a frame: while the
  sum is over the budget, drop the entry drawn longest ago. An entry drawn in
  this frame is never dropped, so a frame that needs more than the budget
  keeps all of its own, and nothing is made twice within a frame.
- **A dropped picture comes back** as a new one does: `texture` reads its file
  through `read` and makes it. Its kept source is dropped with it.
- **A picture saved under `--watch`** (`replace`) keeps its source when its
  texture is dropped, and is made from it: `read` may give the file as it was
  embedded.
- **One log line a run**, at `info`, the first time the sum passes the
  budget: the sum, the number of pictures, and that those not drawn longest
  give their textures back. It is how a crossing of the trigger is heard of.
- ADR-0128 is amended: §5 (the rule above, and why not the table), §7 (the
  row's ticket).

**Out (do not do):**
- Recoloured copies (3228 caps them, by count, and draws a light with none).
  A dropped picture's copies stay.
- Painted pictures: `PaintedTextures` drops a picture not drawn already.
- The packs' bytes, and desktop reading its pack file by file (ADR-0128 §7's
  other row).
- Loading a picture before it is drawn, or decoding off the frame.
- A count in the perf record or the debug view.

## Implementation steps

1. `make` gives the texture and its bytes; the entry holds both, its frame and
   its source. Fold `textures` and `sources` into one map: they always have
   the same keys.
2. `end_frame`, over the generic `T`, with the tests below. Finding the oldest
   by a scan is fine: it runs only over the budget.
3. Call it once at the end of `Renderer::draw`, after both ways of drawing.
   Check that `source`, which the recoloured copies read, is asked only after
   `texture` has given the picture, as `draw_sprite` does today
   (`render.rs:582`, `:598`).
4. Measure the hitch, by hand: the longest frame when one 1280 × 720 PNG and
   when one 64 × 64 PNG comes back, on desktop and in a browser. Write both in
   the notes. If the big one costs over one frame of 16.7 ms, say so in the
   ADR as the cost of passing the budget.
5. The log line, the module's doc and the ADR.

## Acceptance criteria

- [ ] 1,000 pictures of 1 MiB drawn one a frame never hold more than the
      budget and one picture.
- [ ] A picture drawn every frame among them is made once.
- [ ] A frame that draws more than the budget makes each of its pictures once
      and drops none of them; the next frame that draws one of them drops the
      others down to the budget.
- [ ] Under the budget nothing is ever dropped, and the uploads of today's
      tests don't change.
- [ ] A dropped picture drawn again reads its file once and is made once; one
      saved under `--watch` comes back with the saved bytes, not read again.
- [ ] A picture that doesn't decode stays given up through a drop of others.
- [ ] The line is logged once in a run that passes the budget many times.
- [ ] The notes have step 4's numbers.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-app`'s clippy and tests pass locally.

## Tests required

- Unit: the cases above, over the byte vectors and the upload counter the
  module's tests have.
- Property: over any sequence of frames, the sum equals the entries' bytes,
  and after `end_frame` it is at most the budget or what the frame drew.

## Completion notes

*(Filled in by the session that completes the ticket.)*
