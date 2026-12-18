---
id: "4202"
title: "At most one macOS job per PR run: the macOS queue is the tail of slow PR runs"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3905"]
nick_input: none
completed:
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

**Either order with 3359:** if 3359 is done, the Intel port leg is gone
and the ports matrix has one leg (still off on PRs here); if not, the
matrix has two and both are off on PRs.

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
  `macos` is true; on `push` always.
- The macOS leg runs `cargo test --workspace --exclude xtask`.
- On a `pull_request`, `ci.yml` calls `sound-parity.yml` with
  `ports: false`; on `push` and on the calibrate dispatch, `ports: true`.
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
   `github.event_name != 'pull_request' || needs.changes.outputs.macos == 'true'`.
3. The macOS leg's test step adds `--exclude xtask`.
4. `ci.yml:953-962`: pass `ports: ${{ github.event_name != 'pull_request' }}`.
5. `tools/ci-jobs.ron`: a top-level `macos_per_pr: 1`.
6. `crates/xtask/src/workflows.rs` (`check-workflows`): a rule that counts
   the `macos-*` runners a `pull_request` event can start in `ci.yml` and
   the reusable workflows it calls (their `runs-on`, matrices and `if:`
   with the inputs `ci.yml` passes on a PR) and fails above
   `macos_per_pr`. An `if:` it can't evaluate counts as "may run".

## Acceptance criteria

- [ ] On a PR changing only `crates/xtask`, no macOS job starts; on a PR
      changing `crates/app`, exactly one does (checked on two scratch PRs
      or this PR and one other; listed in the completion notes).
- [ ] A push to `main` still runs the macOS test leg and both sound
      parity macOS jobs.
- [ ] **Guard:** `cargo xtask check-workflows` fails a fixture workflow
      that can start two macOS jobs on a `pull_request` (fixture test),
      and passes the repository's.
- [ ] **Guard:** a test of `scripts/ci-changes.sh` (run by the existing
      classifier tests, or a new fixture under `crates/xtask/src/workflows/`)
      shows `crates/app/src/lib.rs` sets `macos` and
      `crates/xtask/src/main.rs` doesn't.
- [ ] The completion notes give macOS jobs per PR before (1-4) and after
      (0-1), and the worst PR wall time over the next ten PRs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the check-workflows rule over fixtures (one macOS job: pass; a
  matrix and a reusable workflow's job both on PRs: fail; a job behind
  `if: github.event_name == 'push'`: not counted).
- The classifier fixture for `macos`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
