---
id: "3481"
title: "`shuyi playtest --against`: each entrant judged against a baseline report, worse or better only when the 95% intervals part, and the run fails on worse"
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

# 3481 — Playtest against a baseline

## Context

Wanaka's agent loop checkpoints before each change and **rolls back
automatically when a self-playtest gets worse**. Shuyi's playtest keeps
a history and prints `was 47/100` beside each entrant (2533). That is a
line for people. There is no verdict "this change made it worse" that
an agent loop or a CI job can branch on.

## Nick input

None.

## Scope

**In:**
- `PlaytestInput.against: Option<String>`: a `--report` JSON file, or
  `last` (the newest history record of the same stage).
- Core: `shuyi_core::bots::playtest::compare(before: &PlaytestReport,
  after: &PlaytestReport) -> Vec<Change>`. For each `Rate` check present
  in both:
  - `Worse` when after's 95% interval (`Band::interval`) lies wholly
    below before's;
  - `Better` when it lies wholly above;
  - else `Same`.

  Each `Median` check: `Worse`/`Better` on the median's direction only
  when the game's `Want` says which is good. Integer only, the same on
  every target.
- The answer gains `changes`. `--fail-worse` makes the answer not ok on
  any `Worse`, and the workflow `playtest.yml` gains an input
  `fail-worse` (default `false`).
- **Either order with 3447:** if 3447 is done, a merged report is a valid
  `--against`; if not, nothing to do (3447's `--report` version field
  covers it).
- `skills/shuyi-balance-bots` and `docs/contract.md`.

**Out (do not do):**
- Reverting code: 3485's loop does that in a throwaway worktree.
- Comparing different stages or entrants.

## Implementation steps

1. Read `bots/playtest.rs` (`Band::interval`, `judge`,
   `PlaytestReport`) and the history code of 2533.
2. Write `compare` and its tests.
3. Add `against` and `--fail-worse` to the op, the flags and the
   workflow; schemas.

## Acceptance criteria

- [ ] 47/100 against 30/100 on a band check is `Worse` (the intervals
      part); 47/100 against 44/100 is `Same`.
- [ ] `--against last --fail-worse` fails after a change to Hello,
      Grid's stage that makes the hero lose more, in a test with a
      temporary history.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `compare` on interval edges.
- Integration: Hello, Grid with a temporary history.

## Completion notes
