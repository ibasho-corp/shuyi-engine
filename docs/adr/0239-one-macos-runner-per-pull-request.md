# ADR-0239: A pull request starts at most one macOS runner, and `check-workflows` counts them

- **Status:** Accepted
- **Date:** 2026-12-18
- **Related tickets:** 4202
- **Extends:** ADR-0207 (`check-workflows` gains a rule 6, on macOS runners); ADR-0188 (the ledger gains `macos_per_pr`)
- **Governs:** `.github/workflows/ci.yml`, `.github/workflows/changes.yml`,
  `scripts/ci-changes.sh`, `tools/ci-jobs.ron`,
  `crates/xtask/src/workflows/macos.rs`, `crates/xtask/src/workflows/expr.rs`

## Context

macOS runners are few, and their queue was the tail of the slowest pull
request runs: the jobs API gave queue times of 172, 131, 77 and 53
minutes (ticket 4202). A pull request could start up to four of them:
the `test` job's `macos-latest` leg on every code change, and through
`sound-parity.yml` the `sound-parity-macos` recording and the two
`sound-macos` port legs (`macos-15`, `macos-15-intel`), whose `ports`
input `ci.yml` never set. A pull request that touched neither the app,
the sound output nor the platform still waited for the macOS test leg.

Since ticket 3905 every push to `main` gets a full run that nothing
cancels, so a macOS-only break a pull request skips is still caught, on
`main`, before a release.

## Decision

1. **At most one macOS runner a pull request.** `tools/ci-jobs.ron`
   holds the limit as `macos_per_pr: Some(1)`.
2. **The classifier's `macos` output** (`scripts/ci-changes.sh`): true
   for `crates/app/`, `crates/sound-out/`, `crates/platform/`,
   `crates/server/`, `crates/net/`, `crates/cli/src/export*`, the root
   `Cargo.toml` and `Cargo.lock`, `.cargo/`, `rust-toolchain.toml` and
   `ci.yml`; `changes.yml` passes it on, `'true'` on any other event and
   `'false'` on a reuse (ADR-0226).
3. **The `test` job's macOS leg** runs on every push, and on a pull
   request only when `macos` is true and `sound` isn't: when the sound
   gates run, `sound-parity-macos` is the pull request's macOS job. The
   matrix is two whole `include` lists, one picked by that condition, as
   GitHub applies `include` after `exclude`. The leg leaves out `xtask`
   (`--exclude xtask`), which Linux and Windows test.
4. **The `ports` jobs run on pushes only**: `ci.yml` calls
   `sound-parity.yml` with `ports: ${{ github.event_name !=
   'pull_request' }}`. `calibrate.yml` already passes `false`.
5. **`cargo xtask check-workflows`' rule 6** counts the macOS runners
   (a `runs-on` label starting `macos`) a `pull_request` can start in
   `ci.yml` and the workflows it calls (`uses: ./…`), and fails above
   the limit. It evaluates GitHub's expressions as far as the files
   tell (`workflows/expr.rs`): `github.event_name` is `pull_request`,
   a called workflow's `inputs` are what the call passes or their
   defaults, and a matrix expands with its `include` and `exclude`. An
   output of another job that a capable job only compares
   (`needs.<job>.outputs.<name> == …`) takes `'true'`, `'false'` and
   `''` in turn, all of them together, and the rule keeps the most
   runners any choice starts: jobs whose conditions exclude each other
   count once. Anything else it can't evaluate is unknown: an `if:`
   then counts as "may run", and a runner or a matrix it can't tell, on
   a job that may run, fails the rule.

## Consequences

- A pull request that changes none of the `macos` paths waits for no
  macOS runner; one that changes the app or the sound, for one.
- A macOS-only break in a pull request's code can reach `main`, where its
  run (never cancelled, ticket 3905) fails and names it. That is the
  price of the queue time saved.
- A new macOS job, leg or called workflow must be gated so that the
  count stays within the limit, or the limit raised in the ledger, in
  the same PR: the check names the runners and the outputs' values that
  start them.
- The evaluator knows a subset of GitHub's expressions (comparisons,
  `&&`, `||`, `!`, `fromJSON`, `format`, `contains`, `startsWith`,
  `endsWith`, `always`); anything else is unknown, which only ever
  counts more.
- The sound give-up (ADR-0068) takes the test leg's `sound` term out
  with the rest (`tools/sound-parity/footprint.ron`).

## Alternatives considered

- **A static count of every `macos` runner in the files, any `if:` as
  "may run".** The test leg and `sound-parity-macos` both "may run", so
  it counts two where no pull request starts more than one; the limit
  would have to be two, and lets two through.
- **Run actionlint or GitHub's own evaluator.** Neither counts runners;
  actionlint type-checks expressions but doesn't evaluate them over the
  classifier's outputs.
- **Keep the macOS test leg on every code change, and drop only the
  ports.** Still two macOS runners on a sound pull request, and one on
  pull requests that change nothing macOS runs differently: the queue
  stays the tail.
