---
id: "4558"
title: "The checks every game must pass are one line from `shuyi-cli`, not about 400 copied test lines in the template, the examples and the book"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src", "templates/shuyi-default/**", "examples/snake/tests", "examples/trails/tests", "site/tutorial", "evals/references/tic-tac-toe"]
---

# 4558 — The checks every game must pass are one line

## Context

Found by the audit of 2026-12-22, four times, by reading.

Some tests in a new game say nothing of that game: its files check clean,
its controls fit every target, a recorded session replays, a playtest's
records replay. Each game carries its own copy, frozen on the day it was
made, so a stronger check in the engine never reaches it. An agent that
replaces a stage has to pick these apart from the stage's own tests; the
tic-tac-toe reference shows it, which kept near copies of them.

Counted by line ranges on 2026-12-22, kept by hand:

| Where | Lines | About |
| ----- | ----- | ----- |
| the base's `tests/it/main.rs:142-251` | 108 | sounds, `check`, quit, targets, a session |
| the grid part's `tests/stage.rs:178-182`, `:363-401`, `:445-469` | 69 | `check` again, bots' records, targets again |
| `evals/references/tic-tac-toe/crates/game/tests/stage.rs` | 63 | the same three |
| `site/tutorial/01-new`'s `tests/it/main.rs` | 57 | `check`, quit, targets |
| `examples/snake/tests/it/contract.rs` and `tools.rs` | 55 | `check`, targets, and tests of `BasicTools` itself |
| the same two in `examples/trails` | 55 | the same |

That is about 400. The nine later steps of the book repeat step 1's, but
are generated. A grid game's `cargo test` runs `check` and the target
check twice, once in each file, and its `ci.yml:75-78` runs both again.

The tests of `--seed`, an unknown option, the option list and the one-bit
look in Snake and Trails repeat `crates/cli/src/basic/tests.rs:501-608`,
which tests them on `BasicTools`.

## Nick input

None.

## Scope

**In:**
- `crates/cli/src/game_tests.rs`: one public function for each check, over
  `&dyn GameTools`, the project's root or the `BasicGame`, which panics
  with what broke:
  - `files_are_clean`: `check` is ok, and read the text against the font;
  - `controls_fit_every_target`: `shuyi.ron` lists a target, `check
    --target all` is ok, and `Controls::fit` finds nothing on each, which
    covers a screen that declares no actions;
  - `menu_sounds_play`: each cue of `AudioConfig::DEFAULT` has a file that
    decodes;
  - `a_recorded_session_replays`: from the game's real start;
  - `playtest_records_replay`: a few tries, each record replayed to the
    outcome the bots saw. A game with no playtest passes.
- `shuyi_cli::game_tests!(game::game, game::stages::tools)`, which writes
  one named `#[test]` for each, so a failure names itself.
- The base, the grid part, the tic-tac-toe reference, `01-new` (then
  `cargo xtask tutorial-steps --write`), Snake and Trails use it, and
  their copies go. Each keeps what is its own: Snake's list of targets,
  its scene, its pause, its missing files.
- Snake's and Trails' tests that repeat `basic/tests.rs` go, each after
  checking that the engine's test covers it. `run_says_the_game_quit…` is
  about the engine's `run`: it moves to `shuyi-cli`'s tests unless one is
  there.
- The `shuyi-test` skill lists the checks, and says that each function can
  be called alone by a game that differs.

**Out (do not do):**
- The help line's colour test and the crash record's: they need the
  stage's own view and its pending command, so they stay in the game.
- Pausing on a lost focus: the test needs a way into each game's stage.
- Moving the title's tests to `tests/title.rs` (4085 does it).
- The grid tests' own map (4557 does it).
- Hello, Grid, which writes its own `GameTools` on purpose.

## Implementation steps

1. Write the functions and their tests on broken fixture games.
2. The macro, with `$crate` paths, so a game needs no new import.
3. The template, both parts, and `plans.golden`; then a fresh `blank` and
   `grid` game's `cargo test`.
4. The reference, the examples, the tutorial. The box pusher's pages show
   lines of `tests/it/main.rs` by anchor: keep the anchors, or change the
   pages.
5. The skill, and `docs/templates.md`.

## Acceptance criteria

- [ ] For each check, a fixture game broken in that one way fails exactly
      the test of that name, with the file, screen, target or record in
      the message.
- [ ] A fresh `blank` and a fresh `grid` game each list the five names
      once in `cargo test -- --list`.
- [ ] `git grep -n "every_sound_the_menus_play" -- templates site/tutorial`
      finds nothing.
- [ ] The completion notes give the test lines before and after for each
      row of the table: at least 300 fewer by hand, and the new module's
      own size.
- [ ] No test name of `basic/tests.rs` was lost, and each test removed
      from Snake or Trails is named beside the one that covers it.
- [ ] `cargo xtask api` takes the new items as additions.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the broken fixture of each check, through `catch_unwind` or
  `#[should_panic(expected = …)]`.
- Integration: CI's `templates`, `tutorial` and `eval` jobs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
