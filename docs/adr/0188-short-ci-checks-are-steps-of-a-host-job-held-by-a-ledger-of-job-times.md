# ADR-0188: Short CI checks are steps of a host job, held by a ledger of job times

- **Status:** Accepted
- **Date:** 2026-12-01
- **Related tickets:** 3593 (this change), 3508 (timeouts, cache policy
  and a weekly budget), 3547 (`mutants.yml` called by games), 2054 (the
  local gates mirror CI's jobs), 2064 (the flaky ledger)
- **Governs:** `.github/workflows/ci.yml`, `tools/ci-jobs.ron`,
  `crates/xtask/src/ci_jobs.rs`, `.github/workflows/codeql.yml`,
  `.github/workflows/fuzz.yml`, `.github/workflows/mutants.yml`

## Context

The account runs 120 jobs at once. A pull request's push that changes
code started about 85 jobs across five workflows, about 470
runner-minutes, and about 55 to 65 of them at the same moment, right
after `changes`: two pushes together filled the account, and jobs waited
in the queue (6 CI runs queued at once on 2026-12-01, Fuzz and Mutants
jobs waiting 140 to 160 seconds for a runner).

Measured over the last 115 runs on 2026-12-01 (each job's `completed_at
- started_at`, medians of the full pull-request runs):

- four checks that build nothing ran under a minute each, most of it
  checkout and `rustup show`: `fmt` 18 s, `machete` 20 s, `zizmor` 13 s,
  `deny` 51 s;
- four that build the workspace paid the same 25 to 40 seconds of setup
  each: `layers` 90 s, `docs` 100 s, `compile-messages` 135 s, `docs-rs`
  187 s;
- the `tutorial` job ran ten legs of 141 to 214 seconds, each about 100
  seconds of building the engine again: each step is a workspace whose
  engine crates are path dependencies, which Cargo fingerprints by their
  files' times, and a fresh checkout resets those;
- `changes / detect` (7 s) ran four times a push, once in each of CI,
  Fuzz, Mutants and CodeQL.

A job that takes seconds still takes a runner at the busiest moment, and
pays the runner's setup again. Nothing stopped the next check from being
a job of its own.

## Decision

1. **Host jobs.** A check that builds nothing is a step of `lint`
   (`fmt`, `machete`, `zizmor`, `cargo-deny`); one that builds the
   workspace is a step of `checks` (`cargo doc`, the doc examples,
   `docs-rs`, `compile-messages`, the layers, the imports, the lints'
   copies, the targets, the publish list and the packaging, last because
   it edits the checkout). Each step after a host's first runs when an
   earlier one failed (`if: ${{ !cancelled() }}`), so one failure still
   reports the rest, and the job fails if any step did.
2. **The tutorial in legs.** The ten steps run in two legs of five, each
   building its steps one after another in the root's target folder, so
   a leg builds the engine once, as `perspectives` already does for its
   games. A leg is one line of the matrix: the count is one edit. Each
   step's checks run after another step's failed; the leg fails if any
   did.
3. **One classifier a push.** `fuzz.yml`, `mutants.yml` and `codeql.yml`
   are reusable workflows (`workflow_call`, a string input of `changes`'
   output, `assets` or `code`) that `ci.yml` calls with its own `changes`
   job's outputs. Their schedules (and Fuzz's and Mutants'
   `workflow_dispatch`) stay in their own files; no input means "run".
   They keep their own result jobs, outside `ci-result`.
4. **The ledger.** `tools/ci-jobs.ron` holds each job of `ci.yml`, the
   seconds it holds a runner (the median, over the runs measured, of its
   longest leg in each), and for a short one why it stands alone. A job
   under **90 seconds** is short. `cargo xtask ci-jobs --check` (CI's
   `tickets` job, and a test in xtask) fails a job with no row, a row
   with no job, and a short job without a reason; its message names the
   host to join. `cargo xtask ci-jobs --measure [--runs N] [--branch B]`
   writes the medians of the last runs on pull requests, keeping the
   reasons.
5. **Reasons to stand alone.** A short job stands alone only for another
   runner (a check that must run on Windows or macOS), another token
   (`api-label`, the one job that writes to the PR), a reusable
   workflow's contract (`playtest`, which games call), as a result or a
   classifier (`ci-result`, `changes`), or as `lint` itself: its checks
   build nothing and report in about a minute, where as steps of
   `checks` they would wait about six, to save one runner for one
   minute. A new job's row holds the
   time expected of it until it has run.

Not merged: `playtest / detect`, part of the reusable workflow games call;
Binaries' `sums` and `install`, with `release`, the one job that may
write, between them; Mutants' shards, each sized so it doesn't time out.

## Consequences

- A push that changes code starts about 15 fewer jobs at once: three
  for `lint`, three for `checks`, eight for the tutorial, three detect
  jobs. The comparison of this change's own runs with the runs of
  2026-12-01 is in ticket 3593's notes.
- A failure in a host job names its step, not its job: read the step's
  log. The flaky ledger names a host's failure as `Job("lint")` or
  `Test("checks", …)`.
- The tutorial's two legs take longer than one old leg, and the run's
  wall time may grow. If a leg passes 12 minutes, a third leg is one
  line.
- Fuzz, Mutants and CodeQL show under CI's run on a pull request
  (`fuzz / fuzz (pack)`, `mutants / mutants (diff)`, `codeql /
  codeql-result`), and CI's run takes as long as its longest of them.
  None is a required check. Their failures now reach CI's one automatic
  re-run (`flaky-rerun.yml`), which re-runs only a run whose every failed
  job failed on a cell of `tools/flaky.ron`: a mutant or a fuzz crash
  beside a listed flake stops that re-run. And a `changes` job that fails
  leaves their own result jobs unrun; `ci-result` fails then.
- The 90 seconds is a judgement: about three times the setup a job pays
  (checkout, Rust, the cache, the system libraries).

## Alternatives considered

- **Merge the short jobs once, with no ledger.** It fixes today's jobs
  and nothing stops the next one: every gate added since ticket 2002
  came as a job of its own. A sentence in a skill isn't a guard (rule 14
  of `AGENTS.md`); the check is.
- **One host for every short check.** `lint`'s checks build nothing and
  report in a minute; as steps of `checks` they would report in about
  six, to save one runner for one minute. Two hosts keep the fast
  feedback.
- **Run the short checks inside a long job they share nothing with
  (`clippy`, `test`).** That job would fail on a format slip only after
  its build, and a red `test` would hide which of its parts failed.
  `lint` and `checks` group checks that pay the same setup.
- **The tutorial in one leg.** Ten steps one after another may take
  longer than the run's slowest job and set its wall time; two legs kept
  each under three minutes on this change's run, and a third is one
  line if they grow.
- **More capacity: larger or self-hosted runners.** They raise the limit
  but each short job still pays its setup on a runner of its own, and
  they cost money or a machine to keep; merging jobs lowers what a push
  needs at no cost.
- **A threshold on the queue time instead of each job's length.** The
  queue depends on what else runs that day, so a test of it would fail
  and pass at random; a job's own length is stable enough to judge.
