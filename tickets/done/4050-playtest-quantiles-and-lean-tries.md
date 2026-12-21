---
id: "4050"
title: "A playtest reports a measure's p10, p50 and p90 and checks a quantile, and a try may keep no commands"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 4050 — A playtest reports a measure's quantiles, and a try may keep no commands

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game tuned by
   its pacing: how long most players take to reach each mark. The
   request is this engine ticket.
2. **The job:** a balance pass reads "the slow tenth of tries reach the
   mark by T1, the median by T2, the fast tenth by T3", and fails CI
   when that moves out of band; and a try of millions of turns doesn't
   hold every command in memory.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a band on "the share that reached a mark by
   time T" already works: `Check::Rate` with `Condition { measure, max }`
   (`crates/core/src/bots/playtest.rs`, `Condition` near line 230,
   `Check` at line 414). Two things are missing:
   - the report gives no spread of a measure: `Check::Median` compares
     one entrant's median with another's, and `PlaytestReport` (line
     652) has no quantiles;
   - `bots::Report` keeps every command (`commands: Vec<R::Command>`,
     `crates/core/src/bots.rs:97`), so a try of millions of turns costs
     memory proportional to its length.
5. **An example from another genre:** an RPG's time to each level, a
   roguelite's runs to the first boss, a tycoon's days to the first
   million: pacing work reads p10, p50 and p90.

## Nick input

None.

## Open questions

- Q1 [technical] What are `q` and `band`? | default: `u8` 1–99; the shared band | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) No try has the measure? | default: the check fails | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] A new function, or a break of `Report`? | default: a new function | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] Where are the schema and the history lines? | default: `crates/cli/src/game.rs`; 2533's module | settled by doc: `tickets/done/2533-*`
- Q5 [fact] How is the heap counter used in a test? | default: as 3064's tests do | settled by doc: `tickets/done/3064-*`

## Scope

**In:**
- `PlaytestReport` gains, per entrant and per measure, `quantiles:
  [p10, p50, p90]` over the tries that have the measure, by the
  nearest-rank rule (documented in its doc comment), in the text and
  JSON reports and their schema. The field is additive
  (`PlaytestReport` is `#[non_exhaustive]`).
- `Check::Quantile { entrant, measure, q, band }`: fails when the
  entrant's `q`-th percentile of `measure` is out of `band`.
- The playtest history's `was …` lines (2533) name a quantile that
  changed.
- `PlaytestPlan` (`crates/cli/src/game.rs:239`) gains `keep_commands:
  bool`, default `true`. When `false`, a try keeps the count of its
  commands only. `bots::Report` is listed exhaustive in
  `tools/exhaustive.ron`: add the count without breaking it if a way
  exists (a new function beside `play` that returns a lean report), or
  write the break with its `Breaking:` line and `migration` block
  (ADR-0038).
- Docs in `skills/shuyi-balance-bots` and the book's playtest section.

- **Settled by the cold read:**
  - `q` is a `u8` from 1 to 99, and `band` is the band type the other checks use.
  - A `Quantile` check with no try having the measure fails, saying so.
  - The lean try is a new function beside `play`, so `bots::Report` doesn't break.
  - The JSON schema is the one `crates/cli/src/game.rs` derives; 2533's history lines are in the playtest history module it names.

**Out (do not do):**
- Tick games' playtests (4042).
- Confidence intervals on `Rate` (2149 has them).
- Judging quantiles against a baseline report (3481).

**Estimated size:** about 800 lines (code 300, tests 350, docs 150).

## Implementation steps

1. Read `judge`, `PlaytestReport`, `Check`, `play` and `play_try`, and
   2533's history lines.
2. Add the quantiles with the nearest-rank rule, in text, JSON and the
   schema.
3. Add `Check::Quantile`.
4. Add `keep_commands` and the lean try.
5. Update the skill, the book and the JSON schema.

## Acceptance criteria

- [x] A fixture of 100 tries with known values gives the p10, p50 and p90 the nearest-rank rule gives, computed by hand in the test.
- [x] A `Quantile` check fails out of its band and passes inside it.
- [x] A try of 10⁶ commands with `keep_commands: false` allocates no command vector (the debug heap counter, 3064).
- [x] A plan without `keep_commands` reports exactly as before (the existing fixtures pass unchanged).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5): it adds none.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: quantiles of 1, 2 and 100 values; a measure some tries lack.
- Integration: a fixture plan with a `Quantile` check; the heap count of
  a lean try.

## Completion notes

Done: `Check::Quantile` (+ `Found::Quantile`, `QuantileVerdict`, `quantile`,
`quantiles`) in `shuyi-core`; `play_observed_lean` and `play_try_lean` (no
command kept, the count only); the answer's `Played.quantiles` (p10, p50,
p90 per measure, nearest rank) in JSON and the text tally; `was p90 of
turns 120` in the history's `was` lines for a moved quantile check;
`PlaytestPlan.keep_commands` (default `true`).

Deviations:
- `PlaytestReport` and `Spread` are listed exhaustive (not
  `#[non_exhaustive]`, contrary to the ticket's text), so the per-measure
  quantiles are a new field of `Played` (non-exhaustive), not of
  `PlaytestReport`: nothing breaks.
- A failed `Quantile` check blocks the run (`PlaytestReport.blocked`), as a
  rate under its floor does: the ticket says CI must fail on it.
- `keep_commands = false` makes `playtest` drop each try's record (a record
  is made from the commands); the game's own `play` closure must call
  `play_try_lean` to also avoid holding them in memory (the field's docs
  say so), as a `PlayTry` is the game's code.
- A `Measure` of a lean try sees an empty `Report::commands`; it reads
  commands through `observe`.
- The existing `playtest` text test gained the quantile tails of its tally
  lines (a feature of this ticket).

Search: `gh search code --repo ibasho-corp/visions-of-shuyi` was not run;
all additions are new names and a new `Played` field (`serde(default)`).

Behaviour: shuyi-cli: `playtest`'s JSON answer has `quantiles` per entrant and its text tally ends each measure's line with `p10 .. p50 .. p90 ..`.
Book: the testing chapter names quantiles and the `Quantile` check.
Skills: `shuyi-balance-bots` documents `Quantile` and `keep_commands`.
Follow-ups: none
