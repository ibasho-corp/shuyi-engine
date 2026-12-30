---
id: "4746"
title: "`tickets pr-ready` says `ready` when GitHub's trial merge stays behind `main` and git's own merge is clean"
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

# 4746 — A trial merge that stays behind `main` no longer holds every pull request

## Context

`cargo xtask tickets pr-ready <branch>`
(`crates/xtask/src/tickets/pr_ready.rs`, ticket
[4740](../done/4740-finished-tickets-land-side-by-side.md)) is
`shuyi-crew.ron`'s `land.pr_ready`. `shuyi-crew pr <item>` and the course's
watcher read it, and its answer alone calls a pull request ready
(`D-2026-12-28.1`).

**Seen 2026-12-30.** After #1182 and #1199 merged, `main`'s tip was
`569ae9217`. For 24 open pull requests GitHub kept answering `mergeable:
MERGEABLE`, `mergeStateStatus: CLEAN`, with a `potentialMergeCommit` made on
the old tip (`8868937ee`), long after the merges. Neither a GraphQL nor a
REST read of a pull request made it refresh. For all 24, git's own merge of
the head into the new tip was clean, and every other condition of `judge`
held. Each answered `pending GitHub hasn't worked out yet whether it merges`
with `settling`, without end. So after each merge the owner is told to wait
for something that may never come.

**Why.** `judge` sets `current` only when GitHub says `MERGEABLE` and the
trial merge's parents are `[tip, head]`. When it isn't current, `judge`
already asks git (`merge`, a `git merge-tree --write-tree`), but uses the
answer only to find a conflict. A clean answer is thrown away, and the last
row returns `pending`/`settling`. 4740's table and step 5 asked for this: it
assumed GitHub always catches up.

This is the rule's first fix: 4740 added it, and no ticket in
`tickets/done` mends it (searched for `pr-ready`, `potentialMergeCommit` and
`settling`; `git log --all -i --grep` too). No ADR covers it.
`D-2026-11-28.46` (no up-to-date rule, no merge queue) is why a moved `main`
is a note and never a hold, and this is the same: a pull request made before
a merge is ready without GitHub having looked again.

Git's answer can stand in for GitHub's here: `.gitattributes` names no merge
driver or `merge=` rule (read 2026-12-30), so nothing makes a local merge
clean that GitHub's would not be for that reason.

## Nick input

None.

## Scope

**In:** `judge` and `note` in `pr_ready.rs`, their tests, and the text that
describes the answer.

The rows where `current` is false, once every earlier row of `judge` has
passed (checks, `ci-result`, threads, lists read whole):

| GitHub's `mergeable` | git's merge of head into `tip` | Answer |
|---|---|---|
| `MERGEABLE` (trial merge of an older base or head, or none) | clean | `ready`, noted as git's own |
| `UNKNOWN` | clean | `ready`, noted as git's own |
| `CONFLICTING` | clean | `pending`, `settling` |
| `MERGEABLE` or `UNKNOWN` | couldn't be tried | `pending`, `settling` |
| `CONFLICTING` | couldn't be tried | `not-ready conflicts with main` (as today) |
| any | conflict | `not-ready conflicts with main` (as today) |

Why two cases stay pending:
- **`CONFLICTING` with a clean git merge:** the two disagree, and GitHub is
  who merges. It won't merge a pull request it calls conflicting, so `ready`
  would be wrong.
- **Git's merge couldn't be tried** (the fetch or `merge-tree` failed):
  nothing says the two merge. GitHub's old answer is for another base.

`UNKNOWN` needs no case of its own for a head just pushed. `judge` reaches
these rows only when `ci-result` has passed on `headRefOid` and no check
there is running, so a head just pushed has already answered `pending
ci-result hasn't reported on the head commit`.

The notes, after `ready `:

| `current` | `main` moved since the checks ran | Note |
|---|---|---|
| yes | no | nothing (as today) |
| yes | yes | today's: `no conflict; main moved since its checks ran, and they did not run again` |
| no | no | `no conflict by git's own merge; GitHub's trial merge is behind` |
| no | yes | `no conflict by git's own merge; GitHub's trial merge is behind; main moved since its checks ran, and they did not run again` |

**Out (do not do):**
- Asking GitHub to work the merge out again (a close and reopen, a push, an
  update of the branch), or waiting for it with a time limit.
- Any other row of `judge`, `pr-state`, `pr-wait` and `hosted.rs`.
- Shuyi Crew's `xtask/src/tickets/ready.rs`, the model of this rule: it is
  that repository's work.

## Implementation steps

1. In `judge`, keep what `merge()` answered when `current` is false. The
   last pending row holds only when that answer is `Merge::Untried`, or
   `mergeable` is `CONFLICTING`. Otherwise fall through to `ready`. `merge`
   is still not called when `current` is true.
2. Give `note` whether git's own merge decided, and build the four notes of
   the table.
3. Rewrite the module's `//!` paragraph on GitHub's answer, and the doc
   comments of `judge` and of the test that names the old rule.
4. `docs/ticket-commands.md` (*`tickets pr-state`, `pr-wait` and
   `pr-ready`*): the `settling` row says the two cases, and the `ready` row
   names the second note. `crates/xtask/src/usage.txt`, under `tickets
   pr-ready`, the same for its `settling` sentence.

## Acceptance criteria

- [ ] A trial merge of an older base, with a clean git merge and
      `mergeable: MERGEABLE`, answers `ready no conflict by git's own merge;
      GitHub's trial merge is behind` (the guard).
- [ ] Each other row of both tables has a test with its exact text.
- [ ] A current trial merge still answers as before and runs no
      `merge-tree` (`with_nothing_open_it_is_ready_and_nothing_is_merged_here`).
- [ ] A stale trial merge never hides an earlier row: with a failed check, a
      running check, no `ci-result`, an open thread or a list cut short, the
      answer is that row's.
- [ ] `docs/ticket-commands.md` and `usage.txt` describe the new answer.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

In `crates/xtask/src/tickets/pr_ready/tests.rs`, over its `Fake`:

- **The guard:** a test that fails when a stale trial merge with a clean git
  merge isn't `ready`. It replaces the first half of
  `only_githubs_merge_answer_being_behind_settles`, which asserts the bug.
  Cover an older base, an older head and `potentialMergeCommit: null`.
- One case for each row of the two tables: `UNKNOWN` clean; `CONFLICTING`
  clean; `merges = (128, "")` with `MERGEABLE` and with `UNKNOWN`; the four
  notes.
- The earlier rows over a stale trial merge.
- `a_conflict_is_gits` passes unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back.)*
