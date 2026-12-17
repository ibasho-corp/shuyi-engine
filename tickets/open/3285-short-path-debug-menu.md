---
id: "3285"
title: "A game on the short path with a Debug action opens the debug menu, where its modules' entries show"
type: feature
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3285 — A game on the short path with a Debug action opens the debug menu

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

Not a break: a game without a `Debug` action sees nothing change.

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
- The probe game (`tools/outside-module/probe-game`) drops its hand-built
  `GameHooks` and uses `BasicGame::game`.
- A `Behaviour:` line: a short-path game with a Debug action now opens
  the debug menu in a build with debug tools.

**Out (do not do):**
- `Debug` in `UiAction`'s set or the template's keymap: ADR-0036 keeps
  a game of the six moves free of it.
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
3. Move the probe game onto it; Hello, Grid stays as it is.
4. Document it in the book's debug-tools chapter (2802).

## Acceptance criteria

- [ ] A short-path game with a Debug action opens the debug menu, and
      its modules' entries are listed (test).
- [ ] A short-path game of `UiAction` behaves as before (test).
- [ ] The probe game builds its `Game` with `BasicGame::game`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit / Harness: the three cases above, reading the screens and the
  menu's items, never cells.

## Completion notes

*(Filled in by the session that completes the ticket.)*
