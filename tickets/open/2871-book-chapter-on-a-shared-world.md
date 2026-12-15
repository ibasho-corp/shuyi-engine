---
id: "2871"
title: "The book's chapter on a shared online world: a world of players' commands and views, sign-in and chat, walked through on delve"
type: feature
milestone: "Engine: networking"
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3607", "2854"]
nick_input: none
completed:
---

# 2871 — The book's chapter on a shared world

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve, the
  example after trails, a shared online world (3601–3609), on the
  engine's world pieces (2631–2637).
- 2854 writes the book's chapter on online play with trails' rooms. This
  chapter follows it: the next step from "a room of eight that restarts"
  to "a world that stays", walked through on delve. Each world ticket's
  `Book:` line names this ticket.
- The book (2802) and its pages' rules are in the `document` skill and
  the docs map (`docs/README.md`).

## Nick input

None.

## Scope

**In:**
- A chapter after 2854's, in the book's online part: what a shared world
  is and when a game wants one; the server holding the world and sending
  views (with delve's view as the example, and why a player never gets
  another party's numbers); commands in order and the journal; sign-in
  through a provider (what is kept, why no passwords); chat with mute
  and block (and that whether to filter or take reports is the game
  owner's decision, with the legal note in plain words, not advice);
  the files and what a crash loses; the operator's command; measuring
  and hosting for free (linking 2856's hosting page and delve's
  runbook).
- Each code block taken from delve's or the engine's code at the
  chapter's revision, as the book's other chapters take theirs.

**Out (do not do):**
- The skill pack (2870).
- A step-by-step project of the book's own (the book's project is
  2824's; a world project would be a decision for Nick).

## Implementation steps

1. Read 2854's chapter and delve's code and README.
2. Write the chapter; check its code blocks and links with the book's
   checks.

## Acceptance criteria

- [ ] The chapter builds with the book and its links pass.
- [ ] Every code block exists in the code it names.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870 does it).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

The book's own checks (links, code blocks).

## Completion notes
