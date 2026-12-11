---
id: "3921"
title: Every kept `Cargo.lock` moves together with `cargo xtask update-locks`, and CI checks the tutorial locks' advisories
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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
  `Cargo.toml` beside it) whose packages hold the crate's name, then
  `tutorial-steps --locks` (which rewrites
  `site/tutorial-steps/locks/` from the steps) and `--check`. It fails,
  naming the lock, when any other `(name, version)` is added, removed or
  moved, unless `--allow-others`. Cargo's own errors (offline, an
  unknown spec) pass through.
- CI runs `cargo deny check advisories` on each tutorial step's lock:
  one step in `ci.yml`'s `lint` job that installs `cargo-deny` with
  `taiki-e/install-action` at the pin `ci.yml` already uses for
  `cargo-machete`, then loops over `site/tutorial/*/` with
  `--manifest-path <step>/Cargo.toml --config deny.toml`.
- The `dependency-upkeep` skill's *An `advisory` issue* step 1 and its
  step 3 (*A requirement change*) name `update-locks`.

**Out (do not do):**
- Putting the `tutorial locks` gate in `gates --fast` (3594).
- A local advisory check at a ticket's start (3920).
- Dependabot's own configuration for the tutorial locks.

**Either order with 3920:** if 3920 is done, use its `kept_locks`; if
not, add `kept_locks` in `crates/xtask/src/locks.rs` (every tracked
`Cargo.lock` with its manifest) and 3920 uses it.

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

- [ ] `cargo xtask update-locks -p serde_json --precise <v>` moves `serde_json` in every kept lock that holds it, and `tutorial-steps --check` passes after.
- [ ] A lock where another package would move fails with its path and the packages, unless `--allow-others`.
- [ ] CI's `lint` job fails on a tutorial step's lock that holds a crate under an advisory (shown once on a scratch branch, its run linked in the completion notes).
- [ ] The `dependency-upkeep` skill names `update-locks`, and `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `packages` over a small lock; the "other packages moved" check over two package sets.
- Integration: `kept_locks` lists the root, `fuzz/` and every `site/tutorial/*/` lock of the checkout.

## Completion notes

