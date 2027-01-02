---
id: "4043"
title: "A turn game's playtest plan and the solver's line bot"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4043 — A turn game's playtest plan and the solver's line bot

## Context

The box pusher is the release smoke test's task and its reference
(`evals/tasks/box-pushing.ron`, `site/tutorial/10-ship`). The outside
review of 2026-12-16 found it long for a Sokoban. Its code is 975 lines
by 2921's script against 2921's target of 926, and its `tools.rs` is
the biggest file after the board (160). Two parts of that file are not
the game's:

- **`LineBot`** (30 lines: the struct, `new` and `impl Bot<Puzzle>`).
  It plays a shortest winning line found by `search::solve_keyed`, and
  maps `Solve::Exhausted` and `Solve::LimitReached` to messages. The
  smoke run's agent wrote one too: it added "a solver bot, since a
  random one never wins" (`evals/smoke/91fefa9b.md`). Any puzzle with
  no luck needs the same bot.
- **A try built by hand** (about 25 lines in `playtest_plan`):
  `PlaytestPlan::new` with a closure that calls `bots::play`, fills
  `Tried` and `PlayedTry`, and serialises the record. The grid template
  does the same in `bot_try` and `playtest_plan` (30 lines,
  `templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs:132-166`),
  and so does tic-tac-toe's reference (`evals/references/tic-tac-toe/.../tools.rs:120-151`).

The core already has the turn runner: the `Entrant` trait
(`crates/core/src/bots/playtest.rs:93`) and `play_try` (`:791`). Unlike
tick games (`PlaytestPlan::ticks`, `crates/cli/src/game.rs:297`), no
plan constructor uses them, so every turn game writes the try itself.

3762 hands a turn game's replay and checks to `BasicTools`, and keeps
the book's `LineBot` and its plan. This ticket moves those into the
engine: 3762 is done, so the plans are the functions the template, the
book and the reference give `with_playtest`. Either order with 4042
(whichever lands second uses the other's `playing`).

**The reference's measure is wrong.** Tic-tac-toe's `bot_try` says it
measures "the empty cells left", and counts `board.legal_commands()`
after the game has ended (`tools.rs:138`). A finished board has no legal
command (`Board::check` answers `Error::Over`,
`evals/references/tic-tac-toe/crates/rules/src/lib.rs:164`), so a game won
on turn 5 measures 0, not 4.

Amended 2026-12-22 (audit): the reference's measure is fixed as it moves,
and `BotEntrant` hands its bots their own seed, so a new entrant can't
share the stage's luck.

## Nick input

None.

## Open questions

- Q1 [technical] Does `LineBot` offer both searches (`solve` over whole states and `solve_keyed` over keys)? | default: yes, `LineBot::solve` and `LineBot::solve_keyed`, as `search` offers both | open
- Q2 [technical] What does `LineBot` play past the end of its line? | default: the first of `legal_commands()`, as the tutorial's does. `play` never asks a bot of a game that is over (the `Bot` contract), so a game with no legal command never reaches it | open

## Scope

**In:**
- `LineBot<R: TurnRules>` in `crates/core/src/bots.rs` (or
  `bots/line.rs`): `LineBot::new(commands)`, `LineBot::solve(start,
  goal, limits)` and `LineBot::solve_keyed(start, goal, limits)`,
  returning `Result<Self, NoLine>`. `NoLine` says the level can't be
  won (`Exhausted { states }`), the search stopped (`LimitReached {
  states }`) or the rules failed (the `SolveError`), with the
  tutorial's messages as its `Display`. `#[non_exhaustive]` where it
  may grow (ADR-0039).
- `BotEntrant<St, R: Sides>`, an `Entrant` built from a name, a start
  (`fn(&St, u64) -> R`) and a boxed `Fn(u64) -> Vec<(R::Side,
  Box<dyn Bot<R>>)> + Send + Sync`, with `.with_measure(...)` and
  `.with_record(Fn(u64, &[R::Command]) -> Option<String>)`.
- `BotEntrant` calls its bots function with `bot_seed(seed)`, not the
  try's seed, and its docs say the seed is the bots' own (ADR-0135
  section 5: the entrant decides). `start` and `with_record` still get
  the try's seed. The grid template then drops its own `bot_seed` call,
  which keeps its numbers. Tic-tac-toe's second bot draws from
  `bot_seed(seed.wrapping_add(1))` today (`tools.rs:135`), which the
  handed seed can't give: it takes the handed seed plus 1, wrapping, so
  its picks change.
- `PlaytestPlan::turns(title, stage, entrants, checks)` in
  `crates/cli/src/game.rs`, the turn twin of `ticks`: each try played
  by core's `play_try`, its commands counted, and its record from
  `Entrant::record`.
- The book's steps 09 and 10, the grid template's part and
  tic-tac-toe's reference move onto them. The book keeps its
  `LevelRecord`, the template its `StageRecord` and its measure.
  Chapter `09-test.md`'s *A bot* section teaches the engine's
  `LineBot`.
- Tic-tac-toe's measure counts the cells where `board.at(pos)` is `None`.
  `with_measure`'s docs say that a finished game lists no legal command,
  so a measure reads the state.
- **Either order with 4518** (the balance skill's example): if 4518 is
  done, move the skill's `Hero` onto `BotEntrant`, and let 4518's xtask
  check accept a file that builds one; if not, nothing to do (4518 writes
  the example on `BotEntrant` when it lands).
- **Either order with 3476:** if 3476 is done, the count of
  `site/tutorial/10-ship`'s lines leaves out the few that wire `solve`; if
  not, nothing to do (3476 gives both counts when it lands).
- **Either order with 3482:** if 3482 is done, `BotEntrant` also takes
  `.with_stall_key(...)` (its `Entrant::stall_key`), and the grid template
  names its piece's tile with it; if not, nothing to do (3482 adds both
  when it lands).

**Out (do not do):**
- `BasicTools` for turn games: 3762.
- Tick games: 4042.
- `examples/hello-grid`: it shows the long form on purpose (ADR-0036).

**Estimated size:** about 1,100 lines (code 300, tests 350, template,
tutorial and reference 200, the book and skills 250).

**Split:** past 1,000 lines, split off step 5 (the book's steps 09 and
10 and chapter 09) into a new ticket.

## Implementation steps

1. Read `bots.rs` (`Bot`, `play`, `RandomBot`), `bots/playtest.rs`
   (`Entrant`, `play_try`, `Tried`), `search.rs` (`solve`,
   `solve_keyed`, `Solve`, `Limits`) and the tutorial's `tools.rs`.
2. Write `LineBot` and `NoLine`, with tests over
   `crates/core/src/bots/fixtures.rs`' rules.
3. Write `BotEntrant`.
4. Write `PlaytestPlan::turns`, with a test that it gives the same
   `PlayedTry` as the grid template's `bot_try` for the same seed.
5. The book: rewrite steps 09 and 10's bot and plan, re-record them
   (`cargo xtask tutorial-steps --record 09`, then `10`), and update
   chapter 09.
6. The grid template's part and tic-tac-toe: `bot_try` goes, and
   `playtest_plan` builds a `BotEntrant` and calls `turns`.
7. The `shuyi-balance-bots` and `shuyi-stage-grid` skills.

## Acceptance criteria

- [ ] `grep -rn "struct LineBot\|PlayedTry::new" templates site/tutorial evals/references`
      finds nothing.
- [ ] The box pusher's `cargo shuyi playtest --tries 5` wins every try,
      and `cargo shuyi replay` of its record agrees at every step.
- [ ] A fresh `shuyi new --template grid` game's playtest gives the same
      JSON for the same seeds as before the change.
- [ ] In tic-tac-toe's reference, a try won on turn 5 measures 4 empty
      cells, and a draw 0 (a test in its `tests/stage.rs`).
- [ ] `LineBot::solve_keyed` on a walled-in level gives
      `NoLine::Exhausted`, and a search past its limit gives
      `LimitReached`.
- [ ] A recording `BotEntrant`'s bots function never gets the seed
      `start` got (a test).
- [ ] `site/tutorial/10-ship`'s code lines (`cargo xtask template-lines
      site/tutorial/10-ship --json`) are at least 35 fewer than 975, and
      `cargo xtask tutorial-steps --check` passes.
- [ ] `cargo xtask template-lines --check` passes, and the grid
      template's lines are fewer than before. If 3464 is done, the
      rows it names are lowered.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `LineBot` plays a solved line to the win, falls back past its
  end, and refuses a level that can't be won. `BotEntrant` with and
  without a measure or a record. `PlaytestPlan::turns` over a fixture.
- Property: for any seed, `PlaytestPlan::turns` with a `BotEntrant`
  and the hand-built closure it replaces give equal `PlayedTry`s.
- Snapshot / integration: the tutorial's `tests/tools.rs` and the grid
  template's `tests/stage.rs` pass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
