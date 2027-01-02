# ADR-0326: A repeated frame is shown from a texture

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 4629 (this), 3345 (the rest and its compare), 4631
  (the graphics chip's time)
- **Extends:** ADR-0286 §2 (the compare of each frame with the last is made for every rest policy, and the frame carries its answer); ADR-0140 (a stretched frame's texture is shown again)
- **Governs:** `crates/app/src/repeats.rs`, `crates/app/src/render.rs`,
  `crates/app/src/render/target.rs`, `crates/platform/src/app/rest.rs`

## Context

macroquad clears the window as each frame starts and swaps it at the end,
so a frame that changed nothing was painted whole again: each fill, glyph
and picture. ADR-0286 shows a resting game fewer frames, and already
compares each with the last.

## Decision

1. **`App` says it, the backend adds its side.** `Frame::repeats` is true
   when the game's buffer, background and look are the last presented
   frame's, compared in full and for every rest policy, `Rest::NEVER`
   included. It is false on the first frame and on one a reload touched.
   `shuyi-app`'s renderer adds the window's size and DPI, the placement
   and the clear colour.
2. **Three steps** (`repeats.rs`, pure). A changed frame is painted
   straight into the window. The first repeat is painted into a kept
   texture and shown from it. Each further one is that texture as an opaque
   quad.
3. **In doubt it is a change.** A font or picture made again under
   `--watch` forgets the last frame, and so does a frame that lacks a
   picture whose file gave nothing yet, as the next one reads it again. No
   other texture changes between two equal frames, so no serial is kept.
   Where the driver refused the opaque material, a frame is always painted.
4. **The texture is as big as the window**, not the console: a shake and a
   moved glyph draw past the console's edge, over the bars. It is made at
   the first repeat and given back when the window's size changes. A frame
   at a fraction is in its stretch texture already, and is shown from it.
5. **Native only.** On the web each frame that runs is painted.

## Consequences

- A still game costs the graphics chip one quad a frame, and a moving one
  what it did.
- Every game pays the compare, and a copy of the buffer when it changed,
  which a game with `Rest::NEVER` didn't.
- A kept frame takes 4 bytes a pixel of the window in graphics memory.
- A game with a sprite whose file is missing is painted in each frame, as
  the file is asked for each time.
- The render card draws each of its frames again and holds the window to
  the painted one, pixel for pixel, and fails if it wasn't shown from a
  texture.
- A new way to change what a buffer looks like (a texture changed outside
  a draw) must call `Repeats::forget`.

## Alternatives considered

- **Draw nothing on a repeat.** miniquad swaps after each frame, and the
  new back buffer's contents aren't defined.
- **Every frame into the texture.** A moving game would pay a full-window
  copy a frame.
- **A compare in the backend.** Each backend would keep its own copy of the
  buffer beside `App`'s.
- **A painted picture's revision as its identity.** One taken out and put in
  again starts its revisions over, so the pixels are compared.
