# ADR-0208: A retitle re-runs CI's ticket checks from CI's completion, by the title each job recorded

- **Status:** Accepted
- **Date:** 2026-12-11
- **Related tickets:** 3927 (this), 2051, 2064
- **Amends:** ADR-0092 §5 (no job waits for CI's run: each title read is recorded, and CI's completion decides which jobs to re-run)
- **Governs:** `.github/workflows/pr-title.yml`, `.github/workflows/ci.yml`, `.github/workflows/flaky-rerun.yml`, `scripts/pr-title-rerun.sh`, `scripts/pr-title.sh`, `crates/xtask/src/pr_title_rerun.rs`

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
   - a run still going: `wait`; one for no open PR, for a commit that is
     no longer the PR's head, or not the PR's newest run at its head (a late
     completion of a superseded run): `none`;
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
4. **Where the script comes from.** Each job checks out
   `scripts/pr-title-rerun.sh` alone, without credentials. The `completed`
   job, which `workflow_run` gives a write token on any PR's completion,
   runs the default branch's copy, never the PR's code. The `retitled` job
   runs the PR's own copy with `actions: write`, from the merge ref whose
   workflow file it already runs under `pull_request`: a PR from this
   repository could change that file as easily, and a fork's PR gets a
   read-only token. `dispatched` runs the ref it was run on. Event values
   reach the script through `env:`.
5. **Runs are grouped by PR and head commit**, cancelling: a newer
   decision for a PR's head replaces an older one, a completion for an
   older head never cancels the decision for the head the PR has now, and
   two PRs at one commit never cancel each other's. An edit of the body
   alone, whose jobs all skip, has a group of its own and cancels nothing.
   A retitle decides for its own PR's latest run at the head, never
   another PR's at the same commit.
6. **A run with no record** (no title-reading step ran, or its commit
   predates the records) decides `none` with a warning: what its jobs read
   is unknown, and a re-run of such a commit records nothing either, so no
   record could say when to stop.

## Consequences

- A retitle holds a runner for seconds, not for CI's length.
- Every decision is made again from GitHub's state, so the concurrency
  group cancels a superseded one and loses nothing.
- A PR open when this lands is re-run by hand after a retitle until its
  next push, whose CI records its reads; the warning says so.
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
