# ADR-0217: The key bindings screen takes a bare modifier on its release

- **Status:** Accepted
- **Date:** 2026-12-13
- **Related tickets:** 2420, 2415
- **Amends:** ADR-0213 §6 (the key bindings screen takes a bare modifier
  into a slot when it is let go with nothing down after it; no mouse
  button or bare modifier opens the first-key screen, as before)
- **Governs:** `crates/ui/src/screens/key_bindings.rs`,
  `crates/ui/src/input/frame.rs`

## Context

ADR-0213 made `Shift`, `Ctrl` and `Alt` keys a keymap binds, so a game's
Shift-like action makes a shift-click. Its point 6 kept the key bindings
screen from taking a bare modifier into a slot: Shift goes down before
the key it shifts, so taking it on its press would make `Shift+z`
impossible to bind. A player who moved such an action off `Shift` could
only get it back with Restore defaults.

A screen saw only the chords pressed in a frame
(`FrameInput::pressed_chords`), never a key let go, so it could not tell
a modifier tapped alone from one held for the next key.

## Decision

1. **`FrameInput` carries the keys let go this frame:**
   `released_keys()`, a `Vec<Key>` in order, set by
   `with_released_keys` beside `with_buttons`. `Game::frame` fills it
   from `RawInputEvent::Up`, leaving out a key pressed again later in the
   frame: it ends the frame held, so a modifier let go and pressed again
   stays pending, never bound while still down. It lists only keys it
   heard go down, and forgets them when the window loses focus or the
   game resumes from a suspend, as `InputState::release_all` does the
   held actions: a release after either never ends a capture. Like `pressed_chords`,
   it is for the key bindings screen; anything else reacts to
   `released()` actions.
2. **While capturing, a modifier that goes down waits.** Only a press
   the screen saw while capturing counts: one held as the capture began
   is not taken on its release, and a resume from a suspend forgets the
   one waiting (what was let go and pressed meanwhile never came).
3. **Let go with nothing down after it, it goes in the slot,** a tap
   within one frame included. The slot and the prompt show nothing new
   while it waits.
4. **Any key or modifier down after it drops it.** A key is captured as
   before (`Shift+z` when Shift shifted it; plain `z` after `Ctrl`, as a
   chord has only `shift`), and a key down in the frame the modifier is
   let go wins. A second modifier takes the first's place.
5. The controller side is unchanged: it takes a button on its release
   already, and takes no key.

## Consequences

- A player rebinds a Shift-like action to `Shift` on the screen, and
  `Shift+z` still binds as before.
- A frame's presses and releases are two lists: within one frame the
  screen reads the presses first, so a modifier pressed and let go in
  the frame its key goes down loses to the key (point 4).
- `Ctrl+z` and `Alt+z` chords stay out: a chord has only Shift.

## Alternatives considered

- **Take a modifier after it is held a while** — a timer the player
  can't see, and slow players binding `Shift+z` would get `Shift`.
- **A separate "bind a modifier" choice on the slot** — one more step
  and one more line of text for what a release already says.
- **One ordered stream of presses and releases in `FrameInput`** — the
  exact order within a frame, at the price of a second way to read keys;
  ticket 2421 orders the platform's events, and the lists keep that
  order each.
