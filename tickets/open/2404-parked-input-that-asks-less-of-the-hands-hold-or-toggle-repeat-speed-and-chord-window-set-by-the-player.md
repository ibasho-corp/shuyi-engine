---
id: "2404"
title: "Input that asks less of the hands: hold or toggle per action, and the repeat speed and the chord window set by the player"
type: feature
milestone: "Engine: accessibility"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3042"]
nick_input: none
completed:
---

# 2404 — Hold or toggle, repeat speed and chord window for the player

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): accessibility moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20 and Godot 4.6, under
accessibility. The Game Accessibility Guidelines ask for alternatives
to holding buttons down, and for timings the player can slow down.
Many games offer "toggle sprint" or "toggle aim".

Today `InputState` (`crates/ui/src/input/state.rs`):

- repeats held repeatable actions with the keymap's `RepeatDef {
  delay_ms, interval_ms }`;
- waits the keymap's `chord.window_ms` for a button chord;
- answers `is_held(action)`, as for "hold to fast-forward" (2312's
  clock that a held action speeds up).

All three are the game's numbers. A player who can't hold a button, or
presses slowly, has no say. Players can already rebind every action
(the key bindings screen).

Rules: actions, never keys (`AGENTS.md` rule 8, the `input-actions`
skill).

Amended 2026-12-22 (audit): the per-action toggle row needs a shape of
its own, as `RowValue`'s function pointers capture nothing.

## Nick input

None.

## Scope

**In:**
- **`ActionSet::can_toggle(self) -> bool`**, defaulted to `false`: the
  actions that make sense held, which a player may switch to a press
  that latches. A defaulted method breaks no game, so the game's PR that
  moves the pin needs no change. An action that is both `can_toggle`
  and `is_repeatable` is a keymap error (a latched repeat would never
  stop).
- **The player's settings**, in the engine's `Settings` and its saved
  form (old saves read as the defaults; if 4344 is done, each versioned
  settings form this changes, the engine's `()` settings and the grid
  template's, raises its `VERSION`, reads the old version by
  `Self::deserialize` in `SaveFormat::upgrade`, and adds a `v<N>_*.ron`
  fixture, written by this build, beside the old ones; if not, 4344's
  version 1 holds them):
  - `toggled`: the names of the actions the player set to toggle (by
    name, as the saved bindings are);
  - `repeat`: `None` (the game's), or a `RepeatDef` from three presets
    (slower, the game's, faster), with bounds checked: delay 150–1500
    ms, interval 30–500 ms;
  - `chord_window`: `None` (the game's), or a longer window, up to
    500 ms.
- **`InputState`:**
  - a toggled action latches on its press: `is_held` is true until the
    next press; its release does nothing;
  - a lost focus or a suspend clears latches as it clears held keys:
    `InputState::release_all` (2411, done), which `Game` calls on the
    frame after a `Resume` and `App` on `FocusLost`
    (`Game::forget_held_input`, 3042, done), forgets latches too, so
    nothing stays stuck;
  - `InputState::set_player_input(&PlayerInput)` applies the three
    settings; `Game` calls it when they change.
  - **either order with 2406 (parked):** if 2406 is done, `Game` calls
    `set_player_input` on every seat's `InputState`, when a seat fills
    and when the settings change: every seat plays with the current
    profile's settings, as it plays with its bindings. If not, nothing
    to do (2406 does it).
- **Option rows:** `OptionRow::toggle(action)`, a row per `can_toggle`
  action ("Fast-forward: Hold / Toggle"); `OptionRow::repeat_speed()`;
  `OptionRow::chord_time()`. A game adds them to its options list.
  **Either order with 2314:** if 2314 is done, `repeat_speed` and
  `chord_time` are `OptionRow::choice` rows over a type each; if not,
  they are written on `RowValue::choice`, and 2314 converts them.
  `toggle(action)` names its action at run time, which `RowValue`'s
  plain function pointers can't capture, so it needs a shape of its
  own, chosen here.
  **Either order with 2351:** if it is done, the English of the keys
  these rows name goes in the engine's `crates/ui/lang/en/ui.ron`; if
  not, in the toy's `en.ron`, and 2351 moves it. A `toggle(action)`
  row's action label stays the game's.
- **The toy game** has one `can_toggle` action and the three rows.

**Out (do not do):**
- one-switch and scanning input (a follow-up if a game asks);
- alternatives to button mashing or quick-time events (game rules);
- help text that says "press" instead of "hold" for a toggled action (a
  follow-up with the engine's own `check-text` (2006, done), if a game names holding in its
  text);
- the motion, shake and flashing settings (2340), and sound captions
  (2366, parked). Each of them adds to `Settings` and every repository
  game's saved form, as this one does; whichever lands later follows
  the shape of the ones before it.

## Implementation steps

1. Read the `input-actions` skill, `InputState` (with 2411's
   `release_all`), `Keymap`, `RepeatDef` and `Settings`. Check whether
   4344, 2314, 2340 and 2351 are done.
2. Add `can_toggle` and the keymap check.
3. Add the settings and their saved form.
4. Add latching, latches in `forget_held` and `set_player_input`.
5. Add the rows and use them in the toy game.
6. Run the gates.

## Acceptance criteria

- [ ] A toggled action is held from its first press to its second, and
      not after its release.
- [ ] Losing focus or a suspend clears a latch.
- [ ] The slower repeat preset repeats later and less often than the
      game's, by the preset's numbers, under a scripted held key.
- [ ] A longer chord window lets a chord through that the game's window
      misses.
- [ ] Settings saved before this ticket load with the defaults (if 4344
      is done, the old fixtures in each changed form's
      `tests/saves/settings/` still read).
- [ ] A keymap with an action both toggled and repeatable fails to load,
      naming it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: latching; focus loss and suspend; each preset; the chord window; the saved
  form, old and new.
- Property: for random press and release scripts, a toggled action is
  held exactly between odd and even presses.
- Snapshot / integration: the toy game's options screen with the new
  rows.

## Completion notes

*(Filled in by the session that completes the ticket.)*
