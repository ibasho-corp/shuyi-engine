# ADR-0226: A pull request's docs-only push reuses the last run's code jobs, and cancels no run it reuses

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 3991
- **Extends:** ADR-0207 (`check-workflows` gains a rule 5, on the reuse)
- **Governs:** `.github/workflows/ci.yml`, `.github/workflows/changes.yml`,
  `scripts/ci-reuse.sh`, `scripts/ci-changes.sh`,
  `crates/xtask/src/workflows/reuse.rs`, `crates/xtask/src/ci_reuse.rs`

## Context

On 2026-12-15 PR #977 pushed one line to its ticket's Markdown. CI
cancelled the run on the commit before, with 49 jobs done, and started
every job again: about an hour of wall time, and the dozens of runners
its jobs take, for a change no code job reads. Two parts of the
workflows did it:

- `ci.yml`'s `concurrency` (`ci-${{ github.ref }}`,
  `cancel-in-progress: true`) cancelled the run the moment the push
  landed, before anything looked at what it changed;
- `changes.yml` classified the whole pull request against its base, not
  the push. A PR that changes code anywhere ran every code job on every
  push, docs-only ones included. The docs-only skip (game ADR-0014)
  helped only a PR with no code at all.

`ci-result` is the one required check (the `protect main` ruleset).
ADR-0208 §3 took out a job that waited for CI's run (`gh run watch`),
because it held a runner beside a run doing all its jobs.

## Decision

1. **`changes` picks a run to reuse** (`scripts/ci-reuse.sh decide`, on a
   pull request). It walks the PR's earlier CI runs, newest first, from
   the same head repository:
   - a run whose head differs from this head in a path any code job could
     read (`scripts/ci-changes.sh`'s rules: anything setting `code`,
     `crates`, `sound`, `assets` or `trails_server`), or whose head can't
     be fetched, ends the walk;
   - a run that was cancelled or ended otherwise than in success, failure
     or a timeout is passed over, and so is a run whose `changes / detect`
     didn't succeed (every job after it skipped, so it checked no code)
     and a run that reused another (its `reuse` job ran): the walk goes
     on to older runs;
   - the first other run is reused, finished or still going.

   On a reuse, `changes` outputs `reuse=<id>` and `'false'` for every
   flag but `crates`, so every job gated on them skips with no change to
   its `if:`; `fuzz`, `mutants` and `codeql`, which take a flag as an
   input, skip inside. `perspectives` and `playtest` skip on
   `reuse != ''`. `tickets`, `site` and `crew` read docs and run. So do
   `api` and `api-label`: `crates` keeps the pull request's value,
   because `api` reads the ticket's notes, and a `Breaking:` line added
   after `api` failed for its lack is a docs-only push.
2. **The `reuse` job takes the results.** It waits for the reused run to
   finish (and, for a failed first attempt, for `flaky-rerun.yml`'s
   decision and the attempt it starts), then fails on each job of its
   `JOBS` that failed there, was cancelled or timed out. `ci-result`
   needs it, so the one required check answers for the reused code.
3. **Cancelling moves from `concurrency` to `changes`.** A pull
   request's run is a group of its own; a push to a branch still cancels
   the branch's older run. `changes.yml`'s `supersede` job, with
   `actions: write` and no checkout, cancels every earlier run of the PR
   still going but the reused one. A fork's read-only token cancels
   nothing, and says so.
4. **The merge with a newer `main` is not a reason to run again.** A
   reuse compares the PR's heads, not its merge commits. `main`'s own
   run after the merge tests the merge, as does the PR's next code push.
5. **`cargo xtask check-workflows` rule 5** (`workflows/reuse.rs`): in a
   workflow whose `reuse` job runs `ci-reuse.sh wait`, the concurrency
   group names `github.run_id`, and `JOBS` lists exactly the jobs the
   result job needs whose `if:` skips on a reuse: each of its `||`
   branches has a `&&` term false on a reuse (a flag `== 'true'` but
   `crates`, `reuse == ''`, or an event that is no pull request's). A new
   job that skips unlisted, a listed one that runs, a stale name, and a
   wait step with no `JOBS` fail.

## Consequences

- A docs-only push costs the `changes`, `tickets`, `site`, `crew` and
  `reuse` jobs, and `api` with `api-label` when the PR changes a crate,
  and lets the run before it finish instead of starting it over.
- The `reuse` job holds one runner while the reused run goes. Unlike the
  job ADR-0208 took out, it replaces the dozens the run's code jobs
  would take again; once that run is done it takes seconds.
- A docs-only push made after `main` moved doesn't test the merge with
  the newer `main` (Decision 4).
- When `flaky-rerun.yml` re-runs the reused run after the `reuse` job
  has failed on it, nothing re-runs the reuse: `gh run rerun <id>
  --failed` on the reusing run, or a push.
- The path rules live in one sourced file, read by both the classifier
  and the reuse.

## Alternatives considered

- **Results cached by tree hash** (a cache entry per job and tree,
  skipped on a hit): survives a run's cancellation only if the job
  finished, needs a cache step in every job, and spends the 10 GB of
  caches ADR-0207 keeps for builds. The run's own record is enough within
  one pull request.
- **Keep `cancel-in-progress` and reuse only finished runs**: the run a
  docs push supersedes is usually still going, as #977's was; it would
  be cancelled before `changes` could look.
- **A `workflow_run` job that re-runs `reuse` when the reused run
  finishes**, as ADR-0208 does: the reusing run would end red, or green
  before its code was known, until then.
- **Compare merge commits, so a moved `main` runs everything**: every
  push after a busy day on `main` would run everything again, which is
  most of them.
