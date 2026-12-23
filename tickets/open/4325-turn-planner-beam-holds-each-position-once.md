---
id: "4325"
title: "The turn planner's beam holds each position once, not once for every order of the same commands"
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

# 4325 — The turn planner's beam holds each position once

## Context

From the audit of 2026-12-22; two auditors found it apart. `TurnPlan`
(`crates/core/src/bots/plan.rs`,
[ADR-0029](../../docs/adr/0029-the-turn-planner-a-beam-over-the-sides-own-commands-copies-kept-and-the-best-continuation-backed-up.md))
is for a side that gives several commands a turn. Many don't touch each
other: move A then B, or B then A. Both orders reach the same state on
the same copies, so they get the same mean and stand side by side after
the sort. `deepen` (`plan.rs:424-426`) sorts by score and cuts to
`width`, and never asks whether two are equal, so both take a place in
the beam.

The engine's own test shows it. In `a_decision_takes_exactly_its_units`
(`plan/tests.rs:139-150`) a beam 2 wide spends depth 3's 4 units on
"raise 0, raise 1" and "raise 1, raise 0": one position, held twice.
ADR-0029 doesn't speak of it. 2113 puts transposition tables out of its
own scope, minimax and MCTS.

**What it is worth is not measured.** `d` commands that don't touch each
other come in up to `d!` orders: 2 at depth 2, 6 at depth 3. Merging
saves no units by itself. It fills the beam with other plans, or lets a
game ask for a narrower one: if half a beam of 4 is doubles, width 2
holds the same plans for 240 units in place of 432 (8 samples, 6
candidates, depth 3: `8 x 6 x (1 + width x 2)`). Commands that draw luck
in another order reach other states and won't merge, which is right.
Nothing in this repository uses `TurnPlan` outside tests. ADR-0135 says
the game moved its personas to it; the worker searches the game for
`TurnPlan` first, and notes what its states hold (a log or an order of
play keeps two states apart).

## Nick input

None.

## Scope

**In:**
- **`Determinize::same_position(&self, other: &Self) -> bool`**, a
  provided method that answers `false`, so every game's picks, records
  and golden values stay. A game whose state is `PartialEq` writes `self
  == other`. Its docs say what it promises: equal for `legal_commands`,
  `apply`, `outcome`, and all that the bot's `Evaluate` and `Order` read.
- **The merge**, where a finished partial turn is put among the children:
  one of equal mean whose copies are all, seed by seed, the same position
  with the same `playing` flag joins the earlier one. Stopped copies that
  hold no state (4340) are the same when their scores are.
- **`Partial::first` becomes the list of first commands that reach it**,
  and `finish` raises each one's value. Without that, a first command
  whose line was merged away loses its deeper value, and the softmax
  changes.
- An ADR extending ADR-0029 §6 and §7, and a passage in
  `skills/shuyi-balance-bots/SKILL.md` (step 3, `TurnPlan`).
- A test helper, `shuyi_core::bots::plan::orders_agree(state, a, b)`:
  plays two commands in both orders and says whether `same_position`
  holds, so a game's test can see which of its commands merge.
- **Either order with 4340:** if 4340 is done, merge inside its bounded
  insert; if not, merge in `deepen` before the cut, and 4340 keeps it.

**Out (do not do):**
- Minimax and MCTS: 2113.
- `Rollout`: it plans one command, so it has no orders.
- Turning it on for Hello, Grid: its hero gives one command a turn.
- A hash or a table of positions: a beam is a few entries long, so
  comparing those of equal score is enough. Say so in the ADR.

**Estimated size:** about 600 lines (code 170, tests 300, docs 130).

## Implementation steps

1. **The trial, before any API.** In a scratch test, count at each depth
   the beam's places held by a position already there, on `Skirmish`
   (`crates/core/src/bots/fixtures.rs:445`) with 4 pieces a side at five
   starts, at width 4 and 6, depth 3, with `Unordered` and with its
   `TacticsOrder`. **Stop when** fewer than one place in ten is a double
   with the `TacticsOrder`: write the table in the completion notes and
   close the ticket.
2. `same_position`, the list of firsts, the merge.
3. The proofs below, the ADR, the skill.

## Acceptance criteria

- [ ] The completion notes have step 1's table.
- [ ] With the default `same_position`, every existing test of
      `bots/plan` passes unchanged.
- [ ] On `a_decision_takes_exactly_its_units`' game with it on, the
      decision takes 6 + 8 + 2 units, not 6 + 8 + 4 (the one combo is
      held once), and both raises keep the combo's value.
- [ ] Property: with a width that cuts nothing, each first command's
      value is the same with the merge as without.
- [ ] **The check that keeps the gain:** on `Skirmish` a beam 4 wide
      holds 4 different positions at depth 2, where there are as many.
- [ ] On step 1's starts, the merged planner's best value is at least the
      plain one's at the same settings in most cases; the notes give both
      for each start, and the units at the narrowest width that still
      finds the plain planner's value.
- [ ] Slicing by 1, 7 and `u32::MAX` units gives one command.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: two orders that merge, two that luck keeps apart, a merge of
  partial turns with stopped copies, `orders_agree`.
- Property: equal values without a cut; slices.

## Completion notes

*(Filled in by the session that completes the ticket.)*
