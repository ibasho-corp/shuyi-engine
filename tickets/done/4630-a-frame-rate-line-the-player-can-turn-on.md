---
id: "4630"
title: "The player can turn on a line with the frame rate, in any build"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
---

# 4630 — The player can turn on a line with the frame rate, in any build

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "One
   line with the frame rate and the GPU's time in a release build"). 4631
   adds the GPU's time to the line.
2. **The job:** a player who reports that a game runs badly can say how
   badly, and a developer sees the number in the build players have.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `Ctx::pacing()` gives a game the measured frames
   a second in every build, but nothing shows it. The debug view's readout
   is for builds with debug tools. So each game would write the line, its
   setting and its row in Options.
5. **An example from another genre:** nearly every action game has a "Show
   FPS" option.

## Nick input

None. It is off until the player turns it on, and a game shows the row only
if it lists it.

## Scope

**In:**
- `Settings::show_frame_rate: bool`, `false` by default, and
  `OptionRow::show_frame_rate()`, a toggle through `preview_settings` as
  `OptionRow::fullscreen()` is. Its text key is
  `options.row.show_frame_rate` ("Show frame rate"). Additive.
- While it is on, `Game` prints one short line in the console's top-right
  corner over the frame, as it prints the crank's hint: `60 fps`. The
  palette's roles color it. It is over the screens and under the debug
  tools.
- The number is `Pacing::fps`, taken once a second, so it can be read and a
  still picture stays still between two numbers. Before anything was
  measured there is no line.
- The line is part of the frame's buffer, so a screenshot has it, and a
  test and a replay give the same.
- The engine's saved record (`crates/ui/src/settings/saved.rs`) has the
  setting, at its default in an older record. The toy and hello-grid list
  the row.
- The book's `saves-and-settings.md` and the `shuyi-screen` skill.

**From 4161 (done)** (the engine saves its own settings): the setting is
one field of `Settings` and one of the engine's record. No game writes it.

**Either order with 4344** (the settings record's version): if 4344 is done,
the forms it changes raise their `VERSION` and get a fixture; if not, the
field is in 4344's version 1.

**Either order with 2351** (the engine's built-in English): if 2351 is
done, the row's English goes in the engine's own file; if not, in the
toy's `en.ron`, and 2351 moves it.

**Out (do not do):**
- The GPU's time (4631).
- Frame times, percentiles or a graph: the debug view's (2325).
- A key that turns it on: a game may bind one and set the setting.
- Another place or size for the line.

## Implementation steps

1. The setting, the row, the text key and the forms.
2. The line in `crates/ui/src/game.rs`, beside `draw_crank_hint`, with the
   number and when it was taken kept in `Game` by the frame clock.
3. The toy's and hello-grid's Options, the docs and the skill.

## Acceptance criteria

- [x] A headless game with the setting on and a report of 60 shows `60 fps`
      in the top-right corner. With it off, or before a report, the frame is
      byte for byte today's.
- [x] Reports of 60, 58 and 61 within one second change the line once.
- [x] It works in a build without debug tools (a test, or a release build
      checked by hand and written in the notes).
- [x] The row turns it on at once, and Discard turns it off again.
- [x] A settings file written before the change loads with it off.
- [x] A console too narrow for the line shows none, and nothing panics.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the number kept for a second; the corner on several consoles.
- Snapshot: the toy with the line, and its Options with the row.

## Completion notes

- **What shipped.** `Settings::show_frame_rate` (off by default),
  `OptionRow::show_frame_rate()` with the key `options.row.show_frame_rate`,
  and `Game::draw_frame_rate` in `crates/ui/src/game.rs`: `60 fps` in the
  top-right corner, `Text` on `Panel`, after the crank's hint and under the
  debug tools' gizmos. The toy and Hello, Grid list the row, after Frame
  rate.
- **4161 was done first** (its pull request #1180), so the setting is one
  field of the engine's one record (ADR-0268), and no game's form names it.
  This branch builds on 4161's.
- **The second** is counted on the game's clock (`Ctx::clock_ms`), so a
  paused game keeps its number. Turning the line off forgets it.
- **Without debug tools:**
  `a_report_of_60_shows_in_the_top_right_corner_of_each_console` runs with
  them off.
- **Hello, Grid's** golden rows "asset en.ron" and "fingerprint files" moved
  with its new English, and its golden session and Options shot were remade.
- Not looked at in a real window: the headless tests and snapshots cover the
  line.
- Guides: none, this adds no direction, module or move.
- Game: nothing to adopt, the setting is off until a game lists its row.
- Coordinated: 4161 (it owns the settings' saved form and lands first; this
  ticket writes against it), 3230 (keeps off its `skills/shuyi-screen`
  bullet and `frame-and-skins.md`), 4316 (its save sections of the book's
  chapter are left alone), 2323 (lands after and works around this line),
  2151 and 4173 (no shared file).

Follow-ups: none

Size: 1,581 counted lines, most of them 4161's, which this branch is built on and whose pull request lands first; this ticket's own are a few hundred.

Breaking: hello-grid: tests/golden/hello-grid.ron "asset en.ron" and "fingerprint files": the example's English has the Show frame rate row; only the example's table moves (and `tests/sessions/stage.session.ron` with it), and a game changes nothing.

Behaviour: shuyi-ui: the settings' saved text has `show_frame_rate` after `flashing`. A record written before reads it off.
