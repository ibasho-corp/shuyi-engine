---
id: "4629"
title: "A frame equal to the last one is shown from a kept texture, as one quad, instead of painted again"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: ["3345"]
nick_input: none
completed: 2027-01-01
---

# 4629 — A frame equal to the last one is shown from a kept texture, as one quad, instead of painted again

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "A
   frame that changed nothing is drawn again whole"). It doesn't wait.
2. **The job:** a game nobody touches, or one paused behind another window,
   costs the graphics chip next to nothing.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** macroquad clears the window as each frame starts
   and swaps it at the end, so a frame that changed nothing still has to be
   drawn. Today it is drawn whole: each fill, glyph and picture. It could
   be one opaque quad of the last frame's picture.
5. **An example from another genre:** a turn game waiting for a move, a
   visual novel's line, any game's pause menu.

This is the follow-up 3345's **Out** names. 3345 shows a resting game at
fewer frames and compares each frame with the last, which this ticket
reads. On the web an animation frame that isn't due paints nothing (4167).

**From 3345 (done):** `Resting` (`crates/platform/src/app/rest.rs`) keeps a
copy of the last frame's `GlyphBuffer`, not a hash, and compares it, the
background and the look in each frame. With `Rest::NEVER` and no idle rate
it compares nothing, so this ticket must turn the compare on there too.

## Nick input

None.

## Scope

**In:**
- Three steps, kept in a small pure type that takes "same" or "changed":
  - a changed frame is painted straight into the window, as today, so a
    moving game pays nothing;
  - the first frame equal to the one before it is painted into a kept
    texture and shown from it;
  - each further equal frame shows that texture as one opaque quad.
- **Equal** means the same picture on the same window: the buffer, the scale
  and placement, the window's size and DPI, the clear colour and the look,
  with no texture or font loaded, replaced or given back since. In doubt it
  is a change.
- **A painted picture's revision isn't enough.** One taken out and put in
  again starts its revisions over, so an equal revision can hide other
  pixels (`Painted::clone_from`, `crates/ui/src/frame/painted.rs`). A frame
  after a picture was taken out or put in is a change.
- `App` compares the buffers and says "same" on the `Frame`, in a new field
  (additive), for every frame and not only at rest. The renderer adds the
  window's side.
- It holds for any equal frame: at rest, and in a game paused without the
  focus.
- `Stretch` (`crates/app/src/render/target.rs`), the one file that names a
  render target, holds the texture. A frame at a fractional scale is
  already drawn into one at its `draw_scale` and stretched: that one is
  shown again. Only a frame at a whole scale needs a new one, of the
  console's size times the scale.
- What the backend paints over the frame itself (the loading card, the
  reload errors) is painted over the quad each time.
- The texture is made at the first repeat and given back when the window's
  size changes. Its memory (about 8 MB for a 1080p window) is said in
  `docs/platform-backends.md`.

**Out (do not do):**
- Drawing nothing at all on native, and waiting on the system's events
  (3345's other follow-up): miniquad swaps after each frame.
- The web.
- Painting only the part of a frame that changed.
- The rest rate and its rule (3345).

## Implementation steps

1. Read what 3345 shipped: what `App` compares, and whether it keeps the
   last buffer or a hash of it. Add the `Frame`'s field from that.
2. The pure type and its tests.
3. A serial in the renderer that moves when a texture, a mask, a font or a
   painted picture's upload changes.
4. The texture's path through `Stretch`, read back pixel by pixel against
   the direct one.
5. Measure a resting example at 1080p, before and after: the chip's time by
   4631's line if that is done, else its use in Windows' Task Manager. Write
   both and the chip's name in the notes. If it saves nothing, stop and say
   so.

## Acceptance criteria

- [x] A capture of three equal frames gives three equal pictures, at a
      whole scale, at a fraction, with a backdrop, a veil and a look.
- [x] In a test of the pure type: changed, same, same, same, changed gives
      direct, into the texture, shown, shown, direct.
- [x] Each thing in the list of "equal" that changes alone ends the repeat
      on that frame: a test for each.
- [x] A frame that changes each time makes no texture.
- [x] A window resized during a rest shows the new size on the next frame.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the pure type; the serial.
- Property: over any sequence of frames, what is shown equals what painting
  each frame would show.
- Integration: the capture mode's repeated frames in the `render` job.

## Completion notes

`Frame::repeats` says a game's frame is equal to the last one, for every
rest policy, paused and quit included. On native `shuyi-app` then paints
the first repeat into a texture and shows each further one as one quad
([ADR-0326](../../docs/adr/0326-a-repeated-frame-is-shown-from-a-texture.md)).
The pure type is `crates/app/src/repeats.rs`, with the property test.

**Deviations:**

- The texture is as big as the window, not the console's size times the
  scale: a shake and a moved glyph draw past the console's edge, over the
  bars, and would be cut off. At 1080p it is the same 8 MB.
- There is no serial. Between two equal frames a texture changes only when
  a file is read again (`Renderer::remake`) or a sprite's file came late,
  and both forget the last frame. What a draw uploads is in that draw's
  picture.
- A frame at a fraction shows its stretch texture from the first repeat, as
  the frame before was painted into it.
- A frame is never kept where the driver refuses the opaque material, nor
  while a picture's file gives nothing: it is asked for again in each frame.

**The captures:** the render card draws the card, its half and large ones,
a veiled and shaken one and the one at a fraction again three times, and
the whole window is equal to the painted one with no tolerance. It fails if
the frame wasn't shown from a texture: the first version of the check
passed without ever showing one, as the card has a picture whose file is
missing. Hello, Grid's plan captures both its looks again. All 11
and 5 captures passed on Nick's machine; the card's code was then only moved
about, to merge cleanly with the sprite batches (#1267), and CI's `render`
job is its first run since. A window resized
in a rest is held by the unit test of the window's side alone: no window
was resized by hand.

**Measured** in a throwaway program: 1,980 text cells and three layers of
16-pixel see-through rectangles in a window of 1,919 × 1,079 pixels, the
same frame each time, 60 to 68 frames a second. Intel Graphics of a Core
Ultra 9 275HX (the chip Windows gave the window), release build, other work
running on the machine. Two runs of each but for the use, which has one:

| | Painted | Shown again |
| --- | ---: | ---: |
| The chip's 3D use, Windows' counter, 5 s | 19.6 % | 12.1 % |
| macroquad's queue and the chip, to `glFinish`, median | 2.9 and 1.8 ms | 1.3 and 1.4 ms |
| `Renderer`'s draw on the processor, mean | 0.86 and 1.06 ms | 0.02 ms |

With the text cells alone the use went from 18.7 to 12.9 % in one run and
21.4 to 19.1 % in another. So the chip's saving is real but noisy, and what
is left is mostly the swap; the processor's is large and steady. The
compare `App` makes wasn't timed.

Behaviour: shuyi-platform, shuyi-app: on native a frame equal to the last one is shown from a texture of 4 bytes a pixel of the window, kept until its size changes; a game with `Rest::NEVER` now compares each frame too
Book: none, a game writes nothing differently, and no chapter speaks of what a frame costs the graphics chip
Skills: none, no schema, template, format or problem code changed
Coordinated: no peers told (the conductor's instruction)
Follow-ups: 4657

## Progress

Delete this section before the push: the ticket lint fails a done ticket
that keeps one. Nothing is pushed, and there is no PR yet.

- Done: the code, the tests, ADR-0326, the docs, the completion notes and
  ticket 4657. `origin/main` at `a2452b66c` is merged in (`283974253`).
- Passed on `283974253`: contract, clippy and the whole tests of
  shuyi-app and shuyi-platform, the workspace's tests built, check-docs,
  check-book, check-context, check-links, docs-rules, changelog, pr-size.
- Passed on `8a30ca192`, before the merge: api-text, rustdoc, clippy for
  wasm32. On `d893985ab`: check-no-std, and the fast gates.
- Not finished: `cargo xtask api --base origin/main` (stopped part way, no
  result), and `gates --fast` on the merged code.
- The render card's 11 captures passed before its code was moved about to
  merge cleanly with #1267. It hasn't run in a window since: none may open
  while Nick plays, so the PR's `render` job is its first run.
- Learned: `contract` and `api` compare with `origin/main`, so a main that
  moved shows as breaks of ours: merge it first.
- Next: those two checks, this section deleted, the push to this branch's
  own name, and the PR. Its body is drafted in the conductor's scratchpad,
  `body4629.md`; it lacks the gates block and the last line.
