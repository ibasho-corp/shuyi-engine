---
id: "3599"
title: "cargo xtask conflict-report learns word lifts and writes the weights 3568's pair reads, and a weekly job posts the report"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["3571"]
nick_input: none
completed:
---

# 3599 — The conflict report's word lifts, its weights, and the weekly job

## Context

**From 3571 (done):** `cargo xtask conflict-report`
(`crates/xtask/src/conflict_report.rs`) replays the merged ticket PRs'
concurrent pairs from their own heads in a bare clone, counts a conflict
only in a file both PRs' squash commits change, and reports per file
`P(conflict | both touch it)` with its support, the renumber commits, and
the backtest of the registry rule and of 3568's `pair` on the earlier
and later half. `--write-fixture` writes
`crates/xtask/tests/fixtures/conflict-pairs.ron`, and `--write-precision`
writes `tools/conflict-precision.ron`, which `tickets conflicts` reads to
mark an `apart` `trusted`. On the history to 2026-12-05 (1,496 replayed
pairs, 219 conflicted), no kind of reason reached the 500 permille the
switching rule asks: `Exclusive` 130, a word 178, the score 178.

3571 split off at its **Split:** point what its estimate put past 1,000
lines: the word lifts, `--write-weights`, and the weekly workflow. Its
priors are still what `pair` scores with: in
`crates/xtask/src/tickets/conflicts.rs`, a file both name by its kind
(`RS` 350, `MARKDOWN` 300, `CI` 100, `OTHER_FILE` 200) and a folder
(`FOLDER` 50); in `tools/resources.ron`, the seeded `lift_words` (their
lifts from the study of 2026-11-28, 11 to 100 pairs each). 3571's report
measured, for example, `crates/cli/src/contract.rs` at 1 of 9 against
the 350 a Rust file gets, and `tools/sound-parity/footprint.ron` at 15 of
49 (no resource lists it).

**Either order with 3730:** if 3730 is done, the learner also counts
each `overlap` reply between two runs the planner let run together as a
conflict of the resources that reply names (its `resources` field),
once per pair and resource however many replies and merge conflicts
say it. The journal never leaves its clone, so the weekly job reads
them from the merged PRs' bodies, their `Overlap:` lines (3730 writes
one per thread), with `gh pr list --json body`; a local run also reads
the clone's journal, and a pair found in both counts once. If not,
nothing to do (3730 writes those lines, and its learning step adds the
count here).

## Nick input

None.

## Scope

**In:**
- **Word lifts** in the report: per word, the lift of `P(conflict |
  both tickets name it)` over the base rate, with its support, over the
  tickets' text before the work (the `tickets/open/` version at the PR's
  parent commit, read in 3571's bare clone), boilerplate stripped as
  `footprint::text_of` strips it. The table lists `sprite`, and the
  notes compare it with the study's 4.8 over 13 pairs.
- `--write-weights`: writes `tools/conflict-weights.ron` (per path, the
  rate in permille and its support; per word, the lift and its support;
  only with support of at least 4, `conflict_report::MIN_SUPPORT`),
  which 3568's `pair` reads before the priors and the seeded
  `lift_words`. The weights are learned on the earlier half of the
  pairs, and the backtest's later half is scored with them, beside the
  priors' row.
- **How the words are read and chosen** (settled by agent, 2026-12-11):
  - A word is a run of letters and `-` in the lower-cased text, as
    `has_phrase` bounds one, of at least 3 letters and no digit (a
    ticket's id lifts nothing it means). A pair both say a word as
    `footprint::says` reads it, the word or its plural, so a word
    ending in `s` whose stem is a word counts as the stem.
  - The base rate is the pairs' whose two PRs both have text before the
    work; a ticket the PR itself wrote has none.
  - The template stripped is today's `tickets/TEMPLATE.md`: an older
    template's lines are in most tickets of their time, and lift
    nothing.
  - The weights list a word when its support is at least
    `MIN_SUPPORT` and its conflicts are unlikely by chance: the chance
    of as many or more at the base rate, binomially, is under 1 in
    1,000. At support 4, 2 conflicts lift 3.4 at today's base rate,
    the hold, and about one word in ten of that support gets there by
    chance; thousands of words have it. A seeded lift word measured
    over at least `MIN_SUPPORT` pairs is listed too, so its measure
    replaces the study's.
  - `pair`, through `Resources`: a listed word lifting over 1000 is a
    lift word (held at `hold_lift_permille`, else a term at its
    `p_permille`); one at or under 1000 is none, seeded or not; a word
    of a resource is left out, as `Resources::check` keeps a word in
    one list. A file both name scores its listed rate, else its kind's
    prior. A resource's own rate is unchanged.
  - The weights written are the earlier half's, so the backtest's later
    half is their own out-of-sample score. Its predictor reads the text
    before the work where the clone has it, else `tickets/done/` as
    3571 did; the reasons' precisions (`--write-precision`) are
    measured with the weights, as `tickets conflicts` now runs.
- `.github/workflows/conflict-report.yml`: weekly and on
  `workflow_dispatch`, read-only token, the report (Markdown, as
  `conflict-report` prints it) as the job summary. Pinned actions,
  zizmor-clean (zizmor is CI's: `gates.rs` runs it there only).

**Out (do not do):**
- Changing 3568's hold thresholds: a session that reads the report may,
  with the backtest numbers in its PR.
- `tools/conflict-precision.ron`, the `trusted` mark and the skill's
  switching rule: 3571 did them.

**Estimated size:** about 700 lines (code 350, tests 250, workflow 50,
docs 50).

## Implementation steps

1. The tickets' text before the work, from the clone, and the word
   table.
2. `--write-weights`, and `pair` reading `tools/conflict-weights.ron`
   before the priors; the backtest's later half scored with weights
   from the earlier half.
3. The workflow; zizmor on it.
4. Docs: `docs/README.md`'s row for the weights.

## Acceptance criteria

- [ ] The word table lists `sprite` with its lift and support, and the
      notes compare it with the study's 4.8 over 13 pairs.
- [ ] `--write-weights` is stable across runs, and 3568's `pair` reads
      it: a test on a fixed weights file changes a pair's score.
- [ ] The backtest prints the later half scored with the learned
      weights beside the priors.
- [ ] The workflow runs on `workflow_dispatch` and writes the summary.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a word's lift from fixed pairs and texts; the weights file
  written twice is the same; `pair` with a weights file.
- Integration: the text before the work read at a parent commit in a
  temporary repository.

## Progress

- Steps 1 and 2: the word table (`conflict_report/words.rs`), the
  weights (`tickets/weights.rs`, `Resources::learned`), `pair` reading
  them, and the backtest's learned row are done and tested. Next: run the
  report on the history and write `tools/conflict-weights.ron`.

## Completion notes
