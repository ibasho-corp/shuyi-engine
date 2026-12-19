---
id: "2428"
title: "Layer buttons: hold a button to give other buttons a second meaning, tap it for its own"
type: feature
milestone: "Engine: input"
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
---

# 2428 — Layer buttons

## Context

1. **The game ticket:** game#1538,
   [a controller trigger layer for the less-used toggles](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1538-a-controller-trigger-layer-for-the-less-used-toggles.md).
   The game wants the right trigger held, then a face button pressed, to
   do a second action (its first: the left face button), while a tap of
   the trigger alone keeps its own action, and a small guide on screen
   while the trigger is held. Nick gave the OK for this engine ticket
   and its PR on 2026-12-18; the game moves its pin in a PR of its own.
2. **The job:** hold one button, and other buttons do something else
   while it is held; tap it alone and it does its own thing; show what
   the held button's partners do after a short hold.
3. **No friction review:** a missing feature.
4. **The generic shape:** a *layer button*, named in the keymap file,
   that waits until it is let go however long it is held, so a chord
   with it fires whenever its partner is pressed during the hold, and
   that gives its own action on release only if no chord used it. Its
   partners act on press, without the chord window's delay. The input
   state answers which layer button is held and for how long, and the
   keymap lists the chords a button is in, for a guide.
5. **An example from a game that isn't tactics:** Final Fantasy XIV's
   cross hotbar (a trigger held turns the face buttons into a bar of
   skills); a farming game whose left shoulder held makes the face
   buttons pick a tool, and whose tap opens the tool ring.

**Why the chords of today don't do it.** A button chord's first button
waits the chord window (80 ms by default) unless a partner of it
repeats (`Keymap::chord_wait`, `crates/ui/src/input/keymap.rs`). The
trigger in `RightTrigger+West` has its own action and `West`'s action
doesn't repeat, so the trigger waits 80 ms, then gives its own action;
`West` pressed after that gives `West`'s own action, not the chord. So
"hold, then press" works only when both go down within 80 ms. And
nothing tells a game that a button is held and waiting, for a guide.

Checked in the game (pin `c53056cb`): it binds no button chord on its
`pad` table yet (`assets/data/keymap.ron`, `chord: (window_ms: 80)`),
so no chord of the game changes behaviour. Its test
`crates/content/src/keymap.rs` compares `k.chord` with
`ChordDef::new(80)`, which this ticket leaves as it is.

## Nick input

None.

## Scope

**In:**
- **`layer_buttons`** in the keymap file: a list of button names,
  optional (absent = none). `KeymapDef::layer_buttons: Vec<Button>`
  (additive: `KeymapDef` is `#[non_exhaustive]` and `Default`). An
  unknown name or a name listed twice is an error naming its line.
- **`Keymap`** (`shuyi-ui`) keeps them: `with_layer_buttons`,
  `is_layer_button`, and `with_default_pad` takes them from the
  definition, as the player's bindings (`bindings.rs`) do.
- **`Keymap::chord_wait`**: a layer button in a chord waits until it is
  let go (`ChordWait::Release`); a button whose every partner is a
  layer button acts on press (`ChordWait::None`), since the layer
  button is held first. Other chords keep today's rule.
- **`Keymap::chords_with(button)`**: each chord `button` is in, with its
  partner and its actions, in `Button::ALL` order of the partner: what a
  guide lists.
- **`InputState::held_layer()`**: the layer button held now (the most
  recently pressed, if several) and how long it has been held, counted
  by `update` from the first update after its press, or `None`. A layer
  button stays held after a chord used it, until it is let go.
- Rebinding stays as it is: the player's chords are read with the
  file's layer buttons, so a chord rebound onto a layer button is a
  layer chord.
- New public items only; the keymap's packed form and golden value change (see `Breaking:`).

**Out (do not do):**
- Drawing a guide: the game builds and paints its own (a view and a
  skin); the engine gives the facts.
- Letting the player choose layer buttons on the rebinding screen.
- 2404's hold-or-toggle settings.
- Any change to keys: layers are for controller buttons, where keys
  have modifiers already.

**Estimated size:** about 450 lines (code 150, tests 200, docs 100).

## Implementation steps

1. `crates/assets/src/keymap.rs`: `RawKeymap` gains `#[serde(default)]
   layer_buttons: Vec<String>`; validate each with `Button::parse` and
   refuse a repeat (`codes::` of the nearest existing error, line by
   `line_of_quoted`); `KeymapDef::layer_buttons`.
2. `crates/ui/src/input/keymap.rs`: a `layer_buttons: ButtonSet` field,
   `with_layer_buttons`, `is_layer_button`, `chords_with`; the new
   `chord_wait` rule; wire it in `with_default_pad` and in
   `bindings.rs` where `with_chord(def.chord)` is.
3. `crates/ui/src/input/state.rs`: `Waiting` gains `held_us`, counted in
   `update` for every waiting button; `held_layer()`.
4. Docs: the module docs of `state.rs` (a layer example beside the
   Playdate's), the book's `actions.md` (a short part on button chords
   and layer buttons), the `shuyi-input` skill's keymap step.

## Acceptance criteria

- [x] A layer button held past the chord window, then its partner
      pressed, fires the chord, and its own action never comes.
- [x] A layer button tapped alone gives its own action on release; held
      long alone and let go, it gives it too.
- [x] Its partner alone acts on press (no wait).
- [x] A partner pressed twice during one hold fires the chord twice.
- [x] `held_layer` is `None` before, counts the time while held (after
      a chord too), and is `None` after the release.
- [x] `chords_with` lists a layer button's chords with their partners.
- [x] A keymap file with an unknown or repeated layer button fails with
      its line; one without `layer_buttons` loads as before.
- [x] Chords without layer buttons behave as before (the existing chord
      tests pass unchanged).
- [x] The book's chapter is updated (2802).
- [x] The skill pack (`skills/`) is updated for the keymap file's new
      field.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `crates/ui/src/input/chord_tests.rs` for each behaviour above;
  `crates/assets/src/keymap/tests.rs` for the file's field.

## Completion notes

- `layer_buttons` in the keymap file (`KeymapDef::layer_buttons`),
  checked by name and for repeats, each error at its line.
- `Keymap::with_layer_buttons`, `is_layer_button`, `chords_with`, and
  `with_def_chords` (the definition's chord window and layer buttons
  together), which `with_default_pad` and `PlayerKeys::keymap` now call,
  so the player's rebound chords read the file's layer buttons.
- `Keymap::chord_wait`: a layer button in a chord waits until it is let
  go; a button whose every partner is a layer button acts on press.
  Chords without a layer button keep today's rule (the old chord tests
  pass unchanged).
- `InputState::held_layer` and `HeldLayer` (`#[non_exhaustive]`): the
  layer button held and how long, counted per `update` from the first
  one after the press; still held after a chord, gone at release or
  `release_all`.
- Docs: `state.rs`'s module docs (a layer example), the book's
  `actions.md` (button chords and layer buttons), the `shuyi-input`
  skill's keymap step.

Deviation: `with_def_chords` is a new public helper, not in the steps,
so the two places that took the definition's chord window take the
layer buttons with it and can't drift apart.

Breaking: shuyi-assets: pack format `VERSION` 31 (the keymap's binary form holds its layer buttons): a game re-bakes its packs; a version 30 pack is refused.
Breaking: shuyi-assets: golden value `keymap: keymap` (and hello-grid's table): a game whose golden table holds its keymap blesses it again (`cargo xtask golden --bless`).

Game: game#1538 adopts it; Nick moves the game's pin in a PR of his own.
Follow-ups: none
