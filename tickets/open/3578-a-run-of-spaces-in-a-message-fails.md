---
id: "3578"
title: A run of spaces inside any message string fails the engine lint
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3578 — A run of spaces inside any message string fails the engine lint

## Context

A string literal broken over lines without its trailing `\` keeps the
next line's indent: about ten spaces in the middle of a message that
agents and players read. 2542 fixed SH3005's help line and `lint`'s
tool description, and tested the codes table and the tool descriptions
for runs of spaces. 3421 then found the same mistake in xtask's
eval-reference refusal, outside both (the survey in 3574). The guard
covered two places of a class that is every message.

## Nick input

None.

## Scope

**In:**
- The engine lint (`cargo xtask` engine lint, run by `gates --fast`)
  reads each string literal of the workspace's Rust and fails one that
  has a newline followed by a run of spaces, or a run of three or more
  spaces between words, unless the line is in a test, a raw string
  meant as a picture, or a table the lint lists.
- Fix what it finds.
- **Either order with 4038:** if 4038 is done, read literals with the
  reader its forbidden-command rule uses, so there is one; if not,
  nothing to do (4038 uses the reader this ticket adds).

**Out (do not do):**
- Strings in Markdown, RON or templates.

## Implementation steps

1. Add the check beside the lint's other string checks, with its
   tests; read literals with the parser the lint already uses.
2. Fix each hit; list each that is right, with why.

## Acceptance criteria

- [ ] The literal of 3421's bug, put back, fails the lint.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a broken continuation fails; `\`-continued text, a test's string
  and a listed table pass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
