---
id: "4079"
title: "A playtest's verdict counts every try, says when it judged none, and treats a quantile like a rate in autobalance, CI and the targets file"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/core/src/bots/playtest.rs", "crates/core/src/bots/playtest/targets.rs", "crates/core/src/bots/balance.rs", "crates/cli/src/contract/playtest.rs", ".github/workflows/playtest.yml"]
---

# 4079 — A playtest's verdict counts every try

## Context

Found by the audit of 2026-12-21, by reading the code. A playtest can say
a game passed when it didn't.

**It judged nothing and passes.** With `--time`, a stage may play no try
at all. `below(0, 0, floor)` (`crates/core/src/bots/playtest.rs:383`) is
`0 < 0`, so nothing is blocked, and `Band::verdict(0, 0)` gives `Within`.
`contract/playtest.rs:333` takes `ok` from `blocked` alone. The answer is
ok, and `kept` adds the empty run to the history, where the next run is
compared with it.

**It counts only the tries that got there.** `values_of` (`playtest.rs:624`)
keeps the tries that have the measure. So a check that the 90th percentile
of `turns_to_boss` is at most 80 passes when 10 tries of 100 reached the
boss by turn 80 and 90 never did. The `shuyi-balance-bots` skill (line
101) and the book (`site/content/learn/book/testing.md:196`) describe such
a check as "the slow tenth reach the mark by turn 80", which isn't what it
tests. 4050 (done) wrote the rule "over the tries that have the measure"
and didn't weigh this case.

**The quantile isn't wired up elsewhere.** 4050 added `Check::Quantile`
to `playtest` only:

- `distance` (`balance.rs:110`) scores `Check::Rate` and gives 0 for
  everything else through a `_` arm. `autobalance` then says a stage is in
  its bands while its quantile check blocks.
- `.github/workflows/playtest.yml:294` reads only `.found.Rate.blocked`.
  A quantile that blocks prints an empty name and "under the floor".
- `Targets` (`playtest/targets.rs:37`) has bands, floors, medians and gaps
  per tier, and no quantiles.

## Nick input

None.

## Scope

**In:**
- **Every try counts.** In a quantile check, a try without the measure
  ranks above every value by default. The 90th percentile of the example
  is then "not reached", which fails. A check can ask for only the tries
  that have the measure, for one like "turns to win, among wins". The
  report gives both counts (10 of 100 reached it).
- **No tries, no verdict.** A rate over 0 tries gets a verdict of its own,
  printed `–`, as `MedianVerdict::Unknown` is. A stage that has checks and
  played no try is not ok, says so, and stays out of the history.
- **`autobalance`** counts a quantile's distance from its band, and an
  answer whose report is blocked is never ok. `distance` matches every
  kind of `Check` by name, with no `_` arm.
- **`playtest.yml`** names the entrant, the measure, the percentile, the
  value and the band of a quantile that blocked. It says "under its floor"
  only of a rate.
- **`Targets`** takes quantiles per tier and entrant.
- **`verify`** says in its `limits` which scenarios expect nothing. They
  still pass.
- The skill, the book and `docs/contract.md` say what is counted. A
  `Behaviour:` line for each changed verdict.

**Out (do not do):**
- Comparing with an earlier run: 3481.
- Changing which tries a median counts. Its `among` already says it.
- The p10, p50 and p90 of the plain report, which describe the tries that
  have the measure. The report says how many those are.

**Estimated size:** about 900 lines (code 380, tests 380, docs 140).

**Split:** past 1,000 lines, split off `Targets`' quantiles and the
workflow's message into a new ticket.

## Implementation steps

1. The new rate verdict and the quantile's ranking, with the counts in
   `Found::Quantile`. `Check` and `Found` are `#[non_exhaustive]`, and so
   are their variants that a game builds with a constructor. Old reports
   in a history must still load (`#[serde(default)]`).
2. `ok` and `kept` in `contract/playtest.rs`, then `distance` and
   `autobalance`'s `in_bands`.
3. `Targets`, then the workflow, then `verify`'s limit.

## Acceptance criteria

- [ ] 100 tries where 10 reach a mark by turn 80: a check of the 90th percentile at most 80 fails and says 10 of 100 reached it. The same check asked over only the tries that have it passes.
- [ ] A playtest with checks that is cut before its first try isn't ok, prints `–`, and adds nothing to the history.
- [ ] `autobalance` on a stage whose only miss is a quantile isn't in its bands, and moves toward it.
- [ ] The workflow's message for a saved report with a blocked quantile names the entrant, measure, percentile, value and band.
- [ ] A targets file with a quantile for one tier gives that check on that tier and on no other.
- [ ] A history file written before this change still loads.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the ranking with 0, some and all tries missing the measure; the
  verdict over 0 tries; a quantile's distance below, in and above.
- Integration: the workflow's `jq` over a saved report, beside the tests
  that read that workflow today.
- **Guard:** `distance` without a `_` arm, so a new kind of check doesn't
  compile until someone says how `autobalance` scores it. One test takes a
  report with each kind of block and holds that `playtest`, `autobalance`
  and the workflow's message all call it a failure.

## Completion notes
