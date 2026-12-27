---
id: "4703"
title: "`cargo xtask set-version 0.1.1` raises the engine's version everywhere at once, and docs/releasing.md says when to run it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-26
---

# 4703 — One command raises the engine's version

## Context

From the audit of 2026-12-22, read in the files; no bump was run. The first
release needs no raise: the workspace says 0.1.0. The one after it does, and
that may be a security release.

`docs/releasing.md:19` says that the version changes at release time only,
and never how. The `security-release` skill (§5.1) says it is raised "as
`docs/releasing.md` says", and that page has no such step. 2028 refuses a
version too small for its breaks. It raises nothing.

What has to move together:

- `Cargo.toml:9`, and the 14 exact pins `=0.1.0` of
  `[workspace.dependencies]` (lines 27 to 40). `check-publish` finds a
  missed pin.
- **16 locks** that hold the engine's crates by version: the root's,
  `fuzz/`'s, `research/ecs/`'s, ten in `site/tutorial/`, and three in
  `site/tutorial-steps/locks/`. CI builds with `--locked`. `cargo xtask
  update-locks` moves one crate and refuses a run where another moves, and
  here every engine crate does.
- **One golden session.** `examples/hello-grid/tests/sessions/stage.session.ron`
  is stamped with the engine's and the game's 0.1.0. `assert_session` plays
  it with `Stamps::Check` (`crates/platform/src/harness.rs:1162`), which
  refuses another version. Snake's and Trails' records are stamped too, but
  nothing checks their stamps.
- **At a new minor**, `templates/shuyi-default/template.ron:8`, `engine:
  ">=0.1, <0.2"`: `shuyi new` refuses its own template at 0.2.0.

Each shows up as a red check on the release's own pull request. In a
security release that is after the fix is public, as the skill merges the
fix first and raises the version later.

## Nick input

None.

## Scope

**In:**
- **`cargo xtask set-version <X.Y.Z>`**, in
  `crates/xtask/src/set_version.rs`:
  1. refuses a version that isn't `X.Y.Z`, or isn't above the workspace's;
  2. sets the workspace's version and each engine pin with `toml_edit`,
     which xtask has, so the comments stay;
  3. at a new minor or major, sets `template.ron`'s `engine` range to that
     minor;
  4. refreshes each kept lock (`locks::kept_locks`) with `cargo metadata` in
     its folder, then `tutorial-steps --locks` and `--check`;
  5. fails if a package from a registry or git was added, removed or moved
     in any lock, and then writes every changed file back as it was, as
     `update_locks::run_with` does for locks;
  6. prints the one command left, `SHUYI_BLESS=1 cargo test -p hello-grid
     --test golden`, and what may change in its diff: the two stamps.
- **`docs/releasing.md`**, *Before a release*: a first step, "raise the
  version". It says who (the release's pull request, never a ticket's), the
  command, the bless, and that the game's pin moves to that merge.
- The `security-release` skill's §5.1 names the command, and so does the
  `work-ticket` skill where it says a pull request never raises the version.

**Out (do not do):**
- **Choosing the version** from the `Breaking:` lines: 4803's
  `next-version` prints it, and 2028 checks it at the tag. This command
  takes the number it is given. **Either order with 4726:** if 4726 is done,
  the step in `docs/releasing.md` names its rule for that number; if not,
  4726 adds it there.
- `CHANGELOG.md`, the tag and the publish.
- `cargo xtask golden --bless`: it builds and tests the whole workspace.
- Raising the version now.

## Implementation steps

1. Write the runbook's step first, by hand: do a raise to 0.1.1 on a scratch
   branch, noting each command and each file. If a file moves that this
   ticket doesn't name, add it to the command.
2. The command over a root folder and a runner for `cargo`, so its tests
   need no network. A lock's package with no `source` is a member or a path
   dependency: only those may move. `locks::packages` drops the source
   today, so read it beside the version.
3. The three docs. Then `pwsh -File scripts/sync-agent-skills.ps1`.
4. Run the command for 0.1.1 and for 0.2.0 on scratch branches. Push the
   first and read its CI, then delete both.

## Acceptance criteria

- [x] On a scratch branch, `set-version 0.1.1` and the bless leave a tree
      whose CI is green (the run in the notes), with no other edit by hand.
- [x] After `set-version 0.2.0`, `shuyi new` makes a game, and `cargo xtask
      check-publish` passes.
- [x] A lock where an outside crate would move fails the run, names it, and
      leaves `git status` clean (a test with a fake `cargo`).
- [x] The comments and the order of `Cargo.toml` and `template.ron` are
      unchanged (a test).
- [x] A test finds each of the kept locks that holds `shuyi-core`, so a new
      project's lock is covered with no list to edit.
- [x] `docs/releasing.md` and the `security-release` skill name the same
      command, and no page says "as `docs/releasing.md` says" of a step that
      isn't there.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit: the version's order, the manifest's and the template's edits, the
  range at a patch and at a minor, and the refusal that restores.
- Integration: step 4's two scratch runs.

## Completion notes

- `cargo xtask set-version <X.Y.Z>` (`crates/xtask/src/set_version.rs`),
  its usage entry, and `locks::outside`, which reads a lock's packages
  with a `source`. A refused or failed run writes every file back.
- `docs/releasing.md`, *Before a release*, has a new step 1, "Raise the
  version"; the old steps 1 to 5 are 2 to 6. The `security-release` and
  `work-ticket` skills name the command.
- Scratch run at 0.1.1: the command, then the bless. 18 files moved: the
  manifest, the 16 locks and the golden session's two stamps. Its CI, on the
  draft #1158 (closed unmerged, branch deleted), commit 2e7bc874f:
  https://github.com/ibasho-corp/shuyi-engine/actions/runs/52015427785.
- Scratch run at 0.2.0, local: `shuyi new --template grid` made a game,
  `cargo xtask check-publish` passed, and `cargo test -p shuyi-cli` passed
  but for one MCP test, which plays the golden session that run left
  unblessed (SH3007, as it should).
- Deviation: the command moves the `engine` range of every tracked
  `template.ron`, not of the engine's own alone. At 0.2.0 the five
  `perspectives` tests failed: their fixture template said `<0.2`. A test
  holds that each tracked template takes the move.
- Deviation: only the kept locks that hold an engine crate are refreshed,
  so `tools/crew/`'s and `lune-cafe`'s are left alone.
- 4726 merged before this: step 1 takes its number from `cargo xtask
  check-publish --bump`.

Coordinated: 4593 (no shared file). 2028 (`main.rs`, `usage.txt`,
`docs/releasing.md`: separate hunks, it lands after this and renumbers).
4726 (this owns the release step and the command's name, 4726 the
sentence on which number; the later one joins them). 3052 (separate
hunks in `crates/xtask/`).

Book: none, `cargo xtask` is this repository's tooling, not a game's.
Skills: none, no schema, template format or problem code changed.

No break, and no change a game sees.

Follow-ups: none
