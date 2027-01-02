---
id: "3285"
title: "A game on the short path with a Debug action opens the debug menu, where its modules' entries show"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3285 — A game on the short path with a Debug action opens the debug menu

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1). 4921 puts a game's scenarios in this menu. Nothing else changes.

## Context

Found by 3518's outside module (`tools/outside-module/`). A module adds
entries to the debug menu with `Install::debug_entry` (ADR-0040), but a
game on the short path (ADR-0036) never shows that menu:

- `BasicGame::game` (`crates/platform/src/basic.rs`) builds its `Game`
  with `GameHooks::default()`, whose `debug` is `None`, so the Debug
  action opens nothing;
- `UiAction`'s action set leaves `UiAction::Debug` out on purpose
  (`crates/assets/src/keymap/action_set.rs`: "a game with a debug key
  writes its own action enum"), and the template's keymap names no
  `Debug`.

So the probe game wrote its own action set with `Debug` and built its
`Game` by hand with a `GameHooks` whose `debug` opens
`DebugMenuScreen::new(ctx, Vec::new())`, as Hello, Grid does
(`examples/hello-grid/src/lib.rs`). A short-path game with its own
action set (snake, trails, a game of the template that adds `Debug`)
still gets no menu.

**The macro can't write that action.** `shuyi::action_set!`
(`crates/shuyi/src/action_set_macro.rs`) gives each of a game's own
actions `ui: None` and makes every action rebindable, so a game with any
`Debug`, `DebugPause` or `DebugStep` action gives the macro up and writes
the whole `ActionSet` impl, as the probe game did (its `Act`,
`tools/outside-module/probe-game/src/lib.rs` lines 13 to 91; about 70
lines go with the macro). ADR-0237 rejected flags for required,
rebindable and a group, since they would make the macro a second spelling
of the trait. These flags are not that: each names an engine role, whose
every answer the engine already knows, and is no general switch.

Not a break: a game without a debug action sees nothing change.

Amended 2026-12-22 (audit): `action_set!` takes `debug`, `debug_pause` and
`debug_step` flags, so a game gets the menu in one line, and the probe game
uses it.

## Nick input

`None.`

## Scope

**In:**
- `BasicGame::game` gives its `Game` the debug hook Hello, Grid has
  (`debug` opens `DebugMenuScreen::new(ctx, Vec::new())`,
  `debug_screens` its name), so a short-path game whose action set has
  an action whose `ui()` is `UiAction::Debug` opens the menu with it,
  with debug tools on.
- A short-path game's own debug entries: `BasicGame::debug_entries(fn(&Ctx<…>) -> Vec<DebugEntry<…>>)`,
  none until said, handed to `DebugMenuScreen::new`. A new public
  method, additive (ADR-0039).
- **Three flags in `action_set!`**, `debug`, `debug_pause` and
  `debug_step` (written `Debug: debug`): the action's `ui` is
  `UiAction::Debug`, `DebugPause` or `DebugStep`, and it is not
  repeatable, not required, not rebindable and has no label key.
  `KeyBindingsScreen::all` lists only rebindable actions
  (`crates/ui/src/screens/key_bindings.rs`), so it leaves them out. Each
  stands alone, with no other flag. The macro's `compile_error!` for an
  unknown flag names them, so the fixture
  `crates/xtask/compile-messages/action_set_macro.rs` changes.
- **An ADR** (the `write-adr` skill) that extends ADR-0237 §1, as
  ADR-0246 did for `optional`, and argues that these flags name an engine
  role and are not the general switches ADR-0237 rejected.
- The probe game (`tools/outside-module/probe-game`) drops its hand-built
  `GameHooks` and uses `BasicGame::game`, and its `Act` is written with
  `action_set!`.
- A `Behaviour:` line: a short-path game with a Debug action now opens
  the debug menu in a build with debug tools.

**Out (do not do):**
- `Debug` in `UiAction`'s set or the template's keymap: ADR-0036 keeps
  a game of the six moves free of it.
- Flags for required, rebindable or a group.
- Hello, Grid's impl by hand and its `KEY_ROWS`: ADR-0237 §5 keeps them as
  the long form's worked example.
- Closures for modules and entries: 3284 (done).

**From 3284 (done):** `BasicGame::modules` hands its function the
game's context, and the probe's debug entry names its greeting through a
captured label. This ticket installs the probe through
`BasicGame::modules` with
`|ctx| vec![Box::new(Probe::new(ctx.game.own.clone()))]` as the probe
game moves onto `BasicGame::game`.

## Implementation steps

1. Add the hook in `BasicGame::game`, and `BasicGame::debug_entries`.
2. A test in `crates/platform/src/basic/tests.rs`: a short-path game of
   an action set with `Debug` opens the menu on it, lists a module's
   entry, and a game of `UiAction` opens nothing.
3. Add the three flags, their ADR and the compile message.
4. Move the probe game onto both; Hello, Grid stays as it is.
5. Document them in the macro's docs, the book's `actions.md` and
   `frame-and-skins.md` (which tells a game to give its own actions
   `DebugPause` and `DebugStep`), both under `site/content/learn/book/`,
   with the short form, and the `shuyi-input` skill (2802).

## Acceptance criteria

- [ ] A short-path game with a Debug action opens the debug menu, and
      its modules' entries are listed (test).
- [ ] A short-path game of `UiAction` behaves as before (test).
- [ ] An action written `Debug: debug` answers `ui`, `is_repeatable`,
      `is_required` and `is_rebindable` as Hello, Grid's `Debug` does, and
      `KeyBindingsScreen::all` has no row for it
      (`crates/shuyi/tests/action_set.rs`).
- [ ] Actions written with `debug_pause` and `debug_step` answer
      `UiAction::DebugPause` and `DebugStep`, are not required, repeatable
      or rebindable, and have no label key (same file).
- [ ] The probe game builds its `Game` with `BasicGame::game` and has no
      `impl ActionSet`; its tests pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit / Harness: the cases above, reading the screens and the menu's
  items, never cells.
- The compile-message fixture of an unknown flag.

## Completion notes

*(Filled in by the session that completes the ticket.)*
