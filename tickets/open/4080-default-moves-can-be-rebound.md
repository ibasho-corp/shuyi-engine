---
id: "4080"
title: "A game on the six default moves can rebind each of them on the Key bindings screen, which today opens empty"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/assets/src/keymap/action_set.rs", "crates/ui/src/screens/key_bindings.rs", "templates/shuyi-default/base/crates/game/files/en.ron"]
---

# 4080 — The six default moves can be rebound

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1). 4083 waits for it. Nothing else changes.

## Context

Found by the audit of 2026-12-21. A game made with
`shuyi new --template blank` plays on `UiAction`: Up, Down, Left, Right,
Confirm and Cancel. When it adds the engine's Key bindings screen with
`KeyBindingsScreen::all(ctx)`, as the book (`actions.md:253`) teaches, the
screen opens with nothing to rebind.

- `all_rows` (`crates/ui/src/screens/key_bindings.rs:243`) keeps only the
  actions with a `label_key`.
- `ActionSet::label_key` is `None` by default
  (`crates/assets/src/keymap/action_set.rs:177`), and `UiAction`'s
  `ActionSet` (line 192) doesn't write its own. It says all six are
  rebindable and required.
- A test holds the empty screen as right
  (`crates/ui/src/screens/key_bindings/tests.rs:1893`).
- The ship bar passes it. `settings()` in
  `crates/cli/src/contract/verify/ship.rs` looks only for a screen named
  `key_bindings`. 4081 changes that part.

4124 (done) gave the labels to a set written with `shuyi::action_set!`.
The engine's own set, which most first games play on, was missed.

## Nick input

None.

## Scope

**In:**
- **`UiAction::label_key`** gives each of the six the key the macro would
  write: `key_bindings.action.up`, `.down`, `.left`, `.right`, `.confirm`
  and `.cancel`. The debug actions keep none.
- **Their English** ("Up", "Confirm" and so on) goes in the template's
  `en.ron`, and in the files of each example, tutorial step and skill
  example that opens the screen on `UiAction`.
- **Either order with 2351:** if 2351 is done, the six keys' English goes
  in the engine's own file (`crates/ui/lang/en/ui.ron`) and in no game's;
  if not, it goes in the template's `en.ron`, and 2351 moves it into the
  engine's file.
- **Never a silent empty screen.** With no row to show, the screen logs
  one `error` line that names `label_key` and `KeyBindingsScreen::new`.
  It logs from the screen's first update, since `all` has only a `&Ctx`.
- The doc comments of `label_key` and `all`, the book's page and the
  `shuyi-input` skill where they say who labels actions.
- **A `Behaviour:` line.** A game on `UiAction` that calls `all` now shows
  six rows, and it needs the six texts: `Ctx::text` panics in a debug
  build on a key the game's English lacks. Visions of Shuyi has its own
  action set and gives its rows itself, so it sees no change (check its
  `crates/ui/src/screens/key_bindings.rs` at its pin).

**Out (do not do):**
- What the ship bar asks of the screen: 4081.
- Wiring the options and Key bindings screens into a new game: 4083.
- Labels for a set a game writes by hand: the log line tells it.

**Estimated size:** about 200 lines (code 50, tests 110, docs 40).

## Implementation steps

1. Write `label_key` for `UiAction`, and change the test at
   `key_bindings/tests.rs:1893` to a set that really has no labels.
2. Find each user: `git grep -n "KeyBindingsScreen::all"`. Add the texts
   where the set is `UiAction`.
3. The log line, then the docs.

## Acceptance criteria

- [ ] `KeyBindingsScreen::all` on `UiAction` lists six rows, all in the required group.
- [ ] In a new blank game with the screen added, a Harness test rebinds Confirm to another key, closes the screen, and the new key confirms in the game's menu.
- [ ] A set with no labels shows an empty screen and one `error` line in the log that names `label_key`.
- [ ] SH2204's page and the book's step 8 still read true.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the six label keys equal what `shuyi::action_set!` writes for the
  same names.
- Integration: the Harness test above.
- **Guard:** a test walks every `ActionSet` the engine ships and fails on
  a rebindable action with no label key.

## Completion notes
