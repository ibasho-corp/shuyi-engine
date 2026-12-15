---
id: "3555"
title: "The worktree tooling keeps up with cargo and writes clean commits: a Rust bump checks the target layout, and mend-merges' split commits read cleanly"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3555 — The worktree tooling keeps up with cargo and writes clean commits

## Context

The retro of engine PRs #489–#680 (2026-11-28) found two tools that
work on a developer's checkout and went wrong without a test seeing it.
Both were checked again at `b5f697ce`.

- **The trim was a no-op on the pinned cargo, and no check said so.**
  `profile_dirs` (`crates/cli/src/worktrees/trim.rs:439`) finds a cargo
  profile folder by its `.fingerprint/` (line 442). The pinned Rust is
  1.100.0, whose cargo builds the new build-dir layout
  (`target/debug/build/<package>/<hash>/fingerprint/`, no
  `.fingerprint/`). 3457 and 3458 found and plan the fixes. Yet 3545
  (#662) made `cargo xtask gates --fast` start that trim once a day,
  and nothing failed: every test of `trim` builds its fixture by hand
  (`trim/tests.rs`), in the old layout, and none runs a real cargo. The
  `bump-rust` skill's checklist (`.claude/skills/bump-rust/SKILL.md`,
  *The checklist*) has no step for what cargo writes under `target/`.
  The next layout change would be missed the same way.
- **`mend-merges`' split commits carry stray indents and lose the
  trailers.** `split` (`crates/xtask/src/merges/mend.rs:134`, ticket
  3532) writes two strings whose line-continuation backslashes were
  lost:
  - the error at line 148 reads "a rename or              delete
    conflict" and "merge              again";
  - the split commit's message at lines 159–161 puts nine spaces before
    the merge's subject. `git show efddefb3 -s` shows it ("Split out of
    merge 2c1514e941: …", a blank line, then `         Merge
    remote-tracking branch 'origin/main' into t2260-part-sets`).

  The split commit's message takes only the merge's first line, so its
  trailers (`Co-authored-by:` and the like) are lost on the commit that
  holds the edits; the remade merge keeps them (`info.message`, line
  154).
- **A pruned upstream would let `mend-merges` rewrite pushed commits.**
  `mend` takes as unpushed every commit no remote-tracking branch has
  (`git rev-list HEAD --not --remotes`, line 34). Pull requests here are
  squash-merged, so after `git fetch --prune` drops a merged branch's
  remote ref, that branch's pushed commits are on no remote-tracking
  branch, and `mend` would make them again. The branch's
  `branch.<name>.merge` is still set, pointing at a ref that no longer
  exists.

## Nick input

None.

## Scope

**In:**
- A test in `shuyi-cli` that builds a tiny crate with the cargo running
  the tests into a scratch `target/`, and asserts that the trim finds
  its profile folder and a last build within the minute. It fails on
  today's code at `b5f697ce`.
- A step in the `bump-rust` skill's checklist: the new cargo's layout is
  checked by that test (it runs in `cargo test -p shuyi-cli`); when it
  fails, the trim and the seed are fixed in the same PR or a ticket is
  written, as 3457 was.
- `mend.rs`: the two strings written with `\` continuations, so no run of
  spaces is left; the split commit's message keeps the merge's
  trailers (`git interpret-trailers --parse`) at its end.
- `mend`: when the branch has an upstream configured
  (`branch.<name>.remote` and `branch.<name>.merge`) whose
  remote-tracking ref is missing, it warns, names the branch and the
  missing ref, mends nothing, and says how to go on (`git branch
  --unset-upstream`, or push the branch again).

**Out (do not do):**
- Reading the new layout in `trim`, `stale` and `seed`: 3457 did it
  (#681, `crates/cli/src/worktrees/layout.rs`), so the real-cargo test
  lands passing. Seeding a new worktree's build dir is 3461's.
- `--merged` on a branch with no commits of its own: 3458 does it, in
  `merged`, which this ticket doesn't touch.
- Checking every string literal of `xtask` for runs of spaces.
- Changing which commits `check-merges` refuses.

## Implementation steps

1. **The real-cargo test.** In `crates/cli/src/worktrees/trim/tests.rs`,
   `a_target_built_by_the_pinned_cargo_is_found`: in a temp folder, a
   worktree-shaped fixture with a one-file `[package]` of no
   dependencies and its own `[workspace]`; run `cargo build` there with
   the `CARGO` environment variable cargo sets for tests (falling back
   to `cargo`), `CARGO_TARGET_DIR` unset and `--target-dir` the
   fixture's `target/`. Then `profile_dirs` on it is `[target/debug]`
   and `last_build` is within the last minute; `trim::run` with
   `--dry-run` reports the worktree as built just now. Write it first,
   and see it fail at `b5f697ce`, before 3457's fix (#681), then pass
   at `main`.
2. **The skill.** In `bump-rust`'s checklist, after step 4 (the full
   gates on Windows): "The trim reads what the new cargo writes:
   `a_target_built_by_the_pinned_cargo_is_found` (`cargo test -p
   shuyi-cli worktrees::trim`) passes. If it fails, cargo's layout
   moved: fix `worktrees::trim` and `worktrees::seed` in this PR, or
   write a ticket as 3457 was, and say so in the PR." Run `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.
3. **The strings.** In `mend.rs`'s `split`, write the error at line 148
   and the message at lines 157–163 with `\` at each line's end, or with
   `concat!`, so neither holds a run of spaces. The split commit's
   message becomes the subject line, a blank line, the merge's subject,
   a blank line, the `(cargo xtask mend-merges, ticket 3532)` line, and
   then the merge's trailers if it has any, after a blank line.
4. **The trailers.** Read them with `git interpret-trailers --parse`
   over `info.message` (through `git`, as the module calls it).
5. **The upstream.** In `mend`, before listing the unpushed commits:
   read `branch.<name>.remote` and `branch.<name>.merge` (`git config
   --get`); if both are set and git can't resolve the upstream (`git
   rev-parse -q --verify <branch>@{upstream}`, which git resolves itself,
   so a branch tracking local `main` with remote `.` is found at
   `refs/heads/main`; no path is built by hand), return a line
   saying "<branch>'s upstream <remote>/<name> is gone (pruned?): its
   pushed commits would look unpushed, so nothing was mended; `git branch
   --unset-upstream` or push it again". The post-commit hook prints it as
   it prints the other lines.

## Acceptance criteria

- [ ] `a_target_built_by_the_pinned_cargo_is_found` builds with the
      pinned cargo, fails at `b5f697ce` before 3457's fix (seen by hand,
      in the notes), and passes on `main`.
- [ ] `bump-rust` has the step, and the loaders are current.
- [ ] A mended merge's split commit has no line starting with a space,
      holds the merge's subject, and ends with the merge's
      `Co-authored-by:` trailer (a test over the existing fixture
      `with_a_bad_merge`, with a trailer added to its merge).
- [ ] The delete-conflict error has no run of two spaces (the existing
      `a_delete_conflict_is_left_to_be_split_by_hand` gains the check).
- [ ] A branch whose upstream ref is missing is left as it was, and the
      report names the branch and the ref (a test: a bad merge on a
      branch with `branch.<b>.merge` set and no remote ref).
- [ ] A branch with no upstream configured is mended as before, and so
      is one tracking local `main` (remote `.`) (a test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (`shuyi-cli`): the real-cargo trim test.
- Unit (`xtask`, `merges/mend.rs`'s tests): the split message's lines
  and trailers; the error's text; the missing upstream; no upstream.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
