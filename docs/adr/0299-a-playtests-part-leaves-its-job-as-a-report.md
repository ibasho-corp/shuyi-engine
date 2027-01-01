# ADR-0299: A playtest split over jobs is cut by tries, and a part's report may leave a job with the private files

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4573, 3447, 2021, 4590, game#1207
- **Amends:** ADR-0130 §1 (an upload of a playtest part's report, by its
  exact path, is allowed beside the private files)
- **Governs:** `.github/workflows/playtest.yml`,
  `crates/cli/src/contract/playtest/part.rs`,
  `crates/cli/src/contract/playtest/merge.rs`,
  `crates/cli/src/contract/new/tests.rs`

## Context

The reusable `playtest.yml` plays every stage in one job, under one
timeout. A game with many stages, or slow ones, outgrows it. 3447 gave
`playtest --merge`, which judges the reports of one stage's seed ranges as
one run, and left the jobs to the game.

Splitting takes two decisions: what a job plays, and how its result
reaches the job that judges. The second meets ADR-0130 §1: a job that
checks out the private files uploads no artifact. A report is not a build.
It holds the stages', entrants' and measures' names, the checks, and
numbers, all of which the job's public log prints, and each try's
`record`, which the log doesn't.

## Decision

1. **A run is cut by tries.** `playtest --part 2/8` plays the second
   eighth of every stage's tries: consecutive seeds, the parts' sizes at
   most one apart. The plan is asked for with the whole run's tries and
   seed, so every part has the checks of the one run.
2. **A part judges nothing.** It is `ok` when it played its tries, a floor
   missed or not; it keeps no history, and its report leaves out every
   try's `record`. `asked.part` says which part it is. It takes no
   `--time`: a part cut short leaves seeds that no part has.
3. **`--merge` wants them all.** It joins every stage, and refuses parts
   that aren't every one of `1/n` to `n/n`, or a stage that one part has
   and another lacks. When every report failed with one code, so does the
   merge.
4. **The workflow's `jobs` input** (default 1, the job as it was) makes a
   matrix of `play` jobs. Each builds the game and uploads its report for a
   day. `playtest`, the job a caller may require, runs whatever became of
   them, and fails before it builds when a report is missing or a `play`
   job didn't succeed.
5. **One exception to ADR-0130 §1.** A job with the private files may
   upload `${{ runner.temp }}/playtest-part-${{ matrix.part }}.json`: that
   one path, not a glob, a folder or a second path, right after the step
   that writes it with `--part`. The test that holds §1 holds this too. No
   built program is shared between jobs.

## Consequences

- A split costs a build a job, and one more for the job that judges.
- Whatever the report gains is public for a day in a public repository. A
  new field that the brief text doesn't print is left out of a part's
  report, as `record` is.
- A game that calls the workflow without `jobs` runs the steps it ran.
- A game whose `command` isn't `cargo shuyi playtest` may have to give
  `merge-command`, the same program without the flags that say how to
  play.

## Alternatives considered

- **A job per stage** — it needs a job that builds the game to list its
  stages, and a list of the slow ones to split again; equal shares of every
  stage cost the same whatever each stage takes.
- **One built program, shared as an artifact** — it embeds the private
  files, which ADR-0130 §1 keeps in the job.
- **The report as a job's output, not an artifact** — an output is at most
  1 MB, and a matrix's jobs overwrite each other's.
- **`merge-command` worked out from `command`** — taking flags off a shell
  command by its text breaks on the first one that isn't plain.
