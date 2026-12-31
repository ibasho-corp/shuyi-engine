---
id: "4573"
title: "The reusable playtest workflow plays a game's stages in several jobs at once and judges them as one run"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["3447"]
nick_input: none
completed: 2026-12-31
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

- [x] For any tries, seed and `n`, the parts' seeds are the run's, each once,
      and their sizes differ by at most one.
- [x] Three parts of a two-stage fixture, merged, give the checks, `blocked`,
      outcomes and exit code of one `--every-stage` run of the same seeds.
- [x] A part under a floor by itself exits 0; the merge exits non-zero when
      the whole run is under it.
- [x] A merge with a part missing names it and fails.
- [x] With `jobs: 1` the workflow's steps are those of today, by a test over
      its text.
- [x] The private-files test passes with the report's upload, and fails on an
      upload of a folder, a glob or the program.
- [ ] ~~The notes link a run with `jobs: 3` and give its wall time beside one
      job's.~~ (not done: moved to 4748)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the arguments, the refusals, the report without records.
- Property: the cut.
- Integration: the fixture's three parts merged; the workflow's script over
  saved reports, beside the tests that read it today.

## Completion notes

- **`shuyi playtest --part 2/3`** (`part` in the contract): a share of every
  stage's tries (`playtest/part.rs`), asked of the whole run's plan, so the
  parts' checks are the run's. It passes under a floor, keeps no history
  and no try's `record`, and says `asked.part`.
- **`--merge`** joins every stage. It names a `--part` missing, the last one
  included, which the seeds alone don't show, and a stage that one part
  lacks. Reports that all failed with one code fail the merge with it, so
  `allow-no-plan` still passes over several jobs.
- **`playtest.yml`** has `jobs` and `merge-command`. `playtest` runs whatever
  became of `play`, and fails before it builds when a report is missing or
  a `play` job didn't succeed. With one job its steps are those of before
  this change: compared once with `main`'s file, and held by a test.
- The scripts are run by tests over reports of the fake game: one run and
  three parts give the same output, summary, errors and exit code. They
  need `bash` and `jq`, are skipped where those lack, and must run on CI's
  Linux.
- **Not run on GitHub** (step 6): the session worked overnight and was told
  to start no run. 4748 does it. Only a real run shows the artifacts' upload
  and download, `playtest` after a part out of time, a caller's job that
  needs this workflow's when `play` is skipped, and the times.
- **Deviations:** `merge-command` is an input the ticket didn't name: a merge
  takes no flag that says how to play, so it can't be the `command`.
  `--part` refuses `--time`, as a part cut short can't be merged. A part that
  broke uploads nothing: its job's own error says why. ADR-0299 amends
  ADR-0130 §1, as an accepted ADR isn't edited.
- **With 4590 (#1255), whoever lands second:** a plan's `notes` and `lines`
  are made again in `joined_run`, once a stage. Its `lines::check` there sees
  one stage, so it moves to `merge`, over all the `outputs`. A part prints
  both with `--brief`, so its report may hold them (ADR-0299).
  Both add fields to the MCP tool list, which is close to its budget
  (`the_tool_list_stays_under_its_budget`): this ticket shortened
  `playtest`'s descriptions to make room for `part`.
- The game's code was searched for `playtest --merge` and the workflow's
  path: it uses neither yet.

Behaviour: shuyi-cli: `playtest --merge` takes reports of several stages, which it refused, and answers the parts' own code when they all failed with the same one, where it answered `SH0001`
Size: 1,593 counted lines, a third of them tests: the flag, the merge and the workflow that runs both are checked against each other, and none is of use alone
Follow-ups: 4748
Game: game#1747
