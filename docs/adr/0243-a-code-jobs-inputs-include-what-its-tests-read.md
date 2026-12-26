# ADR-0243: A reused code job's inputs include what its tests read, and xtask's tests run on every push

- **Status:** Accepted
- **Date:** 2026-12-19
- **Related tickets:** 4236 (this); 3991 (the reuse); 4201 (jobs by crate)
- **Amends:** ADR-0226 §1 (what a docs-only push is: what `shuyi`'s build
  embeds and the crates' tests read is code) and §2 (xtask's tests leave
  the reused jobs for `xtask-tests`, which runs on every push)
- **Governs:** `.github/workflows/ci.yml`, `scripts/ci-changes.sh`,
  `crates/xtask/src/ci_reuse.rs`, `crates/xtask/src/workflows/reuse.rs`

## Context

ADR-0226 lets a pull request's docs-only push reuse its last run's code
jobs. On 2026-12-19 PR #1057 fixed a book page that had failed `test`,
`coverage` and mutants' baseline on xtask's book check. The next push
changed only the page, which the classifier calls `site`, so it reused
the failed run, and its `reuse` job failed on the old failures. The other
direction is worse: a docs push that breaks such a test after a green run
reuses green, and `main` breaks at the merge.

Ticket 4236 listed what the reused jobs' tests read. xtask's tests check
the repository as it is: the ticket lint test reads every ticket,
`docs/decisions.md` and the docs; the links test every `*.md`; the bpy
check every tracked file; the book, the docs map, the decisions, the
reading budget and the guides each their own. Outside xtask,
`crates/cli/build.rs` embeds `site/content/learn/` in `shuyi`,
`site/data/how-do-i.toml` is included in it, and three cli tests read
`THIRD_PARTY_ASSETS.md`, `.claude/settings.json` and the names in
`tickets/open/`.

Classing all of that as code would class every path as code: no docs push
would reuse, and every docs-only pull request would run all of CI.

## Decision

1. **xtask's tests run in a job of their own, `xtask-tests`, on every
   push.** Like `tickets` and `site`, it has no `if:`, so no reuse skips
   it and `reuse`'s `JOBS` leaves it out. It runs Linux always, and
   Windows on a push with code, on a reuse (its Windows result can't be
   taken from the reused run) and off pull requests. `test` and `coverage`
   pass `--exclude xtask`. A docs push that breaks one of xtask's checks
   fails there, and one that fixes it passes there.
2. **What the other crates' builds and tests read is code**
   (`scripts/ci-changes.sh`): `site/content/learn/`,
   `site/data/how-do-i.toml` (`site/data/engine-terms.toml` was already),
   `THIRD_PARTY_ASSETS.md`, `.claude/settings.json`. The cli's check of
   the skill pack's `waits_for` against `tickets/open/` moves to xtask's
   tests.
3. **Guards.** `check-workflows`' rule 5 fails a job that skips on a
   reuse and runs xtask's tests (`cargo test`, `cargo nextest run` or
   `cargo llvm-cov` with `-p xtask`, or `--workspace` without `--exclude
   xtask`, in the root's workspace), but those `XTASK_ALLOWED` names with
   why (`sound-give-up`). `ci_reuse.rs` fails a literal of any crate but
   xtask, test or not, that names a tracked path the classifier doesn't
   class code, but those `NOT_READ` names with why. It also fails an
   input of `shuyi`'s build (`origin::INPUTS`) that isn't code.

## Consequences

- A docs-only pull request runs `xtask-tests` on Linux, about ten
  minutes, besides `tickets`, `site` and `crew`; a docs push in a pull
  request with code runs it on both systems and reuses the rest.
- A change to a Learn page or `site/data/how-do-i.toml` runs every code
  job, as a code change does: they are compiled into `shuyi`.
- `coverage` no longer measures xtask, and SonarCloud sees no coverage of
  it.
- Commands a reused job runs (`checks`' `cargo xtask check-layers`,
  `check-context` and the like) may still read docs. xtask's tests run the
  same checks on every push, so a docs push that breaks one fails there.
  The reused job can still fail on the old result, as #1057's did.
- 4201's per-job table can carry the paths each job reads in place of the
  classifier's `code` line.

## Alternatives considered

- **Class every path the tests read as code** (the ticket's plan): that is
  every path, so docs-only pull requests would run everything.
- **Reuse only successful runs**: fixes #1057's direction, not the other.
- **Run `test` and `coverage` again on every docs push**: the whole
  workspace's tests on three systems, where only xtask's read the docs.
