---
id: "4326"
title: "A playtest check that names a measure no try has, or a band nothing can meet, is said to the reader instead of being judged as if it were right"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/core/src/bots/playtest.rs", "crates/core/src/bots/playtest/targets.rs", "crates/cli/src/contract/playtest.rs", "crates/cli/src/contract/autobalance.rs"]
---

# 4326 — A check's mistakes are named

## Context

Found by the audit of 2026-12-22, by reading the code.

[ADR-0135](../../docs/adr/0135-the-bots-data-as-files.md) §3 says a
misspelt name in the bots' data is caught by the code that knows the
names. Ticket 2133 (done) did that for entrants (`UnknownEntrant`) and
features (`UnknownFeature`). It left out the third kind of name in a
checks file, the **measures**. With `wno` written for `won`
(`crates/core/src/bots/playtest.rs`):

| Check | What it finds | What the reader sees |
| ----- | ------------- | -------------------- |
| `Gap` | 0 successes on both sides, so `gap_verdict` gives `Within` | a pass, ✓ |
| `Rate` | 0 of n (`met_by` is false for a missing measure) | too hard, ✗ |
| `Median` | no value on either side, `Unknown` | a dash, and the run is ok |
| `Quantile` | `Missing` | a failure |

Only the last leads to the typo. `Rate` sends an agent to make a stage
easier that was fine, and `autobalance` searches until it is stuck, since
every setting is equally far from the band.

**Bands are never checked either.** A band with `min` over `max` can't be
met. A rate's `min` over 100 can't be met, and a `floor` over 100 always
blocks. A `q` of 0 or 100 is quietly taken as 1 or 99 (`quantile`, line
606; its docs say so).

**A band can be dropped.** `Targets::checks_of`
(`playtest/targets.rs:189-191`) makes no check for an entrant that has a
band and no `success` rule. That is documented, but nothing lists such an
entrant, as `unknown_entrants` lists a misspelt one.

A measure no try has isn't always a mistake. `turns_to_boss` is missing
from every try when no bot got there. So the tool must say it, and can't
refuse it.

## Nick input

None.

## Scope

**In:**
- **A check that can't be right is refused before the first try**, in
  `playtest` and `autobalance`: `min` over `max` (a rate or a quantile), a
  rate's `min` or `floor` over 100, a `q` outside 1 to 99. The error
  counts the check from 1, as `UnknownEntrant` does, and names the
  numbers. All the problems are listed at once.
- **A measure that no try of any entrant has** gets a line in the answer's
  `limits`: `check 2 names the measure wno, which no try has (they have:
  deaths, turns, won): a misspelt name, or something no try reached`. The
  verdicts and the answer's `ok` don't change. `autobalance` says it too,
  from the report of the stage as authored.
- **`Targets::unjudged(&self) -> Vec<String>`**, beside
  `unknown_entrants`: the entrants with a band, a tier's or a kind's, and
  no success rule, sorted, each one time.
- A `Behaviour:` line for the refusal, `q` among it: `playtest` took a `q`
  of 0 or 100 before.

**Out (do not do):**
- The verdict over no tries, and quantiles that some tries lack (4079).
- A new verdict for a gap or a median. `GapVerdict` and `MedianVerdict`
  are closed enums, so a variant would break games.
- Changing `judge`'s error type, or what `quantile` does with its `q`.

## Implementation steps

1. In `crates/core/src/bots/playtest.rs`, add `Check::problems(&self) ->
   Vec<String>`. Match every kind by name, with no `_` arm.
2. In the CLI, `checks_of` (`contract/playtest.rs:673`) returns those
   problems as its error, before its call of `judge`. `playtest` and
   `autobalance` both go through it and answer `GAME_ERROR`.
3. Add `Check::measures(&self) -> Vec<&str>`: the measures in its
   conditions, and a median's or a quantile's own. No `_` arm.
4. Add `PlaytestReport::unknown_measures(&self) -> Vec<UnknownMeasure>`,
   computed from the tries the report holds, so the report gains no field.
   `UnknownMeasure` has the check's place, the measure and the measures
   the tries have. It is `#[non_exhaustive]` with a constructor (ADR-0039)
   and has a `Display` that gives the line above. A report with no try
   gives none.
5. Push those lines to `limits` in `playtest` (prefixed with the stage, as
   the others are) and in `autobalance`'s `limits`.
6. Add `Targets::unjudged`.
7. Docs: `docs/contract.md` (*playtest*, what it refuses and the limit),
   the `shuyi-balance-bots` skill (step 4 and *Targets by tier*), and
   ADR-0135 §3's list of who checks which name, changed the way the
   `write-adr` skill says.

## Acceptance criteria

- [ ] A plan whose `Gap` names `wno` answers with the limit naming check,
      measure and the measures there are. So do `Rate`, `Median` (its
      `among` too) and `Quantile`.
- [ ] A right plan's answer and text are the same as before.
- [ ] A measure that one try of one entrant has gives no limit.
- [ ] `Band(min: 80, max: 20)`, a rate's `min: 101`, `floor: 101` and
      `q: 0` are each refused with no try played (a test plan counts its
      tries), and two wrong checks are both named.
- [ ] A quantile's band of 200 to 900 is accepted: it is in the measure's
      units.
- [ ] `autobalance` on a stage whose only miss is a misspelt measure says
      so in `limits`.
- [ ] Every checks file in `examples/`, `templates/` and `site/tutorial/`
      still plays.
- [ ] The worker searches the game for checks files and `Targets` first,
      and the notes say whether one would now be refused.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `problems` at each bound (100 and 101; 1, 99, 0 and 100; `min`
  equal to `max`); `unknown_measures` with none, some and all tries having
  the measure, and with no try; `unjudged` for a tier's and a kind's band.
- Integration: the contract's fake game, through `playtest` and
  `autobalance`.
- **Guard:** one table test runs each kind of `Check` over a misspelt
  measure and holds that each is named. `Check::measures` and
  `Check::problems` have no `_` arm, so a new kind of check doesn't
  compile before someone says what it names and what it refuses.

## Completion notes

*(Filled in by the session that completes the ticket.)*
