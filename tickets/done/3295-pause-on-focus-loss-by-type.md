---
id: "3295"
title: "Pause on focus loss names its screens by type, so a renamed or misspelt screen is a compile error, not a pause that never opens"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 3295 — Pause on focus loss names its screens by type

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #723
(ticket 3275, the ready-made pause menu and run's end).

#723 opens the engine's `PauseMenu` when the window loses focus while a
named screen is on top. The screen is named by a string:

- `Start::pause_on_focus_lost(screen: &'static str)`
  (`crates/platform/src/app.rs:424`), kept in `Start::pause_over:
  Option<&'static str>` (`app.rs:352`) and in `App`'s own field
  (`app.rs:747`);
- `BasicGame::pause_on_focus_lost` (`crates/platform/src/basic.rs:205`),
  `App::set_pause_on_focus_lost` (`app.rs:909`) and
  `Harness::with_pause_on_focus_lost` (`crates/platform/src/harness.rs:383`)
  pass the same string on;
- on `FocusLost`, `App` compares it with `game.top_screen()`
  (`app.rs:1240-1251`).

The games write `.pause_on_focus_lost("stage")`
(`examples/snake/src/lib.rs:116`) and `.pause_on_focus_lost("arena")`
(`examples/trails/src/lib.rs:149`): each string has to equal what that
screen's `Screen::name` returns. A screen renamed, or a string
misspelt, compiles and never pauses. The engine's own test shows it
happening without a word: named `"stage"` over a game whose screen is
`"lobby"`, the focus is lost and nothing opens
(`crates/platform/src/app/tests.rs:750-752`). Snake and trails each
have a focus test (`examples/trails/tests/it/focus.rs`), but a game
made from the template or the book has none.

The same review found the other way already in use: #722's
`BasicTools::with_scene::<S, D>` finds its stage screen by type
(`h.screen::<S>()`, `crates/cli/src/basic.rs:147`). A type can't be
misspelt.

It names one screen only. The game's open ticket game#0928 (a sign
while the game is paused for another window,
`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/0928-a-sign-while-the-game-is-paused-for-another-window.md`)
notes that `pause_on_focus_lost` opens the menu "only over the one
screen it names", so over every other screen the game's hook would
push it itself.

Checked against the game at its pin `81ff016f`: `gh search code --repo
ibasho-corp/visions-of-shuyi 'pause_on_focus_lost'` finds only
`docs/engine/pins.md`, its copy of the `shuyi-screen` skill and
game#0928. No game code calls it, so changing its signature breaks no
game code. game#0928 should read the new form when it is worked.

## Nick input

None.

## Scope

**In:**
- **By type.** `Start::pause_on_focus_lost::<S>()`,
  `BasicGame::pause_on_focus_lost::<S>()`,
  `App::set_pause_on_focus_lost::<S>()` and
  `Harness::with_pause_on_focus_lost::<S>()`, with `S: Screen<G> +
  'static`, replace the `&'static str` forms. Each may be called more
  than once, and each call adds a screen type: the menu opens over any
  of them (game#0928's "only over the one screen"). `Start`'s public
  `pause_over` field becomes a list of what identifies those types
  (for example `Vec<TypeId>`; `Start` stays `#[non_exhaustive]`).
- **Finding the top screen's type without asking the screen to opt
  in.** `Screen::as_any` is opt-in (`crates/ui/src/screen.rs:191`,
  `None` by default), so it can't be how the stack finds the type: a
  screen that doesn't opt in would silently never pause, which is the
  failure this ticket removes. Use something every screen has, such as a
  provided `Screen` method whose default body returns
  `TypeId::of::<Self>()` (callable on `dyn Screen<G>`, so it needs no
  `Self: Sized` bound). Not the type the stack records at a push: a
  screen that holds another can't forward that.
- **A screen that holds the stage names the stage.** The `flow`
  template pushes a `Flow` that holds the stage as a field
  (`templates/shuyi-default/flow/crates/game/src/stages/flow.rs:55`, the
  field at line 61, its `hold` boxing the stage back into a new `Flow`
  at line 109),
  and forwards the stage's name (`fn name`, line 122). The string
  form pauses over it today, since the name is the stage's. A type
  must keep that working: what tells the top screen's type is a
  `Screen` method a holder can override, and `Flow` forwards it to its
  stage as it forwards `name`. So pausing selects the stage's type
  whether it is pushed alone or held by a `Flow`. Apart from such a
  holder, no screen writes anything for it.
- **Either order with 3294:** if 3294 is done, the engine's holder
  (`screen::Holder`, or what 3294 named it) holds the stage in the
  `flow` template: make it forward the new method to the screen it
  holds, and add the method to its probe screen's list, so 3294's
  forwarding test and trait-listing test cover it (the listing test
  fails until you do); the template's `flow.rs` then needs no change
  for it. If not, the template's `Flow` forwards it as step 3 says, and
  3294 carries the forwarding over to its holder when it lands.
- **Either order with 4159:** if 4159 is done, a game says its pause menu's
  own rows in one place, and the pause that opens on focus loss has them:
  keep that when it opens by type. If not, nothing to do (4159 adds it).
- **Either order with 4114:** if 4114 is done, every `Screen` is `Any` and
  a screen that holds another says so with `held`: compare the type of the
  top screen, and of each screen down its `held` chain, with the named
  types, and add no method that tells a screen's type (`Flow` and 3294's
  holder then need nothing for it); if not, add the method as written here
  (4114 replaces it with the chain).
- **The pause menu itself** is never paused over, as today
  (`app.rs:1248`).
- **Callers moved:** snake (`examples/snake/src/lib.rs:116`), trails
  (`examples/trails/src/lib.rs:149`) and the tests that use the string
  (`crates/platform/src/app/tests.rs`, `crates/ui/tests/it/run_screens.rs`);
  the `flow` template's `Flow` forwards the new method to its stage.
- **Docs:** `crates/ui/src/screens/run.rs`'s module docs, the book's
  *Saves and settings* chapter, the `shuyi-screen` skill
  (`skills/shuyi-screen/SKILL.md:270`), snake's and trails' READMEs, and
  `docs/platform-backends.md`'s `FocusLost` row write the typed form.
- **Breaking:** the four methods' signatures and `Start::pause_over`'s
  type change. The completion notes get a `Breaking:` line for each
  (ADR-0038). No game code calls them (the search above).

**Out (do not do):**
- Pausing over every screen at once, or a hook that decides by state
  rather than type: the game's own `SystemHook` does that today.
- Changing `PauseMenu`, `RunOver` or `RunChoice`.
- The game's adoption (game#0928, which will read this ticket's form).

## Implementation steps

1. Add how the stack tells a screen's type (Scope, second bullet) in
   `crates/ui/src/screen.rs`, with `Game::top_is(type)`, or the same
   thing under another name, in `crates/ui/src/game.rs`.
2. Change `Start`, `App`, `BasicGame` and `Harness` to keep a list of
   screen types, and `App`'s `FocusLost` branch (`app.rs:1240`) to push
   `PauseMenu` when the top screen is one of them and isn't `PauseMenu`.
3. Move snake, trails and the tests onto `::<Stage>()`, and make the
   `flow` template's `Flow` forward the method to its stage (or 3294's
   holder, if 3294 is done: see the clause with 3294).
4. Update the docs and the skill.

## Acceptance criteria

- [x] `pause_on_focus_lost` takes a screen type and no string; a type
      that isn't a `Screen` of the game doesn't compile (a `compile_fail`
      doc test).
- [x] A screen that doesn't override `Screen::as_any` is paused over
      when named by its type (a test with such a screen).
- [x] In a game made with the `flow` template, naming a stage's type
      pauses over that stage while a `Flow` holds it (a test in the
      template's tests, or on a game `shuyi new` makes with it).
- [x] Two screen types named by two calls: losing focus over either
      opens the pause menu, and over a third screen nothing opens (the
      test at `crates/platform/src/app/tests.rs:740-755`, rewritten).
- [x] Losing focus over the pause menu itself opens no second one.
- [x] Snake's and trails' focus tests pass unchanged in what they
      assert.
- [x] `grep -rn 'pause_on_focus_lost("' crates examples site skills templates docs`
      finds nothing (today it finds 6 files).
- [x] The completion notes have a `Breaking:` line for each changed
      signature and for `Start::pause_over`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the stack tells a screen's type with no opt-in; `App` pauses
  over each named type and not over others or over `PauseMenu`.
- Doc test: `compile_fail` for a type that isn't a screen of the game.
- Integration: snake's and trails' focus tests on the typed form.

## Completion notes

`pause_on_focus_lost` names screen types. `Screen` has a provided method,
`is_type(id)`, which the focus-loss branch asks of the top screen
(`Game::top_is`). The flow template's `Flow` and the engine's `PageHost`
override it, answering for their own type and the held screen's. 3294 and
4114 weren't done, so the method is written as the ticket says; 4159 wasn't
merged.

Deviations:

- The method is `is_type(id) -> bool`, not one returning a `TypeId`: a
  holder answers for itself and for what it holds, so naming
  `PageHost<G>` or `Flow` never silently does nothing.
- `PageHost` (done since the ticket was written) is a second holder.
- `BasicGame` is `Copy`, so it can't keep a `Vec` without a break: it keeps
  up to 8 types, and its data doesn't load past that. `Start`, `App` and the
  Harness have no cap.
- Snake's and trails' READMEs wrote no string; only their wording changed.

The flow template's new test runs in CI's `perspectives` job; it was run here
on a game of that job.

Follow-ups: none

Game: game#0928, which reads this form when it is worked (no game code calls
it: `gh search code --repo ibasho-corp/visions-of-shuyi pause_on_focus_lost`
finds docs, a skill copy and that ticket).

Coordinated: no peers told (the conductor's instruction)

Breaking: shuyi-platform: Start::pause_on_focus_lost: takes the screen's type, not its name
```migration
since: 0.1.1
what: The pause on focus loss names its screen by type.
old: "Start::pause_on_focus_lost(screen: &'static str)"
new: "Start::pause_on_focus_lost::<S: Screen<G>>()"
before: |
  let start = start.pause_on_focus_lost("stage");
after: |
  let start = start.pause_on_focus_lost::<Stage>();
find: ["pause_on_focus_lost(\""]
```
Breaking: shuyi-platform: BasicGame::pause_on_focus_lost: takes the screen's type, not its name
```migration
since: 0.1.1
what: The short path's pause on focus loss names its screen by type; a screen that holds the stage forwards Screen::is_type.
old: "BasicGame::pause_on_focus_lost(screen: &'static str)"
new: "BasicGame::pause_on_focus_lost::<S: Screen<G>>()"
before: |
  game().pause_on_focus_lost("stage")
after: |
  game().pause_on_focus_lost::<Stage>()

  // In a screen that holds the stage and forwards its name, as a flow does:
  fn is_type(&self, screen: TypeId) -> bool {
      screen == TypeId::of::<Self>() || self.stage.is_type(screen)
  }
find: ["pause_on_focus_lost(\""]
```
Breaking: shuyi-platform: App::set_pause_on_focus_lost: takes the screen's type, not its name
```migration
since: 0.1.1
what: App's pause on focus loss names its screen by type.
old: "App::set_pause_on_focus_lost(screen: &'static str)"
new: "App::set_pause_on_focus_lost::<S: Screen<G>>()"
before: |
  app.set_pause_on_focus_lost("stage");
after: |
  app.set_pause_on_focus_lost::<Stage>();
find: ["set_pause_on_focus_lost(\""]
```
Breaking: shuyi-platform: Harness::with_pause_on_focus_lost: takes the screen's type, not its name
```migration
since: 0.1.1
what: The Harness's pause on focus loss names its screen by type.
old: "Harness::with_pause_on_focus_lost(screen: &'static str)"
new: "Harness::with_pause_on_focus_lost::<S: Screen<G>>()"
before: |
  let h = h.with_pause_on_focus_lost("stage");
after: |
  let h = h.with_pause_on_focus_lost::<Stage>();
find: ["with_pause_on_focus_lost(\""]
```
Breaking: shuyi-platform: Start::pause_over: a Vec<TypeId> of the screens' types, not an Option of a name
```migration
since: 0.1.1
what: Start keeps the types of the screens to pause over.
old: "Start::pause_over: Option<&'static str>"
new: "Start::pause_over: Vec<TypeId>"
before: |
  start.pause_over = Some("stage");
after: |
  start.pause_over.push(TypeId::of::<Stage>());
find: ["pause_over = Some("]
```
Behaviour: shuyi-ui: a PageHost is of its own type and of the shown page's (Screen::is_type)
