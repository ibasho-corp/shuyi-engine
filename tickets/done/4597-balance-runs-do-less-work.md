---
id: "4597"
title: "Balance runs do less work for the same answer: a copy checked once a game, a setting dropped once it can't win, and tools built with optimization on request"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4597 — Balance runs do less work for the same answer: a copy checked once a game, a setting dropped once it can't win, and tools built with optimization on request

## Context

Small requests from a game on the engine, all about how long its balance
runs take or where their report can be made.

1. **The game tickets:** game#1624, game#1689 and game#1021. None is a
   blocker of this one.
2. **The job in one sentence:** the same playtest and autobalance answers,
   sooner. (The report made by a tool of the game's own moved to 4655.)
3. **No friction review.** Measured by the game: one autobalance search
   takes 40 minutes to 2.5 hours, and its bots run 8 to 10 times slower in
   an unoptimized build. What each item below saves was **not** measured,
   so step 1 profiles first.
4. **The generic shape:**
   - `checked_copy` (`crates/core/src/bots/rollout.rs`) lists a copy's
     legal commands and compares them with the root's for each sample of
     each decision, in release builds too.
   - `autobalance_by` (`crates/core/src/bots/balance.rs`) plays every try
     of every entrant at a setting, though the search only asks whether
     its distance is below the best one so far.
   - The MCP server builds the game's tool program with `cargo run` and no
     profile (`GameProgram::cargo_args`, `crates/cli/src/project.rs`;
     `crates/cli/src/mcp/child.rs`), so an agent's `playtest` is always a
     dev build.
   - A playtest's lines for people are made in `shuyi-cli`
     (`contract/playtest.rs`: `text` and `brief` are public; what counts
     the outcomes and measures into a `Played` isn't), so a small tool that
     ships beside a game can't print them without the whole command.
5. **An example from another genre:** a card game tuned by bots, whose
   modders run the same report on their own decks.

## Nick input

None.

## Scope

**In:**
- **The copy's check once a game in release.** Debug builds check every
  copy, as now. In release a bot checks its first decision of a game. The
  panic's message stays. An amendment of the ADR that asks for the check.
- **A setting is dropped early.** The search tells the evaluation the
  distance to beat. Entrants play cheapest first (fewest commands a try at
  the last setting), and once those played already put the distance at or
  over it, the rest don't play. It only skips runs whose answer couldn't
  change the search: the changes found, their order and the final report
  are the same. A setting that is played as the best, or reported, is
  played whole.
  - `autobalance_by` keeps its signature. The early stop comes as a new
    form beside it, which `shuyi autobalance` calls.
- **`game.profile`** in `shuyi.ron`: the cargo profile the game's tool
  program is built with, for `shuyi`'s commands and the MCP server alike.
  None, the default, keeps today's build. A profile that `Cargo.toml`
  doesn't have gives cargo's own error.
- **The report as a library.** The counting of tries into outcomes, turns
  and measures, and the lines `text` and `brief` print, move into
  `shuyi_core::bots::playtest` as pure functions, with no clock: the
  seconds a try took are handed in, or left out. `shuyi-cli` calls them and
  prints the same bytes.
- **Either order with 4340:** if 4340 is done, a rollout keeps one copy a
  seed, so the check runs once for each of those in debug and once a game
  in release; if not, 4340 keeps the check where this ticket puts it.
- Additive, no dependency. The game's PR that moves the pin follows this
  one.

**Out (do not do):**
- Which command a bot picks, its draws, and any band or knob.
- How the thread pool shares out the tries.
- The dev profile of a new game: 3384 measures that.
- Autobalance in a modder's tool.

**Estimated size:** about 950 lines (code 380, tests 430, docs 140).

**Split:** past 900 lines, split off the report as a library into a new
ticket.

## Implementation steps

1. Profile one playtest and one autobalance of the grid template's bots in
   release: the share of `checked_copy`, and how many of a search's runs
   lose. An item that saves under 3 % is dropped, and the notes say so.
2. The copy's check.
3. The early stop, with the slow search kept in the tests to compare with.
4. `game.profile`, through `GameProgram::selected`.
5. The report's functions moved, with `shuyi-cli`'s snapshots unchanged.

## Acceptance criteria

- [x] For random stages and knobs, the search with the early stop gives the same changes, stop and final report as the one without.
- [x] A count of the tries played shows fewer with it on the template's autobalance.
- [x] A `determinize` that changes the commands panics on a bot's first decision in release, and on any in debug.
- [x] With `game: (profile: "bots")`, the cargo command of `shuyi playtest` and of the MCP server holds `--profile bots`; without it both are as before.
- [ ] ~~A test makes a playtest's lines with `shuyi_core` alone, equal to what `shuyi playtest` prints but for the seconds.~~ (not done: moved to 4655)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the search with and without the early stop.
- Unit: the check in both builds, the cargo arguments, the lines.
- Snapshot: `shuyi playtest`'s output, unchanged.

## Completion notes

- **Measured first** (step 1), on Hello, Grid: the grid template has no
  planning bot. In an optimized build, listing and comparing the copies' commands
  was 5–6 % of a rollout decision (271 decisions, five rounds each of 8
  candidates on 4 copies and 4 on 8). Its autobalance (50 tries, quick
  runs of 10) plays 310 tries in place of 360 on one thread, 14 % fewer,
  for the same answer. Both pass the 3 % bar. What a profile saves wasn't
  timed here: the game's own figure is 8 to 10 times.
- **The copy's check** (ADR-0310): `Checking` in `rollout.rs`, for
  `Rollout` and `TurnPlan`. A turn before the bot's last decision's is a
  new game's.
- **The early stop:** `autobalance_beating` in the core tells each run
  the distance it has to beat, `None` for one that is measured by or
  reported. A distance only grows as entrants play, so a run cut at a tie
  or over never could have won. `shuyi autobalance` calls it through
  `TunableStage::search_beating`, which plays whole runs for a game's own
  stage that doesn't override it. A dropped run is still one evaluation.
- **`game.profile`** in `shuyi.ron`. `bench` and a bake of a content root
  keep their own profile: cargo takes one.
- Deviation: with more threads than an entrant has tries, the next
  cheapest entrants play at the same time, so no core idles. They are
  judged one after another and those past the one that settled it are left
  out, so no answer depends on the threads; more tries are then played
  than on one thread, never more than before.
- Deviation: the report as a library is split off to 4655, as the *Split*
  line says: this PR passed 900 lines without it. It waits on 4573 (#1262)
  and 4590 (#1255), which change the same functions.
- For whoever lands second: #1251 changes `pool.rs` inside only, whose
  `run` the new `autobalance/cheapest.rs` calls as it is. #1255 and #1262
  touch other parts of `game.rs`, `docs/contract.md` and the balance skill:
  keep both sides. This PR doesn't change `contract/playtest.rs`.
- Searched the game for `autobalance_by`, `TunableStage`, `GameProgram` and
  the check's message: it calls `autobalance_by`, which is unchanged.

Follow-ups: 4655

Game: game#1689

Behaviour: shuyi-core: in a build without debug assertions, `Rollout` and `TurnPlan` compare a copy's legal commands with the root's at a bot's first decision of a game only; a debug build still does at every one
Behaviour: shuyi-cli: `autobalance` no longer plays the costlier entrants at a setting the cheaper ones already rule out, so an error only they would give there no longer ends the search, and `seconds_per_try` averages the tries played; when two entrants give an error, the cheaper one's is told

Guard: `runs_cut_short_never_change_what_the_search_finds` and `the_search_finds_what_whole_runs_find_on_any_threads` compare random searches with and without the early stop

Coordinated: no message sent, as the conductor asked; 3746 told of its files, which share `docs/contract.md` in another section
