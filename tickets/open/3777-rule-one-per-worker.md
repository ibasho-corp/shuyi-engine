---
id: "3777"
title: "Hard rule 1 holds per worker: one chat may conduct several tickets through Shuyi Crew's conductor, each worker one ticket, one branch, one PR"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3772", "crew#3708"]
nick_input: none
completed:
---

# 3777 — Hard rule 1, per worker

## Context

`AGENTS.md`'s hard rule 1 says to work one ticket at a time, one ticket
= one branch = one PR. Nick's answers of 2026-11-28 (*the north star*)
say rule 1 holds per worker: each worker works one ticket, one branch,
one PR, and one chat may conduct several at once, up to the user's
agent count. crew#3708 builds that conductor in Shuyi Crew; its plan
gave the engine's hard rule 1 and its `work-ticket` skill that form, and
3758 cut the edit on the move only because no engine skill step could
run Shuyi Crew then (ADR-0210 §2). Since 2026-12-12 developing the
engine requires Shuyi Crew (ADR-0214 §1), so the edit comes back here.

## Nick input

None: the rule's form is his answer of 2026-11-28.

## Scope

**In:**
- `AGENTS.md`'s hard rule 1: one ticket, one branch, one PR per
  worker; a chat may conduct several workers through Shuyi Crew's
  conductor, up to the user's agent count (the agent count is a hard
  cap on the whole task).
- The `work-ticket` skill's §1: a session started by the conductor
  works the ticket it was given, and skips the pick; a step that names
  the conductor and how a chat starts it, at the pinned Shuyi Crew
  (3772).
- `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.

**Out (do not do):**
- The conductor itself: crew#3708.
- The skill pack (`skills/`): a game's skills never need Shuyi Crew
  (ADR-0214 §2).

**Estimated size:** about 80 lines (docs 80).

## Implementation steps

1. Read crew#3708's done notes for the conductor's command and what a
   worker is told.
2. `AGENTS.md` and the `work-ticket` skill.

## Acceptance criteria

- [ ] Hard rule 1 says one ticket, one branch, one PR per worker, and
      that a chat may conduct several up to the agent count.
- [ ] The `work-ticket` skill says how a conducted worker starts.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates: a rule and a skill step (`check-siblings` keeps
  the pack free of it).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
