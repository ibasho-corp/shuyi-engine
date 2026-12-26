---
id: "4803"
title: "A security fix reaches every game on the current minor version, even when `main` already holds a break: it ships from a branch at the last release's tag"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2005"]
nick_input: none
completed:
---

# 4803 — A security patch ships from the last release when `main` holds a break

## Context

From the audit of 2026-12-22. Two accepted ADRs disagree on the version of a
security release:

- [ADR-0244](../../docs/adr/0244-security-releases.md) §3, and the
  `security-release` skill (§2.2 and §5.1): the fix ships from `main` as the
  next **patch**, and as a minor only when the fix itself breaks.
- [ADR-0254](../../docs/adr/0254-version-policy.md) §2: the version comes
  from **every** `Breaking:` line since the last tag. A release from `main`
  contains them all.

Breaks are frequent: 91 done tickets numbered 3xxx and 4xxx hold about 190
`Breaking:` lines (counted). So soon after a release, `main` will usually
hold one. Say 0.2.3 is out and a hole is reported. Following the skill, Nick
writes *Patched versions* 0.2.4 in the advisory and merges the private fix,
which makes the hole public. Then one of two things happens:

- 0.2.4 is published with the unrelated breaks, and every game on `"0.2"`
  gets them on `cargo update`; or
- the version is corrected to 0.3.0. The affected 0.2.x are yanked (§4), so
  `"0.2"` resolves to nothing new, and a game must port every break to get
  the fix.

A patch cut from the last release's tag has neither problem. It is no
backport: it patches the latest release only, as ADR-0254 §9 asks. Today
nothing allows it. `ci.yml` runs on pushes to `main` alone, and `cargo xtask
game-green` asks for such a run ("it was never pushed to main").

This matters from the first release on, which is why 2005 is a blocker: the
path starts at a release's tag.

## Nick input

None. His rules stand: the latest release only, and a release commit that is
green twice over (his decision of 2026-11-28, `docs/releasing.md`, *Before a
release*).

## Scope

**In:**
- **`cargo xtask next-version`**: the highest `vX.Y.Z` tag, the done tickets
  that tag's tree lacks, how many `Breaking:` lines they hold (each with its
  ticket), and the version ADR-0264 §1 gives. It reads git,
  `tickets/done/` and the root `Cargo.toml` (the minimum Rust) only.
  **From 4726 (done):** a new feature makes a minor release too
  (`D-2026-12-25.3`). `changelog::bump::causes(root, tags, last, git)` gives the
  causes with their tickets, and `level` and `next` the version: call them,
  never count again. `cargo xtask check-publish --bump` prints the same for
  the newest tag up to the workspace's version, so `next-version` may
  replace that printing. A pending feature takes the release branch below,
  as a pending break does; the `security-release` skill's §5.1 says until
  then that such a fix ships as a minor, or that Nick counts the feature as
  a fix.
- **An ADR** (`write-adr`) amending ADR-0244 §2 and §3 and ADR-0254 §9:
  - **no break pending:** as today, from `main`;
  - **a break pending:** a branch `release/<x.y>` at the last release's tag.
    The advisory's fork holds two pull requests, one against that branch and
    one against `main`, with the same fix and test. GitHub allows one per
    target branch and merges them all at once (ADR-0244's *Context*), so
    both go public together. The tag goes on the release branch. The branch
    is deleted after the release;
  - what the branch holds beyond the tag: the fix, its test, its ticket and
    the raised patch version, nothing else.
- **The gates of a release branch:** `ci.yml`'s `push` also runs on
  `release/**`; `game-green`'s message and `docs/releasing.md` allow a push
  run on either branch.
- **The game's green:** the game must report on the release commit too. Its
  `main` may already be past the tag, so it reports from a branch of its own
  at the commit whose pin was the tag. Check with `gh` whether its
  `engine-status` job runs on such a branch. If not, write the `game#`
  ticket (`write-ticket`) and name it in the runbook as a step that waits.
- **The changelog reads side tags:** `changelog.rs` finds releases by the
  decorations of `git log --first-parent HEAD`, so a tag on a release branch
  would show in no changelog and no News post. A release tag that isn't in
  that history gets its own section: the tickets its tree has and the
  release before it lacks. They leave *Unreleased*.
- **The runbook:** the skill's first step after triage runs `next-version`,
  before Nick fills in *Patched versions*. Its §3 to §5 say both paths, and
  `docs/releasing.md` names the branch.
- **A rehearsal** with nothing published: a scratch `release/0.0` branch, and
  `gh workflow run release.yml --ref release/0.0`, which stops at a draft
  (`docs/releasing.md`, *Rehearsing a release*). Delete both after.

**Out (do not do):**
- Fixes for an older minor, or any bug that isn't a security hole.
- Refusing a version too small for its breaks at the tag: 2028.
- The yank, the CVE and RustSec: as ADR-0244 has them.
- Dropping the smoke test before a release: Nick's rule.

**Estimated size:** about 850 lines (code 300, tests 300, docs and the ADR
250).

**Split:** past 900 lines, split off the changelog's side tags into a new
ticket, which the runbook then names as needed before the first such
release.

## Implementation steps

1. `next-version`, beside `changelog.rs`, reusing `is_release_tag`,
   `read_entry` and the tests' fake history.
2. The ADR. Read GitHub's page on temporary private forks again first: the
   rule of one pull request per target branch and the merge of all at once
   are what the design stands on. If either changed, only the release
   branch's fix goes through the fork, and `main` gets a normal pull request
   right after.
3. `ci.yml`, `game_green.rs`, `releasing.md`.
4. The changelog's side tags.
5. The skill, then `pwsh -File scripts/sync-agent-skills.ps1`.
6. The rehearsal, with its run linked in the notes.

## Acceptance criteria

- [ ] `next-version` gives 0.2.4 for a fixture with bug fixes alone after
      v0.2.3, and 0.3.0 with a pending `Breaking:` line or a new feature,
      naming its ticket (tests).
- [ ] With a v0.2.4 on a side branch, it counts from v0.2.4, and a ticket
      both branches hold isn't pending (a test).
- [ ] The changelog of a history with a side tag has that release's section,
      with its `Security:` line, and the ticket isn't in *Unreleased* (a
      test).
- [ ] `game-green` passes a commit whose green push run was on
      `release/0.2`, and still fails one with no push run (tests).
- [ ] The skill asks for the version before the step where Nick writes it,
      and ADR-0244 and ADR-0254 no longer disagree.
- [ ] The notes link the rehearsal's run and say that its draft, tag and
      branch are gone.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `next-version` and the changelog, over fake histories and trees.
- Unit: `game_green`'s reader on a run of a release branch.
- `check-workflows`, `check-pins` and zizmor pass on `ci.yml`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
