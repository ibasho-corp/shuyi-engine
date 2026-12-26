---
id: "4269"
title: "The flaky ledger sees a job that hung and a test that fails alone on `main`, and no longer counts `reuse` as a flake"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4269 — The flaky ledger sees a hung job and `main`'s lone failures

## Context

From the audit of 2026-12-22. `cargo xtask flaky`
(`crates/xtask/src/flaky.rs`, 2064, 3958, 4234) decides CI's one re-run,
names what a re-run attempt failed on, and lists flakes seen twice in the
weekly `flaky` issue. It misses two kinds of failure and invents a third.

**A job that hung is invisible.** `load_jobs` (`flaky.rs:350`) sets
`failed` for the conclusion `failure` alone, and
`scripts/flaky-failures.sh:30` fetches a log for `failure` alone. A job
past its `timeout-minutes` ends as `cancelled` or `timed_out`. The rest of
CI counts those as failures: `ci-result` fails on `cancelled`
(`ci.yml:2678`), and `scripts/ci-reuse.sh:231` and
`scripts/pr-title-rerun.sh:160` read all three. So, read from the code:

- a run whose only failure is a hung job gets no re-run and no note:
  `rerun` finds nothing matched and nothing unmatched (`flaky.rs:689`);
- a listed flake beside a hung job gives `Rerun::Failed`, and `gh run
  rerun --failed` runs the hung job again too, though the ledger's rule is
  that a cell not listed gets no re-run;
- `report` and `sightings` never name it.

The audit found no recorded case. It gets likelier when every job has a
timeout.

**`main`'s flakes are never read.** `scripts/flaky-sightings.sh:25` lists
runs with `status=success` and more than one attempt. Nobody re-runs a red
run of `main`: the next commit's run passes and the failure is forgotten.
The audit counted 76 pushes to `main` that ended red in the 600 newest CI
runs (2026-12-15 to 12-23), and 1 that passed on a re-run. Two tests failed
alone there on 12-22 and are in no ticket and no ledger entry:
`a_crashing_guard_blocks_the_call` (`crates/guard/tests/hook.rs`, run
51151813681) and `tests::the_system_or_a_quiet_output_and_why`
(`crates/sound-out/src/lib.rs`, run 50984386826). Since 4202 most pull
requests run no macOS test, so `main` is where those flakes show.

**`reuse` is counted as a flake.** The `reuse` job fails whenever the run
it reused failed (`scripts/ci-reuse.sh wait`), and passes when that run was
re-run. `READS_THE_PR` (`flaky.rs:824`) leaves out only `api` and
`tickets`, so the same step of `reuse` counts as an unlisted cell. The
audit names runs 50466201126, 50384809639 and 49651444697.

3958 built the sightings and taught `failed_step` a lost runner. It read
one conclusion and one kind of run, so these classes went round it.

## Nick input

None.

## Scope

**In:**
- **One reading of "failed"**, shared by `rerun`, `report` and
  `sightings`: `failure`, `cancelled` and `timed_out`. `Job` keeps which it
  was, in an enum in place of the bool, and the messages say `timed out or
  was cancelled in step …`.
- **A run cancelled whole counts nothing.** A push cancels the run before
  it, and each of its jobs ends `cancelled`. `flaky-rerun.yml` reads only
  runs that concluded `failure`, but `flaky report` in `ci-result` has no
  such guard. `flaky-failures.sh` writes the attempt's own conclusion with
  the jobs, and a `cancelled` job counts only when the attempt concluded
  `failure`.
- **`main`'s lone failures** are sightings. A cell that failed the first
  attempt of a push run on `main` counts when the same job concluded
  `success` in both the nearest earlier and the nearest later completed
  push run of `main` in which it ran. A break that lasted several commits
  is left out. They get a heading of their own with the runs' links, and
  one on `main` plus one elsewhere makes two sightings.
- **`reuse` is left out**, and `READS_THE_PR` gets a name that says what it
  holds. The run it reused is counted on its own.

**Out (do not do):**
- A second re-run, or a re-run of a job that hung and isn't listed.
- A failure of the network: 4252.
- A timeout on every job: 3508.
- Fixing the two tests above: the first weekly run lists them.

**Either order with 4709:** if 4709 is done, `api` and `tickets` no longer
read the pull request's title or body, so the list left out holds only the
jobs that still fail with no commit to fix them, `reuse` among them; if
not, `reuse` joins `api` and `tickets`, and 4709 takes the two out.

**Estimated size:** about 450 lines (code 200, tests 220, docs 30).

## Implementation steps

1. **Read a real one first.** Find a job that ended at its timeout
   (`mutants.yml`'s weekly runs are the likeliest, `gh api
   repos/<repo>/actions/runs/<id>/jobs`) and note the conclusion GitHub
   gives the job and its steps. `failed_step` finds a step that concluded
   `failure`, else one with none: it probably needs `cancelled` and
   `timed_out` too. With no such run to read, make one on a scratch branch
   with `timeout-minutes: 1`. Keep a cut-down JSON as the fixture.
2. `flaky.rs`: the enum, `load_jobs`, `failed_step`, and the words in
   `explain_untested` and `Cell::Step`'s doc.
3. `scripts/flaky-failures.sh`: the attempt's conclusion, and the log of
   the three conclusions (a missing log is tolerated already).
4. `scripts/flaky-sightings.sh`: the push runs of `main` in the window.
   Write their jobs under `$out/main/<run id>/`. Fetch logs only for the
   failures kept. A neighbour whose run concluded `success` needs no call.
   The workflow's token has 1,000 calls an hour: print the calls made, and
   shorten `main`'s window to 7 days if 14 need more than 600.
5. `sightings` takes each run's kind, and `sightings_summary` gets the
   heading.
6. The docs: `tools/flaky.ron`'s header, `flaky-sightings.yml`'s header,
   and `run-gates`' `reference/ci-fails.md` (then `pwsh -File
   scripts/sync-agent-skills.ps1`).

## Acceptance criteria

- [ ] A fixture of one timed-out job gets no re-run and a note naming the job and its step.
- [ ] A listed flake beside a timed-out job that isn't listed gets no re-run.
- [ ] A listed `Step` cell explains a job that timed out in that step.
- [ ] `flaky report` over a run cancelled whole names no job.
- [ ] Runs of `main` green, red, green give a sighting. Green, red, red, green give none. A failed `reuse` gives none.
- [ ] **Guard:** the fixtures above, and a test that `flaky-failures.sh` and `load_jobs` name the same conclusions.
- [ ] The PR's dry run of `flaky-sightings.yml` lists `main`'s cells, and the notes give its calls to the API.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `failed_step`, `judge`, `rerun`, `report` and `sightings` over the
  cases above, in `crates/xtask/src/flaky/tests.rs`.
- Integration: the dry run on the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
