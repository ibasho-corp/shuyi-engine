---
id: "4573"
title: "The reusable playtest workflow plays a game's stages in several jobs at once and judges them as one run"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: ["3447"]
nick_input: none
completed:
touches: [".github/workflows/playtest.yml", "crates/cli/src/contract/playtest.rs", "crates/cli/src/contract/new/tests.rs"]
---

# 4573 — The playtest workflow splits a run into jobs

## Context

Found by the audit of 2026-12-22.

1. **The game ticket:** game#1207
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1207-use-the-engines-playtest-command-history-and-workflow.md`)
   moves the game onto the engine's playtest command and workflow. It says:
   "If the engine's reusable workflow can't split by stage, that is an engine
   ticket first". This is that ticket. It isn't a blocker of this one.
2. **The job:** a game with many stages, or slow ones, plays them in CI
   within a job's time, and gets one verdict.
3. **The friction:** the game's own `.github/workflows/playtest.yml` is 531
   lines. One job playing every stage in turn ran past its 150 minutes at 14
   stages, and its slowest stage takes 20 to 33 minutes (its comments). So it
   builds once, plays a job per stage, two for a slow one, merges and
   gathers. Its wall time stays about what it is now: the gain is that most
   of that file goes, and that game#1207 can start.
4. **The generic shape:** the engine's `playtest.yml` has one `playtest` job
   (lines 167-316). It runs `cargo shuyi playtest --every-stage --brief` under
   one timeout, and `playtest()` plays the stages in turn
   (`crates/cli/src/contract/playtest.rs`). Nothing splits it. 3447 added
   `--merge` for one stage's seed ranges, and leaves the jobs to the game.
5. **Another genre:** a roguelike with 40 seeded floors and 200 tries each.

**Split by tries, not by stage.** A job per stage needs a job that builds the
game only to list its stages, a list of which stages are slow, and a rule for
each. Give every job the same share of **every** stage's tries instead: job 3
of 8 plays the third eighth of each stage's seeds. The shares are equal
whatever each stage costs, every entrant plays in each job as a "faster than"
check wants, and the number of jobs is one input. The cost is one build a
job, in place of one build and a listing.

**Private files.** ADR-0130 §1 lets no job that checks out the private files
upload an artifact, and the test
`every_job_with_the_private_files_caches_no_build_and_uploads_none`
(`crates/cli/src/contract/new/tests.rs:1642`) reads this workflow. So no
built program is shared here: each job builds its own. The reports do have
to leave the jobs. A report holds numbers and the names of stages, entrants
and measures, which the job's public log already prints, and each try's
record, which it doesn't.

## Nick input

None.

## Scope

**In:**
- **`shuyi playtest --part <i>/<n>`** (and `part` on the contract's
  operation): each stage's tries cut into `n` runs of seeds, as even as they
  go, and the `i`-th played. It fails with `SH0001` when `n` is more than
  the tries. It keeps no history, and its answer is `ok` when it played what
  it was given: a share of the tries judges no floor. The report says it is
  a part, in 3447's `asked`. A part's report leaves out each try's `record`.
- **From 3447 (done):** `--merge` refuses a report whose tries aren't the
  seeds `asked.seed` to `asked.seed + tries_played`, so a part's `asked`
  holds its own first seed and tries.
- **`--merge` takes parts of `--every-stage`.** 3447 refuses them. Lift that:
  the parts must have the same stages, and each stage is joined and judged
  by 3447's rules. A stage missing from a part is named as not played.
- **`playtest.yml` gains `jobs`** (a number, default 1). With 1 nothing
  changes, step for step. Past 1:
  - `play`, a matrix of 1 to `jobs`, checks out, builds and runs the command
    with `--part`, then uploads its report for one day;
  - `playtest`, the job whose name callers may require, builds the tool
    program, downloads the reports, runs `--merge`, and writes the summary
    and the errors as the one job does today. A part with no report (its job
    failed or ran out of time) is an error that names its number;
  - `timeout-minutes` is each job's.
- **The rule for uploads.** ADR-0130 §1 is amended: a job with the private
  files may upload one file, the report `--part` wrote, by its exact path.
  The test gains that one exception and a case that a second path, a glob or
  a folder still fails.
- `docs/contract.md`, *The playtest in CI*, and the `shuyi-balance-bots`
  skill's list of inputs.

**Out (do not do):**
- Sharing one built program between jobs, or a cache of it.
- Reusing reports when the inputs are the same, by their hash: the game keeps
  its own `detect` for that. A ticket if a second game wants it.
- A private-files action of another name: a game whose action isn't
  `.github/actions/private-files` puts one there that calls its own.
- The wording of a blocked quantile (4079 does it).
- The game's move (game#1207).

**Estimated size:** about 900 lines (code 350, tests 400, docs 150).

## Implementation steps

1. Read 3447 as merged, and the game's workflow, lines 213-530.
2. `--part`: the cut (a pure function with its property), the answer and the
   report without records. Regenerate the schemas.
3. `--merge` over several stages.
4. The workflow. Keep the summary's script in one place: a step both the one
   job and the gathering job run.
5. The ADR's amendment and the test's exception.
6. Run it on Hello, Grid with `jobs: 3` from a branch, and put the link and
   the times in the notes.

## Acceptance criteria

- [ ] For any tries, seed and `n`, the parts' seeds are the run's, each once,
      and their sizes differ by at most one.
- [ ] Three parts of a two-stage fixture, merged, give the checks, `blocked`,
      outcomes and exit code of one `--every-stage` run of the same seeds.
- [ ] A part under a floor by itself exits 0; the merge exits non-zero when
      the whole run is under it.
- [ ] A merge with a part missing names it and fails.
- [ ] With `jobs: 1` the workflow's steps are those of today, by a test over
      its text.
- [ ] The private-files test passes with the report's upload, and fails on an
      upload of a folder, a glob or the program.
- [ ] The notes link a run with `jobs: 3` and give its wall time beside one
      job's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the arguments, the refusals, the report without records.
- Property: the cut.
- Integration: the fixture's three parts merged; the workflow's script over
  saved reports, beside the tests that read it today.

## Completion notes

*(Filled in by the session that completes the ticket.)*

## Progress

- `--part`, `--merge` over several stages, the schemas, the workflow with its scripts' tests, and the leak test's exception: done. Next: the ADR (0299 is reserved), the docs (contract, skill, book), the follow-up ticket for a real run, the gates.
