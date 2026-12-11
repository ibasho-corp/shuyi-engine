---
id: "3927"
title: "A retitle re-runs CI's ticket checks without holding a runner while CI runs: the re-run starts from CI's completion"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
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
completion runs a job only once CI is done. Two facts shape it, checked
on that run:

- the run's `display_title` already shows the new title (`gh api
  repos/ibasho-corp/shuyi-engine/actions/runs/48717782882 --jq
  .display_title`), so it can't tell whether the run read the old one;
- the pull request's timeline holds each retitle with its time (`gh api
  "repos/ibasho-corp/shuyi-engine/issues/860/timeline" --jq '.[] |
  select(.event=="renamed")'` gave `2026-12-11T05:08:17Z`, `rename.from`
  and `rename.to`); the `tickets` job read the title when it started
  (05:03:37 there). A retitle after the `tickets` job last started is
  one CI hasn't read. Not the attempt's `run_started_at`: a retry by
  `flaky-rerun.yml` re-runs only the failed jobs, so an attempt can
  start after a retitle without running `tickets` again.

## Nick input

None.

## Scope

**In:**
- **The decision**, the same for every trigger: when the head commit's
  latest CI run (any attempt) is still going, `wait`: its completion
  decides. When it is done, and the pull request was retitled (the
  timeline's latest `renamed` event) after the `tickets` job last
  started (the latest `started_at` of the jobs named `tickets` in
  `gh api …/runs/<id>/jobs?filter=all`, every attempt's), it re-runs
  `tickets`: as one of the failed jobs (`gh run rerun --failed`) when
  `tickets` failed, or alone (`gh run rerun --job`) when it passed,
  whether the run succeeded or not. Otherwise `none`. A re-run of
  `tickets` starts after the retitle, so its completion decides `none`:
  it never loops.
- `pr-title.yml` keeps its `edited` trigger, and its job no longer
  waits: it takes the decision above and exits. No `gh run watch`.
- A second trigger, `workflow_run` on the `CI` workflow's `completed`
  runs whose `event` is `pull_request`. Its job (same `permissions:
  actions: write`, no checkout, the token never meets the PR's code)
  takes the decision above. A fork's pull request (empty
  `pull_requests`) is skipped, as today's job can't re-run one either.
- `flaky-rerun.yml` re-runs a failed CI run's first attempt from
  `workflow_run` (its `if:` on `run_attempt == 1`), only its failed
  jobs. While that retry runs, the decision is `wait`; at its
  completion, a `tickets` job it didn't re-run still started before the
  retitle, so `tickets` is re-run then.
- A `workflow_dispatch` trigger with a `run_id` input and a `dry_run`
  input (default true), calling the same script: `workflow_run` runs only
  the workflow file of the default branch, so the dispatch is how the
  completion path is tried on this ticket's branch.
- The decision (which run, whether to re-run, which jobs) is one script,
  `scripts/pr-title-rerun.sh`, that both triggers call, reading the
  event's fields from the environment, so it can be run by hand with
  fixtures.
- `timeout-minutes: 10` on the job: it no longer waits.
- The workflow's header comment and ADR-0092's line about the re-run (an
  amendment note, `write-adr`), and `tickets/README.md`'s "A retitle is
  safe, and re-runs CI's ticket checks", if it says how.

**Out (do not do):**
- What `tickets` and `api` check, or how they read the title.
- Re-running on a body edit (the trigger reads `changes.title`, as
  today).
- Timeouts of other workflows: 3508.

## Implementation steps

1. Write `scripts/pr-title-rerun.sh`: from `RUN_ID` (or the head SHA to
   find it), the run's status, its `tickets` job's latest `started_at`
   and conclusion (`filter=all`), and the PR's latest `renamed` time,
   decide one of `wait` (the run still going), `none` (no retitle after
   `tickets` last started), `failed` (re-run the failed jobs, `tickets`
   among them) or `tickets` (re-run that job alone), print it, and act
   on it unless `DRY_RUN=1`. It reads the timeline and the jobs with
   `--paginate`, and a retitle at the same second as `tickets`' start
   counts as read. The
   event's values reach it through `env:` only, never inline in `run:`.
   It prints the bare decision on standard output and exits 0; notices
   go to standard error.
2. `pr-title.yml`: the `edited` job calls it with the head SHA; a new
   `workflow_run` job (its `if:` on `event == 'pull_request'` and a
   non-empty `pull_requests`) and the `workflow_dispatch` job call it
   with a run's id. The group is `pr-title-${{
   github.event.pull_request.number ||
   github.event.workflow_run.pull_requests[0].number || github.run_id
   }}`, `cancel-in-progress` as today: every decision is recomputed
   from GitHub's state, so a cancelled one loses nothing.
3. Test the script with `DRY_RUN=1` over saved API answers: a test in
   `crates/xtask` runs it with `bash`, a stub `gh` first on `PATH` that
   prints fixture files. Each decision; the loop case (a re-run of
   `tickets` whose start follows the retitle gives `none`); a green run
   retitled after `tickets` started (`tickets`); a failed run whose
   `tickets` passed (`tickets`); and a flaky retry that didn't re-run
   `tickets`: `wait` while it runs, `tickets` after.
4. On this ticket's PR, retitle while CI runs: the `edited` run ends in
   seconds saying it waits. After CI's end, dispatch the workflow on the
   branch with that run's id and `dry_run: true`: it prints `failed` or
   `tickets`. Put both run ids in the notes. The `workflow_run` path
   itself runs only once merged.

## Acceptance criteria

- [ ] No job of `pr-title.yml` runs longer than a minute (the notes give
      both runs' times from step 4).
- [ ] A retitle during a CI run gives, once it ends, `failed` when its
      `tickets` job failed and `tickets` when it passed (step 4's
      dispatch).
- [ ] The script's four decisions, the no-loop case, a green run
      retitled, and a flaky retry that skipped `tickets` are tested.
- [ ] `zizmor` passes the new trigger (a `workflow_run` job with a write
      token and no checkout).
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the script's decisions over fixtures (step 3).
- CI: the retitle of step 4.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
