---
id: "4629"
title: "A frame equal to the last one is shown from a kept texture, as one quad, instead of painted again"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: ["3345"]
nick_input: none
completed:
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

- [ ] A capture of three equal frames gives three equal pictures, at a
      whole scale, at a fraction, with a backdrop, a veil and a look.
- [ ] In a test of the pure type: changed, same, same, same, changed gives
      direct, into the texture, shown, shown, direct.
- [ ] Each thing in the list of "equal" that changes alone ends the repeat
      on that frame: a test for each.
- [ ] A frame that changes each time makes no texture.
- [ ] A window resized during a rest shows the new size on the next frame.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the pure type; the serial.
- Property: over any sequence of frames, what is shown equals what painting
  each frame would show.
- Integration: the capture mode's repeated frames in the `render` job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
