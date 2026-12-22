---
id: "3240"
title: "The player's pick of the picture: sharp pixels or fill the screen, an options row and a saved setting"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: ["2333"]
nick_input: none
completed: 2026-12-22
---

# 3240 — The player's pick of the picture

## Context

Split off 2333 at its step 7 (its PR passed about 600 counted lines
without it). 2333 built the placement (`ScaleMode`, `place`,
ADR-0140), `GameSettings::DEFAULT_SCALE`, `Frame::scale` and the sharp
drawing in `shuyi-app`; a frame carries the game's default today. This
ticket lets the player choose, as `frame_cap` lets them choose the frame
rate (2321, done: the shape to copy).

The game that asked for 2333 (Visions of Shuyi, game#1320) sets its own
default; whether it offers the row is its own choice, through its
`engine-change` skill. A farming game or a platformer that fills the
window by default wants the same row for players who prefer pixels
square.

## Nick input

None. A game opts in to the row.

## Open questions

- Q1 [technical] How does a short-path game's own scale reach "no pick
  yet" and "Restore defaults", when `Settings::<()>::default()` and a
  saved form without `scale` know only the constant `DEFAULT_SCALE`? |
  default: an `Option`, as `language` is, and the game's data answers |
  settled by agent: Scope, `Settings::scale` and `GameData::default_scale`
- Q2 [fact] Are 2110, 2314, 2351, 4161 and 4162 done? | default: no, so
  each *if not* branch holds | settled by doc: tickets/open/ holds all five
  (4161, 4162, 2110, 2314, 2351)

## Scope

**In:**
- `Settings::scale: Option<ScaleMode>` (`crates/ui/src/settings.rs`),
  beside `frame_cap`: `None` until the player picks, as `language` is.
  `GameData::default_scale` is the game's own (its settings'
  `DEFAULT_SCALE` unless the game's data says another), and
  `Ctx::scale_mode` the one in use. "Restore defaults"
  (`Settings::restored`) gives `None`, so the game's own.
- `present_game` (`crates/platform/src/app.rs`) sets `Frame::scale` from
  the settings in place of `DEFAULT_SCALE`; the loading card keeps the
  default (the settings aren't read yet).
- **`BasicGame::scale(ScaleMode)`** (`crates/platform/src/basic.rs`): the
  scale a short-path game starts with, as `.background(…)` sets what it
  does without focus. A short-path game's settings are `()`, whose
  `DEFAULT_SCALE` is `Integer`, so today it can't choose to fill the
  window (found by Wurmvor Idle, the audit of 2026-12-21). The builder's
  value reaches the first frame, the loading card and "Restore defaults".
  `check --target` compares it with `shuyi.ron`'s targets once 3242 is
  done, which builds that comparison.
- `ScaleMode::key`: the options screen's text key of each, as
  `TextSpeed::key` gives (`options.value.sharp`, `options.value.fill`).
- `OptionRow::scale()`: a choice row built with `OptionRow::choice` if
  2314 is done, else written like `OptionRow::text_speed`; label
  `options.row.scale` ("Picture"), values "Sharp pixels" and "Fill the
  screen". The English goes in the engine's `crates/ui/lang/en/ui.ron`
  if 2351 is done, else in the toy's and hello-grid's `en.ron`.
- `scale` in the toy's `File`, hello-grid's saved form
  (`examples/hello-grid/src/settings.rs`) and the `()` form's
  `EngineOnly` (`impl GameSettings for ()`), each `#[serde(default)]`
  so a file without it loads with the default; with 2110 done, a new
  `VERSION` of the `()` form and its fixture, as its guard asks.
- **Either order with 4161:** if 4161 is done, the engine writes its own
  fields in one place: add `scale` there, and in no game's form. If not,
  add it to the three forms as above, and 4161 moves it.
- **Either order with 4162:** if 4162 is done, a short-path game may have a
  settings type of its own: it says its scale there or in the builder, and
  both at once is an error that names them. If not, 4162 adds that rule.
- hello-grid's options screen gets the row after the map look; the
  templates don't.

**Out:** a different default per target; a remembered window size
(3044); the Fit capture (ticket 3241).

**For the game:** additive. `Settings` gains a public field but already
has a private one, so no game builds it field by field. The game's PR
that moves the pin follows this one.

**Estimated size:** about 600 lines (code 250, tests 240, docs 60, text
50).

## Implementation steps

1. Read `settings.rs`, `toy.rs`, `screens/options.rs`, 2321's
   `frame_cap` row and settings, and `examples/hello-grid/src/settings.rs`.
   Check which of 2110, 2314 and 2351 are done.
2. Add `Settings::scale`, its default and `restored`, and `ScaleMode::key`.
3. Set `Frame::scale` from the settings in `present_game`.
4. Add `OptionRow::scale` and its text; the row on hello-grid's options
   screen.
5. Save it in the toy's, hello-grid's and `()`'s forms.
6. Docs: `docs/platform-backends.md`'s `frame.scale` line says it is the
   player's setting; the ADR-0140 index row notes this ticket.

## Acceptance criteria

- [x] `OptionRow::<Toy>::scale()` steps between the two values and sets
      `Settings::scale`; `Settings::restored()` gives back the toy's
      `Fit` (`Ctx::scale_mode`).
- [x] A `Harness` test: the toy's presented frame carries `Fit`; after
      `Settings::scale` is set to `Integer`, it carries `Integer`.
- [x] A toy settings file without `scale` loads with none picked, so the
      toy's `Fit`.
- [x] A short-path game with `.scale(ScaleMode::Fit)` shows its first frame
      and its loading card filling the window, and "Restore defaults" comes
      back to `Fit`. Without the call it starts at `Integer`, as today.
- [x] hello-grid's options test (`tests/it/options.rs`) lists
      `options.row.scale` after `options.row.look`.
- [x] All gates in the `run-gates` skill pass: the fast ones and the
      touched crates' clippy and tests locally, the rest in CI.

## Tests required

- Unit: `Settings::default()` and `restored()` with the toy's default;
  the row; the saved forms with and without `scale`.
- Integration: the `Harness` test above; hello-grid's options test.

## Completion notes

The player picks how the picture fills the window:

- `Settings::scale` (`Option<ScaleMode>`), saved in the toy's,
  hello-grid's and the engine's `()` forms; a file without it reads as
  none picked. `Ctx::scale_mode` is the one in use, and `present_game`
  puts it on `Frame::scale`.
- `GameData::default_scale`, by default the settings' `DEFAULT_SCALE`.
- `BasicGame::scale(ScaleMode)` and `scale_mode()`, over
  `BasicData::scale` (its data's `default_scale`) and `Start::scale` (the
  loading card); the dialogue preview takes it too.
- `OptionRow::scale` (`SCALE_ROW`, "Picture") and `ScaleMode::key`, with
  their English in the toy's and hello-grid's `en.ron`. hello-grid's
  options show the row after the map look.

Deviations:

- **`Settings::scale` is an `Option`**, not a `ScaleMode` that
  `Settings::default()` fills (Q1). A saved form and `restored()` see only
  the constant `DEFAULT_SCALE`, which for `()` is always `Integer`: a
  short-path game that fills the window would have gone back to `Integer`
  on "Restore defaults" and on every settings file saved before this
  change. Picking the game's own value in the row is no pick, so stepping
  there and back asks nothing on leaving.
- **`check --target` doesn't compare the scale yet.** No comparison
  exists for any game: 3242 builds it, and now says it reads
  `BasicGame::scale_mode`.
- ADR-0140 is accepted and already names this ticket, so it and its index
  row are unchanged.
- hello-grid's options are a row longer: its `options` shot's keys, its
  snapshot and the tests that walk to Key bindings changed with it.

Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi`
for `DEFAULT_SCALE`, `impl GameSettings`, `.scale()` and
`Presented::Game`): it sets `DEFAULT_SCALE` to `Fit` and has a saved form
of its own, which doesn't hold `scale`, so its frames stay as they are. If
it offers the row, its form must save `scale` too.

No break of the public API: `Settings` can't be built field by field
outside the engine (`layout` is private), and `Start` is
`#[non_exhaustive]`.

Breaking: hello-grid: tests/golden/hello-grid.ron "asset en.ron" and "fingerprint files": the example's English has the Picture row; only the example's table moves (and `tests/sessions/stage.session.ron` with it), and a game changes nothing.

Behaviour: shuyi-ui: the engine's `()` settings form writes one more field, `scale` (`None` until the player picks).

Book: `site/content/learn/book/saves-and-settings.md` has a paragraph on the setting, its row and `BasicGame::scale`.

Skills: `shuyi-screen` names the Picture row, its text keys and where a game says its own scale.

Game: nothing to adopt, its default already fills the window; offering the row is its own choice.

Coordinated: 3079 (it landed first, and this merged `main` after it; the shared `docs/platform-backends.md` is edited in other paragraphs), 4250 told, no answer; 4077's intent has no file of this ticket's; 3747 told which `crates/ui` files this ticket holds

Follow-ups: none new; 3242 (the check compares a short-path game's scale), 4161, 4162, 2314 and 2351 say what they take from here
