---
id: "3481"
title: "`shuyi playtest --against`: each check judged against a baseline report, worse or better by its own band and only when the change is past chance, and the run fails on worse"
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

# 3481 — Playtest against a baseline

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It names the gap: no playtester that ships with the engine. This is one of the pieces (with 3479, 3481, 3482, 3485 and 4065).

## Context

Wanaka's agent loop checkpoints before each change and **rolls back
automatically when a self-playtest gets worse**. Shuyi's playtest keeps
a history and prints `was 47/100` beside each entrant (2533). That is a
line for people. There is no verdict "this change made it worse" that
an agent loop or a CI job can branch on.

Three facts of today's code shape it:
- A `Check::Rate` is a band, not "more is better": Hello, Grid wants its
  random hero to win 5–20% (`examples/hello-grid/playtest.ron`). So worse
  means farther from the band.
- Two 95% intervals that don't overlap is too strict a test of a change.
  `Band::interval` gives 38–56 for 47/100 and 22–39 for 30/100, which
  overlap; from 47/100 it would first see a drop at 28/100. The score test
  of two shares (below) first sees one at 33/100 (both worked by hand from
  the formulas).
- `kept` (`crates/cli/src/contract/playtest.rs`) compares with the newest
  line of the history and then adds this run, so a worse run would be the
  next run's baseline. A history line doesn't hold the turn limit, which
  changes a win rate.

Amended 2026-12-22 (audit): the verdict follows the check's band and a
two-share test, and a worse run never becomes `last`'s baseline.

## Nick input

None.

## Scope

**In:**
- `PlaytestInput.against: Option<String>`: a `--report` JSON file, or
  `last`: the newest history record of the same stage, entrants and
  options that was asked the same tries, first seed and turn limit. The
  record gains those three (`#[serde(default)]`; an older line without
  them never matches).
- Core: `shuyi_core::bots::playtest::compare(before: &PlaytestReport,
  after: &PlaytestReport) -> Vec<Change>`, in integers, for each check of
  `after` that `before` has too (the same kind, entrants, measure and
  conditions; the band is `after`'s):
  - **A rate** of `s1` of `n1` tries before and `s2` of `n2` after has
    changed when `(s1·n2 − s2·n1)² · (n1 + n2) · 10 000 > 38 416 · n1 · n2
    · (s1 + s2) · (n1 + n2 − s1 − s2)` (the pooled score test, z² = 3.8416
    as `Band::interval`'s). Not changed is `Same`. A changed one is
    `Worse` when it is farther from its band than before
    (`Band::distance`, each multiplied by the other's count), `Better`
    when nearer, and `Moved` when neither: both in the band, or as far off
    on its other side.
  - **A median, a gap or a quantile** has no such test: `Worse` when it
    passed before and fails now, `Better` the other way, else `Same`.
  - A rate over no tries, or a median that can't be taken, gives no
    change. Every kind of `Check` is matched by name, with no `_` arm.
- The answer gains `changes`. `--fail-worse` makes the answer not ok on
  any `Worse`.
- **The baseline holds.** A run found `Worse` than its baseline is not
  added to the history, and a limit says so. A plain `playtest` still adds
  its run: that is how a change made on purpose becomes the baseline, and
  the docs say that it does so after a bad change too.
- **No baseline** (no history, or no line that matches) is `SH0001`,
  naming the history file it looked in: a new worktree has none, as the
  history is under `target/`.
- The workflow `playtest.yml` gains the inputs `against` (a report file of
  the game's repository, none by default) and `fail-worse` (default
  `false`): a CI run has no history of its own.
- **From 3447 (done):** a merged report is a valid `--against`, and the
  report's `asked` field says its turn cap and start options: refuse a
  baseline whose differ.
- **Either order with 3707:** if 3707 is done, `last` is the record its
  rule picks (this worktree's newest, else the newest on HEAD's own
  history), and only its checks are read, since a history line keeps no
  try; if not, read only the checks all the same, and 3707 changes which
  record is picked.
- `skills/shuyi-balance-bots` and `docs/contract.md`, with how small a
  change 100 tries can see (47/100 to 33/100, not to 34/100).

**Out (do not do):**
- Reverting code: 3485's loop does that in a throwaway worktree.
- Comparing different stages or entrants.

## Implementation steps

1. Read `bots/playtest.rs` (`Band`, `Check`, `Found`, `judge`,
   `PlaytestReport`), `kept` in `contract/playtest.rs` and
   `contract/playtest/history.rs`.
2. Write `compare` and its tests.
3. The history record's tries, seed and turn limit; `last`; the worse run
   kept out.
4. Add `against` and `--fail-worse` to the op, the flags and the
   workflow; schemas.

## Acceptance criteria

- [ ] On a band of 40–60, 47/100 before and 30/100 now is `Worse`, 33/100
      now is `Worse`, and 34/100 or 44/100 now is `Same`.
- [ ] On a band of 5–20, 45/100 before and 12/100 now is `Better`, the
      other way round `Worse`, and 2/100 before and 23/100 now `Moved`.
- [ ] `--against last --fail-worse` fails after a change to Hello,
      Grid's stage that makes the walking hero lose more, in a test with a
      temporary history, and fails again when run a second time.
- [ ] `--against last` with another turn limit than the history's, or with
      no history, is `SH0001` naming the file.
- [ ] A history file written before this change still loads.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `compare` at the test's edges, with different counts before and
  after, with 0 and all successes, and for each kind of check.
- Integration: Hello, Grid with a temporary history.

## Completion notes
