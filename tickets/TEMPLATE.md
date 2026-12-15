---
id: "NNNN"
title: Short imperative title
type: feature
milestone: MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# NNNN — Short imperative title

## Context

Why this ticket exists. Link the ADRs (`docs/adr/…`), Nick's decisions
(`docs/decisions.md`) and the tickets it builds on, here or in the game
repository (`game#NNNN`).

## Nick input

`None.` — or — **Decision:** the question. — or — **Setup:** exact steps.
— or — **Sign-off:** what Nick should look at and what to comment on.

## Scope

**In:**
- …

**Out (do not do):**
- …

**Estimated size:** about … lines (a `feature` or `infra` ticket of effort
`high` or above; the `write-ticket` skill, step 5).

**Split:** past … lines, split off … (an estimate over 1,000 lines).

## Implementation steps

1. …
2. …

## Acceptance criteria

- [ ] …
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: …
- Property: …
- Snapshot / integration: …

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
