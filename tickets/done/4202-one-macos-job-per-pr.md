---
id: "4202"
title: "At most one macOS job per PR run: the macOS queue is the tail of slow PR runs"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3905"]
nick_input: none
completed: 2026-12-18
---

# 4202 — At most one macOS job per PR run: the macOS queue is the tail of slow PR runs

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

macOS runners are few, and their queue is the tail of the slowest PR
runs: the finder read queue times of 172, 131, 77 and 53 minutes from the
jobs API (not re-pulled here). A PR can start up to four of them:

- `ci.yml:124-136`: the `test` matrix includes `macos-latest` on every
  code change.
- `ci.yml:953-962` calls `.github/workflows/sound-parity.yml` with no
  `ports` input; `sound-parity.yml:19` defines `ports`, the jobs at
  `:397` and `:433` run `if: inputs.ports`, and the ports matrix at `:438`
  is `[macos-15, macos-15-intel]`. `sound-parity-macos` itself has
  `runs-on: macos-15` (`:323`).

So a sound PR starts the macOS test leg, `sound-parity-macos` and two
port legs. A PR that touches neither the app, the sound output nor the
platform still waits for a macOS test leg.

3905 is the blocker: once every push to `main` gets a full run that is
never cancelled, a macOS-only break skipped on the PR is caught on `main`.

**Either order with 3908:** if 3908 is done, its narrowed `sound` filter
decides when the sound jobs run, and this ticket only sets `ports: false`
on PRs; if not, the same, and 3908 keeps the ports off on PRs when it
narrows the filter.

**From 3359 (done):** the Intel port leg is gone, and `sound-macos` is
one job on `macos-15` (still off on PRs here).

**Either order with 4201:** if 4201 is done, the `macos` output joins its
selection as the `test (macos)` row's rule; if not, the `macos` output is
read by the job's `if:` directly.

**Either order with 4222:** if 4222 is done, set `ports: false` on PRs for the sound jobs as it left them; if not, nothing to do (4222 counts the `ports` jobs toward its target until this lands).

## Nick input

None.

## Scope

**In:**
- A `macos` output in `scripts/ci-changes.sh`'s `ci_classify`, true for
  `crates/app/*`, `crates/sound-out/*`, `crates/platform/*`,
  `crates/server/*`, `crates/net/*`, `crates/cli/src/export*`,
  `Cargo.lock`, `Cargo.toml`, `.cargo/*`, `rust-toolchain.toml` and
  `.github/workflows/ci.yml`; `changes.yml` passes it on.
- On a `pull_request`, the `test` matrix's macOS leg runs only when
  `macos` is true and `sound` isn't (then `sound-parity-macos` is the
  PR's one macOS job); on `push` always.
- The macOS leg runs `cargo test --workspace --exclude xtask`.
- On a `pull_request`, `ci.yml` calls `sound-parity.yml` with
  `ports: false`; on `push`, `ports: true` (`calibrate.yml` calls
  `sound-parity.yml` itself, with `ports: false`, unchanged).
- A check-workflows rule capping the macOS runners a PR can start.

**Out (do not do):**
- Removing the Intel slice: 3359.
- Narrowing the sound filter: 3908.
- The general crate closure: 4201.

## Implementation steps

1. `scripts/ci-changes.sh`: add `macos=false` beside the other outputs
   and the case above; `changes.yml`'s `detect` step writes it to
   `$GITHUB_OUTPUT` and the job's `outputs:` lists it.
2. `ci.yml` `test`: build the matrix's `os` list with an `include` (or a
   `fromJSON` expression) that adds `macos-latest` only when
   `github.event_name != 'pull_request' || needs.changes.outputs.macos == 'true' && needs.changes.outputs.sound != 'true'`.
3. The macOS leg's test step adds `--exclude xtask`.
4. `ci.yml:953-962`: pass `ports: ${{ github.event_name != 'pull_request' }}`.
5. `tools/ci-jobs.ron`: a top-level `macos_per_pr: 1`.
6. `crates/xtask/src/workflows.rs` (`check-workflows`): a rule that counts
   the `macos-*` runners a `pull_request` event can start in `ci.yml` and
   the reusable workflows it calls (their `runs-on`, matrices and `if:`
   with the inputs `ci.yml` passes on a PR) and fails above
   `macos_per_pr`. An `if:` it can't evaluate counts as "may run"; the
   classifier's outputs, which the files can't tell, take each value in
   turn, so jobs whose conditions exclude each other count once.

## Acceptance criteria

- [x] On a PR changing only `crates/xtask`, no macOS job starts; on a PR
      changing `crates/app`, exactly one does (checked on two scratch PRs
      or this PR and one other; listed in the completion notes).
- [x] A push to `main` still runs the macOS test leg and both sound
      parity macOS jobs.
- [x] **Guard:** `cargo xtask check-workflows` fails a fixture workflow
      that can start two macOS jobs on a `pull_request` (fixture test),
      and passes the repository's.
- [x] **Guard:** a test of `scripts/ci-changes.sh` (run by the existing
      classifier tests, or a new fixture under `crates/xtask/src/workflows/`)
      shows `crates/app/src/lib.rs` sets `macos` and
      `crates/xtask/src/main.rs` doesn't.
- [ ] ~~The completion notes give macOS jobs per PR before (1-4) and after
      (0-1), and the worst PR wall time over the next ten PRs.~~ (not done: dropped, the before and after counts are below, but the next ten PRs' wall times exist only after the merge, and no session of this ticket is left to read them)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the check-workflows rule over fixtures (one macOS job: pass; a
  matrix and a reusable workflow's job both on PRs: fail; a job behind
  `if: github.event_name == 'push'`: not counted).
- The classifier fixture for `macos`.

## Completion notes

What shipped:

- `scripts/ci-changes.sh`: a `macos` output, true for the ticket's
  paths; `changes.yml` passes it on (`'true'` on other events, `'false'`
  on a reuse) and its header says what it gates.
- `ci.yml` `test`: the matrix is two whole `include` lists, one picked
  by `github.event_name != 'pull_request' || macos == 'true' && sound != 'true'`;
  the macOS leg runs `--exclude xtask` (its `args`), in the tests and
  the doctests.
- `ci.yml` calls `sound-parity.yml` with
  `ports: ${{ github.event_name != 'pull_request' }}`.
- `tools/ci-jobs.ron`: `macos_per_pr: Some(1)` (`ci_jobs.rs`' `Ledger`
  reads, merges and writes it).
- `cargo xtask check-workflows` rule 6 (`workflows/macos.rs`, with an
  evaluator of GitHub's expressions in `workflows/expr.rs`), ADR-0239.

macOS runners a PR can start: **before 4** (the rule, run on `main`'s
`ci.yml`: the test leg, `sound-parity-macos` and both `sound-macos`
legs, on a sound PR), 1 on any other code PR; **after 1 at most**: 0 on
a PR that changes only `crates/xtask`, 1 on one that changes
`crates/app/src/screens.rs` (the test leg), 1 on one that changes
`crates/app/src/lib.rs` (`sound-parity-macos`, the test leg yielding).
The first two criteria are checked by
`workflows::macos::tests::the_repository_ci_starts_one_macos_runner_at_most`,
which classifies those paths with the real `ci-changes.sh` and counts
the runners of the real `ci.yml` and `sound-parity.yml`, not on scratch
PRs: this PR changes `ci.yml`, so its own run is a sound PR and starts
`sound-parity-macos` alone. On a push every expression picks the full
list and `ports: true`: the macOS test leg, `sound-parity-macos` and
`sound-macos` (one job since 3359) run as before.

Deviations:

- The test leg also yields when `sound` is true. As written, a PR
  changing `crates/app/src/lib.rs` (in both filters) started the test
  leg and `sound-parity-macos`: two, which the ticket's own guard fails.
  Settled by agent: the sound job is then the PR's macOS job; the guard
  tries the classifier's outputs together, so the two count once.
- The calibrate dispatch: `calibrate.yml` calls `sound-parity.yml`
  itself, with `ports: false`, not through `ci.yml`; left as it is.
- The ledger line is `macos_per_pr: Some(1)`, not `macos_per_pr: 1`:
  RON writes an `Option` so, as the file's `alone: Some(…)` does.
- The ticket's `ci.yml` line numbers had moved; the jobs were as it said.
- `tools/sound-parity/footprint.ron` gains two `Replace`s, so giving up
  the sound replacement takes the test leg's `sound` term out too.

Book: none, CI's own workflows and xtask; no public API.
Skills: none, no schema, template, format or problem code changed.
Guides: none, no direction, module or move.
Docs: `docs/README.md`'s ledger row names `macos_per_pr`;
`run-gates`' `reference/tickets.md` lists rule 6; ADR-0239.

Size: 1,522 counted lines, not split: the guard (rule 6) is the ticket's own criterion and can't count the test leg and `sound-parity-macos` as exclusive without the expression evaluator, so the two modules (about 1,300 lines, a third of them their tests, which `pr-size` counts as code as they sit in the modules) land together with the CI change they hold.
No break.
Follow-ups: none
Nick input: none.
Coordinated: 4226 (#1049 numbers its `check-workflows` rule 7, `workflows/retries.rs`, beside this PR's rule 6; in `workflows.rs` and `ci.yml` the PR merged second keeps both)
Coordinated: 4232 (#1051 numbers its `check-workflows` rule 8, `workflows/downloads.rs`, after this PR's 6 and 4226's 7; in `workflows.rs` and run-gates' `reference/tickets.md` the PR merged second keeps both)
Coordinated: 4231 (#1052 numbers its `check-workflows` rule 9, `workflows/install.rs`, and in `ci.yml`'s `test` job changes only the `rustup show` step; the PR merged second keeps both)
Coordinated: 3359 (#1042 leaves tickets/open/4202 as main has it; in 3359, 3908 and 4222 the PR merged second keeps both facts: 3359 done, one `sound-macos` leg; 4202 done, the ports off on pull requests; if #1042 merges first, this PR drops its rewrite of 3359's clause, as 3359 is then done)
