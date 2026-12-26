---
id: "3769"
title: "A decision or setup ticket's question is prepared before it is asked"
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

# 3769 — A question prepared before it is asked

## Context

Ticket 3758 moved the studio's tickets to Shuyi Crew
(`ibasho-corp/shuyi-crew`, ADR-0210) and carved out the parts that are
the engine's own skill text, which stays the protocol whether or not
Shuyi Crew is installed (ADR-0210 §5). This is one of them. The other, the
`waits` reply, moved to 3760 on 2026-12-21.

- **From crew#3751** (a ticket that waits on the user): a `decision` or
  `setup` ticket's question is asked as written, with no worker first
  reading the code to check its options and their costs. Nick's decision
  of 2026-12-03 (`docs/decisions.md`, *a ticket that waits on the user
  blocks only what needs its answer*) wants the question asked early and
  kept current; crew#3751 builds the planning and the waiting in Shuyi
  Crew, and leaves to the engine the step its worker follows: prepare
  the question, as the `ask-nick` skill's format already asks, and write
  it down, before asking.

Shuyi Crew's copies name this ticket as `engine#3769` (3758's step 4).

## Nick input

None.

## Scope

**In:**
- **The preparation step**, in the `work-ticket` skill's §0.4 (the
  question pass, *Product questions*): before a ticket waits on Nick
  (`nick_input: decision`, or `setup`), its session prepares what it
  asks. For a `decision`: it reads what the question needs and writes
  each question in the `ask-nick` skill's format (options from real
  projects, their costs, the default, "or describe your own", at most
  three) into the ticket's `## Open questions` lines. For a `setup`: it
  writes the exact steps into the ticket's *Nick input*. It does nothing
  that depends on the answer, writes its `## Progress` line (§3), and
  only then asks. A question asked before it was prepared, and not yet
  answered, is revised in place (its `Q<n>` kept) when the preparation
  finds its options or costs were wrong, and asked again with what
  changed. An answer is final: a question answered before the
  preparation is neither revised nor asked again, and the session
  works from the answer.
- `pwsh -File scripts/sync-agent-skills.ps1` after the edit.

**Out (do not do):**
- The `waits` reply and the `Waits on: #N` line: 3760.
- Anything of Shuyi Crew: the planner's two phases of a human item and the
  question inbox (crew#3751).

**Estimated size:** about 50 lines (docs 50: one skill section and its loaders).

## Implementation steps

1. The `work-ticket` skill's §0.4: the preparation step for a `decision`
   or `setup` ticket.
2. `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.

## Acceptance criteria

- [ ] §0.4 says a `decision` or `setup` ticket's question is prepared
      (in `ask-nick`'s format, or as setup steps) and written into the
      ticket before its session asks it; that a question already asked
      as written (by a conductor) and still unanswered is revised in
      place by the preparation, keeping its `Q<n>`, while one already
      answered is final and never asked again; and that the preparation
      does nothing that depends on the answer.
- [ ] `cargo xtask check-siblings` passes.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None in code: skill text only. `check-siblings` and the loaders' sync
  check run in `gates --fast`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
