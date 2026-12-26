---
id: "3760"
title: "A session that waits on another's PR says so with a waits reply and a Waits on line, and wakes itself when that PR merges or closes"
type: feature
milestone: "Engine: studio"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3760 — A merge wakes the sessions that wait on it

## Context

Nick, 2026-12-04, after #822 (3282) merged and he had to tell the
session of #831 (3287), which had agreed to merge `main` once #822
landed:

> "make sure when one session is waiting for another to merge that after
> merge its notified w/o me needing to direct it... auto-fix on the PR
> doesn't also notify about merge but our mod or whatever needs to give
> the "merged" status to waiting agents"

It was the second time in two days. crew#3752's Context tells the same
story for #809. The pieces as they are:

- The `work-ticket` skill's §2 and §3 (3729) let two sessions agree
  "this one lands first, the other merges `main` after", recorded as a
  `Coordinated:` line. Nothing tells the second one that the first landed,
  and none of §3's answers (`me too`, `tell me`, `concern`) says "I wait
  for yours".
- Claude Code's Auto-fix wakes a PR's own session for CI failures, merge
  conflicts and review comments, never for a merge (checked on #809 and
  #822). The waiter is another session anyway.
- A session's background command keeps running while the session is idle,
  and re-invokes it when it exits. So a waiter can ask GitHub itself.

**Rescoped on 2026-12-21.** Developing the engine requires Shuyi Crew now
(ADR-0214), and crew#3752 builds the whole answer there: a `waits` event,
a `landed` event and the wake. So this ticket dropped its own command
(`cargo xtask tickets wait`), its lint warning and its ADR. What is left
works today, as skill text. The `waits` reply came here from 3769.

**The skill has no room for it.** `work-ticket`'s `SKILL.md` measured
42,313 bytes on 2026-12-21, under a cap of 42,900
(`tools/context-budget.ron`). `cargo xtask check-context` holds the cap in
CI, not in `gates --fast`. So the text goes in a file of the skill's
`reference/` folder, read only by a session that waits.

Amended 2026-12-22 (audit): the text moves from `SKILL.md` to
`reference/waits.md`, and the loop's end is named.

## Nick input

None: his request above is the input.

## Scope

**In:** the `work-ticket` skill only: a new file,
`.claude/skills/work-ticket/reference/waits.md`, which holds everything
below. `SKILL.md` gains only `waits` in §2's `answer:` line, a line in §3's
*Answering* that names the answer and links the file, and a line in §0.5
that sends a branch with a `Waits on:` line to it: at most 400 bytes in
all, and no cap raised.
- **`waits`,** a fourth answer: `[shuyi-reply] 3912 → 3911: waits: #812
  (merges main after it lands)`. It says that the sender's branch waits for
  the receiver's PR to land, and why. The receiver goes on with its own
  work. The sender records it: `Coordinated: 3911 (waits for #812, then
  merges main)`.
- **The line.** The waiter writes `Waits on: #N` in its PR body, one line
  a PR. With no PR of its own yet, it writes the line in its ticket's
  `## Progress`, and moves it to the PR body when it opens one.
- **A PR that isn't open yet.** The reply and the line name the ticket
  (`Waits on: 3911`). The receiver sends one line when it opens its PR
  (`[shuyi-reply] 3911 → 3912: opened #812`), and the waiter writes the
  number.
- **The wait.** The waiter starts one background command: a loop that
  runs `gh pr view <N> --json state --jq .state` once a minute and exits
  when the answer isn't `OPEN`. Its exit wakes the session. The file has
  the loop, ready to copy, and says that it goes when the pinned Shuyi
  Crew wakes a waiter itself (crew#3752).
- **Woken:** on a merge, merge `main` into the branch and drop the line.
  On a PR closed unmerged, ask the other session what replaces it, and
  keep the line until they agree. With more lines left, start the loop
  again.
- **After a compaction, or in a new chat on an existing branch,** read
  the `Waits on:` lines and start the loop again. A line is dropped when
  its PR's outcome is handled, before the session's own PR is ready (§6).
- **Either order with 3778:** if 3778 is done, `waits` is sent through
  Shuyi Crew's journal like §3's other answers; if not, nothing to do
  (3778 moves it with them, and drops the loop if the pinned Shuyi Crew
  wakes a waiter).
- `pwsh -File scripts/sync-agent-skills.ps1` after the edit.

**Out (do not do):**
- A command, a lint check or an ADR of its own.
- The journal's `waits` and `landed` events and the wakes another session
  sends: crew#3752. A mod that wakes a waiter from the desktop app: Shuyi
  Studio.
- Auto-merge, or merging anything but `main` into the waiter's branch.

**Estimated size:** about 100 lines (docs 100).

## Implementation steps

1. Check on the day that a background loop's exit re-invokes an idle
   Claude Code session, and what Codex does with one. Say it in the file.
2. Write `reference/waits.md` and the three lines of `SKILL.md`, then sync
   the loaders and run `cargo xtask check-context`.
3. The trial: two sessions, one waiting on the other's PR.

## Acceptance criteria

- [ ] §2's `answer:` line and §3 name `waits`, and §0.5 and §3 link
      `reference/waits.md`.
- [ ] `reference/waits.md` gives the answer's form and its `Coordinated:`
      line, and says how to write the `Waits on:` line, how to wait, and
      what to do when woken, for a merge, a close and a PR that isn't open
      yet.
- [ ] `cargo xtask check-context` passes with no cap raised.
- [ ] In the trial, an idle waiter merges `main` within two minutes of the
      other PR's merge, with no message from anyone (in the notes).
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None in code: skill text only. The trial, by hand.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
