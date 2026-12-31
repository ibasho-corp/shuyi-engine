---
id: "3482"
title: "The playtest says what no try reached and where tries stalled: content marks a game names, and unfinished tries grouped by the place the game says they stand, with a record each"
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

# 3482 — What no try reached, and where play stalled

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It names the gap: Talos' FAQ (`talosengine.ai/faq`, read 2026-12-31) says a built-in playtester plays toward goals and reports where it got stuck.

## Context

Vitric's `playtest` report has:
- **unreachable endings** and **dead content**;
- **soft-locks, clustered and replayable**;
- **pacing stalls**.

Shuyi's report (2126, 2149, 2533) judges rates, medians and gaps over
the game's measures. A try the turn limit stopped is only counted as
`UNFINISHED` (`crates/core/src/bots/playtest.rs`). A room, an item or
an ending that no bot ever reached is invisible, and twenty stalled
tries in one corridor read as twenty separate numbers.

The command sees neither an entrant nor an end state. It judges the
`PlayedTry` that `PlaytestPlan::play` returns
(`crates/cli/src/contract/playtest.rs`, `played`), and the grid template
and the book's box pusher build theirs by hand, with no `Entrant`. So a
try must carry its own stall key. A hash of the end state is no key: the
state of Hello, Grid and of the grid template holds the turn and the
try's luck, so every try would be a group of its own.

Amended 2026-12-22 (audit): the stall key travels on the played try, the
grouping by state hash is dropped, and tick games are in.

## Nick input

None.

## Scope

**In:**
- `PlaytestPlan` gains `content: Vec<String>`, measure names that are a
  mark (1 once reached).
  - The answer gains `unreached`: on `PlaytestOutput`, each mark no try of
    any entrant reached, and on each `Played`, those its tries never
    reached.
  - It never fails the run. The text report prints a line for it.
- **The stall key.** `PlayedTry` and `PlayedTicks` gain `stalled_at:
  Option<String>`, the game's words for where an unfinished try stands (a
  room, a tile). Both are `#[non_exhaustive]`, so it is additive; `Tried`
  gets no field, since games build it by literal.
  - `Entrant` and `TickEntrant` gain `stall_key(&self, end) ->
    Option<String>`, `None` by default. `play_try`, `play_try_lean` and
    `play_tick_try` call it, only when the turn limit stopped the try.
    `PlaytestPlan::ticks` copies it across.
  - Each `Played` gains `stalls`: unfinished tries grouped by the key,
    each group with its key, its count and the record of its lowest seed
    (2544's records).
  - With no key there is one group, with no key: its count, its lowest
    seed's record, and a limit that says how to name a place.
- Hello, Grid's `Hero` gives the hero's tile as its key, and its plan
  names `won` and two marks it adds to `StageMeasure`. Snake's `Steer`
  gives the head's tile.
- **Either order with 4043:** if 4043 is done, its `BotEntrant` gains
  `with_stall_key` and the grid template names its piece's tile with it;
  if not, 4043 adds both.
- **Either order with 4042:** if 4042 is done, its `PilotEntrant` gains
  `with_stall_key`, and Snake uses that; if not, 4042 adds it.
- `skills/shuyi-balance-bots` and `docs/contract.md`.

**Out (do not do):**
- Economy runaway: a game's own `Median` checks over its measures do
  it.

## Implementation steps

1. Read `bots/playtest.rs` (`PlayedTry`, `play_try`, `play_try_lean`,
   `Entrant`), `bots/playtest/ticks.rs` (`PlayedTicks`, `play_tick_try`),
   and `played` and `PlaytestOutput` in `contract/playtest.rs`.
2. Core: `stall_key` and `stalled_at`, with tests.
3. The command: `content`, `unreached` and `stalls`, the text report and
   the schemas.
4. Wire Hello, Grid and Snake; the docs.

## Acceptance criteria

- [ ] A fixture with a room no bot can enter lists it in `unreached`.
- [ ] On Hello, Grid, whose state holds a turn and luck, ten unfinished
      tries of different seeds that end on two tiles give two groups, with
      counts that sum to ten and a record each that `replay` runs.
- [ ] An entrant with no key gives one count and the limit.
- [ ] Snake's unfinished tries are grouped by the head's tile.
- [ ] `cargo xtask api` shows no change to `Tried`, and a history file
      written before this change still loads.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: grouping and `unreached` on fixtures.
- Integration: Hello, Grid's report and Snake's.

## Completion notes
