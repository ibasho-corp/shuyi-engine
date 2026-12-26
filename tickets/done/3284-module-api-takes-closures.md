---
id: "3284"
title: "A module's debug entries and a short-path game's modules are made by closures, so they can carry what the game loaded"
type: feature
milestone: MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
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
  keeps its signature; the template, examples, tutorial steps, the
  quick start's snippet and `shuyi add`'s hint that pass
  `shuyi::enabled_modules` take `|_| shuyi::enabled_modules()`.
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

- [x] A module's debug entry built by a closure that captures a
      `String` shows that string on the debug menu (a test in
      `crates/ui/src/module/tests.rs`).
- [x] A short-path game installs a module made from its own part
      through `BasicGame::modules` (a test in
      `crates/platform/src/basic/tests.rs`).
- [x] The template and every example build unchanged but for the
      `|_|` of `modules`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the closure-made entry's label; `BasicGame::game` hands the
  modules its context.
- Integration: the probe game's Harness test, its debug entry's label
  the captured greeting.

## Completion notes

- `Install::debug_entry` takes `impl Fn() -> DebugEntry<G> + 'static`,
  kept boxed in `module::States`; `DebugMenuScreen::new` calls each as
  before. Test: `a_debug_entry_made_by_a_closure_shows_what_it_captured_on_the_menu`
  (`crates/ui/src/module/tests.rs`), two modules of one type whose
  entries each name their own captured greeting on the menu.
- `Modules<A, T>` is `fn(&Ctx<BasicData<A, T>>) -> Vec<…>`; `BasicGame::game`
  and `preview_game` make the list on the context before `Game::new`
  takes it. Test: `its_modules_are_made_from_its_own_part_on_its_context`
  (`crates/platform/src/basic/tests.rs`), in the game and its Harness.
- The probe module's entry is labelled `debug_label(greeting)`, captured
  at install; `probe-game`'s Harness tests read the greeting on the menu.
  `probe-game` keeps its hand-built `Game`: 3285 is not done, and now
  says it moves it (its **From 3284 (done)** note).
- Deviation (a fact fixed before the code): the ticket said callers pass
  `|| shuyi::enabled_modules()`; they pass the function itself,
  `shuyi::enabled_modules`. Each becomes `|_| shuyi::enabled_modules()`:
  the template, `snake`, `trails`, the ten tutorial steps (patch 02
  recorded again), the quick start's snippet, the `shuyi-new-game`
  skill, `shuyi add`'s hint, and 2552's text.
- Game: nothing to adopt. `gh search code --repo
  ibasho-corp/visions-of-shuyi` for `debug_entry`, `enabled_modules`
  and `BasicGame` (2026-12-16) finds only its copied skills and its pin
  log: its code calls neither.

Breaking: shuyi-platform: BasicGame::modules: its function is given the game's context; a game passing `shuyi::enabled_modules` passes `|_| shuyi::enabled_modules()`.

```migration
since: 0.1.0
what: BasicGame::modules makes the modules on the game's context, so a module can be made from the game's own part.
old: shuyi_platform::basic::Modules<A, T> = fn() -> Vec<Box<dyn Module<BasicData<A, T>>>>
new: shuyi_platform::basic::Modules<A, T> = fn(&Ctx<BasicData<A, T>>) -> Vec<Box<dyn Module<BasicData<A, T>>>>
before: |
  BasicGame::with_own(APP, files, own, first).modules(shuyi::enabled_modules)
after: |
  BasicGame::with_own(APP, files, own, first).modules(|_| shuyi::enabled_modules())
find: [".modules(shuyi::enabled_modules)"]
```

Behaviour: shuyi-cli: `add`'s `install` hint for a game that installs no module now names `.modules(|_| shuyi::enabled_modules())`.

`Install::debug_entry` gets no line: a `fn` item and a closure that
captures nothing pass as before, and nothing a game sees changes.

Book: the module section of *Games and screens* shows the closure and a
module made from the game's own part.

Skills: `shuyi-new-game` names the new `.modules(|_| …)`.

Coordinated: no overlap reported; told local_f07c0667-12ab-488f-a8f3-fdac30145828 (2359), local_88e34e9f-5961-47d9-b294-d79f578ede12 (3511), local_f79c8d40-d345-4624-a965-f2ac6c62bea5 (4044)

Follow-ups: none
