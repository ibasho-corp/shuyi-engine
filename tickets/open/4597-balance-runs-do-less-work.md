---
id: "4597"
title: "Balance runs do less work for the same answer: a copy checked once a game, a setting dropped once it can't win, and tools built with optimization on request"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4597 — Balance runs do less work for the same answer: a copy checked once a game, a setting dropped once it can't win, and tools built with optimization on request

## Context

Small requests from a game on the engine, all about how long its balance
runs take or where their report can be made.

1. **The game tickets:** game#1624, game#1689 and game#1021. None is a
   blocker of this one.
2. **The job in one sentence:** the same playtest and autobalance answers,
   sooner, and the playtest's report made by a tool of the game's own.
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

- [ ] For random stages and knobs, the search with the early stop gives the same changes, stop and final report as the one without.
- [ ] A count of the tries played shows fewer with it on the template's autobalance.
- [ ] A `determinize` that changes the commands panics on a bot's first decision in release, and on any in debug.
- [ ] With `game: (profile: "bots")`, the cargo command of `shuyi playtest` and of the MCP server holds `--profile bots`; without it both are as before.
- [ ] A test makes a playtest's lines with `shuyi_core` alone, equal to what `shuyi playtest` prints but for the seconds.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the search with and without the early stop.
- Unit: the check in both builds, the cargo arguments, the lines.
- Snapshot: `shuyi playtest`'s output, unchanged.

## Progress

- Step 2 (the copy's check once a game in release, `Checking` in `rollout.rs`) and its tests: done. Next: step 1's measurements on hello-grid, step 3's `autobalance_beating` in core.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
