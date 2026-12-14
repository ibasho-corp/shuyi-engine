---
id: "3569"
title: "cargo xtask tickets ready --parallel N picks N ready tickets that may run together, and says why each other one waits"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3514", "3568", "3571", "3914"]
nick_input: none
completed:
---

# 3569 — N ready tickets that may run together

## Context

3514 lists the ready tickets in order. 3568 says whether two tickets
may run together.

**From 3568 (done):** `tickets::conflicts::pair` gives the verdict on
two footprints, `pr_footprint` an open PR's footprint from
`ids::gh_open_prs` (which carries each PR's title), and `pr_ticket` the
ticket a PR's title names. Its `report` already compares every named
ticket with every open PR and marks a ticket's own open PR apart
(`already open as #N`). Nick starts several sessions at once and today chooses
them by hand; by the study's count of what open tickets mention, about a
third of the next ten ready tickets would race on `contract::VERSION` or
`versions.json`. This ticket picks a wave: the first N ready tickets in
3514's order that are together with each other and with every open PR,
and prints each one it skipped with its reason (Kiro runs waves too; its
docs don't say how it detects shared files or whether it says why).

**From the retro of PRs #720–#830 (2026-12-04):** a wave holds tickets
back on 3568's `apart`, whose priors nothing has measured yet. On its
own trial (3568's notes) it held 0 of 500 ticket-and-PR pairs apart and
17 of 45 ticket pairs. 3571's backtest says which `apart` reasons can
be trusted. 3571 lists them in
`tools/conflict-precision.ron` and marks an `apart` with such a reason
`trusted`.

**From 3571 (done):** `tickets conflicts` marks an `apart` `trusted`
(`trusted: true` in its JSON, `apart (trusted: …)` in its text) by
`tools/conflict-precision.ron`, which `cargo xtask conflict-report
--write-precision` writes. On the report to 2026-12-05 (1,496 replayed
pairs, 219 conflicted) no kind reached 500 permille (`Exclusive` 130 over
169 pairs held apart, a word 178 over 28, the score 178 over 285), so no
`apart` is trusted today and the `work-ticket` skill switches on none.

**Waits for 3914:** its verdict retires, rescopes or keeps this ticket;
Shuyi Crew's pinned program already has `plan --agents <n>` and `claim`
(its `docs/shuyi-crew-ron.md` at `92715055`).

## Nick input

None.

## Scope

**In:**
- `--parallel N` on `tickets ready`: greedy in 3514's order; a ticket
  joins when 3568's `pair` is together with every picked ticket and
  every open PR's diff. A ticket an open PR's title names (3568's
  `pr_ticket`) is held, `already open as #N`, whatever `pair` says: a
  ticket with an open PR stays `status: todo`, so the ready list still
  has it.
- **Only a trusted `apart` holds a ticket**, the same rule as the
  `work-ticket` skill's (3571): one `tickets conflicts` marks
  `trusted` (its reason's kind listed at 500 permille or more in
  `tools/conflict-precision.ron`, and an `Exclusive` resource with
  support of at least 4). Any
  other `apart` lets the ticket join the wave, and its line says so:
  `3561 joins: apart from 3542, not trusted (score 540, measured 310)`.
- N counts only the tickets the wave picks. The open PRs are compared
  with and never counted, so with one open PR `--parallel 1` still picks
  one ticket when one is together with it.
- Under the wave, `held:` lines: `3561 held: apart from 3542 (both write
  registry:pack-version)`.
- `--json`.
- The `work-ticket` skill's §1: with several sessions, each takes the
  next of the wave; the line saying so.

**Out (do not do):**
- Claims that make a picked ticket visible before its PR: 3572.
- Anything in Shuyi Crew: the wave stays the engine's, in `crates/xtask`
  (decision of 2026-12-03). Shuyi Crew may copy its logic (3758), and
  nothing here waits on it.
- A best wave over all orders: greedy in roadmap order is the rule;
  a smarter choice is the planner's (crew#3701).

## Implementation steps

1. In 3514's `crates/xtask/src/tickets/ready.rs`, a `wave(ready, open_prs,
   resources, n) -> (Vec<Id>, Vec<Held>)`, pure (the `gh` read stays in
   the caller), so crew#3701 moves it unchanged.
2. `main.rs`: the flag and `--json`.
3. The skill line; `pwsh -File scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] With three ready tickets where the first two share an exclusive
      resource that `tools/conflict-precision.ron` trusts,
      `--parallel 2` picks the first and third and holds the second
      with the reason.
- [ ] A pair `apart` only on a reason the file lists under 500
      permille, or doesn't list, is not held: both join, and the second
      one's line says the `apart` isn't trusted.
- [ ] A ticket `apart` from an open PR on a trusted reason is held,
      naming the PR number.
- [ ] A ticket an open PR names is held, `already open as #N`, even when
      the PR's diff shares nothing with its footprint.
- [ ] When the file trusts the word lift, two ready tickets that both
      say "sprite" are never in one wave; the second is held with the
      word as its reason.
- [ ] `--parallel 1` picks the first ready ticket that is together with
      every open PR.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ready.rs`): each acceptance case on a faked tree, a fixed
  open-PR list and a fixed `tools/conflict-precision.ron`.

## Completion notes
