---
id: "4630"
title: "The player can turn on a line with the frame rate, in any build"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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
- The `()` form and the toy's save the setting, with a default for an older
  record. The toy and hello-grid list the row.
- The book's `saves-and-settings.md` and the `shuyi-screen` skill.

**Either order with 4161** (the engine saves its own settings): if 4161 is
done, the setting is one field of the engine's own form; if not, it is
added to each form named above, and 4161 moves it.

**Either order with 2110** (saved forms with versions): if 2110 is done,
the forms it changes raise their `VERSION` and get a fixture; if not, the
field is in 2110's version 1.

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

- [ ] A headless game with the setting on and a report of 60 shows `60 fps`
      in the top-right corner. With it off, or before a report, the frame is
      byte for byte today's.
- [ ] Reports of 60, 58 and 61 within one second change the line once.
- [ ] It works in a build without debug tools (a test, or a release build
      checked by hand and written in the notes).
- [ ] The row turns it on at once, and Discard turns it off again.
- [ ] A settings file written before the change loads with it off.
- [ ] A console too narrow for the line shows none, and nothing panics.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the number kept for a second; the corner on several consoles.
- Snapshot: the toy with the line, and its Options with the row.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
