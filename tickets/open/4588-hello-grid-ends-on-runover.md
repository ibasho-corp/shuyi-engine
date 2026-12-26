---
id: "4588"
title: "Hello, Grid ends its stage on the engine's `RunOver` and centres its text with the engine's helpers"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["area:hello-grid"]
---

# 4588 — Hello, Grid ends its stage on the engine's `RunOver`

## Context

Found by the audit of 2026-12-22. The `shuyi-screen` skill tells an agent
not to write a pause menu or a game-over screen by hand, but to push the
engine's (`skills/shuyi-screen/SKILL.md`, about line 303). Hello, Grid, the
engine's example of a grid game, which `shuyi docs` serves to agents, still
writes one by hand:

- `End`, `EndChoice`, `END_ITEMS` and its `Screen`
  (`examples/hello-grid/src/screens.rs:363-457`, 95 lines), and `EndView`
  and `paint_end` (`src/skin.rs:47-58` and `190-203`, 26 lines). It offers
  what `RunOver` offers: play again, or the title.
- 3275 (done) wrote `RunOver` and moved Snake onto it, not this example.

`skin.rs` also has its own `centred`, `line`, `line_styled` and `help`
(60-105). They count characters where the engine's `print_centered` and
`print_centered_styled` (`crates/ui/src/screens.rs:50`, `:59`) count cells
and cut at the edge. A line of Japanese would stand too far right.
`paint_title` sizes its box the same way (line 126). The example ships
English only, so no player sees it today; a game copied from it would.

**What changes to look at.** The end becomes a box over the finished map
instead of a screen of its own. Its title is in the highlight colour
whether you won or were caught (`screens/run/glyph.rs:100`), where today
the two differ. Cancel now goes to the title. The words still say which
end it was.

**Either order with 2351:** if 2351 is done, the engine's English has
`over.again`, `over.title` and `over.help`: add none of them to
`files/en.ron`. If not, add the three there, as Snake's has them.

**Either order with 2353:** if 2353 is done, its walk in
`tests/it/pseudo.rs` names the screen `end`: make it `over`. If not,
nothing to do (2353 walks `over`).

## Nick input

None.

## Scope

**In:**
- **The stage pushes `RunOver`.** `StageScreen::walked`
  (`src/screens/stage.rs:366`) returns `Transition::Push` of
  `RunOver::new(Label::key("end.won" or "end.caught").with_arg("turn",
  turn))`, from a small function `over(outcome)` in `screens.rs`, as
  Snake's (`examples/snake/src/screens.rs:354`).
- **The stage reads the answer.** `uncovered` (`stage.rs:487`) takes a
  `bool` today, and `ScreenResult::take` uses the result up, so it can't
  try two types. It asks the rules first: with
  `self.stage.outcome().is_some()` it takes a `RunChoice` (`Again`
  replaces the stage with a new one, anything else pops); otherwise it
  takes the `Leave` question's `bool` as now.
- **Nothing of a live stage shows under the box:** with an outcome,
  `scene` gives no cursor and `view` an empty help line, as both already
  do while a piece walks.
- Remove `End`, `EndChoice`, `END_ITEMS`, `EndView`, `paint_end` and the
  keys `end.again`, `end.title` and `end.help`. `end.won` and `end.caught`
  stay.
- Remove `centred`, `line` and `line_styled` for the engine's two helpers.
  `help` stays as the one line that prints on the last row through them.
  `paint_title` measures the name with `text_width` and the buffer's
  widths.

- **Either order with 4197** (`Menu::update` takes a whole frame): if 4197
  is done, the end's call of it goes with the screen; if not, nothing to do
  (4197 moves the title's menu alone).

**Out (do not do):**
- `Leave`: it is a question on one row over the stage, which no engine
  screen is.
- The title and its pointer: it is a `Menu` already.
- A colour for `RunOver`'s title, or any change to the engine.

## Implementation steps

1. `screens.rs` and `stage.rs` as above. `screens::all` lists
   `over(Outcome::Won { turn: 1 })` in `End`'s place. Fix both files' `//!`
   docs, which name `End`.
2. `skin.rs`, and its test `the_end_clears_the_help_on_a_short_console`:
   make it check that `RunOver` on the Playdate's 50 × 15 console draws its
   title, both rows and its help inside the frame.
3. `files/en.ron`; `play.ron`'s `win` and `lose` (lines 12 and 13), whose
   `/top_screen` is now `"over"`.
4. Tests: `playthrough.rs` (140-192) reads `["title", "stage", "over"]`,
   the outcome from `stage(&h).stage.outcome()` and the headline from the
   snapshot; `pointer.rs:63-65` the same; `controls.rs:22` lists `over`.
5. Look at the `end` text snapshot, rename it `over`, and accept it.

## Acceptance criteria

- [ ] Winning and being caught each leave `["title", "stage", "over"]`,
      with the words of `end.won` or `end.caught` and the turn on screen.
- [ ] Play again gives a new stage with its scene, on the next seed; Back
      to the title, and Cancel, give `["title"]`. By the keys and by a
      click.
- [ ] Answering the `Leave` question works as before, yes and no.
- [ ] With `RunOver` up, the snapshot shows no cursor and no help line of
      the stage.
- [ ] A test prints a name of wide characters with the title's painter and
      finds it centred by cells, inside its box.
- [ ] `rg "\bEnd\b|EndView|END_ITEMS|chars\(\)\.count"` over
      `examples/hello-grid/src` finds none of the removed code.
- [ ] `cargo shuyi check --target all` and `cargo shuyi verify` pass from
      the example's folder.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the example's clippy and tests pass locally.

## Tests required

- Unit: `RunOver` on the Playdate's console; the wide name in the title.
- Integration: the playthroughs to each end by keys and by pointer; the
  `Leave` question's tests, unchanged.
- Snapshot: `over`, in place of `end`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
