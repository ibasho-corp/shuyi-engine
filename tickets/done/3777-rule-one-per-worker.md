---
id: "3777"
title: "Hard rule 1 holds per worker: one chat may conduct several tickets through Shuyi Crew's conductor, each worker one ticket, one branch, one PR"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3772", "crew#3708"]
nick_input: none
completed: 2026-12-17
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

## Open questions

- Q1 [fact] How does an engine chat start the conductor at the pinned Shuyi
  Crew? | default: the pinned crate's skill | settled by doc: crew#3708's
  completion notes and Shuyi Crew's `.claude/skills/conduct/` at `v0.2.0`:
  the crate (`shuyi-crew-0.2.0`) ships no skill, so the chat reads `conduct`
  from Shuyi Crew's repository at the pinned tag, and runs the program
  `cargo xtask crew` builds
- Q2 [technical] Who opens a conducted worker's PR, the conductor's `land`
  pushing the branch (the engine lands by pull request)? | default: the
  conducting chat, with the worker's body | settled by agent: `work-ticket`
  §1, the worker leaves `<worktree>/pr-body.md` and the chat runs §6's
  `gh pr create` after `land`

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

- [x] Hard rule 1 says one ticket, one branch, one PR per worker, and
      that a chat may conduct several up to the agent count.
- [x] The `work-ticket` skill says how a conducted worker starts.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates: a rule and a skill step (`check-siblings` keeps
  the pack free of it).

## Completion notes

- `AGENTS.md` hard rule 1 is now *One ticket per worker*: each worker one
  ticket, one branch, one PR; a chat may conduct several through Shuyi
  Crew's conductor, up to the user's agent count, a hard cap on the whole
  task, citing `D-2026-11-28.40`.
- `work-ticket` §1 gains a bullet pointing at its new
  `reference/conducted.md` (the skill is capped at 42,900 bytes in
  `tools/context-budget.ron`), which says how a worker the conductor
  started works the ticket its `/work-ticket <NNNN>` prompt names and skips the pick and
  §2's new branch (the conductor made it and ran `journal start`); and how
  a chat conducts: Shuyi Crew's `conduct` skill read from its repository at
  the pinned tag (the command reads the version from
  `crates/xtask/Cargo.toml`), with `cargo xtask crew` for the program.
- `dependency-upkeep` and `sonar-fix` quoted rule 1's old words; they quote
  the new ones. `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes
  (no skill's description changed).

Deviations:
- The ticket's step 1 asked what a worker is told: Shuyi Crew's
  `references/worker-brief.md` at `v0.2.0`. A conducted worker pushes
  nothing (the conductor's `land` pushes, the floor's push stays at the
  conductor), so its PR body is left uncommitted in its worktree and the
  chat opens the PR (Q2). Shuyi Crew's conductor doesn't read that file:
  the engine's §1 tells the conducting chat to.
- The hooks, the worker replacement after a compaction and the recorded
  run went to crew#0042 with 3708's split; nothing of them is here.

Book: none, `AGENTS.md` and `.claude/skills/` are the engine's own
workflow; the book is for people making games.
Skills: none, the pack (`skills/`) never names Shuyi Crew (ADR-0214 §2), and
no schema, template, format or problem code changed.
Coordinated: 3755 (both PRs edit `work-ticket`'s SKILL.md; each moved its text into a `reference/` file, so together they stay under the skill's 42,900-byte cap)
Follow-ups: none
