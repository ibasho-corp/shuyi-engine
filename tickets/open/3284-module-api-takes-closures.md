---
id: "3284"
title: "A module's debug entries and a short-path game's modules are made by closures, so they can carry what the game loaded"
type: feature
milestone: MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3284 — A module's debug entries and a short-path game's modules are made by closures

## Context

Found by 3518's outside module (`tools/outside-module/`), which tried the
extension API from outside the workspace before the first release freezes
it (ADR-0192). Two ways in take a `fn` pointer where an outside module
needs a closure:

- `Install::debug_entry(make: fn() -> DebugEntry<G>)`
  (`crates/ui/src/module.rs`), kept as `Vec<fn() -> DebugEntry<G>>` in
  `module::States`. A `fn` captures nothing, so an entry can't carry
  the module's settings (its file, a name given at install): the probe's
  entry reads everything from its state on the context instead. Two
  instances of one module type with different settings can't each have
  an entry that names its own.
- `BasicGame::modules(modules: Modules<A, T>)`, with
  `Modules<A, T> = fn() -> Vec<Box<dyn Module<BasicData<A, T>>>>`
  (`crates/platform/src/basic.rs`). It gets nothing: a module made from
  the game's loaded data (the probe's `Probe::new(def)`, where `def` is
  the game's own part) can't be installed on the short path. The probe
  game builds its `Game` itself (`Game::new`, then `with_module`), which
  a short-path game otherwise never writes.

Both are signature changes to the extension API, so they come before
the first release (Nick's rule of 2026-11-14, *no run of breaking
versions after the MVP*; 3518's scope: a friction ticket that breaks the
API is MVP and in 2005's `blocked_by`).

The game (pin `81ff016` on 2026-12-03): `gh search code --repo
ibasho-corp/visions-of-shuyi 'debug_entry'` finds nothing, and
`BasicGame` appears only in its copied skills, not its code. It has one
`impl Module` (`crates/ui/src/hot.rs`), which doesn't call
`debug_entry`. Nothing in the game changes.

## Nick input

`None.`

## Scope

**In:**
- `Install::debug_entry` takes `make: impl Fn() -> DebugEntry<G> + 'static`;
  `States` keeps `Vec<Box<dyn Fn() -> DebugEntry<G>>>`. A `fn` item and a
  closure that captures nothing still pass, so callers compile as they
  are.
- `Modules<A, T>` becomes `fn(&Ctx<BasicData<A, T>>) -> Vec<Box<dyn Module<BasicData<A, T>>>>`:
  the modules are made from the context the game was made on, so they
  read the game's own part (`ctx.game.own`). `BasicGame::game` calls it
  with the context before `Game::new` takes it. `shuyi::enabled_modules`
  keeps its signature; the template and examples that pass
  `|| shuyi::enabled_modules()` take `|_| …`.
- The probe module's debug entry (`tools/outside-module/probe-module`)
  names the probe file's greeting through a captured `String`.
  `probe-game` keeps its hand-built `Game` (`Game::new` with a debug
  hook): `BasicGame::game` has none until 3285, which moves it onto the
  short path. The short-path install is tested in
  `crates/platform/src/basic/tests.rs` instead.
- **Either order with 3285:** if 3285 is done, `probe-game` installs the
  probe through `BasicGame::modules` with
  `|ctx| vec![Box::new(Probe::new(ctx.game.own.clone()))]`; if not,
  nothing to do here (3285 moves it).
- A `Breaking:` line and a `migration` block for `Modules`; a
  `Behaviour:` line, or none, for `debug_entry` as `cargo xtask api`
  reads it.

**Out (do not do):**
- A debug menu on the short path: 3285.
- A module's formats on the short path: 3811.

## Implementation steps

1. Change `Install::debug_entry` and `module::States::makers` as the
   scope says; `DebugMenuScreen::new` calls each maker.
2. Change `Modules<A, T>` and `BasicGame::game`; update every caller
   (`grep -rn "\.modules(" crates examples templates site`).
3. Give the probe module's entry a captured label (and, with 3285
   done, move the probe game onto `BasicGame::modules`).
4. Write the `Breaking:` line and the `migration` block.

## Acceptance criteria

- [ ] A module's debug entry built by a closure that captures a
      `String` shows that string on the debug menu (a test in
      `crates/ui/src/module/tests.rs`).
- [ ] A short-path game installs a module made from its own part
      through `BasicGame::modules` (a test in
      `crates/platform/src/basic/tests.rs`).
- [ ] The template and every example build unchanged but for the
      `|_|` of `modules`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the closure-made entry's label; `BasicGame::game` hands the
  modules its context.
- Integration: the probe game's Harness test, its debug entry's label
  the captured greeting.

## Completion notes

*(Filled in by the session that completes the ticket.)*
