---
id: "4340"
title: "The planning bots do a decision's fixed work once: one checked copy a seed, no second score of a stopped copy, and only the beam's states kept"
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

# 4340 — The planning bots do a decision's fixed work once

## Context

From the audit of 2026-12-22; six auditors found the first point apart.
`shuyi_core::bots`' two planning bots repeat work whose answer they
already have. None of it is a work unit (ADR-0027 *Consequences*,
ADR-0029 §9), so 3009's budget a frame won't see it.

1. **`Rollout` makes each copy once a candidate.**
   `RolloutSearch::start` (`crates/core/src/bots/rollout.rs:344-346`)
   calls `checked_copy` for every pair of candidate and seed: the game's
   `determinize`, then a whole `legal_commands()` compared with the
   root's. All candidates share the seeds (ADR-0027 §6), and
   `determinize` is a function of the state, the side and the seed, so
   every candidate after the first redoes it. `TurnPlan::search` already
   makes one copy a seed (`plan.rs:176-182`).
2. **`TurnPlan` clones and scores a stopped copy again.**
   `PlanSearch::step` (`plan.rs:379-400`) clones `from.state` and calls
   `Evaluate::score` for a copy that no longer plays, for each candidate
   at each later depth, though neither can change.
3. **`TurnPlan` keeps states it will drop.** `finish` pushes every
   partial turn (`plan.rs:404-418`), and only `deepen` cuts them to
   `width` (line 426).
4. **A tactics order floods its goals again for each partial turn.**
   `TacticsOrder` calls `hooks.prepare` at each `order`
   (`threat/order.rs:258`), and the trait's docs, the skill and the
   `Skirmish` fixture (`bots/fixtures.rs:679`) all build a new
   `GoalDistance` there. ADR-0044's *Consequences* promise one flow field
   a kind each turn. `GoalDistance::goals()` lets a hook keep it while
   the goals stay.

What it saves, counted from the code and not timed:

| Decision | `determinize` calls today | after |
| -------- | ------------------------- | ----- |
| Hello, Grid's rollout hero (8 candidates, 4 samples) | 32 | 4 |
| the balance skill's (4 candidates, 8 samples) | 32 | 8 |

The root's list is made that often too, and one time more for the root
itself. At width 4, 6 candidates and
8 samples the planner holds up to 192 child states, and 32 plus the one
being built after. **As a share of a decision this is probably small for
the two bots above**, whose playouts search or list at every step. It is
large when the root's list is dear and playouts are short. Step 1
measures it.

## Nick input

None.

## Scope

**In:**
- **`RolloutSearch` keeps `copies: Vec<Option<R>>`**, one a seed, filled
  by `checked_copy` the first time a seed is played, and cloned by each
  later candidate. Lazy, so `search` stays cheap and a bad `determinize`
  panics where it does today. The order of the playouts stays (a
  `RandomBot` playout draws from its own stream).
- **`plan.rs`'s `Sample` is playing with its state, or stopped with its
  score**: a stopped parent copy adds its score, with no clone and no
  call.
- **`finish` keeps the `width` best** in the stable order `deepen` sorts
  by today: best first, the earlier among equals.
- **`OrderHooks::prepare`'s docs, the skill's *Threat areas* and
  *Candidate orders*, and the fixture** keep the `GoalDistance` while its
  goals are equal, and say when to make a new one: other goals, or a cost
  that depends on where pieces stand.
- Docs: a rollout decision holds up to `samples` states, which matters on
  a small target. `Evaluate::score` depends on its arguments alone.
- An ADR change, as the `write-adr` skill says for an accepted one:
  ADR-0027 §2 and its cost line (one list a seed), ADR-0029 §8 (the
  bound) and §9 (a stopped copy is no longer cloned or scored).

- **From 4597 (done):** `checked_copy` compares the lists when it is
  given the root's, which `Checking` decides (ADR-0310): every decision in
  a debug build, a bot's first of a game in a release one. Keep it: the
  check then runs once for each copy kept.

**Out (do not do):**
- Which command a bot picks, its units and its draws: unchanged.
- Merging equal positions in the beam: 4325. **Either order with 4325:**
  if 4325 is done, keep its merge inside the bounded insert; if not,
  nothing to do (4325 merges there).
- Moving the shared helpers to a module: 2113. Slicing: 3009. The owned
  search forms: 3344.
- A cheaper flood, and the scan of the goals inside it: 2198.
- `LookaheadPilot`'s small allocations.

## Implementation steps

1. Baseline: a fixture game that counts its `determinize`,
   `legal_commands` and `score` calls, and the time of 1,000 decisions of
   Hello, Grid's rollout hero in a release build (median of 5).
2. The rollout copies, then `Sample`, then the bounded insert, each with
   the slicing tests passing unchanged.
3. Rewrite `a_refused_command_ends_the_plan_of_that_copy_where_it_stopped`
   (`plan/tests.rs:191-224`): it counts 24 scores and compares the
   repeated ones of stopped copies.
4. The goals: docs, skill, fixture.
5. The ADR, then the time again.

## Acceptance criteria

- [ ] **The check that keeps it:** a test holds a rollout decision to
      `samples` calls of `determinize` and `1 + samples` of
      `legal_commands` at the root (playouts aside), for 8 x 4 and 4 x 8.
- [ ] A test holds a copy that stopped to one score, and the planner to
      `width` kept children.
- [ ] Every other test of `bots/rollout`, `bots/plan`, `bots/order` and
      `threat/order` passes unchanged: picks, units, slices, panics.
- [ ] On the `Skirmish` fixture a decision floods its goals once, and the
      planner picks what it picked.
- [ ] The completion notes have step 1's and step 5's times, even if they
      are equal.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the counting fixtures; a stopped copy among playing ones.
- Property: the existing slicing and luck tests; the bounded insert keeps
  what a stable sort and a cut keep, over random scores.

## Completion notes

*(Filled in by the session that completes the ticket.)*
