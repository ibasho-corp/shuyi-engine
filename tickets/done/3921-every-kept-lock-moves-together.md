---
id: "3921"
title: Every kept `Cargo.lock` moves together with `cargo xtask update-locks`, and CI checks the tutorial locks' advisories
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3921 — Every kept `Cargo.lock` moves together with `cargo xtask update-locks`, and CI checks the tutorial locks' advisories

## Context

The repository keeps seventeen `Cargo.lock` files: the root's,
`fuzz/Cargo.lock`, one in each of the ten `site/tutorial/NN-*/` steps,
`research/ecs/`, `tools/export-check/lune-cafe/`, and three in
`site/tutorial-steps/locks/` that the steps are made from
(`cargo xtask tutorial-steps`, ticket 2858, ADR-0168; `LOCK_GROUPS` in
`crates/xtask/src/tutorial_steps.rs`).

Moving one crate in all of them is five steps today: `cargo update -p`
in the root, again in `fuzz/`, again in each tutorial step, then
`cargo xtask tutorial-steps --locks` and `--check`. PR #860
(2026-12-11, `serde_json` 1.0.154 → 1.0.157 for three RustSec
advisories) did them by hand from a brief that named them. The
`dependency-upkeep` skill names only `cargo update -p <crate>`.

And CI checks advisories in two of them: `ci.yml`'s `lint` job
(the root) and `fuzz.yml` (`fuzz/`). The tutorial steps held the same
`serde_json` 1.0.154 and no job would have failed on them.

## Nick input

None.

## Scope

**In:**
- `cargo xtask update-locks -p <spec> [--precise <version>]`: runs
  `cargo update -p <spec>` (with `--precise` when given; `<spec>` may be
  `name@version` when a lock holds two versions, as cargo takes it) in
  every kept lock (`kept_locks`: a tracked `Cargo.lock` with a
  `Cargo.toml` beside it) that holds the spec: the name for a bare name,
  that exact version for `name@version` (a lock holding the name at
  other versions only is skipped and listed, never an error), then
  `tutorial-steps --locks` (which rewrites
  `site/tutorial-steps/locks/` from the steps) and `--check`. It fails,
  naming the lock, when any other `(name, version)` is added, removed or
  moved, unless `--allow-others`. Cargo's own errors (offline, an
  unknown spec) pass through. The baseline is each lock's bytes when the
  run starts: on a refusal or any error, every kept lock (and
  `site/tutorial-steps/locks/`) is written back as it was, so a refused
  run leaves no change to commit.
- CI runs `cargo deny check advisories` on each tutorial step's lock:
  one step in `ci.yml`'s `lint` job that installs `cargo-deny` with
  `taiki-e/install-action` at the pin `ci.yml` already uses for
  `cargo-machete`, then loops over `site/tutorial/*/` with
  `cargo deny --all-features --manifest-path <step>/Cargo.toml --config deny.toml
  check advisories` (`--config` before `check`).
- The `dependency-upkeep` skill's *An `advisory` issue* step 1 and its
  step 3 (*A requirement change*) name `update-locks`.

**Out (do not do):**
- Putting the `tutorial locks` gate in `gates --fast` (3594).
- A local advisory check at a ticket's start (3920).
- Dependabot's own configuration for the tutorial locks.

**Either order with 3920:** if 3920 is done, use its `kept_locks`; if
not, add `kept_locks` in `crates/xtask/src/locks.rs` (every tracked
`Cargo.lock` with its manifest) and 3920 uses it. And if 3920 is done,
change its report so a tutorial step's advisory fails `lint` (this
ticket's CI step); if not, nothing to do (3920 maps it to `lint`).

## Implementation steps

1. `crates/xtask/src/locks.rs`: `kept_locks()` (if 3920 hasn't added it)
   and `packages(lock) -> BTreeSet<(name, version)>` read with the `toml`
   crate xtask already uses.
2. `crates/xtask/src/update_locks.rs`: the loop, the check of what
   moved, then `tutorial_steps::run` with `--locks` and `--check`.
3. Wire `update-locks` into `main.rs`.
4. Add the `ci.yml` steps (the install and the loop), with
   `if: ${{ !cancelled() }}` as the `lint` job's other checks; `cargo
   xtask check-pins` passes with the install-action's existing SHA.
5. Update the skill and run `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [x] `cargo xtask update-locks -p serde_json --precise <v>` moves `serde_json` in every kept lock that holds it, and `tutorial-steps --check` passes after.
- [x] A lock where another package would move fails with its path and the packages, unless `--allow-others`, and leaves every lock as it was before the run.
- [x] `-p <name>@<version>` moves the locks holding that version and lists, without failing, a lock holding the name at another version.
- [x] CI's `lint` job fails on a tutorial step's lock that holds a crate under an advisory (shown once on a scratch branch, its run linked in the completion notes).
- [x] The `dependency-upkeep` skill names `update-locks`, and `sync-agent-skills.ps1 -Check` passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `packages` over a small lock; the "other packages moved" check over two package sets; selecting locks for a bare name and for `name@version`.
- Integration: a refused run (a fixture lock where another package must move, in a temporary folder) leaves the lock files' bytes unchanged.
- Integration: `kept_locks` lists the root, `fuzz/` and every `site/tutorial/*/` lock of the checkout.

## Completion notes

- `crates/xtask/src/locks.rs`: `kept_locks` (3920 wasn't done, so it is
  added here; 3920's clause now says to use it), `tracked_locks` and
  `packages` (the `toml` crate). The checkout's kept locks are the root's,
  `fuzz/`'s, the ten steps', `research/ecs/`'s and
  `tools/export-check/lune-cafe/`'s; the three under
  `site/tutorial-steps/locks/` have no manifest and are rewritten by
  `tutorial-steps --locks`, but are saved and written back with the rest.
- `crates/xtask/src/update_locks.rs`: `cargo update -p <spec>` in each
  kept lock holding it, then `tutorial-steps --locks` and `--check`. A
  refusal doesn't stop at the first lock: every refused lock is named
  before all are written back. `name@version` matches a partial version
  as cargo does (`serde_json@1.0` matches 1.0.154). A spec no kept lock
  holds fails (`no kept lock holds <spec>`) rather than doing nothing.
  The cargo and tutorial steps are passed in, so the tests drive refusals
  and cargo errors in a temporary folder.
- Run on the checkout: `-p serde_json --precise 1.0.155` moved the root,
  `fuzz/` and the ten steps (and the three source locks) with
  `tutorial-steps --check` passing, and `--precise 1.0.157` moved them
  back; `-p serde --precise 1.0.228` was refused in every lock for
  `serde_core` and `serde_derive`, and `git status` showed no lock
  changed.
- CI: `ci.yml`'s `lint` job installs `cargo-deny` with the
  `taiki-e/install-action` pin it uses for `cargo-machete`, and checks
  each `site/tutorial/*/` step's advisories against the root's
  `deny.toml`, every step before failing. Shown on the scratch draft PR
  #868 (the 02-board group's locks at `serde_json` 1.0.154): `lint` failed on exactly the five 02-board steps
  (https://github.com/ibasho-corp/shuyi-engine/actions/runs/48729740022/job/149795959130).
- From CodeRabbit's review: after `tutorial-steps --locks`, every tracked
  lock is held to its starting bytes by the same guard, so a source lock
  copied from steps that held another version is refused too. A
  `name@version` spec matches as cargo's partial versions do: build
  metadata only when given, and a prerelease only when named. A lock that
  can't be written back is named with the `git checkout` that restores it,
  instead of the run saying every lock is as it was.
  And before anything runs, each kept lock that differs from `HEAD` is
  held to the same guard against its committed text: cargo resolves the
  root's lock as `cargo xtask` starts, so a manifest edited for a
  requirement change could otherwise move other packages before the run's
  own baseline is read. Tried on the checkout: `serde` moved by hand in
  the root's lock refused `-p serde_json`, and nothing ran.
- The `dependency-upkeep` skill's *An `advisory` issue* step 1 and
  step 3 (*A requirement change*) name `update-locks`.

At 1,132 counted lines (`cargo xtask pr-size`), past the 1,000 planned,
mostly the tests of the refusal and the restore: it would split cleanly
into the `update-locks` command (`locks.rs`, `update_locks/`, `main.rs`,
the skill) and the CI step (`ci.yml`), which share no file.

Book: none, `cargo xtask` is repository tooling; the book teaches no lock upkeep.
Skills: none, no schema, template, format or problem code changed; the skill pack (`skills/`) teaches games, not this repository's upkeep.
No break: `xtask` is not published.
Follow-ups: none
Coordinated: 3084 (#852 adds the in-house sound's crates to every tutorial lock, which `tools/sound-parity/footprint.ron` quotes; this PR changes no lock, and `update-locks` runs `tutorial-steps --locks` itself, so a later run keeps them; `gates --fast`'s sound footprint gate checks the quotes before a push; separate `ci.yml` hunks)
Coordinated: 3571 (#855 adds `conflict-report` to `crates/xtask/src/main.rs` and a pathspec to `ci.yml`'s `sound-give-up` job; separate hunks, #855 lands first and this PR merges `main`)
Coordinated: 3924 (both edit `.github/workflows/ci.yml` and `crates/xtask/src/main.rs`: 3924 the `eval` job and the eval-reference usage, this PR the `lint` job and the `update-locks` command; separate hunks, the second to land merges `main`)
Coordinated: 3925 (both edit `.github/workflows/ci.yml`: 3925 the `test` job, this PR the `lint` job; separate hunks, the second to land merges `main`)
Coordinated: 3927 (both edit `.github/workflows/ci.yml`: 3927 the `api` and `tickets` jobs, this PR the `lint` job; separate hunks, the second to land merges `main`)
Coordinated: 3926 (both edit `.github/workflows/ci.yml`: 3926 the export jobs, `bench` and `ci-result`, this PR the `lint` job's steps, no new job; separate hunks, the second to land merges `main`)
Coordinated: 3923 (both edit `.github/workflows/ci.yml` and `crates/xtask/src/main.rs`: 3923 the rust-cache steps, the `tickets` job and a `check-workflows` command, this PR the `lint` job, which has no rust-cache step, and the `update-locks` command; separate hunks but for one adjacent line in `main.rs`, where the second to land keeps `mod tutorial_steps;`, `mod update_locks;`, `mod workflows;` in that order)
Coordinated: 3931 (both edit `crates/xtask/src/main.rs`: 3931 a test module line, this PR the `update-locks` command; separate hunks, the second to land merges `main`)
Coordinated: 3928 (#866 and this PR both edit `.github/workflows/ci.yml`: #866 the `export` job, this one the `lint` job; separate hunks, either lands first and the other merges `main`)
