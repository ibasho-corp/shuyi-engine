---
id: "3941"
title: "The conflict weights learn each resource's rate, which pair reads before its seeded Ordinary rate"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
---

# 3941 — The conflict weights learn each resource's rate

## Context

**From 3599 (done):** `cargo xtask conflict-report --write-weights`
writes `tools/conflict-weights.ron` (`crates/xtask/src/tickets/weights.rs`),
learned on the earlier half of the replayed ticket PR pairs: per file
both PRs changed, its rate and support (`paths`), and per word both
tickets said before the work, its lift and support (`words`).
`tickets conflicts`' `pair` (`crates/xtask/src/tickets/conflicts.rs`)
reads them before its priors, through `Resources::learned`. It learns no
resource's rate: a resource both tickets write still scores the
`Ordinary(p)` of `tools/resources.ron`, seeded from the study of
2026-11-28 or set at 100 unmeasured (`area:hello-grid`, `area:site`,
`area:skills`, `area:template`); its comments name this ticket for
their measure.

**Before 3730:** 3730 is open, so the `Overlap:` lines of the merged
PRs' bodies are not counted here: 3730 adds that count to the
resources' learned rates.

## Nick input

None.

## Scope

**In:**
- The weights gain `resources`: per resource of `tools/resources.ron`
  whose paths both PRs of a pair changed, the share in permille of those
  pairs that conflicted in one of its files, and their count, with
  support of at least `conflict_report::MIN_SUPPORT`, learned on the
  earlier half as `conflict_report::learn` learns the paths.
- `pair` scores an `Ordinary` resource both write at its learned rate,
  else its seeded one. `Exclusive` and `Append` stay as they are.
- `tools/resources.ron`'s comments say what holds: the seeded rates are
  read when the weights don't measure one.
- The backtest's learned row and the weights written again, with the
  report's numbers in the PR.

**Out (do not do):**
- Changing a resource's kind, or the holds: a session that reads the
  report may, with the backtest in its PR.

**Estimated size:** about 250 lines (code 100, tests 120, data and docs
30).

## Implementation steps

1. `resources` in `Weights`, written and parsed; `learn` fills it.
2. `pair` reads it before the seeded `Ordinary` rate; its reason says
   `learned over N pairs`, as a file's does.
3. The report run with `--write-weights --write-precision`, the
   `work-ticket` skill's §1 numbers if they move, and `resources.ron`'s
   comments.

## Acceptance criteria

- [x] A resource's learned rate replaces its seeded `Ordinary` rate in
      `pair`: a test on a fixed weights file changes a pair's score.
- [x] The weights file written twice is the same.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a resource's rate learned from fixed pairs; `pair` with a
  weights file listing it; the weights read back.

## Completion notes

- `Weights` gains `resources` (`id`, `permille`, `support`), written
  sorted by id and parsed with the same check of a rate over 1000.
  `conflict_report::resource_rates` counts, per resource of
  `tools/resources.ron`, the pairs whose PRs each changed one of its
  files (not always the same one: two PRs editing two files of
  `site/**` both write `area:site`), and those that conflicted in one of
  its files; `learn` keeps those with support of at least `MIN_SUPPORT`,
  on the earlier half, and now takes the priors' `Resources` in place of
  the seeded lift words alone.
- `pair` scores an `Ordinary` resource both write at its learned rate,
  `both write <id> (<p>, learned over <n> pairs)`, else at its seeded
  one; `Exclusive` and `Append` are untouched (a test holds an
  `Exclusive` with a learned rate apart still). The weights list every
  resource, whatever its kind, so a session reading the report sees the
  measured rate of an `Exclusive` or `Append` one too.
- The report (to 2026-12-12: 1,659 replayed pairs, 230 conflicted),
  written again with `--write-weights --write-precision`. The later half
  (826 pairs, 118 conflicted):

  | 3568's predictor | Held apart | Caught | Recall | Precision | Held |
  | --- | --: | --: | --: | --: | --: |
  | priors | 204 | 39 | 0.330 | 0.191 | 0.246 |
  | learned, paths and words only | 182 | 40 | 0.338 | 0.219 | 0.220 |
  | learned, with the resources | 178 | 39 | 0.330 | 0.219 | 0.215 |

  The second row is this branch's code run once with the resources'
  rates dropped from `learn`, on the same history. The resources' rates
  hold 4 fewer pairs apart and miss one more conflict: on this history
  they move the score little. Among them, `area:site` (31 over 224
  pairs), `area:skills` (0 over 52) and `area:hello-grid` (57 over 35)
  now score under their unmeasured 100; `golden:template-plans` (444)
  and `golden:formats` (214) near their seeded 500 and 330. The kinds
  are left as they are (the ticket's **Out**), though the weights now
  show `index:adr`, `Append`, at 891 over 74 pairs and
  `registry:contract-version`, `Exclusive`, at 391 over 23: a session
  that reads the report may change them, with the backtest in its PR.
- The `work-ticket` skill's §1 numbers moved with the report: 1,659
  pairs, 230 conflicted, the later half's base rate 0.142, the score's
  precision 0.240 over 125 (was 150).
- Deviation (settled by agent): the ticket's "whose paths both PRs of a
  pair changed" is read as each PR changing one of the resource's files,
  as `pair` reads a resource both tickets write; a resource's conflict
  is a conflicted file of its (the replay counts a conflict only in a
  file both PRs changed).
- The `Overlap:` count of the context's branch for 3730 is not done
  here: 3730 is open, and its text now says it adds the count to the
  resources' learned rates.

Follow-ups: none
Book: none, xtask's conflict weights are tooling of this repository, in no game's book.
Skills: none, the weights file is no schema, template, format or problem code of the skill pack.
Nick input: none
