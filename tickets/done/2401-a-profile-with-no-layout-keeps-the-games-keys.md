---
id: "2401"
title: "A profile with no layout of its own keeps the game's keys: a game with one layout never loses them on a switch"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
---

# 2401 — A profile with no layout of its own keeps the game's keys

## Context

- Found while working 2310 (the player profiles screen). No friction
  review: a bug.
- `Ctx::switch_profile` (`crates/ui/src/ctx.rs`, through
  `load_profile`) sets the layout in use to the profile's saved one
  (`settings.layout()`). A profile just added, or one that never chose a
  layout, has none, so `refresh_keymap` maps nothing: every action shows
  `! not mapped` and Cancel no longer works.
- A game with a layout picker opens it for such a profile (the game,
  game#1164, opens its first-launch picker after adding). A game with one
  layout and no picker, like `examples/hello-grid` (`LAYOUT`, set with
  `ctx.use_layout` at start), is left with no keys. Hello, Grid works
  around it in `Title::update` (`examples/hello-grid/src/screens.rs`):
  it calls `ctx.use_layout(LAYOUT)` when `ctx.layout()` is `None`.
- Outside tactics: any one-layout game (a platformer, a puzzle game)
  that lets a family share one copy.

## Nick input

None.

## Scope

**In:**
- A game can say its default layout, used whenever the profile in use
  has none: an optional `GameData` method (say
  `fn default_layout(&self) -> Option<Layout> { None }`), read by
  `Ctx::load_profile` and wherever else the layout in use is set from
  the settings.
- Hello, Grid gives its `LAYOUT` that way and drops its workaround in
  `Title::update`.
- **From 2511 (done):** a game on the short path has no `GameData` of
  its own: `BasicData` (`crates/ui/src/basic.rs`) is the engine's, so
  the game can't add the method. `BasicData` implements it as its
  keymap file's first layout (`keymap_def().first_layout()`), the one
  `BasicGame::ctx` (`crates/platform/src/basic.rs`) sets at start. If
  `Ctx::new` reads the default too, that `use_layout` call goes.

**Out (do not do):**
- What a profile holds or how it is saved (`crates/ui/src/profiles.rs`).
- The profiles screen (`crates/ui/src/screens/profiles.rs`).
- Saving the default layout into a profile's settings: it is used, not
  chosen.

## Implementation steps

1. Read `Ctx::new`, `Ctx::load_profile`, `use_layout`, `choose_layout`,
   `saved_layout` and `shown_layout` in `crates/ui/src/ctx.rs`, and the
   `first_key` hook in `crates/ui/src/game.rs` (it opens a picker while
   no layout is chosen: it must still do so for a game without a
   default).
2. Add the `GameData` method with a `None` default and doc comment.
3. In `load_profile` (and `Ctx::new` if it sets the layout), use the
   profile's saved layout, else the game's default.
4. Hello, Grid: implement the method; remove the workaround from
   `Title::update`; keep `tests/it/profiles.rs` passing.

## Acceptance criteria

- [x] With a default layout, switching to and adding a profile with none
      keeps every action mapped (a toy-game unit test in
      `crates/ui/src/ctx/tests.rs`).
- [x] A game on the short path keeps every action mapped after adding
      and switching to a profile with no layout (a test on
      `BasicData`).
- [x] Without one, nothing changes (the existing first-launch and
      picker tests pass unchanged).
- [x] Hello, Grid has no `use_layout` call in `Title::update`, and
      `tests/it/profiles.rs` passes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a switch to a new profile with and without a default layout,
  and on `BasicData`.
- Integration: Hello, Grid's `tests/it/profiles.rs`.

## Completion notes

- `GameData::default_layout` (default `None`) names the layout used
  while the profile in use has none. `Ctx::new` starts in it and
  `Ctx::load_profile` (so `switch_profile`) falls back to it; a layout
  the keymap file lacks is ignored. It is never written into the
  profile's settings, so `saved_layout` stays `None`. `Ctx::with_storage`
  works the layout out again (the profile's saved one, else the default)
  unless the game set one with `use_layout` (a player's choice or new keys
  are the profile's, not the game's), so a launch opens where a
  switch would (CodeRabbit on #899). A private `LayoutFrom` in `Ctx`
  says which. `Ctx::refresh_keymap` works a profile's layout out again
  (its chosen one, else the one in its storage, else the one in use,
  else the default, else none, each only if the keymap file has it: a
  reordered file doesn't move a profile off the layout it plays with), and replaces a layout the
  game set that the file no longer has the same way: a watched keymap
  edit never leaves a short-path game with no keys, and a layout back in
  the file is used again (CodeRabbit on #899).
- `BasicData` returns its keymap file's first layout, and
  `BasicGame::ctx` drops its own `use_layout` call.
- Hello, Grid returns `LAYOUT`; the workaround in `Title::update` and the
  two `use_layout(LAYOUT)` calls after `Ctx::new` are gone.
- `Toy` gains a `default_layout` field (`None`) for the tests.
- Docs: a sentence in the book's *Actions* (Rebinding) and the
  `shuyi-input` skill.
- Deviation: none. The game has no `default_layout` and uses the layout
  picker (`gh search code --repo ibasho-corp/visions-of-shuyi
  'default_layout'`: no hit), so nothing in it changes.

Follow-ups: none
Coordinated: 2334 (#905 adds `GameData::fonts` and `Toy::fonts` to the same files, placed apart from `default_layout`; whichever lands second merges main and keeps both)
Guard: `a_profile_with_no_layout_keeps_the_games_default`,
`a_default_layout_the_keymap_lacks_is_ignored`,
`a_new_storage_works_out_the_layout_again_unless_the_game_set_it`,
`a_moved_default_leaves_the_layout_in_use`
(crates/ui/src/ctx/tests.rs)
and `a_short_path_game_keeps_its_keys_on_a_profile_with_no_layout`,
`a_reloaded_keymap_without_the_layout_in_use_falls_back_to_its_first`
(crates/ui/src/basic/tests.rs) cover every place the layout in use is set
from the settings (`Ctx::new`, `with_storage`, `load_profile`), for a game
with a default, a bad one and the short path.
Game: nothing to adopt, the game opens its layout picker (game#1164) and
sets no default; the new method has a default.
Behaviour: shuyi-ui: a game whose `GameData::default_layout` is `Some`
starts in it and keeps it after a switch to a profile with no layout; a
game without one sees no change.
