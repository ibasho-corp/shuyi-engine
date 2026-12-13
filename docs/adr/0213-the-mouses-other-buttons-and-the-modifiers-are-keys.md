# ADR-0213: The mouse's other buttons and the modifiers are keys, and a click keeps the actions held as it went down

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related tickets:** 2415, 2419, 2420, 2421, 1121, 2409
- **Amends:** ADR-0134 (only the primary button points; the others are
  keys a keymap binds)
- **Governs:** `crates/assets/src/keymap.rs`, `crates/app/src/pointer.rs`,
  `crates/app/src/keys.rs`, `crates/ui/src/input/pointer.rs`,
  `crates/cli/web/index.html`

## Context

ADR-0134 made the primary button UI input that no keymap binds. Turn
games need the others too: a tactics game cancels or inspects on a right
click, a card game moves a stack on a shift-click, an adventure looks
and uses on two buttons (the Bevy coverage audit of 2026-11-28, ticket
2415). Rule 8 holds: a game binds a button to an action, and text names
it through the keymap.

The keymap had two kinds of thing to bind: keyboard `Key`s, in each
layout, named by the keymap's own spelling (`Escape`, `Shift+h`), and
controller `Button`s, named by position and shown by the pad's labels.
Shift was only ever part of a chord: no key stood for it, so no action
could be held by it, and a screen could not tell a shift-click from a
click without naming the key.

## Decision

1. **The other mouse buttons are `Key`s:** `MouseRight`, `MouseMiddle`,
   `MouseBack` and `MouseForward`, named so in keymap files, in help text
   and on the key bindings screen. They ride with the keyboard: a
   layout binds them, the device stays the keyboard, the key bindings
   screen captures a right click into a slot, and `controls_fit` and the
   targets' button tables never see them. The primary button stays the
   pointer of ADR-0134, bound to nothing.
2. **The modifiers alone are keys too:** `Shift`, `Ctrl` and `Alt`,
   either side's. An action bound to one is held while either side is
   down: the key is let go with its last side.
3. **They are never shifted.** A mouse button or a modifier always goes
   down as a plain chord (`Key::takes_shift`), and `Chord::parse` refuses
   `Shift+MouseRight`: a modifier held on a click is read as an action
   held (point 5), so one binding covers both.
4. **The platform sends them as keys.** `shuyi-app` turns each press of
   an other button inside the frame into `RawInputEvent::Down` of its key,
   and its release, wherever it happens, into `Up`, by the primary's
   rules (ADR-0134 §2), after the primary's events and before the wheel.
   macroquad 0.4 reports only the right and middle buttons; the back and
   forward buttons are read beside it on the web (the engine's
   `mouse.js` plugin) and on Windows (`GetAsyncKeyState`, while the
   window has the focus), and nowhere on Linux and macOS (ticket 2419). The
   web page cancels the browser's menu on a right click and its history
   step on the side buttons over the canvas.
5. **A click keeps the actions held as it went down.**
   `PointerInput::held` is an `ActionBits`, a bitset of the game's
   actions by their place in `ActionSet::ALL`, on every frame that has
   the press, its release included. It is taken where the press comes
   among the frame's key events, so a modifier let go after the press in
   the same frame still counts; a frame that lets go of one press and
   starts another reports the one let go's, whose click it is. Today
   `shuyi-app` gives a frame's key events before its pointer events, so
   a modifier let go after a click within one frame is lost; ticket 2421
   reads them in one ordered stream. A screen reads a shift-click as its
   game's Shift-like action held, never as a key, and the player can
   move that action to another key.
6. **No mouse button or bare modifier opens the first-key screen**, as
   the pointer doesn't (ADR-0134 §5); and the key bindings screen never
   takes a bare modifier into a slot, since it goes down before the key
   it shifts (ticket 2420 takes one on its release).

## Consequences

- A game binds `Cancel` to `MouseRight` in its keymap file and cancels
  on a right click, with the pointer's place in `FrameInput::pointer` for
  what was clicked; a run's record holds the key's press as any key's.
- A game that binds an action to `Shift` sees it held while Shift is
  down: every shifted key press comes after one of that action's.
- Help text and the key bindings screen name the buttons by their
  keymap names (`MouseRight`); no language file is needed for them.
- The pointer as a game action in `TickInput`, and mouse chords, stay
  parked with 1121.

## Alternatives considered

- **Controller `Button`s, as the ticket first said** — a right click
  would make the help text name a pad, the button would sit in the
  controller column of the key bindings screen, and each pad kind would
  need a label for it.
- **A `Modifiers { shift, ctrl, alt }` on the pointer** — a screen would
  read Shift by name, which rule 8 forbids, and the player could not
  move it.
- **`Shift+MouseRight` as its own chord** — two bindings for one button,
  and a click with Shift held would miss the plain one.
