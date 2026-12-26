---
id: "3461"
title: seed-target seeds the build-dir layout cargo 1.100 builds in
type: bug
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3457"]
nick_input: none
completed: 2026-11-28
---

# 3461 — seed-target seeds the build-dir layout cargo 1.100 builds in

## Context

- **Split from 3457** at its **Split:** line (past 900 lines, the seed
  goes to a ticket of its own). 3457 made `trim-targets` read both of
  cargo's layouts, with the module `crates/cli/src/worktrees/layout.rs`
  that tells them apart; this ticket is its steps 5 to 7 for the seed.
- **The game ticket:** game#1274 seeds every new worktree with `cargo
  shuyi seed-target`. Nick held it until 3457 and 3458 are fixed; this
  half of 3457 is needed too.
- **What goes wrong:** `worktrees::seed` (2078) seeds `target/debug/`'s
  `deps/`, `build/` and `.fingerprint/`, the old layout. The pinned Rust
  1.100 builds in the build-dir layout, `build/<package>/<hash>/` with
  `fingerprint/`, `out/` and a build script's `run/`. On the game's
  machine on 2026-11-28 the seed linked 19 GB of the main checkout's old
  files (dated before 2026-11-18), and the first `cargo test --workspace`
  in the new worktree then compiled 69 third-party crates.
- **The code is written** (2026-11-28, in the session of 3457) on the
  branch `t3461-seed-target-build-dir-layout`, stacked on 3457's: the
  seed, its tests, the help texts and the docs below. Checked by hand
  then: seeded from the main checkout, `linked 204 files (228 MiB)`
  instead of 19 GB; a worktree seeded from one that had run `cargo build
  --bin xtask -p xtask -p shuyi-cli --bin shuyi` and then built the same
  thing compiled only the workspace's crates, its other 87 units Fresh.
- **An example from a game that isn't tactics:** every game on Shuyi
  with more than one worktree.

## Nick input

None.

## Scope

**In:**
- `crates/cli/src/worktrees/seed.rs`: seed only the layout the donor was
  last built in (its newest fingerprint's, a new
  `layout::built_in_build_dir`): in the build-dir layout, each
  third-party unit `build/<package>/<hash>/`, its `out/` files of
  `LINKED` hard-linked and the rest copied, written under
  `<hash>.seeding` and renamed into place whole; a build script's
  `run/stdout` and `run/root-output` get the new root; a path package's
  `build/<package>/` left out whole (`Report::rebuilt` names
  `<package>/<hash>`); a unit the new worktree already has kept whole.
  In the old layout, as before, the build-dir layout's package folders
  left out. The volume probe also finds a linked file in a unit's
  `out/`.
- A new public const `seed::UNIT_FOLDERS` (`fingerprint`, `out`, `run`),
  additive (ADR-0039); `FOLDERS` and `LINKED` keep their types.
- `seed-target --help`, `cargo xtask seed-target`'s help,
  `docs/contract.md`, the `run-gates` skill's seed paragraph and
  `skills/shuyi-worktrees/SKILL.md` ("Where it looks") say which layout
  is seeded.

**Out (do not do):**
- The trim (3457, done).
- Seeding both layouts from a donor that holds both: the old files are
  ones the pinned cargo never reads.

**Estimated size:** about 520 lines (code 220, tests 280, docs 20).

## Implementation steps

1. Merge `main` into the branch `t3461-seed-target-build-dir-layout`
   once 3457 is merged, and read its diff against `main`.
2. Run the seed's tests (`cargo test -p shuyi-cli --lib worktrees`).
3. Check it by hand again: seed a new worktree from the main checkout,
   then `cargo build -v` there of what the main checkout last built.

## Acceptance criteria

- [x] A worktree seeded from a build-dir donor compiles no third-party
      crate the donor built, on its first build of the same units
      (`cargo build -v` shows `Fresh` for them).
- [x] An old-layout donor is still seeded as before.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`seed/tests.rs`): a build-dir donor's links and copies, its
  path packages left out, its run's root rewritten and times kept, a
  partly built target, and a donor last built by an older cargo.

## Completion notes

- **Done:** the code written in 3457's session (see Context), on the
  branch `t3461-seed-target-build-dir-layout`, with `main` merged in
  after 3457 landed (#681). The merge's conflicts were 3457's own
  commits, squashed on `main`: `layout.rs` and the skill took this
  branch's side, and `layout/tests.rs` took `main`'s test with this
  branch's `built_in_build_dir` checks folded in.
- **Step 2:** `cargo test -p shuyi-cli --lib worktrees`: 55 passed.
- **Step 3, checked by hand** on `ddd13606` (the merge of `main` at
  `049b8cf6`): a new worktree at `origin/main`, seeded from the main
  checkout with this branch's `shuyi seed-target`, `linked 209 files
  (237 MiB), copied 790 files (0 MiB), rewrote the root in 18 build
  outputs`, in 8 s. `cargo build -v -p xtask -p shuyi-cli --bin xtask
  --bin shuyi` there: 83 units `Fresh`, 11 compiled, 10 of them the
  workspace's crates and one `once_cell`, whose unit
  (`build/once_cell/1d31788c42cd4f05`) the donor had never built (it
  holds only `f42e96658eb5afd4`, which stayed Fresh). The scratch
  worktree was removed after.
- **An old-layout donor** is checked by the unit test
  `a_donor_last_built_by_an_older_cargo_seeds_the_old_layout_only` and
  the old layout's tests, unchanged: no checkout here builds with an
  older cargo.
- **Deviation: the summary's wording.** `Report`'s line said `left out
  N fingerprints of path packages`, wrong in the build-dir layout, where
  whole units are left out; it now says `left out N units of path
  packages`, true of both.
- **3458's clause** now says 3461 is done.
- Behaviour: shuyi-cli: `seed-target` (and `cargo xtask seed-target`)
  seeds only the layout the donor was last built in: from a donor built
  by cargo 1.100 and later, the units of `build/<package>/<hash>/`
  instead of the old layout's `deps/`, `build/` and `.fingerprint/`, so
  the counts it prints are of that layout (on the main checkout, 237 MiB
  linked instead of 19 GB).
- Behaviour: shuyi-cli: in the build-dir layout, `rebuilt` (`--json`)
  names a path package's units `<package>/<hash>`, and the summary line
  says `left out N units of path packages (they rebuild)` instead of
  `N fingerprints of path packages`.
- No break: `seed::UNIT_FOLDERS` is new and additive (ADR-0039);
  `FOLDERS`, `LINKED` and `Report` keep their types.
- Guides: none, `docs/guides/` names no module of `worktrees`.
- Book: none, the book names `seed-target` only as a command
  (`quick-start.md`), and the one public item added is a constant of
  the CLI's library no game calls.
- Skills: `skills/shuyi-worktrees/SKILL.md` updated ("Where it looks"),
  and the `run-gates` skill's seed paragraph.
- Game: game#1274 adopts it, once 3458 lands too; the game names
  `seed-target` only as a command (`gh search code --repo
  Zafnok/visions-of-shuyi 'seed-target'`: its skill copy, `docs/engine/
  pins.md` and game#1274) and no game code reads its summary line
  (`'fingerprints of path packages'`: no hit).
- Follow-ups: none
