---
id: "2415"
title: "The right, middle and side mouse buttons and Shift, Ctrl and Alt as keys a keymap binds, and the actions held on a click, for turn games: split out of parked 1121"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2409"]
nick_input: none
completed: 2026-12-12
---

# 2415 — The other mouse buttons and the modifiers as keys, and the actions held on a click

## Context

`shuyi-app` reads only the primary mouse button
(`crates/app/src/pointer.rs`, `read`: `MouseButton::Left`). The only
plan for the others is 1121, parked with the real-time work, and 2409
and 3233 both put "mouse buttons other than the primary" out. The Bevy
coverage audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game coverage*)
found the turn games that need them now: tactics and strategy games
that right-click to cancel or inspect, card and inventory games that
shift-click to move a stack, and point-and-click adventures with look
and use on two buttons. Bevy reads every mouse button and modifiers
(`crates/bevy_input/src/mouse.rs`; `examples/input/mouse_input.rs`,
`keyboard_modifiers.rs`). As 2405 split the menus' mouse out of 1121,
this splits out the other buttons for turn games; 1121 keeps their use
in `TickInput`.

Rule 8 holds: a game binds a button to an action, and text names it
through the keymap.

## Nick input

None.

## Scope

**In:**
- `shuyi-app` turns the right and middle buttons into `RawInputEvent`s
  of their keys, beside the primary's (ADR-0134); macroquad reports no
  back or forward button (2419 reads them).
- `shuyi_ui::input` gains `Key::MouseRight`, `MouseMiddle`, `MouseBack`
  and `MouseForward` as keys a keymap binds (ADR-0213; `Key` is
  `#[non_exhaustive]`), named in help text and on the key-bindings
  screen, and `Key::Shift`, `Ctrl` and `Alt`, so a game's `Shift`-like
  action can be bound.
- `PointerInput` carries the actions held on each press as a plain
  bitset (`ActionBits`: a game's `Shift`-like action, never key codes),
  so a screen reads shift-click as data.
- The web page suppresses the browser's context menu, and the side
  buttons' history step, over the canvas.
- The Harness gains a right click and a click with a modifier held.

**Out (do not do):**
- the buttons in `TickInput` and the pointer as a game action (1121,
  parked, which reuses these events);
- mouse chords (two buttons at once as one binding);
- a context menu widget.

## Implementation steps

1. Read `crates/app/src/pointer.rs`, ADR-0134, the `input-actions`
   skill, `crates/ui/src/input/` and 2409's code.
2. Read the other buttons in `shuyi-app` (native and web) into events.
3. Add the bindable buttons and their names.
4. Add the modifiers to `PointerInput`.
5. Extend the Harness; write the docs page: right-click to cancel on a
   grid map.

## Acceptance criteria

- [x] A keymap binding `Cancel` to `MouseRight` cancels on a right
  click in the Harness.
- [x] A shift-click reports the modifier on the press, and a plain click
  doesn't.
- [x] The key-bindings screen shows `MouseRight` with its name from the
  keymap's language.
- [x] A right click over the web canvas opens no browser menu (checked
  in the web build's test page).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: event reading, the bitset, the names.
- Snapshot / integration: Harness runs of each button and a modifier.

## Completion notes

Done. The other mouse buttons and the modifiers are keys
([ADR-0213](../../docs/adr/0213-the-mouses-other-buttons-and-the-modifiers-are-keys.md),
amending ADR-0134):

- `shuyi-assets`: `Key::MouseRight`, `MouseMiddle`, `MouseBack`,
  `MouseForward`, `Shift`, `Ctrl` and `Alt`, named so in keymap files;
  `Key::is_mouse`, `is_modifier` and `takes_shift`. `Chord::parse`
  refuses `Shift+` on a mouse button or a modifier.
- `shuyi-app`: the pointer reader sends each right or middle press
  inside the frame as `Down` of its key and its release, wherever it
  happens, as `Up`, by the primary's rules (`PointerReader`'s
  `other_events`, after the primary's events, before the wheel). The key
  reader maps either side's Shift, Control and Alt, always as plain
  chords, and lets a modifier go only with its last side.
- `shuyi-ui`: `PointerInput::held`, an `ActionBits` (a bitset of the
  game's actions by their place in `ActionSet::ALL`), on every frame
  that has the press, its release included, taken where the press comes
  among the frame's key events (a release-then-press frame reports the
  click's own);
  `Pointer::frame_holding`, which `Game` calls with its input's actions
  held. A mouse button or a bare modifier never opens the first-key
  screen, and the key bindings screen never takes a bare modifier into a
  slot (a right click goes in one).
- `shuyi-platform`: `Harness::right_click` and `click_holding`.
- The web page (`crates/cli/web/index.html`) cancels `contextmenu`, and
  the `mouseup` of buttons 3 and 4, over the canvas. `check.py boot`
  fails a page that doesn't, with the fixture `context-menu` that must
  fail it; checked by hand in the browser pane at this branch's commit:
  a right click's and the side buttons' events over the canvas are
  cancelled, the left button's and one off the canvas are not.
- Tests: the keymap's names and the shift refusal, the pointer reader's
  other buttons, the key reader's modifiers, `ActionBits` and the press's
  `held`, and the Harness in `crates/ui/tests/it/mouse_buttons.rs` (a
  right click cancels when bound and not otherwise, the key bindings
  screen names and takes `MouseRight`, a bare Shift stays out of a slot
  while `Shift+z` goes in, a shift-click holds the action and a plain
  click nothing, no first-key screen on a mouse button or a modifier).
- Docs: ADR-0213, the book's *The other buttons, and a shift-click*
  (`site/content/learn/book/actions.md`, the right click to cancel on a
  grid map), the `shuyi-input` skill's rule 10 and the `input-actions`
  skill's rule 5, `crates/cli/web/README.md`'s *Checked in CI*.

**Deviations:**

- **Keys, not controller buttons.** The ticket said
  `Button::MouseRight`. `Button` is a pad's button by position: a right
  click would have switched the help text to a pad, sat in the
  controller column of the key bindings screen and needed a label per
  pad kind. As `Key`s they ride with the keyboard (ADR-0213, its
  alternatives). Their name is the keymap's spelling (`MouseRight`), as
  every key's is.
- **`Shift`, `Ctrl` and `Alt` became keys.** No key stood for Shift, so
  no action could be held by it and a shift-click could not be read as
  an action held. Bare modifiers now reach `FrameInput::pressed_chords`
  (see the `Behaviour:` lines).
- **The side buttons are bindable but not read.** miniquad 0.4.11 knows
  only left, middle and right (the web's buttons 3 and 4 both arrive as
  `Unknown`; Windows' `WM_XBUTTON*` is unhandled): moved to 2419.
- **The order of keys and clicks within a frame.** `Game` takes each
  press's held actions in the events' order, but `shuyi-app` gives a
  frame's keys before its pointer, so a modifier let go after a click in
  the same frame is lost (CodeRabbit on #902): one ordered stream from
  macroquad's input queue is 2421.
- **A bare modifier on the key bindings screen** is never captured, as
  it goes down before the key it shifts: taking it on its release is
  2420.
- **The web build's test page** is `tools/web-check/check.py boot`, the
  page CI's `web-render` job opens; Playwright isn't installed here, so
  the check runs in CI, and the page was checked by hand as above.

Follow-ups: 2419, 2420, 2421

Breaking: none. `Key` and `PointerInput` are `#[non_exhaustive]`; the
new variants, field and type are additions.

Behaviour: shuyi-app, shuyi-ui: a bare Shift, Ctrl or Alt, and the right and middle mouse buttons, now come as `RawInputEvent::Down` and `Up` and reach `FrameInput::pressed_chords`: a "press any key" check that reads it now ends on them too (the game's title screen, `crates/ui/src/screens/title.rs` `pressed`, found with `gh search code --repo ibasho-corp/visions-of-shuyi 'pressed_chords'`), and a session record holds them.
Behaviour: shuyi-assets: `Chord::parse` refuses `Shift+` before a mouse button or a modifier.
Behaviour: shuyi-ui: the key bindings screen ignores a bare Shift, Ctrl or Alt while it waits for a key, and takes a right or middle click into the slot.
Behaviour: shuyi-cli: the web page cancels the browser's menu on a right click, and its history step on the back and forward buttons, over the canvas.

Book: the book's *The mouse and taps* gains *The other buttons, and a shift-click*.
Skills: `shuyi-input` gains rule 10.
Game: nothing to adopt; a game binds the new keys when it wants them.
