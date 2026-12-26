---
id: "3593"
title: CI's short jobs run in host jobs, the tutorial's steps in two, Fuzz, Mutants and CodeQL share CI's classifier, and a ledger of job times keeps it so
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 3593 — CI's short jobs run in host jobs, the tutorial's steps in two, Fuzz, Mutants and CodeQL share CI's classifier, and a ledger of job times keeps it so

## Context

The account runs 120 jobs at once. One pull request's push that changes
code starts about 85 jobs across five workflows (`ci.yml` 54,
`mutants.yml` 12, `binaries.yml` 11 when its paths change, `codeql.yml`
4, `fuzz.yml` 4): about 470 runner-minutes, and about 55 to 65 of them
at the same moment, right after `changes / detect`. Two pushes together
fill the account. On 2026-12-01, 6 CI runs sat queued at once, and Fuzz
and Mutants jobs waited 140 to 160 seconds for a runner.

Measured on 2026-12-01 over the last 115 completed runs (`gh api
repos/ibasho-corp/shuyi-engine/actions/runs/<id>/jobs`, `completed_at -
started_at` per job, medians of 5 to 11 full pull-request runs):

| Job | Median run | Of which setup | Starts |
| --- | ---: | ---: | --- |
| `fmt` | 18 s | 12 s (checkout, `rustup show`) | after detect |
| `machete` | 20 s | 8 s | after detect |
| `zizmor` | 13 s | 7 s | after detect |
| `deny` | 51 s | 15 s (building the action) | after detect |
| `layers` | 90 s | 13 s | after detect |
| `docs` | 100 s | 25 s | after detect |
| `compile-messages` | 135 s | 25 s | after detect |
| `docs-rs` | 187 s | about 40 s with the nightly | after detect |
| `tutorial (NN)` ×10 | 141 to 214 s each | 30 s; then about 100 s of `Test` building the engine | after detect |
| `changes / detect` | 7 s | | at the start, once in each of CI, Fuzz, Mutants and CodeQL |
| `codeql-result` | 3 s | | at CodeQL's end |

Each tutorial step is a workspace of its own whose engine crates are path
dependencies. Cargo fingerprints those by their files' times, which a
fresh checkout resets, so each of the ten legs builds the engine again.
The `perspectives` job already builds several games in the root's target
folder so the engine builds once for them all.

Nick asked on 2026-12-01 to merge the short jobs that start together,
and that whatever wins the before-and-after comparison stays repeatable
for the next job someone adds: a heuristic says whether a new job joins
an existing one or stands alone. Rule 14 (`AGENTS.md`) asks for a guard,
not a sentence: a ledger of each job's measured time and a test that
fails a short job standing alone without a reason.

Mutants' shards stay as they are: each shard is long enough that fewer of
them time out (Nick, 2026-12-01).

## Nick input

None.

## Scope

**In:**
- `ci.yml`: a `lint` job running `fmt`'s, `machete`'s, `zizmor`'s and
  `deny`'s steps; a `checks` job running `docs`', `compile-messages`',
  `docs-rs`' and `layers`' steps; each step after the first runs when an
  earlier one failed (`if: ${{ !cancelled() }}`), so one failure still
  reports the others.
- `ci.yml`'s `tutorial` job: the ten steps in two legs (`01`–`05` and
  `06`–`10`), each leg building its steps one after another in one target
  folder, so the engine builds once a leg. The legs are one matrix list,
  so the count is one edit.
- `fuzz.yml`, `mutants.yml` and `codeql.yml` become reusable workflows
  that `ci.yml` calls with the outputs of its own `changes` job; their
  own `changes` jobs go. Their schedules and `workflow_dispatch` stay in
  their own files, and run as before (no input means "run").
- `tools/ci-jobs.ron`: each job of `ci.yml`, its median run time in
  seconds, and, for a job under the threshold, why it stands alone.
- `cargo xtask ci-jobs --measure [--runs N]`: refreshes the ledger's
  times from the last runs of CI on pull requests, keeping the reasons.
- A test in xtask that fails when a job of `ci.yml` has no row, a row
  names no job, or a job's time is under the threshold (90 seconds) and
  its row gives no reason; its message names the host to join (`lint`
  for a job that builds nothing, `checks` for one that builds the
  workspace).
- `crates/xtask/src/gates.rs`: the gates name the new jobs; `fuzz`,
  `mutants` and `codeql` are CI-only gates.
- An ADR for the heuristic; a row of the docs map for the ledger; the
  `run-gates` skill where it names the jobs.
- What changes for a game: nothing. The template's workflows are the
  game's own and keep their jobs.

**Out (do not do):**
- Mutants' shard count (each shard is sized not to time out).
- `playtest / detect`: `playtest.yml` is the reusable workflow games
  call, and its `detect` is part of its contract (its `paths` and
  `levers` inputs). Folding it into `changes.yml` would need a new input
  for games to save one 7-second job.
- Binaries' `sums` and `install`: `release`, the only job that may
  write, stands between them, and the workflow runs on a pull request
  only when its own paths change.
- `api-label`: a job of its own so its write token never meets the PR's
  code.
- Adding Fuzz, Mutants or CodeQL to `ci-result`'s `needs`: they keep
  their own result jobs, which aren't required checks today.
- Timeouts, `save-if` and cache keys: 3508's.

**Either order with 3508:** if 3508 is done, the `lint`, `checks` and
`tutorial` jobs keep the timeouts and `save-if` its `check-workflows`
asks for, the tutorial's cache key names the leg instead of the step,
and `--measure` reads runs through 3508's `ci-budget` code where it can;
if not, nothing to do here (3508 gives the new jobs theirs).

**Either order with 3547:** if 3547 is done, `mutants.yml`'s
`workflow_call` already has its inputs: add `code` beside them, and move
the engine's pull-request run from `mutants.yml`'s own `pull_request`
trigger into CI's call; if not, add `workflow_call` with the `code` input
alone, and 3547 adds its inputs beside it (its clause says so).

**Estimated size:** about 1,400 lines (code 700, tests 300, docs 400).

**Split:** past 1,500 lines, split off `cargo xtask ci-jobs --measure`
(step 7) into a new ticket and fill the ledger's times by hand from this
PR's runs.

## Implementation steps

1. Record the "before": the medians of the table above, from the runs of
   2026-12-01, in the PR's body.
2. `lint` in `ci.yml`: checkout, `rustup show`, `cargo fmt --all
   --check`, `taiki-e/install-action` with `cargo-machete` then `cargo
   machete`, the zizmor action, the cargo-deny action. Remove `fmt`,
   `machete`, `zizmor` and `deny`, and update `ci-result`'s `needs`.
3. `checks` in `ci.yml`: checkout, `rustup show`, the nightly of
   `docs-rs`, rust-cache, `scripts/setup-linux.sh`, then `cargo doc`
   (with `RUSTDOCFLAGS: -D warnings` on its step alone), `cargo xtask
   check-doc-examples`, `cargo xtask compile-messages`, `cargo xtask
   docs-rs`, and `layers`' steps last (its packaging step turns the
   workspace's `publish` on in the checkout).
4. `tutorial`: a matrix of `steps: "01-new 02-board 03-walk 04-push
   05-undo"` and `"06-levels 07-save 08-polish 09-test 10-ship"`, named
   `tutorial (1/2)` and `tutorial (2/2)`; `CARGO_TARGET_DIR` set to the
   root's `target/`, a loop of fmt, Clippy, the tests and the `git diff`
   per step, each step in a log group, every step run even after one
   fails, and the job failing if any did.
5. `fuzz.yml`, `mutants.yml`, `codeql.yml`: `workflow_call` with string
   inputs (`assets` for Fuzz, `code` for Mutants and CodeQL); their jobs
   read `inputs.<name> != 'false'` where they read their `changes` job;
   `pull_request` (and CodeQL's `push`) leaves their triggers. `ci.yml`
   calls each from a job `needs: changes`, granting CodeQL's
   `security-events: write`.
6. `gates.rs`: the gates' `job` fields name `lint` and `checks`; CI-only
   gates for `fuzz` (`assets`), `mutants` and `codeql` (`code`).
7. `crates/xtask/src/ci_jobs.rs`: the ledger's type, its reading, the
   test of step 8, and `--measure`: `gh api` over the last N completed CI
   runs on pull requests (default 10), each job's name mapped to its
   `ci.yml` key (the text before ` (` and ` / `), the median of its legs'
   run times, written back with the reasons kept.
8. The test: every key of `ci.yml`'s `jobs` has a row and every row a
   job; a row under 90 seconds has a reason. Seed the ledger from step
   1's data and the PR's own runs.
9. ADR: the heuristic (a job whose median run is under 90 seconds joins a
   host with the same `needs`; a job stands alone for a different runner,
   a different token, a reusable workflow's contract, or as a result
   job), and the before-and-after numbers.
10. The docs map's row for `tools/ci-jobs.ron`, and the `run-gates`
    skill's mentions of the old jobs.
11. Compare: the PR's own runs against step 1 (each job's run time, the
    run's peak of jobs at once, its runner-minutes and its wall time).
    If the tutorial's legs take over 12 minutes, add a third leg.

## Acceptance criteria

- [x] `ci.yml` has no `fmt`, `machete`, `zizmor`, `deny`, `layers`, `docs`,
  `docs-rs` or `compile-messages` job, and its `lint` and `checks` jobs run
  each of their steps.
- [x] A failure in `lint`'s or `checks`' first step still runs the steps after
  it, and fails the job.
- [x] The `tutorial` job runs two legs on a pull request, and each step's fmt,
  Clippy, tests and diff check run in them.
- [x] A pull request starts one `changes / detect` job, not four; Fuzz,
  Mutants and CodeQL run under CI on a pull request and on their schedules
  from their own files.
- [x] `cargo test -p xtask` fails a job of `ci.yml` that has no row in
  `tools/ci-jobs.ron`, and a row under 90 seconds without a reason.
- [x] `cargo xtask ci-jobs --measure` rewrites the times and keeps the reasons.
- [x] The PR's body compares its runs with the runs of 2026-12-01: each
  changed job's run time, the peak of jobs at once, runner-minutes and wall
  time.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] ~~Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).~~ (not done: dropped, it adds none)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the ledger's check on a `ci.yml` text with a job missing, a row
  with no job, and a short job without a reason; the name mapping of
  `--measure` (`tutorial (1/2)`, `fuzz / fuzz (pack)`, `export (web) /
  export (web)`).
- Integration: the test over the real `ci.yml` and `tools/ci-jobs.ron`;
  `gates.rs`' `every_ci_job_is_a_gate_with_its_filter`.
- CI: the PR's own runs.

## Completion notes

- `ci.yml`: `lint` (fmt, machete, zizmor, cargo-deny) and `checks` (the
  docs, the doc examples, docs-rs, compile-messages, the layers and the
  rest of `layers`' steps, the packaging last) replace eight jobs; each
  step after the first runs when an earlier one failed. `checks` keeps a
  timeout (45 minutes: `layers`' 20 plus the steps it gained).
- `tutorial`: two legs of five steps, each in the root's target folder
  (`CARGO_TARGET_DIR`), a log group a step, every step run, the leg
  failing on any; the rust-cache key is the leg's.
- `fuzz.yml`, `mutants.yml`, `codeql.yml`: `workflow_call` with a string
  input (`assets` or `code`), their `changes` jobs gone; `ci.yml` calls
  Fuzz and Mutants on a pull request and CodeQL on every run. Their
  schedules (and dispatches) stay.
- `tools/ci-jobs.ron`, `cargo xtask ci-jobs --check | --measure`
  (`crates/xtask/src/ci_jobs.rs`), run by the `tickets` job and the
  `tickets' checks` gate, with a test over the real files. The ledger's
  times were measured with `--measure --runs 5` on 2026-12-01; the new
  jobs' rows are estimates until this PR's runs measure them.
- ADR-0188; a row of the docs map; the `run-gates` skill (the jobs'
  names, the check, *A new CI job, or a step of one*); the docs and open
  tickets that named the old jobs (2005, 2016, 2601, 2608, 2616, 3047),
  and 2016's required check, now `mutants / mutants (diff)`.

Deviations:
- `playtest / detect` (B) and Binaries' `sums` with `install` (D) were
  not merged: the first is part of `playtest.yml`'s contract with games,
  and `release`, the only job that may write, stands between the other
  two. Both are in the ticket's **Out**.
- The ADR is 0188: 0187 was taken.

Before (the runs of 2026-12-01, medians of the full pull-request runs of
each workflow): CI 54 jobs, at most 44 at once, 290 runner-minutes, 43.5
minutes of wall time; Mutants 12 jobs (9 at once, 102 runner-minutes);
CodeQL 4 (2 at once, 13); Fuzz 4 when its paths change (3 at once, about
17); one `changes / detect` in each.

After (CI run 46760717762 at 117ee111, the first that finished; its
`sound-parity` and `sound-give-up` jobs left out, which ran because the PR
changes `ci.yml`): the jobs of CI, CodeQL, Fuzz and Mutants (four shards)
are 52 where they were 70 (54, 4, 4 and 8). CI's own jobs are 39 where
they were 54, at most 34 at once where they were 44, and 236
runner-minutes where they were 290. The tutorial's two legs took 161 and
175 seconds, where the ten took 141 to 214 seconds each (about 31
runner-minutes, now under 6): no third leg. `lint` took 60 seconds where
its four jobs took 102 runner-seconds on four runners; `checks` 357
seconds where its four took 512 on four. Two detect jobs ran, where there
were five. Every job started within 2 to 9 seconds of being queued, so
the run's wall time (28 minutes to `web-render`'s end, against a median of
43.5) says more about the queue that day than about this change. The
ledger is measured over the last 20 pull-request runs (`tutorial` from
this PR's run alone: the others' are the ten old legs); `lint` stands
alone at 60 seconds, its reason in the ledger and ADR-0188.

Book: none, CI's jobs only; no public item, operation or format changes.
Skills: none, no schema, template, format or problem code changes.
No break: no public API changes.
Nick input: none.
Follow-ups: none
