---
id: "3549"
title: The ticket lint fails a done ticket whose completion notes have no Follow-ups line
type: infra
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 3549 — The ticket lint fails a done ticket whose completion notes have no Follow-ups line

## Context

Nick reads a ticket's completion notes and its PR for what the work
leaves behind. The `work-ticket` skill named follow-up tickets only as
one word in a list (§5.2, §6), and sessions often left them out,
including when there were none, so a missing line could not be told
from a forgotten one. Nothing checked it: ticket 2059's lint warns on a
follow-up promised in prose, not on one never written down.

## Nick input

`None.`

## Scope

**In:**
- `cargo xtask ticket-lint --pr-branch` fails when the ticket the PR
  moves to `done/` has no `Follow-ups:` line in its completion notes
  that names a ticket (this repository's id or `game#NNNN`) or says
  `none`, as it fails a missing `Game:` line.
- The `work-ticket` skill asks for the line always, in the notes and the
  PR's body; the ticket template and `tickets/README.md` say so.

**Out (do not do):**
- Checking the PR's body: no gate reads it; the squash message comes
  from it, and the ticket's notes carry the line.
- Adding the line to tickets already done.

## Implementation steps

1. `check_follow_ups_line` in `crates/xtask/src/tickets.rs`, called for
   the PR's done ticket beside `check_game_adopter`; the prose check
   skips the `Follow-ups:` line.
2. The skill, the template and the README's table.

## Acceptance criteria

- [x] A done ticket without the line fails the PR's ticket lint; `Follow-ups: none` and `Follow-ups: <id>` pass; a line outside the notes, an empty one or an unknown id don't.
- [x] The `work-ticket` skill asks for the line always, `none` included, in the notes and the PR body.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the line's forms that pass and fail; a line outside the notes;
  the PR's run with the line.

## Completion notes

Added `check_follow_ups_line` to the ticket lint and the rule to
`work-ticket` §5.2 and §6, `tickets/TEMPLATE.md` and `tickets/README.md`.
Docs: the skill and the README are where this rule lives; no public API,
guide or book page changes. Open PRs whose ticket lacks the line fail
the `tickets` job once they merge `main`, and add it then.

Book: none, xtask's lint only, no public API.

Skills: none, no schema, template, format or problem code changes.

Follow-ups: none.
