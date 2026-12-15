---
id: "3991"
title: A pull request's push that changes only docs reuses the last run's code jobs, and cancels no run it reuses
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3991 — A pull request's push that changes only docs reuses the last run's code jobs, and cancels no run it reuses

## Context

On 2026-12-15 PR #977 (ticket 2886) pushed `ead2631a4`, one line added
to `tickets/done/2886-llms-full-glossary-rows.md`. CI cancelled the run
on the commit before (run 49454689873: 49 jobs done, 9 skipped, 2
cancelled by the push) and started every job again, about an hour of
wall time, for a change no code job reads. Nick asked for CI to run
again only what a change can affect.

Two parts of the workflows do it:

1. **`ci.yml`'s `concurrency`** (`group: ci-${{ github.ref }}`,
   `cancel-in-progress: true`) cancels the earlier run of a PR the
   moment a push lands, before anything has looked at what the push
   changed.
2. **`changes.yml` classifies the whole pull request**, the merge
   commit against its base (`HEAD^1..HEAD`), never the push. A PR that
   changes code anywhere has `code=true` on every push, so its
   docs-only pushes run every code job again. The docs-only skip (game
   ADR-0014) helps only a PR with no code at all.

`ci-result` is the one required check (the `protect main` ruleset), so a
run that skips its code jobs and instead takes their results from an
earlier run of the same code can still answer for the PR truthfully.
`flaky-rerun.yml` re-runs a failed run's flaky jobs (ticket 2064), and
`scripts/pr-title-rerun.sh` with its tests in
`crates/xtask/src/pr_title_rerun.rs` (ticket 3927) is the pattern for a
CI shell script tested under a stub `gh`. ADR-0188 holds `ci.yml`'s
jobs to `tools/ci-jobs.ron`.

## Nick input

None.

## Scope

**In:**
- `changes.yml` also compares the PR's head with the head of each
  earlier CI run of the same PR, and picks the run to **reuse**: the
  newest earlier run whose head differs from this one only in docs-only
  paths (the `code` rule, and none of `crates`, `sound`, `assets`,
  `trails_server`), that was not cancelled, and that ran its code jobs
  itself (a run that reused another is passed over; the walk goes on to
  the run it reused, whose diff is docs-only too). The walk stops at
  the first run whose head changed code.
- On a reuse, `changes` outputs `reuse=<run id>` and `false` for
  `code`, `crates`, `sound`, `assets` and `trails_server`, so every job
  gated on them skips with no change to its `if:`; `fuzz`, `mutants` and
  `codeql`, which take `code` or `assets` as an input, skip inside.
- The jobs that run on every pull request and build code,
  `perspectives` and `playtest`, skip on a reuse too; `api-label` skips
  on a reuse, leaving the reused run's label (else it would write
  `api: none`). `tickets`, `site` and `crew` still run: docs are what
  they read.
- A new `ci.yml` job `reuse` (on a reuse only) waits for the reused run
  to finish, then fails if any of its jobs failed or was cancelled,
  apart from the jobs a reuse runs again itself and the result jobs.
  `ci-result` needs it.
- **Cancelling moves from `concurrency` to `changes`** for pull
  requests: `ci.yml`'s group is unique per run on a `pull_request`
  event and stays `ci-${{ github.ref }}` on a push (main still cancels
  its older runs). A `supersede` job in `changes.yml` cancels every
  earlier in-progress or queued run of the PR but the one reused. A
  docs-only push therefore lets the run it reuses finish. A fork's PR
  has a read-only token: the cancel then warns and goes on.
- **Decided: main's moves are not a reason to run again.** A reuse
  compares the PR's heads, not the merge commits, so a docs-only push
  made after `main` moved doesn't test the merge with the newer `main`.
  `main`'s own run after the merge tests it, as does any later code push
  on the PR (and Nick's rule is a green `main` at release, not at each
  merge). The ADR says so.
- An ADR: *A pull request's docs-only push reuses the last run's code
  jobs* (the `write-adr` skill).
- The guard (`cargo xtask check-workflows`, rule 5): `ci.yml`'s
  `concurrency.group` names `github.run_id` for a `pull_request` event,
  and each `ci.yml` job either skips on a reuse (its `if:` or its
  inputs read a `changes` output the reuse sets) or is named in the
  `reuse` job's `RERUN` list, and no other is. A new job that runs on
  every push and isn't listed fails, and so does a list entry that
  skips.

**Out (do not do):**
- Caching results by tree hash across branches or PRs (a reuse is
  within one PR's runs).
- Changing `playtest.yml`, `fuzz.yml`, `mutants.yml` or `codeql.yml`:
  the reusable workflows games call keep their contracts.
- Reusing on a push to `main`, a schedule or a dispatch: they run
  everything, as now.
- Re-running the reuse job when the reused run is re-run after the
  reuse job failed on it: the ADR says to re-run the reusing run's
  failed jobs by hand (`gh run rerun <id> --failed`). The `reuse` job
  does wait for `flaky-rerun.yml`'s decision on a first attempt that
  failed, and for the attempt it starts.

**Estimated size:** about 900 lines (code 350: the script 200 and the
workflows 150; tests 350; docs 200).

## Implementation steps

1. `scripts/ci-reuse.sh`, in the style of `scripts/pr-title-rerun.sh`
   (bash, `jq`, `gh api`, no checkout of its own), with two commands:
   - `decide`: reads `REPO`, `RUN_ID`, `PR_HEAD_SHA`, `HEAD_REF`,
     `HEAD_REPO`; lists the CI workflow's `pull_request` runs of that
     branch and head repository with a smaller id
     (`repos/$REPO/actions/workflows/ci.yml/runs?branch=…&event=pull_request`),
     newest first; for each, fetches its head (`git fetch --depth=1
     origin <sha>`; a head that can't be fetched ends the walk) and
     classifies `git diff --name-only <sha> $PR_HEAD_SHA` with the same
     path rules as `changes.yml` (move the `case` lists into the script,
     sourced by both, so there is one copy). A run whose `changes /
     detect` job hasn't finished is waited for, up to two minutes. It
     writes `reuse=<id or empty>` and `supersede=<space-separated ids>`
     to `$GITHUB_OUTPUT`, and says why for each run it read.
     "Ran its code jobs itself" is read from the run's jobs: a run whose
     `reuse` job didn't skip reused another.
   - `wait`: reads `REUSE`, `RERUN`; polls the reused run until it
     completes (every 30 seconds), then fails, naming each, on a job
     that failed or was cancelled whose name (before ` / ` or ` (`) is
     not in `RERUN`, `ci-result`, `reuse` or `crew-status`.
   `DRY_RUN=1` prints what it would cancel.
2. `changes.yml`: `detect` keeps its classification of the PR against
   its base and, on a `pull_request` event, runs `ci-reuse.sh decide`
   (with `actions: read`); on a reuse every output but `reuse` is
   `false`. New outputs `reuse` and `supersede`. A `supersede` job
   (`needs: detect`, `actions: write`, no checkout) runs `gh run cancel`
   on each id, warning on a refusal. Its header comment says all this.
3. `ci.yml`: the concurrency group as in the scope; `changes` gets
   `permissions: {contents: read, actions: write}`; `perspectives` and
   `playtest` get `needs: changes` and `if: needs.changes.outputs.reuse
   == ''`; `api-label`'s `if:` adds the same term; the `reuse` job with
   its `RERUN` env (`tickets site crew`) and `timeout-minutes` above
   the longest job's; `ci-result` needs `reuse`.
4. `tools/ci-jobs.ron`: a `reuse` row, `alone: Some("waits for the run
   it reuses")`.
5. `crates/xtask/src/workflows.rs`: rule 5, as the scope says, with
   unit tests on small workflows (one per failure, and `ci.yml` itself
   passes).
6. `crates/xtask/src/ci_reuse.rs` (tests only, as `pr_title_rerun.rs`):
   `ci-reuse.sh` under a stub `gh` and a scratch git repository, with
   fixtures for each case below.
7. The ADR, and the docs the `document` skill names for CI's behaviour
   (`changes.yml`'s header, the `run-gates` skill's CI section if it
   describes when jobs run).

## Acceptance criteria

- [x] A push to a PR whose only change since the last run is docs-only
      skips every code job, doesn't cancel that run, and its
      `ci-result` follows the reused run's code jobs.
- [x] A push that changes code cancels every earlier in-progress run
      of the PR and runs everything, as before.
- [x] A push to `main` still cancels `main`'s older run.
- [ ] ~~`api-label` keeps the reused run's label on a reuse.~~ (not done: dropped, `api` and `api-label` run again on a reuse, as `api` reads the ticket's `Breaking:` lines; CodeRabbit's review of #980)
- [x] `cargo xtask check-workflows` fails a `ci.yml` whose PR runs
      share a concurrency group, a job that skips on a reuse without
      being in `JOBS`, and a `JOBS` entry that runs on a reuse.
- [x] The ADR is written and `changes.yml`'s header says how a reuse is
      chosen.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- `ci-reuse.sh decide`: reuses the newest earlier run whose diff is
  docs-only; passes over a cancelled run and a run that reused; stops
  at a run whose head changed code, at one whose `crates`-only path
  changed (`site/data/engine-terms.toml`), and at a head it can't fetch;
  supersedes every in-progress run but the reused one; reuses nothing on
  the PR's first run.
- `ci-reuse.sh wait`: passes when the reused run's code jobs passed
  while a `RERUN` job failed; fails naming a failed or cancelled code
  job (a matrix leg, a reusable workflow's job).
- `check-workflows` rule 5: each failure, and the real `ci.yml`.
- The PR's own CI: a docs-only push on this PR after its first green run
  reuses it (the run's `reuse` job links the run it waited for).

## Completion notes

Done as the scope says, in ADR-0226:

- `scripts/ci-reuse.sh decide` (in `changes.yml`'s `detect`) walks the
  PR's earlier runs and picks the one to reuse and those to supersede;
  on a reuse every flag of `changes` but `crates` is `false`, so the
  code jobs skip unchanged, and `perspectives` and `playtest` skip on
  `reuse`; `api` and `api-label` run again. `changes.yml`'s new `supersede` job, with `actions: write`
  and no checkout, cancels the superseded runs; `ci.yml`'s concurrency
  group is a run's own on a pull request and the ref's on a push.
- `ci.yml`'s `reuse` job runs `ci-reuse.sh wait`: it waits for the
  reused run (and for `flaky-rerun.yml`'s decision on a failed first
  attempt), then fails on each job of `JOBS` that failed there, was
  cancelled or timed out. `ci-result` needs it; `tools/ci-jobs.ron` has
  its row.
- The guard: `cargo xtask check-workflows` rule 5
  (`crates/xtask/src/workflows/reuse.rs`), with a test that the real
  `ci.yml` is held to it. The script's tests are
  `crates/xtask/src/ci_reuse.rs`, under a stub `gh` and a scratch git
  repository; they run on Linux (CI's `test` job) and skip on Windows,
  so locally they were run as a bash harness of the same cases in WSL's
  Ubuntu 24.04 with its `jq` 1.7: every case passed.
- `.claude/skills/run-gates/reference/ci-fails.md` says what a failed
  `reuse` job means and how to take a re-run's result.

Deviations:

- From CodeRabbit's review of #980:
  - `api` reads the ticket's notes, and the fix of its failure for a
    missing `Breaking:` line is a docs-only push, so a reuse keeps
    `crates` at the PR's value: `api` and `api-label` run again, and
    leave `JOBS` (the scope had `api-label` skip and keep its label).
  - A run whose `changes / detect` didn't succeed checked no code (every
    job after it skipped), so the walk passes over it.
  - Rule 5 reads the `if:`'s structure: each `||` branch needs a `&&`
    term false on a reuse (or an event no pull request has), `==` is
    read with or without spaces outside quotes, and a wait step with no
    `JOBS` fails, the concurrency still checked.

- `wait` reads `JOBS`, the jobs whose results it takes, not `RERUN`, the
  jobs it ignores: a list of what is taken can't take a new job's result
  by default. Rule 5 and the criterion hold `JOBS` to the jobs that skip
  on a reuse.
- The path rules moved to `scripts/ci-changes.sh`, sourced by
  `changes.yml` and by `ci-reuse.sh`, rather than into `ci-reuse.sh`.
- No `DRY_RUN`: `decide` cancels nothing itself (the `supersede` job
  does), so it is a dry run already.
- Rule 5 lives in a module of its own, `workflows/reuse.rs`.
- Not in the steps: `cargo xtask gates` read the path rules from
  `changes.yml`'s `classify` step, so it reads `scripts/ci-changes.sh`
  now (`gates::CLASSIFIER`), and passes over `reuse`, which is no path
  filter, when it matches a job's `if:` to its gate. The sound give-up's
  footprint (`tools/sound-parity/footprint.ron`) follows the lines it
  quotes into their new places, and takes `sound-parity` and
  `sound-give-up` off the `reuse` job's list.
- The first criterion is checked on this PR's own CI by a docs-only push
  while the first run went (run 49466649842): this line is that push,
  and the PR's body links the runs. The skips, the run left going and
  the waiting `reuse` job were seen there; the review's fixes, a code
  push, superseded those runs before the first finished, so that
  `ci-result` follows the reused run's result rests on `wait`'s tests.

Size: 1,619 counted lines, past the estimate of 900. It would split
cleanly at rule 5 (`workflows/reuse.rs`, about 370 lines with the
review's fixes) as a guard ticket of its own, but the reuse without its
guard would let a new job skip on a reuse with its result never read, so
they land together; the review's fixes close holes in both.

Book: none, CI's workflows are no public item, format or chapter's subject.
Skills: none, no schema, template, format or problem code changes.

No break.

Coordinated: 3799 (#971 changes one step of `ci.yml`'s `templates` job; the second to land keeps both at its merge of main).
Coordinated: 3502 (#978 adds a `web-tutorial` job that `ci-result` needs: whichever lands second adds `web-tutorial` to the `reuse` job's `JOBS` after `web-render`, as `check-workflows` rule 5 requires, and to `tools/sound-parity/footprint.ron`'s find of that list).
Coordinated: 3980 (#970 adds a `check-lld` step to the `tickets` job; separate hunks, and `changes.yml` neither installs gcc nor builds for windows-gnu).
Coordinated: 2184 (#976 touches only tickets and docs: no overlap).

Follow-ups: none
