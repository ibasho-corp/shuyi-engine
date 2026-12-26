---
id: "4296"
title: "The book's steps lock from the root's `Cargo.lock`: 13 kept copies go, and the steps are tested on the versions the engine is tested on"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4296 — The book's steps lock from the root's `Cargo.lock`

## Context

From the audit of 2026-12-22.

The repository tracks 13 `Cargo.lock` files for the book's project: one in
each of `site/tutorial/*/` (21,621 lines) and three source copies in
`site/tutorial-steps/locks/*/` (6,486 lines), 28,107 generated lines with
three distinct contents.

**They have drifted.** Every outside package they name is in the root's
lock too, at other versions. Step 09 against the root: `serde` 1.0.229 and
1.0.230, `syn` 3.0.9 and 3.0.6, `fontdue` 0.9.5 and 0.9.4, `lz4_flex`
0.14.0 and 0.14.2, `sha2` 0.11.1 and 0.11.3, `uuid` 1.29.0 and 1.26.1,
`wasm-bindgen` 0.2.130 and 0.2.129; the auditor counted 19 packages. So the
book's games and pictures are tested on crates the engine's own tests never
use, and nothing reports it: `--locked` passes on any lock that agrees with
itself.

**They cost upkeep.** A new dependency of an engine crate makes all of them
stale, and three PRs in a fortnight failed CI on it (3594's Context). They
need a gate of ten commands (`crates/xtask/src/gates.rs:535-555`), ten
`cargo deny` runs on each code PR (`ci.yml:96-109`), and `LOCK_GROUPS`,
`--locks` and their tests in `tutorial_steps.rs`. `cargo xtask
update-locks` (3921, done) moves one crate in every lock; it doesn't help
when a dependency is added.

**The better way is here already.** `compile_messages.rs:196`,
`docs_rs.rs:320`, `compile_times.rs:354` and `:440`, `tries.rs:508` and
`ci.yml:2000` each copy the root's lock into another workspace, and cargo
prunes it. ADR-0168 refused one identical lock for every step, because a
lock with a crate the manifest doesn't need fails `--locked`. It didn't
consider deriving each step's lock from the root's and letting cargo prune
it first.

## Nick input

None.

## Scope

**In:**
- No tracked `Cargo.lock` under `site/tutorial/` or `site/tutorial-steps/`,
  and a line for the steps' in the root's `.gitignore`.
- `locks::lock_from_root(root, dir)` (`crates/xtask/src/locks.rs`): copies
  the root's lock into `dir`, then runs `cargo metadata --format-version 1`
  there, so cargo prunes it and adds the game's package. For shells, the
  same in `scripts/lock-step.sh <folder>`.
- Each reader below derives the lock first, then stays `--locked`.
- `LOCK_GROUPS`, `lock_of`, `read_locks`, `keep_locks`, `--locks`, the
  `tutorial locks` gate with `touches_tutorial_locks`, and *Tutorial steps'
  advisories* go: the root's own `cargo deny` covers every version.
- An ADR amending ADR-0168 §2, §4 and §6. It says too why a step shown as a
  whole game carries no lock while a new game's CI asks for one (4055): a
  step builds against the engine beside it, by path, never alone.

**Out (do not do):**
- `fuzz/`, `research/ecs/` and `tools/export-check/lune-cafe/`: they lock
  crates the root doesn't have.
- The template's rule that a game commits its lock (4055).

**Either order with 4293:** if 4293 is done, `tries.rs`' `prepare` copies
each step's lock with its folder and the `tutorial` job runs the exercises
too: give both the derived lock; if not, replace `prepare`'s `cargo
update`, and 4293 builds on that.

**Either order with 3594:** if 3594 is done, take `tutorial locks` out of
`--fast`, its tests and the `run-gates` text again; if not, 3594 drops that
part of its scope.

**Either order with 3922:** if 3922 is done, `scripts/audit-locks.sh --list`
prints 4 folders and not 14, with no change to the script; if not, delete
`ci.yml`'s tutorial step, and 3922 replaces nothing there.

**Either order with 3920:** if 3920 is done, drop the tutorial steps' row
from its preflight's report; if not, 3920 never writes it.

**Estimated size:** about 750 lines (code 200, tests 250, workflows and docs
300), with about 28,100 generated lines removed and not counted.

## Implementation steps

1. Prove it on step 09: copy the root's lock in, run `cargo metadata`, then
   `cargo test --workspace --locked`, and list any package whose version
   isn't the root's. If cargo must add an outside package the root lacks,
   stop and write down which: the idea falls for that step.
2. `lock_from_root` and the script, with their tests.
3. The readers:
   - `exercises.rs` `copy` (so `--copy` gives `pages.yml` and
     `web-tutorial` a derived lock) and `tries.rs` `prepare`;
   - `tutorial-steps --write`: writes a derived lock into each step. `SKIP`
     gains `Cargo.lock`, so `--check` ignores one;
   - `devcontainers/features.rs:47` (`cargo tree --locked` in each step):
     derive it first;
   - `ci.yml`'s `tutorial` job, before each step's first cargo command, and
     `.devcontainer/book/build.sh`;
   - the `cargo update` of `ci.yml:838` and `pages.yml:195` goes;
   - `ci.yml:86-88`, whose `cargo-deny` fetch globs the steps' manifests.
4. `crates/cli/src/mcp/forward/origin.rs:54-58`: `site/tutorial` is one of
   the server's inputs, and `git ls-files --others` there lists ignored
   files too. Add `Cargo.lock` to that folder's `BUILD_OUTPUT` row, or every
   checkout with a derived lock reads as built dirty.
5. `update_locks.rs:391-456` and the test
   `kept_locks_lists_the_root_fuzz_and_every_tutorial_step`. `locks.rs`
   holds a raw NUL byte (3959 fixes it): write it as `'\0'` if it is still
   there.
6. Delete the locks and the code Scope names. Run `cargo xtask
   tutorial-tries --check`: `fontdue` moves back to 0.9.4, so look at any
   picture that changes and say so.
7. The ADR, `run-gates`' `reference/tutorial.md`, `site/README.md`, the
   comment at `ci.yml:910-917`, and 3594's, 3920's and 3922's text if they
   are still open.

## Acceptance criteria

- [ ] `git ls-files site | grep Cargo.lock` prints nothing.
- [ ] **Guard:** an xtask test derives step 01's and step 10's locks and
      asserts that each outside package is in the root's lock at the same
      version; another fails on a tracked `Cargo.lock` under
      `site/tutorial/` or `site/tutorial-steps/`.
- [ ] A dependency added to `shuyi-assets` on a scratch commit, with only
      the root's lock changed, passes `tutorial`, `exercises` and `tickets`
      (the run is in the notes).
- [ ] A checkout with a derived lock in each step isn't "built dirty": a
      test of `built("site/tutorial/01-new/Cargo.lock")`.
- [ ] The dev container's `build.sh` builds a step from a clean clone.
- [ ] The notes give the lines removed, generated and written apart.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `lock_from_root` on a small workspace whose root lock holds more
  than it needs; `--check` with and without a lock in a step's folder.
- Integration: the two guards above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
