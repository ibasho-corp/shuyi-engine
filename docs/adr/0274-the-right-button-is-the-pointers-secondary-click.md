# ADR-0274: The right button is a key, and also the pointer's secondary click

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 2436, 2415, 2421, 2416
- **Amends:** ADR-0213 §1 (the right button is a key, and also the
  pointer's secondary click, with no action bound)
- **Governs:** `crates/ui/src/input/pointer.rs`, `crates/app/src/pointer.rs`, `shuyi.ron`

## Context

ADR-0213 made every mouse button but the primary a key: a screen hears a
right click only as an action the keymap binds, on the press, wherever it
lands. It has to join that to the pointer's place itself and gets no
"pressed and let go on the same thing", and a game played with the pointer
alone, which binds no action of its own, can't hear it at all. The game
Tarrowby Idle reads any mouse key among the frame's pressed chords, so its
item menu opens on a middle click too (its `engine-notes.md`).

The platform already sends the right button's press and release as
`Down` and `Up` of `Key::MouseRight`, in one ordered stream with the
pointer's events (ticket 2421).

## Decision

1. `PointerInput::secondary_clicked: Option<Hit>`: on the release of the
   right button, the hit area its press began on, if the release is over
   the same widget's same item. The rule is `clicked`'s.
2. `Pointer` (`crates/ui/src/input/pointer.rs`) reads it from the two key
   events it is handed, and keeps a press of its own beside the
   primary's: neither changes the other's `clicked`, `repeats`,
   `double_clicked`, `down_at` or `held`. A press with no place is
   dropped. A lost focus forgets it (`Pointer::forget`), and `shuyi-app`
   sends `PointerLeft` before the release it makes up for a right button
   still held, so a press sent in that poll, or kept for the game, is no
   click either (`crates/app/src/pointer.rs`).
3. The key is unchanged. The keymap still binds `MouseRight`, a game that
   does still hears the action on the press, and a screen that reads both
   decides which it uses.
4. It is no action, as the primary click is none (ADR-0134 §1): a gesture
   of the pointer, named by what it does and never by a button. It never
   enters a command.

## Consequences

- A screen opens an item's menu on a right click with no action of the
  game's own, and gets "pressed and let go on the same thing".
- A game that binds an action to `MouseRight` and whose screen reads
  `secondary_clicked` hears both: the action first, on the press.
- A touch has no secondary click here; a long press is ticket 2416's.
- `held` stays the primary press's: a modifier with a right click is read
  from the frame's held actions, so one let go in the release's own frame
  is missed.
- Session records need nothing: they hold the events.

## Alternatives considered

- **A `UiAction` bound to `MouseRight` by default** — it goes on the
  press, wherever it lands, and enters every game's keymap, controls
  check and key bindings screen.
- **Buttons on the pointer's events** (`PointerDown` with which button) —
  changes the backends and the session records for what they already
  carry as keys.
- **Every mouse button as a click** — no game has asked for a middle or
  side click, and each would be a field.
- **A `held` for the secondary press** — one more field for a case with a
  way already; it can be added later, `PointerInput` being
  `#[non_exhaustive]`.
