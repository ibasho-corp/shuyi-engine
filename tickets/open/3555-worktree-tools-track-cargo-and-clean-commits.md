---
id: "3555"
title: "`mend-merges` writes clean split commits, keeps their trailers, and leaves a branch whose upstream is gone alone"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3555 — `mend-merges` writes clean split commits

## Context

The retro of engine PRs #489–#680 (2026-11-28) found that
`cargo xtask mend-merges`, which works on a developer's checkout, went
wrong without a test seeing it. It was checked again at `b5f697ce`.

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
- `mend.rs`: the two strings written with `\` continuations, so no run of
  spaces is left; the split commit's message keeps the merge's
  trailers (`git interpret-trailers --parse`) at its end.
- `mend`: when the branch has an upstream configured
  (`branch.<name>.remote` and `branch.<name>.merge`) whose
  remote-tracking ref is missing, it warns, names the branch and the
  missing ref, mends nothing, and says how to go on (`git branch
  --unset-upstream`, or push the branch again).

**Either order with 3578:** if 3578 is done, `mend.rs`'s two strings
already have no runs of spaces, so keep only their tests; if not, fix
them here.

**Out (do not do):**
- The test of the pinned cargo's `target/` layout, and the `bump-rust`
  skill's step for it: 3577 has the layout test.
- Checking every string literal for runs of spaces (3578 does it).
- Changing which commits `check-merges` refuses.

## Implementation steps

1. **The strings.** In `mend.rs`'s `split`, write the error at line 148
   and the message at lines 157–163 with `\` at each line's end, or with
   `concat!`, so neither holds a run of spaces. The split commit's
   message becomes the subject line, a blank line, the merge's subject,
   a blank line, the `(cargo xtask mend-merges, ticket 3532)` line, and
   then the merge's trailers if it has any, after a blank line.
2. **The trailers.** Read them with `git interpret-trailers --parse`
   over `info.message` (through `git`, as the module calls it).
3. **The upstream.** In `mend`, before listing the unpushed commits:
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

- Unit (`xtask`, `merges/mend.rs`'s tests): the split message's lines
  and trailers; the error's text; the missing upstream; no upstream.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
