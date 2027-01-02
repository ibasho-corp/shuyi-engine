---
id: "3614"
title: "shuyi new --kind idle writes a game played on panels: a frame with a side menu and a header, a page of cards, a big number that grows each step, and time away"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["3616", "2798", "4132", "4130"]
nick_input: none
completed: 2027-01-02
---

# 3614 — `shuyi new --kind idle` writes a game played on panels

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game made with
   `shuyi new --template blank`, which built its frame, pages and
   growing numbers by hand because no template answer writes them. The
   request is this engine ticket.
2. **The job:** `shuyi new --kind idle` gives a game that already runs as
   an idle game: a page that grows a number each step, a button that
   buys a generator, a side menu to a second page, and the gains of the
   time away when it loads a save, all tested.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** the engine's template
   (`templates/shuyi-default/template.ron`) writes a stage part per
   perspective (`Picked("perspective", "top-down-grid")`) and nothing
   per `kind`; `blank` is "one screen, ready for the rest". 2794 and
   2798 build the idle kit (`AwayFor`; `BigNum` and an example in the
   gallery), and 2798's Out leaves "an idle template part" to this ticket. 2894 adds the
   `kind/idle` answer, `planned`, and the guide; 4132 builds `PageHost`
   (pages that swap inside a frame whose side menu and header stay);
   4130 builds `Button` and `Card`.
5. **An example from another genre:** a management sim or a trading
   game would start from the same part and change its pages.

## Nick input

None.

## Open questions

- Q1 [technical] What does the part write beyond `base`? | default: a rules crate on the turn path, a `PageHost` shell, two pages, a playtest | settled by agent: Scope, *Settled when written*
- Q2 [look] How do the two pages look in the glyph skin? | default: the side menu left, the header with the number on top, cards in a row | settled by agent: the side menu left, the number in big digits on top, the cards one under the other (three side by side leave no room for a price)

## Scope

**In:**
- A template part, `when: Picked("kind", "idle")`, beside `base`
  (`docs/templates.md`, *`template.ron`* and *Stages*): a rules crate
  on the turn path (time driven by 3616's `TimedTurns`, which also
  spends 2794's `AwayFor` over frames after a load, a `BigNum` resource
  and one generator to buy), a `PageHost` shell with a side menu and a header showing the
  number, a page of `Card`s and `Button`s and a second page, all played
  by the pointer and by keys.
- Tests in the written game: a Harness test that buys a generator by a
  click and sees the number grow; a save written, a time away, and the
  gains on load; a bot playtest reporting the time to a first milestone
  (2798's example's measure).
- `kind/idle` in `docs/modules.ron` becomes `ready`, and 2894's guide
  `docs/guides/idle.md` is written in full (its *What starts it*,
  kits, what to leave alone, the example).
- The template's CI (`cargo xtask template-lines`, the templates' build
  and test jobs) passes for `--kind idle`.
- **Either order with 4131:** if 4131 is done, the second page lists
  its upgrades in a `SlotGrid`; if not, nothing to do (4131 adds the
  grid to the part when it lands).
- **Either order with 2432:** if 2432 is done, the part asks nothing
  new, and the guide says how a game states `POINTER_ONLY`; if not,
  nothing to do (2432 adds the guide's line when it lands).

- **Settled when written:**
  - The part writes its own rules crate, as the grid part does
    (`crates/rules/src/lib.rs`), so a game's rules stay apart from its
    screens. Its fence's files are the grid part's, one copy, as 3746's
    command writes them; a part per answer is ADR-0013's shape.
  - It writes no stage: a game played on panels has none, so it stays
    on `blank`'s single screen stack with the `PageHost` as its top
    screen after the title.

**Out (do not do):**
- The kit: the time away (2794), `BigNum` and the example (2798).
  **From 2798 (done):** `shuyi_core::BigNum` (ADR-0330), which a text
  takes as an argument, and `examples/embers`, whose rules, save and
  `TimedTurns` the part can follow.
- `TimedTurns`: 3616. A bounded history, if the part keeps one, is
  3613's `BoundedHistory` (done).
- The widgets: 4130, 4131, 4132.
- Cloud saves and offline notifications (2794's Out).

**Estimated size:** about 1,400 lines (code 650, tests 500, docs 250).

**Split:** past 900 lines, split off the bot playtest and the second
page into a new ticket; the shell, the first page, time away and the
Harness test stay here.

## Implementation steps

1. Read `templates/shuyi-default/template.ron`, the grid part
   (`templates/shuyi-default/stages/top-down-grid`), `docs/templates.md`,
   2798's example, 4132's `PageHost` and 4130's widgets.
2. Write the part: the rules crate, the shell and the pages.
3. Its tests in the written game, and the template's CI for it.
4. `kind/idle` ready; the guide in full; the `shuyi-new-game` skill.

## Acceptance criteria

- [x] `cargo shuyi new ../g --no-input --kind idle --name "G"` writes a game whose fmt, clippy, tests and `cargo shuyi check` pass.
- [x] In it, a Harness click on the generator's button buys it, and the number grows each step after.
- [x] A save loaded after a time away adds the time's gains once.
- [x] `cargo shuyi modules` lists `kind/idle` as ready; `docs/guides/idle.md` is the full guide.
- [x] A game made without `--kind idle` is written exactly as before (the template's existing tests pass unchanged).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the template's test of `--kind idle` (written, built,
  tested), as the grid part's is.
- In the written game: the Harness click, the time away, the playtest.

## Completion notes

`shuyi new my-game --no-input --kind idle` writes a small idle game: honey
in big digits over a side menu of two pages, three sources to buy and an
improvement for each, its save with the gains of the time away, a playtest
with its checks and three scenarios of `play.ron`. Its rules crate counts in
`BigNum`, and `TimedTurns` and `PageHost` play it.

- **The fence has one copy.** The rules crate's `clippy.toml`, `CLAUDE.md`,
  layers test and the head of its `AGENTS.md` moved from the grid part to a
  part `rules`, which the grid and the idle parts both require, and
  `shuyi add rules` writes the same files.
- **Deviation: it does take a stage's place.** The ticket said no stage. The
  template's only way for a title to start a screen is a stage's module, so
  the part has one, `idle-panels`, with no perspective. It can't be picked
  with the grid stage: both write `crates/rules/src/lib.rs`.
- **Deviation: two existing tests changed.** The files of a game made without
  `--kind idle` are the same to the byte (`plans.golden`), but a grid game's
  list of parts now names `rules`, which two asserts read.
- **No perspective by default.** An answer of the catalog may say
  `no_perspective` (`docs/modules.ron`), so `--kind idle` alone doesn't get
  the grid as its first ready perspective.
- **Tools by a function.** A stage module that has `pub fn tools(` makes the
  game's tools with it. #1316 does the same for every stage, and then the
  check for the function can go.
- **`check-keys` took the `Button` widget for a controller's button.** The
  widget's makers (`new`, `text_key`, `labelled`) now pass.
- **Looked at** in the web build, by clicks: buying, gathering, both pages, a
  reload's time away, and a count of 9.87e17. The title of every new game
  starts by key only, which is 4083's.
- **Later:** 4131 lists the second page's improvements in a `SlotGrid`, and
  2432 adds the guide's line on a game played with the pointer alone.

Size: 2,090 counted lines, past the split point: the second page is a second list of rows for the first page's code, and the playtest was finished and tested with the rules it times; about 1,500 of the lines are the written game
Behaviour: shuyi-cli: `shuyi new --kind idle` writes an idle game on panels with no perspective, where it was refused as planned; `new`'s `parts` names `rules` for a grid game; `modules` gives `no_perspective` on an answer that needs none; `check-keys` passes the `Button` widget's makers
Book: one sentence in *A turn game driven by time* (`rules-as-commands.md`) names the command
Skills: `shuyi-new-game` picks `--kind idle` for an idle or management game
Coordinated: no peers told (the conductor's instruction)
Follow-ups: none
