---
id: "3941"
title: "The conflict weights learn each resource's rate, which pair reads before its seeded Ordinary rate"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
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

**Either order with 3730:** if 3730 is done, the resources' rates also
count each `Overlap:` line of the merged PRs' bodies (3730 writes one
per overlap thread, and the weekly job reads them with `gh pr list
--json body`; a local run also reads the clone's journal) as a conflict
of the resources it names, once per pair and resource however many
replies and merge conflicts say it, a pair found in both counted once;
if not, nothing to do (3730 adds the count).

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

- [ ] A resource's learned rate replaces its seeded `Ordinary` rate in
      `pair`: a test on a fixed weights file changes a pair's score.
- [ ] The weights file written twice is the same.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a resource's rate learned from fixed pairs; `pair` with a
  weights file listing it; the weights read back.

## Completion notes

## Progress

- Steps 1–2: `resources` in `Weights` (written, parsed), `learn` fills it
  through `resource_rates`, `pair` reads it before the seeded `Ordinary`
  rate; tests pass. Next: step 3, the report run.
