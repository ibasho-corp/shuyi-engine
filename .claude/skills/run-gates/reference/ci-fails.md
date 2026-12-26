# When CI fails but local passes

`shuyi-gates` has the general case. Here, also: CI's Windows runners
build with MSVC and Nick's machine with GNU, and a red `main` may be
`main`'s own break: check the latest `main` run before blaming your
branch.

**A failed `reuse` job** is the run it reused failing (ticket 3991,
ADR-0226): a pull request's push that changes only docs since an earlier
run skips every code job and takes that run's results. The job's log
links the run and names each code job that failed there: fix that, and
push. If the reused run was re-run green after the `reuse` job failed
(by hand or by `flaky-rerun.yml`), `gh run rerun <id> --failed` on this
run takes the new result.

**A flake is written down, never just re-run** (ticket 2064):

- `tools/flaky.ron` lists the cells known to fail now and then, each with
  its open ticket, the day it was seen, its measured rate and the runs
  that measured it. When every failed job of a CI run failed on listed
  cells, CI re-runs it **once** by itself (`flaky-rerun.yml`), and the
  re-run's `ci-result` names the entries in a warning. A cell not listed
  gets no re-run.
- A job that gives up its own runner, one it found bad (the macOS sound
  job's runner that keeps losing frames, ticket 4228), needs no entry
  (ticket 4234): it prints `::error title=runner given up::runner given
  up: <why>`, which the log keeps as `##[error]runner given up: <why>`.
  A failure whose log holds that line and names no failed test is re-run
  once, on attempt 1 only, as a listed cell is, with a warning naming the
  job and the line; a failed test beside it is a real failure. A new job
  that gives its runner up prints that line, never a `Log` entry.
  `flaky sightings` lists these jobs apart, under *Runners given up*.
- A re-run you start by hand goes in the PR body with its run link and
  what failed. The re-run's `ci-result` warns with what the attempt
  before it failed on.
- A second sighting of the same flake gets an entry in `tools/flaky.ron`
  and a ticket (the `write-ticket` skill), with its rate measured.
  `ticket-lint` fails an entry whose ticket is done: the PR that fixes a
  flake removes its entry.
- No session has to know it is the second to see a flake (ticket 3958):
  each Monday `flaky-sightings.yml` reads CI's runs of the last 14 days
  whose first attempt failed and whose last passed, and keeps one open
  issue labelled `flaky` listing each cell seen in two runs or more that
  the ledger doesn't (`cargo xtask flaky sightings`). Work it with one
  ticket-only PR (`Ticket NNNN: …`, which may write `tools/flaky.ron`): a
  fix ticket for each cause, with the issue's runs as its evidence, and
  its entry, whose `rate` counts the runs that failed against the runs
  where the job ran in those days. A failure with no failed test is a
  `Log(job, text)` cell when one line of its log tells it from a real
  failure, else a `Step(job, step)` cell. The next weekly run closes the
  issue. A cell whose fix ticket was done since its runs (search
  `tickets/done` for its job and step) gets no entry, as `ticket-lint`
  holds an entry's ticket open: it leaves the list when its runs are 14
  days old.
- To measure a rate, or calibrate a limit, run the job N times on one
  commit with `calibrate.yml`, never a scratch branch:

  ```bash
  gh workflow run calibrate.yml --ref <branch> -f job=<job> -f count=20
  ```

  It runs on the dispatched branch's tip (push the commit to measure
  there first); it takes no other ref, so that no run from `main` builds
  unreviewed code. Each run uploads its artifacts as `<job>-run-<n>`, and
  the `summary` job
  writes one table: each run's jobs and failed cells, and each cell's rate.
  Put the run's link in the notes. A job is offered once its jobs live in a
  reusable workflow that `ci.yml` calls.
