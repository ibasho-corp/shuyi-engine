---
id: "3599"
title: "cargo xtask conflict-report learns word lifts and writes the weights 3568's pair reads, and a weekly job posts the report"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3571"]
nick_input: none
completed: 2026-12-11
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
    `MIN_SUPPORT`, at most a tenth of the tickets say it
    (`words::MOST_SAID_PERMILLE`), and its conflicts are unlikely by
    chance: the chance of as many or more at the base rate, binomially,
    is under 1 in 1,000 for the whole table, so 1 in 1,000 times the
    words tested for each (`words::CHANCE_ONE_IN`). At support 4, 2
    conflicts lift 3.4 at today's base rate, the hold, and about one
    word in ten of that support gets there by chance; thousands of
    words have it. A seeded lift word measured over at least
    `MIN_SUPPORT` pairs is listed too, so its measure replaces the
    study's.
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

- [x] The word table lists `sprite` with its lift and support, and the
      notes compare it with the study's 4.8 over 13 pairs.
- [x] `--write-weights` is stable across runs, and 3568's `pair` reads
      it: a test on a fixed weights file changes a pair's score.
- [x] The backtest prints the later half scored with the learned
      weights beside the priors.
- [x] The workflow runs on `workflow_dispatch` and writes the summary.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a word's lift from fixed pairs and texts; the weights file
  written twice is the same; `pair` with a weights file.
- Integration: the text before the work read at a parent commit in a
  temporary repository.

## Completion notes

Done on 2026-12-11.

- **The text before the work** (`conflict_report/words.rs`):
  `ticket_before` reads the ticket's file in `tickets/open/` at the
  parent of its PR's squash commit in the bare clone;
  `footprint::parse_ticket` (split out of `read_ticket`) and
  `footprint::text_of` (now public) strip it. `words_of` and
  `word_lifts` count each word as the ticket's *How the words are read
  and chosen* says.
- **The report's `## Words`**: the 30 words that lift most with support
  of at least 4, then the seeded words, and each seeded word against the
  study. On the history to 2026-12-11 (1,604 replayed pairs, 226
  conflicted; 1,305 pairs whose two tickets had text before the work,
  207 conflicted, 15.8%): `sprite` lifts 2.10 over 21 pairs, against the
  study's 4.8 over 13; `skin` 1.32 over 19 (study 3.1 over 16),
  `schema` 1.98 over 35 (2.8 over 18), `golden` 2.01 over 47 (2.3 over
  11), `contract` 1.35 over 135 (2.1 over 72), `pack` 1.07 over 76 (2.0
  over 100). Every seeded word lifts less over more pairs than the study
  measured.
- **The weights** (`tickets/weights.rs`, `tools/conflict-weights.ron`):
  `--write-weights` writes the earlier half's, 38 files and the 6 seeded
  words re-measured; no other word passes the chance bar on this
  history. `read_repo` reads the file into `Resources::learned`, and
  `pair` and `predict` read it through `Resources::lift_words_in_use`
  and `Weights::path`. Two runs wrote the same bytes (weights,
  precisions and report).
- **The backtest**, later half (802 pairs, 116 conflicted): priors
  recall 0.344, precision 0.192, held 0.259; learned weights recall
  0.387, precision 0.221, held 0.253.
- **The workflow** `.github/workflows/conflict-report.yml`: Mondays at
  05:00 UTC and on `workflow_dispatch`, `contents: read` and
  `pull-requests: read`, the report as the job summary. zizmor 1.31.1
  finds nothing, the pedantic persona included; actionlint neither.
  GitHub dispatches a workflow only from the default branch, so a
  temporary `pull_request` trigger ran it once on #884 (run 48892711547,
  2026-12-11): the report step built xtask, ran 2 min 8 s and passed,
  its output to the summary; the trigger was then taken out. After the
  merge, `gh workflow run conflict-report.yml` dispatches it.

Deviations:

- **The predictor reads the text before the work** where the clone has
  it, else `tickets/done/` as 3571 did, so the priors' rows compare with
  the learned row on one text. It changed 3571's measures: `Exclusive`
  held 37 pairs apart, not 169, as the done tickets' notes name the
  contract's files the work changed.
- **The reasons' precisions are measured with the learned weights**, as
  `tickets conflicts` now runs, and `tools/conflict-precision.ron` is
  written again (the **Out** line left 3571's mechanism alone, not its
  numbers): `Exclusive` 162 over 37, `Word` 176 over 17, `Score` 240
  over 150. None reaches 500. The `work-ticket` skill's §1 numbers
  follow.
- **Two bars added to the words after the first runs** (technical,
  settled later than planned): with a word learned at 1 in 1,000 per
  word, 49 words were learned, `when`, `already` and `through` among
  them (long tickets share them and conflict more), and the learned
  weights held 91.6% of the later half apart at a precision of 0.158.
  With the most-said cut (a tenth of the tickets), 11 were, and
  `together` (8 of 10 earlier, 0 of 4 later) held the conflict check's
  own tickets apart. With the chance taken for the whole table, the
  result above. (Those first runs also scored the earlier half's paths
  out of order, a bug the review found: `Weights::path` searched them as
  sorted. The words' story holds without it; the numbers above are after
  the fix.)
- After CodeRabbit's review: `Weights::path` finds a path in any order;
  a seed learned from its plural keeps its spelling, so a ticket saying
  the word alone still says it; and `--write-precision` and
  `--write-weights` go together, as the precisions measure the weights
  learned beside them. `docs/README.md`'s refresh condition is the
  comparison the report makes, learned weights against the priors.
- `pr-size` counts the weights file as generated, as 3571's two files,
  and the sound give-up's record (`give_up::HISTORY`, and CI's
  `sound-give-up` grep) keeps it as it keeps 3571's fixture: it lists
  `tools/sound-parity/footprint.ron`'s learned rate.
- `tools/resources.ron`'s comments said 3599's weights replace the
  resources' rates: this ticket's scope is per file and per word, so
  3941 learns them, and the comments name it.
- Where it would split cleanly: the workflow and the docs row from the
  rest (about 80 lines).

Size: 1,496 counted lines, the review's three fixes and their tests took
it from 1,418; they fix this PR's own code, so they can't land apart.

Coordinated: told 3924, 3933, 3925 and the advisory #861 session of the
files.
Coordinated: 3924 (#871 changes another hunk of `crates/xtask/src/main.rs`,
the eval line of the usage; whichever lands second merges `main`).

Follow-ups: 3941

Book: none, `cargo xtask` only: no public item of a published crate
changed.
Skills: none, no schema, template, format or problem code changed.
Sound parity: none, the gates are unchanged: the give-up keeps one more
file of measured history, as it keeps the fixture.
Nick input: none.
