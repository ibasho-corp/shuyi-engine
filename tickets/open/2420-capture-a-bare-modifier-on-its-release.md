---
id: "2420"
title: "The key bindings screen takes a bare Shift, Ctrl or Alt into a slot when it is let go with no key pressed after it"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2415"]
nick_input: none
completed:
---

# 2420 — Capture a bare modifier on its release

## Context

2415 made `Shift`, `Ctrl` and `Alt` keys a keymap binds, so a game's
Shift-like action makes a shift-click
([ADR-0213](../../docs/adr/0213-the-mouses-other-buttons-and-the-modifiers-are-keys.md)).
The key bindings screen (`crates/ui/src/screens/key_bindings.rs`,
`capture`) never takes a bare modifier into a slot: Shift goes down
before the key it shifts, so taking it on its press would make
`Shift+z` impossible to bind. So a player who moves such an action off
`Shift` can only get it back with Restore defaults.

## Nick input

None.

## Scope

**In:**
- While capturing, a modifier that goes down is remembered; a key that
  goes down after it is captured as today (shifted when it is Shift);
  the modifier let go with no other key pressed since goes in the slot.
- `FrameInput` carries the keys let go this frame beside
  `pressed_chords` (`with_typing`, or a method of its own that
  `Game::frame` fills from `RawInputEvent::Up`), which the capture
  reads.

**Out (do not do):**
- Modifier chords other than `Shift+` (`Ctrl+z`).
- The controller side, which captures on release already.

## Implementation steps

1. Read ADR-0213, `key_bindings.rs`' `capture` and `update`, and
   `crates/ui/src/input/frame.rs`.
2. Add the released keys to `FrameInput`, filled in `Game::frame`.
3. Keep the modifier pending in the screen while capturing, and bind it
   on its release when nothing else went down.

## Acceptance criteria

- [ ] On the key bindings screen, Confirm on a slot, then Shift pressed
  and let go alone, puts `Shift` in the slot (a Harness test).
- [ ] Confirm, Shift down, `z`, Shift up still puts `Shift+z` in it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the screen's capture of a bare modifier, and of a modifier
  followed by a key.
- Integration: the two criteria above through the Harness
  (`crates/ui/tests/it/mouse_buttons.rs`).

## Completion notes

*(Filled in by the session that completes the ticket.)*
