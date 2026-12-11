---
id: "3927"
title: "A retitle re-runs CI's ticket checks without holding a runner while CI runs: the re-run starts from CI's completion"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3927 — A retitle re-runs CI's ticket checks without holding a runner while CI runs: the re-run starts from CI's completion

## Context

`.github/workflows/pr-title.yml` (ticket 2051, ADR-0092) re-runs CI's
ticket checks after a pull request's title changes: a retitle starts no
`ci.yml` run, and CI's `tickets` and `api` jobs read the title as it is
when they run (`scripts/pr-title.sh`). GitHub re-runs no job of a run
that is still going, so its one job, `rerun`, waits:
`gh run watch "$run" --interval 60` holds an `ubuntu-latest` runner until
the whole CI run ends, up to its `timeout-minutes: 180`, then re-runs the
failed jobs, or the `tickets` job if none failed.

On PR #860 (2026-12-11) the title went from `[advisory] serde_json …`
(which names no ticket, so `tickets` failed at 05:05:08) to `[advisory
#861] serde_json …` at 05:08:17. `rerun` (run 48718395569) started at
05:08:25 and was still watching 42 minutes later, because CI run
48717782882's `sound-parity` and `bench` jobs were still going. For that
time it held one of the account's 20 concurrent jobs (GitHub's Free plan;
3508's Context), which another pull request's CI job could have used.

GitHub can start the re-run instead: a `workflow_run` trigger on CI's
completion runs a job only once CI is done. What it must decide is
whether a job read a title that is no longer the pull request's. Facts
checked on that run:

- the run's `display_title` already shows the new title (`gh api
  repos/ibasho-corp/shuyi-engine/actions/runs/48717782882 --jq
  .display_title`), so the run can't say which title it read;
- a job's start time can't say it either: `scripts/pr-title.sh` falls
  back to the event's title (the one from before a retitle) when
  GitHub's answer fails (its lines 9–13), and a retry by
  `flaky-rerun.yml` re-runs only the failed jobs, so an attempt can
  start after a retitle without any title-reading job running again;
- four steps of `ci.yml` read the title with `scripts/pr-title.sh`: the
  `api` job's (line 1711) and three of the `tickets` job's (lines 1849,
  1866 and 1875).

So each of those steps records the title it read, on its job, and the
decision compares those records with the title now.

`flaky-rerun.yml` (ticket 2064) runs on CI's completion too, when the
run failed on its first attempt (`if: … conclusion == 'failure' &&
… run_attempt == 1`), and re-runs the failed jobs once if
`tools/flaky.ron` lists them. GitHub refuses a re-run request while the
run is running again ("This workflow is already running"), so whichever
of the two asked second would lose its re-run: the two take turns
instead (Scope).

## Nick input

None.

## Scope

**In:**
- **The record.** `scripts/pr-title.sh` gains `--notice <title>`, which
  prints `::notice title=pr-title::<title>` to standard output with `%`,
  CR and LF escaped (`%25`, `%0D`, `%0A`) as GitHub's workflow commands
  read them. Each of the four steps that reads the title calls it right
  after (`bash scripts/pr-title.sh --notice "$title"`), so the job's
  check run carries a `pr-title` annotation holding the title it used,
  the event's fallback included.
- **The decision**, one script, `scripts/pr-title-rerun.sh`, from a CI
  run's id:
  - the run is still going (any attempt): `wait`, and its completion
    decides;
  - the run belongs to no pull request (a push, a fork's empty
    `pull_requests`): `none`;
  - a run for a commit that is no longer the pull request's head: `none`
    (the head's run reads the title as it is);
  - otherwise, the *stale* jobs are those whose latest execution (by
    `started_at`, over `gh api …/runs/<id>/jobs?filter=all`, every
    attempt's; an attempt copies each job it doesn't re-run, with a new
    id, the same times and no annotations, so the record is the
    original's and a re-run takes the latest attempt's copy) has a
    `pr-title` annotation (`gh api
    …/check-runs/<job id>/annotations`) unlike the pull request's title
    now. None: `none`. One that failed: `failed` (`gh run rerun
    --failed`, which re-runs it among the failed jobs). Else the first
    by name: `job:<id>` (`gh run rerun --job`, it and the jobs that need
    it). Its completion decides again, so a second stale job is taken
    then;
  - no `pr-title` record in the run at all (no title-reading step ran,
    or its commit predates the records): `none`, with a `::warning`
    saying to re-run by hand (settled by agent, from review: what it read
    is unknown, and a re-run of such a commit records nothing, so the
    no-loop rule couldn't stop it);
  - **no loop:** a job whose executions since the latest retitle (the
    timeline's latest `renamed` event, read with `--paginate`) already
    number two, and still read another title, is not re-run a third
    time: the script decides `none` and prints a `::warning` naming the
    job and the title it read.
- **Who decides when.** `pr-title.yml` runs the script:
  - on its `edited` trigger (the title changed): from the head commit's
    latest CI run, at once. No `gh run watch`;
  - on a new `workflow_run` trigger, CI's `completed` runs whose `event`
    is `pull_request`, but not when `flaky-rerun.yml` will act on that
    run: its job's `if:` is the negation of `flaky-rerun.yml`'s, so the
    two never both start on one completion;
  - on a `workflow_dispatch` trigger with `run_id` and `dry_run`
    (default true) inputs: `workflow_run` runs only the default
    branch's workflow file, so the dispatch is how the completion path
    is tried on this ticket's branch.

  `flaky-rerun.yml` gets a last step, `if: ${{ !cancelled() }}`, that
  runs the same script on the run it handled: after its own re-run the
  run is going, so the script says `wait`; with none, it decides.
- **Where the script comes from.** No job runs code the pull request
  could not already run with the write token: each job checks out only
  `scripts/pr-title-rerun.sh` (`actions/checkout`, `sparse-checkout`,
  `persist-credentials: false`): the completion job at the default
  branch (`ref: ${{ github.event.repository.default_branch }}`), never
  the pull request's code; the dispatch at the dispatched ref; the
  `edited` job at the pull request's merge ref, the ref its workflow file
  already runs from under `pull_request` (a fork's pull request gets a
  read-only token), so this ticket's own PR can try it (settled by agent:
  the default branch has no script before the merge). `flaky-rerun.yml`
  checks out `main` already.
- The event's values reach the script through `env:` only, never inline
  in `run:`. It prints the bare decision on standard output and exits 0;
  notices go to standard error. `DRY_RUN=1` decides and acts on nothing.
- `timeout-minutes: 10` on each job: none waits.
- The concurrency group is `pr-title-<PR>-<head>`, the PR's number
  (`github.event.pull_request.number ||
  github.event.workflow_run.pull_requests[0].number || github.run_id`)
  and its head commit (`github.event.pull_request.head.sha ||
  github.event.workflow_run.head_sha || github.run_id`),
  `cancel-in-progress` as today: every decision is recomputed from
  GitHub's state, so a cancelled one loses nothing, and a completion for
  an older head never cancels the decision for the head the PR has now,
  nor one PR's decision another's at the same commit (settled by agent,
  from review: keyed by PR number alone, or head alone, it could).
- The workflow's header comment, `flaky-rerun.yml`'s, ADR-0092's line
  about the re-run (an amendment note, `write-adr`), and
  `tickets/README.md`'s "A retitle is safe, and re-runs CI's ticket
  checks", if it says how.

**Out (do not do):**
- What `tickets` and `api` check, or how they read the title (they only
  record it).
- When `flaky-rerun.yml` re-runs, or what (`cargo xtask flaky rerun`).
- Re-running on a body edit (the trigger reads `changes.title`, as
  today).
- Timeouts of other workflows: 3508.

## Implementation steps

1. `scripts/pr-title.sh --notice`, and the call after each of `ci.yml`'s
   four reads.
2. `scripts/pr-title-rerun.sh`, the decision of Scope, from `RUN_ID` or
   from `HEAD_SHA` (the head commit's latest CI run).
3. `pr-title.yml`: the three triggers, their jobs, the sparse checkout,
   the group. `flaky-rerun.yml`: its last step.
4. Tests in `crates/xtask`:
   - the script with `DRY_RUN=1`, run with `bash` under a stub `gh`
     first on `PATH` that prints fixture files: each decision (`wait`,
     `none`, `failed`, `job:<id>`); a green run whose `tickets` read the
     old title (`job:`); a failed run whose stale `api` passed and
     `tickets` failed (`failed`); the fallback (a `tickets` that started
     after the retitle but read the old title: `job:`); the no-loop case
     (two executions since the retitle, still the old title: `none` and a
     warning); a push run (`none`);
   - `--notice` over a title with `%`, a newline and a quote;
   - the guard: every `ci.yml` step that runs `scripts/pr-title.sh`
     without `--notice` is followed in the same step by a `--notice`
     call, and `pr-title.yml`'s `workflow_run` job's `if:` is the
     negation of `flaky-rerun.yml`'s `rerun` job's (both read from the
     files).
5. On this ticket's PR, retitle while CI runs: the `edited` run ends in
   seconds deciding `wait`. After CI's end, dispatch the workflow on the
   branch with that run's id and `dry_run: true`: it prints `failed` or
   `job:<id>`. Put both run ids in the notes. The `workflow_run` path
   itself runs only once merged.

## Acceptance criteria

- [ ] No job of `pr-title.yml` runs longer than a minute (the notes give
      the runs' times from step 5).
- [ ] Every title-reading step of `ci.yml` records the title it read, and
      the guard test of step 4 fails a step that doesn't.
- [ ] A retitle during a CI run gives, once it ends, `failed` when a
      stale job failed and `job:<id>` when none did (step 5's dispatch).
- [ ] The tests of step 4 pass, each case named there among them.
- [ ] `pr-title.yml`'s completion job and `flaky-rerun.yml`'s `rerun`
      job never both start on one CI completion (the guard test), and
      `flaky-rerun.yml` runs the decision after its own.
- [ ] `zizmor` passes the new triggers (a `workflow_run` job with a write
      token and a sparse checkout of the default branch).
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the script's decisions over fixtures, `--notice`, and the guard
  (step 4).
- CI: the retitle of step 5.

## Progress

- Steps 1–4 done: `--notice` and its four calls, `scripts/pr-title-rerun.sh`,
  the workflows, the tests (the script's skip locally without `jq`; CI runs
  them). zizmor passes. Next: push, open the PR, step 5's retitle and dispatch.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
