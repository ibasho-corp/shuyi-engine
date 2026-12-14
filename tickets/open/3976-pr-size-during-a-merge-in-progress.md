---
id: "3976"
title: "`pr-size` counts only the branch's own lines while a merge of `main` is in progress, not what the merge brings in"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3976 — `pr-size` during a merge in progress

## Context

Found while working 3792 (PR #949). After `git merge FETCH_HEAD` stopped
on conflicts and they were resolved, the Claude Code hook (`cargo xtask
pr-size --hook`, before the next shell command, the `git commit` of the
merge) said the PR was at 2,890 counted lines, over 1,500, and asked for
a `Size:` line. Once the merge was committed, `cargo xtask pr-size`
counted 515.

`changed_files` (`crates/xtask/src/pr_size.rs`) counts from `git
merge-base <base> HEAD` to the working tree. While a merge is in
progress (`MERGE_HEAD` exists), `HEAD` is still the branch's old tip,
so the merge base is the old one, and the working tree already holds
everything the merge brings in: other PRs' merged work (about 2,400
lines here) is counted as this branch's. The hook then asks for a
`Size:` line or a split the PR doesn't need, exactly when a session is
resolving conflicts.

The class: every count of a branch's change taken from `merge-base
<base> HEAD` to the working tree while `HEAD` isn't the tree's parent
(a merge in progress, and a cherry-pick or a revert in progress,
`CHERRY_PICK_HEAD`, `REVERT_HEAD`).

3950 (open) makes the hook answer a commit only when it crosses 1,000 or
1,500 against the count at `HEAD`. Both counts use the same base, so a
stale one can still make a merge look like a crossing.

## Nick input

None.

## Scope

**In:**
- With `MERGE_HEAD` present, `changed_files` counts from the merge base
  the commit will have: `git merge-base <base> HEAD MERGE_HEAD` read as
  the newest common ancestor of `<base>` with the merged result (when
  `MERGE_HEAD` contains `<base>`'s tip, `<base>` itself). The answer's
  `from` says it.
- The same for the other `*_HEAD` states of the class, or each says why
  it can't be wrong there.

**Out (do not do):**
- Changing `base_of` (which ref is the base).
- 3950's threshold rule.

## Implementation steps

1. Read `.git/MERGE_HEAD` (through `git rev-parse -q --verify
   MERGE_HEAD`) in `changed_files`, and pick the base as the scope says.
2. Tests in `crates/xtask/src/pr_size/tests.rs`: a scratch repository
   with a branch, a `main` that moves on by many lines, and `git merge
   main` stopped on a conflict, then resolved and not committed: the
   count is the branch's own lines, as it is once the merge is committed.

## Acceptance criteria

- [ ] During a merge of `main` in progress, `pr-size` and its hook count
      what the branch changes, the same number as after the merge
      commit, and a test holds it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the stopped merge, resolved and uncommitted, against its count
  once committed.

## Completion notes
