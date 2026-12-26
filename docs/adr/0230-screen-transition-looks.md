# ADR-0230: Screen transition looks are composed from the last frame, over a veil every painter draws, with presses dropped while one plays

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 2339, 4105, 2340
- **Extends:** ADR-0003 §1 (the transition the engine gives between stages)
- **Governs:** `crates/ui/src/frame/transition.rs`,
  `crates/ui/src/frame/glyph_buffer/veil.rs`, `crates/ui/src/game.rs`,
  `crates/ui/src/frame/onebit.rs`, `crates/ui/src/frame/onebit/reference.rs`,
  `crates/ui/src/frame/raster.rs`, `crates/app/src/render.rs`

## Context

Every change of screen was a cut. `screen::Transition` changes the
stack at once, and `Game::redraw` draws the new stack. ADR-0003 §1 said
the engine "gives the transition (fades, 0813)" between stages; nothing
did. game#0813 asks for a cut, a fade to black or a wipe of cells over
the whole frame, items included, with input ignored while one plays.
Unreal's Common UI animates its widget switches; Godot, Bevy and Unity
leave a fade to the game's own code (the comparison of 2026-10-20).

The frame had no way to draw one colour over everything. An `Overlay`
has no opacity, `GlyphBuffer::fade` darkens toward black only, and
cells cut items (ADR-0002 §4: items belong to the cells they were drawn
with), so a colour drawn as cells or items would be cut by the next
fill. The one-bit renderer already fades a sprite's pixels in a 4 × 4
Bayer order (ADR-0026).

## Decision

1. **A look is composed from the last frame, per cell.** A screen asks
   with `Ctx::transition_look(look)` in the update that returns its
   `Transition`, as it asks for a sound; `Transition` keeps its shape (a
   variant wrapping it would hide `PopWith` from a game's `match`). In
   `Game::redraw` a look asked for keeps the screens' last drawing as
   the outgoing frame and starts at `ctx.clock_ms()`. Each redraw draws
   the stack, then `transition::compose(look, from, to, progress)` makes
   the frame shown, before the modules that draw over the screens
   (ADR-0040) draw: the outgoing frame is the stack's drawing alone, so
   no module's drawing is composed or shown twice. A look asked for
   while one plays replaces it from the same outgoing frame; a cut stops
   it. `progress` is `Ease::Smooth` (2109) in thousandths, integers
   only, so a look is the same frame on every target.
2. **Logic switches at once.** The stack changed when the screen asked.
   While a look plays nothing is pressed: the screens get frames with
   time and steps, and no actions, held actions, typing, buttons or
   pointer; the first-key and Debug hooks don't open; `Game::act` does
   nothing. The events still reach the input state, so a key held
   through the look is let go cleanly. Presses are dropped, not queued
   (game#0813).
3. **The frame's whole-frame fields are look only.** `GlyphBuffer` holds
   a `Veil` (one colour at an alpha, over the backdrop, the cells and
   every item) and a `TransitionNote` (the look's name and progress, for
   the snapshot and `frame-png`'s summary). No cell cuts them; filling
   the whole frame with a solid cell removes them, and `Game::redraw`
   removes them itself, as a game's blank cell may be see-through. The
   shake offset of 2340 is a field of the same kind.
4. **Every painter draws the veil, last.** The raster (`frame-png`, the
   reference picture every backend matches, 2332) blends every pixel with it at
   `alpha / 255`; `shuyi-app` draws one rectangle over the console at
   that alpha; the one-bit renderer and its reference paint the veil
   colour's shade, as a rectangle's, where a sprite of opacity `alpha`
   would show a pixel (the Bayer order), and `render_changed` redraws
   the whole screen when the veil changed. A new whole-frame field is
   drawn by every painter in the PR that adds it.
5. **Idle motion off means cuts.** With `IdleMotion::Off` (`Ctx::new`,
   so every Harness) a look asked for is dropped: nothing is dropped from
   input, and tests read end states as before. A platform turns idle
   motion on (`Setup::ctx`), and so do the frame tools (`ToyTools`,
   `BasicTools`, the templates'), which add the look playing to
   `Shot::shows` (`options, fade 542/1000`) through `Shot::of_game`.
6. **The looks:** `TransitionLook` is `#[non_exhaustive]` plain data:
   `Cut` (the default) and `Fade { ms, through }`, half a fade into a
   veil of `through` over the old frame, half out of it over the new.
   4105 adds `Wipe` and `Dissolve`, whose cells come from either frame
   per cell (`GlyphBuffer::copy_from`), under the same rules.

ADR-0003 §1's promise of a transition between stages is now kept: a
stage change is a change of screen, and asks for its look the same way.

## Consequences

- A game asks for a fade in one call where its screens change, and
  `frame-png --keys … --wait 0.2` shows it half way and names it.
- Tests are unchanged: a Harness has idle motion off. A test of a look
  turns it on (`h.ctx_mut().idle_motion = IdleMotion::On`).
- A see-through cell of the composed frame shows the new frame's
  backdrop: where the backdrop changes with the screen, a `Fade` looks
  right and a per-cell look (4105) may not.
- While a look plays with a module drawing over the screens, the crank
  hint or debug tools on, `Game` keeps a copy of the stack's drawing
  each frame (idle motion on only).
- A fade on the one-bit screen dithers instead of blending: at alpha
  128 half the pixels take the veil's shade.

## Alternatives considered

- **A `Transition` variant wrapping another** (`Transition::With(look,
  inner)`): hides `PopWith(result)` from a game's flow, which matches it,
  and changing every variant breaks every screen.
- **A crossfade of two frames per pixel:** needs both frames in every
  painter, the one-bit one included; the veil needs one colour.
- **The veil as a top `Overlay` with an opacity:** an item is cut by
  the cells drawn after it and belongs to a layer; the veil must cover
  everything, gizmos and backdrop included.
- **Queueing the presses made during a look:** game#0813 asks for them
  ignored, and a queued Cancel would close the screen the player just
  opened.
- **Looks played with idle motion off too:** every Harness test would
  have to wait out each look, or read frames under a veil.
