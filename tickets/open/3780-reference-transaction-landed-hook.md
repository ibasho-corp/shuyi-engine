---
id: "3780"
title: "The engine's reference-transaction hook writes Shuyi Crew's landed event once, when the clone first sees a branch's merge"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3772", "crew#3752"]
nick_input: none
completed:
---

# 3780 — A reference-transaction hook for the landed event

## Context

crew#3752 makes a run that waits on another hear when it lands, however
it lands: a `landed` event the clone writes once, when it first sees the
merge, and a wake for each waiter. It planned a `reference-transaction`
git hook in the engine's `scripts/git-hooks/` to write that event the
moment a fetch moves `origin/main` past a live branch's head, and 3758
cut it on the move only because no engine hook could run Shuyi Crew then
(ADR-0210 §2): without it, the event waits for the next Shuyi Crew call
or Shuyi Studio hook that sees the merge. Since 2026-12-12 developing
the engine requires Shuyi Crew (ADR-0214 §1), so the hook comes back
here, at the pinned Shuyi Crew (3772).

The audit of 2026-12-22 proposes to close this ticket: 3779's hooks call
Shuyi Crew at each edit, prompt, stop and commit of a session, so the event
is written at a live session's next step without a git hook, and its work
goes there. This hook would start a shell for each state of each ref
transaction, in every worktree. What is lost: the event waits for that next
step, and for what 3779 itself needs (3914, crew#3731).

## Nick input

None.

## Scope

**In:**
- `scripts/git-hooks/reference-transaction`: on `committed`, when a ref
  under `refs/remotes/origin/` moves, runs the pinned Shuyi Crew's
  command that records landed branches (the one crew#3752 names). It
  never fails the transaction: git ignores its exit on `committed`, and
  it prints nothing on success.
- It stays fast: one call per transaction, none when no remote ref
  moved, and none while the pinned program isn't installed (it says so
  once, at most once a day).
- The `run-gates` skill's `reference/hooks.md`: the hook among git's hooks.

**Out (do not do):**
- The `Waits on: #N` line and the `waits` reply: 3760.
- Anything in Shuyi Crew's repository.

**Estimated size:** about 150 lines (scripts 60, tests 60, docs 30).

## Implementation steps

1. Read crew#3752's done notes for the command.
2. The hook and its test on a temporary repository with a bare remote.
3. `AGENTS.md`.

## Acceptance criteria

- [ ] A fetch that brings a branch's merge runs the pinned command once
      (test with a stand-in program); a fetch that moves no remote ref
      runs nothing.
- [ ] The hook never fails a fetch, a commit or a checkout.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: a temporary repository with a bare remote, a stand-in
  `shuyi-crew` that logs its calls, and fetches that do and don't move
  `origin/main`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
