---
id: "2164"
title: "Pilots for tick games: a seeded input maker per seat, a lookahead pilot on copies, and `shuyi playtest` judging tick games by the same checks"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-30
---

# 2164 — Pilots and playtest for tick games

## Context

2739, 2776, 2787 and 2788 each say "a bot trait for tick games, and
`playtest` on a tick game: a ticket of its own". None was written.

Vitric's playtest swarm (with lookahead search: snapshot, roll forward,
score, restore) plays real-time games, and so does Arcane's test
tooling. Shuyi's playtest runner (`shuyi_core::bots::playtest`) is
bound to `TurnRules + Sides`. Its checks read only `Measures`
(`BTreeMap<String, i64>`), so `judge` serves tick games unchanged.

## Nick input

None (Q1).

## Scope

**In:**
- `shuyi_core::bots::tick` (`no_std`):
  - `Pilot<S: TickSim>`: `fn input(&mut self, sim: &S) -> SeatInput`,
    seeded by `bot_seed`;
  - `RandomPilot` over a list of `ActionId`s;
  - `LookaheadPilot<E>`: each `every` steps, for each of a few moves
    (2163's `Move`) it clones the sim, rolls forward `horizon` steps,
    and scores with `E: Fn(&S) -> i64`. It keeps the best, in work
    units (3009's `think::Progress` if done).
- `TickEntrant<St, S>`, beside `Entrant`: `start`, `pilots(seed)` per
  seat, `measure` (observing each step's events), `record` (a
  `TickRecord`), and `steps` as the limit.
- `playtest::run_ticks`: plays tries of tick entrants into the same
  `Tried` and `judge`. The CLI's `PlaytestPlan` accepts tick entrants.
- Snake's tools get a plan: `random` and `lookahead` entrants, a measure
  `score`, and a band check.
- **Either order with 3009:** if 3009 is done, `LookaheadPilot` spreads
  by `think::Progress`; if not, it runs whole per decision and 3009
  adds slicing.
- **Either order with 2163:** if 2163 is done, reuse its `Move`; if
  not, define `Move` here and 2163 reuses it.

**Out (do not do):**
- The soak of tick sims (2549).
- Trails' own bot (2788 keeps its game bot).

**Estimated size:** about 1,400 lines (code 650, tests 550, docs 200).

**Split:** past 1,000 lines, split off `LookaheadPilot` into its own
ticket.

## Implementation steps

1. Read `bots/playtest.rs`, `bots/rollout.rs` (the lookahead pattern on
   copies), `tick.rs`, and snake's `tools.rs`.
2. Write `bots/tick.rs` and `run_ticks` with fixture tests.
3. Wire the CLI's plan and snake; update `shuyi-balance-bots`.

## Acceptance criteria

- [x] Snake's `lookahead` entrant eats more than `random` in 20 tries,
      judged by a `Median` check.
- [x] The report of a tick game is the same for any `--threads`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: pilots on a fixture sim; seed rules.
- Integration: snake's playtest through the op.

## Completion notes

- **Core** (`shuyi-core`, `no_std`, behind `bots`): `bots::tick` has the
  `Pilot<S>` trait, `RandomPilot` (taps a drawn action every few steps)
  and `LookaheadPilot<E>` (every `every` steps, each `Move` on a clone,
  rolled `horizon` steps, scored by `E`, ties drawn by its seed; work in
  `units()`). `bots::playtest` has `TickEntrant`, `TickMeasure`,
  `PlayedTicks`, `play_tick_try`, `play_tick_tries` and `run_ticks`,
  into the same `Tried` and `judge`. `tick::Move` and
  `SeatInput::releasing` are outside the `bots` feature. The pilots are
  in `core::prelude`, the runner in `shuyi::prelude::test`.
- **CLI:** `PlaytestPlan::ticks(title, stage, entrants, checks)` plays
  tick entrants, a try's commands its steps and its record a
  `TickRecord` in RON; `BasicTools::with_playtest(plan, tries)` gives a
  short-path game a playtest. The schema's `turns` text says a tick
  game counts steps (contract version 62 kept, a line added to
  `versions.json`: no break, `cargo xtask contract`).
- **Snake:** `random` and `lookahead` entrants, a `score` measure
  counted from `Ate` events, and `playtest.ron` with a `Median` check
  (lookahead's score higher) and a band check (lookahead eats at least 5
  in 80–100% of the runs, floor 50%). Over seeds 0–19, a minute each:
  random's median 1, lookahead's 15, 20 of 20 at 5 or more.
- **ADR-0183** records the design: one pilot a seat, `Move` in `tick`,
  clones that share the luck, the runner as the turn runner's twin. It
  extends ADR-0148 (whose "no bots or `playtest` yet" this ends) and
  ADR-0027.

Deviations:
- 2163 and 3009 are not done, so `Move` is defined here, and the
  lookahead pilot runs each decision whole. `Move` is in `tick` rather
  than `bots::tick` or 2163's `search::ticks`, so the search, outside
  the `bots` feature, can use it; its input is a `SeatInput`, not 2163's
  `TickInput`, as a pilot gives one seat's. 2163 and 3009 say what they
  take from here ("From 2164 (done)").
- `TickEntrant::record(seed)` gives an empty `TickRecord` the runner
  fills, and `TickEntrant::outcome` says when a try ends: a `TickSim`
  has no end of its own. The ticket's "`steps` as the limit" is the
  tries' `turns`, read as steps, so `PlaytestInput` gains no field.
- Snake's first scoring made death worst; the pilot then circled food by
  a wall forever (a clone that eats goes on into the wall). Its
  `promise` makes a meal worth more than a death, as the pilot decides
  again before the fatal move.

Size: 1,281 counted lines, past the 1,000 the ticket planned. Its split
point (`LookaheadPilot` in a ticket of its own) wasn't taken: the pilot
was finished and tested when the count passed it, and the first
criterion (lookahead eats more than random) needs it.

Book: `site/content/learn/book/testing.md`'s Bots section says what
pilots are and points at snake; `tools-for-agents.md` lists
`with_playtest`.
Skills: `shuyi-balance-bots` has a section on pilots for a game that
steps in time; `shuyi-new-game` lists `with_playtest`.
Evals: none, `evals/tasks/snake.ron` changed only a comment's reason
for its missing Replay check; no grader or task changed.
Guides: none, no direction, module or move of ADR-0009 §5 is added.

No break: every item is new. Searched the game (`gh search code --repo
ibasho-corp/visions-of-shuyi`) for `struct Move`, `enum Move`, `trait
Pilot`, `RandomPilot`, `LookaheadPilot` and `prelude::*`: it names `Move`
only as `MenuSound::Move` and globs no engine prelude, so the prelude's
new names clash with nothing.

Behaviour: shuyi-cli: `playtest --help` says `--turns` is a tick game's
steps, and the input schema's `turns` description says so.

Follow-ups: none
