# ADR-0208: A retitle re-runs CI's ticket checks from CI's completion, by the title each job recorded

- **Status:** Accepted
- **Date:** 2026-12-11
- **Related tickets:** 3927 (this), 2051, 2064
- **Amends:** ADR-0092 §5 (no job waits for CI's run: each title read is recorded, and CI's completion decides which jobs to re-run)
- **Governs:** `.github/workflows/pr-title.yml`, `.github/workflows/flaky-rerun.yml`, `scripts/pr-title-rerun.sh`, `scripts/pr-title.sh`, `crates/xtask/src/pr_title_rerun.rs`

## Context

ADR-0092 §5 made `pr-title.yml` re-run CI's ticket checks after a retitle:
its one job ran `gh run watch` on the PR's latest CI run, then re-ran the
failed jobs, or `tickets` if none failed. GitHub re-runs no job of a run
that is still going, so the job held an `ubuntu-latest` runner for as long
as CI ran, up to 180 minutes: on PR #860 (2026-12-11) 42 minutes and more,
one of the account's 20 concurrent jobs (ticket 3927's Context).

A `workflow_run` trigger runs a job only once CI is done. It then has to say
which jobs read a title the PR no longer has, and GitHub doesn't keep that:
a run's `display_title` shows the title now, and a job's start time doesn't
tell either, as `scripts/pr-title.sh` falls back to the event's (old) title
when GitHub doesn't answer, and a re-run of failed jobs runs no other.

Two more facts, read on run 48717782882's two attempts:

- an attempt copies each job it doesn't re-run, with a new id, the same
  start and end times and conclusion, and **none of its annotations**;
- `flaky-rerun.yml` (ticket 2064) acts on CI's completion too, and GitHub
  refuses a re-run while the run runs again.

## Decision

1. **Each read of the title is recorded.** `scripts/pr-title.sh --notice
   <title>` prints `::notice title=pr-title::<title>` (`%`, CR and LF
   escaped), and each `ci.yml` step that reads the title calls it right
   after, so the job's check run carries the title it used, the event's
   fallback included. A test fails a read left unrecorded.
2. **`scripts/pr-title-rerun.sh` decides** from GitHub's state alone, and
   prints `wait`, `none`, `failed` or `job:<id>`:
   - a run still going: `wait`; one for no open PR, or for a commit that is
     no longer the PR's head: `none`;
   - a job's latest execution is the jobs of its name with the latest start
     time: their annotations are the original's, and its copy in the latest
     attempt is the one a re-run takes. It is *stale* when a `pr-title`
     annotation differs from the title now;
   - a stale job that failed: `failed` (`gh run rerun --failed`); else the
     first stale job by name: `job:<id>`; the next completion takes the next;
   - a stale job that ran twice since the PR's latest `renamed` event, copies
     not counted, is not run a third time: `none`, with a warning.
3. **Nothing waits.** `pr-title.yml` runs the script on `edited` (from the
   head's latest run: `wait` while it runs), on CI's `completed`
   (`workflow_run`), and on `workflow_dispatch` with `run_id` and `dry_run`.
   Each job has `timeout-minutes: 10`. The `completed` job's `if:` is the
   negation of `flaky-rerun.yml`'s `rerun` job's, and that job's last step
   (`if: !cancelled()`) runs the script instead: one of the two decides on
   each completion.
4. **The token never meets the PR's code.** Each job checks out
   `scripts/pr-title-rerun.sh` alone, without credentials: `completed` from
   the default branch; `retitled` from the PR's merge ref, whose workflow
   file it already runs (a fork's PR gets a read-only token); `dispatched`
   from the ref it was run on. Event values reach the script through `env:`.

## Consequences

- A retitle holds a runner for seconds, not for CI's length.
- Every decision is made again from GitHub's state, so the concurrency
  group cancels a superseded one and loses nothing.
- `ci.yml`'s title-reading jobs carry one more notice each.
- The completion path runs only from the default branch: a branch tries it
  by dispatch.
- The script reads one call for the jobs and one for the check runs, then
  the annotations of the annotated jobs only, within the token's rate.

## Alternatives considered

- **Keep `gh run watch`**: the runner held for CI's length is the problem.
- **Compare a job's start time with the retitle's**: wrong after the
  fallback to the event's title, and after a re-run of failed jobs only.
- **Let both workflows act on every completion**: the second re-run request
  is refused while the first runs.
- **Read the annotations of every job**: one call a job, about 130 a run;
  the check runs' `annotations_count` narrows it to a handful.
