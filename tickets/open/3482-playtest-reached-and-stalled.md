---
id: "3482"
title: "The playtest says what no try reached and where tries stalled: content marks a game names, and unfinished tries grouped by their last state with a record each"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3482 — What no try reached, and where play stalled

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

## Nick input

None.

## Scope

**In:**
- `PlaytestPlan` gains `content: Vec<String>`, measure names that are a
  mark (1 once reached).
  - The report gains `unreached`: each mark no try of any entrant
    reached, and per entrant those it never reached.
  - It never fails the run; it is a `Found` line.
- `Entrant::stall_key(&self, end: &R) -> Option<String>` (defaulted
  `None`): the game's words for where a stalled try stands (a room, a
  tile).
  - Unfinished tries are grouped by it in `stalls`: each group's key,
    count, and the record of its lowest seed (2544's records).
  - With no key, `stalls` groups by `state_hash` of the end state.
- Hello, Grid's plan names `reached-goal` and two marks; its `Chase`
  stall key is the hero's tile.
- `skills/shuyi-balance-bots` and `docs/contract.md`.

**Out (do not do):**
- Economy runaway: a game's own `Median` checks over its measures do
  it.
- Tick games (2164).

## Implementation steps

1. Read `bots/playtest.rs` (`Found`, `judge`, `PlaytestReport`,
   `Entrant`).
2. Add `content`, `unreached`, `stall_key` and `stalls`, with tests.
3. Wire Hello, Grid; update the text report and the docs.

## Acceptance criteria

- [ ] A fixture with a room no bot can enter lists it in `unreached`.
- [ ] Ten unfinished tries standing on two tiles give two groups, with
      counts that sum to ten and a record each that `replay` runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: grouping and `unreached` on fixtures.
- Integration: Hello, Grid's report.

## Completion notes
