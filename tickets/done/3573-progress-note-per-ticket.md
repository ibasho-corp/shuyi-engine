---
id: "3573"
title: "A ticket session writes a Progress section as it goes, so a compacted or new chat continues from it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-02
---

# 3573 — A progress note per ticket

## Context

A ticket's memory is its file plus completion notes written at the end.
When the harness compacts a session mid-ticket, what was done, what
failed and what is next live only in the chat's summary, and users of
Claude Code report summaries dropping constraints (the study of
2026-11-28: anecdotes, not measurements). Anthropic's long-running harness
pattern keeps a progress file a new window reads first. The ticket file
on the branch is the right place: it is already read first and travels
with the branch.

## Nick input

None.

## Scope

**In:**
- The `work-ticket` skill:
  - §3: after each implementation step, add one line under a
    `## Progress` heading of the ticket on its branch: the step, what is
    done, the failing check if any, the next step. Commit it with the
    step's code.
  - §0: after a compaction or in a new chat on an existing branch, read
    the ticket's `## Progress`, `git status` and `git log
    origin/main..HEAD` before anything else, then continue from its last
    line.
  - §5: delete the section when the completion notes are written.
- The ticket lint fails a ticket in `done/` with a `## Progress` heading.

**Out (do not do):**
- A harness hook that re-injects it after compaction: 3708.
- A journal of events: 3703.

## Implementation steps

1. The three skill edits; `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
2. The lint check in `crates/xtask/src/tickets.rs`, next to
   `check_done_boxes`.
3. `tickets/README.md`: the section's purpose in one line.

## Acceptance criteria

- [x] A done ticket with `## Progress` fails the lint, naming the file.
- [x] An open ticket with one passes.
- [x] The `work-ticket` skill's §0, §3 and §5 say what **In** says.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two lint cases.

## Completion notes

Done as scoped: the skill's §0 (new step 4), §3 (the Progress bullet) and §5 (delete it); `check_done_progress` in `crates/xtask/src/tickets/criteria.rs`, beside `check_done_boxes`, with its two unit tests; one paragraph in `tickets/README.md`.

Coordinated: 3729 (3729 owns §2's "Tell the other sessions", §3's "Keep the other sessions told" and §6's Body clause and landed first; 3573 added its §3 bullet after the "Follow the Implementation steps" bullet, and §0 and §5, no shared hunk)
Follow-ups: none
Book: none, an internal process rule, no public API changed
Skills: none, no schema, template, format or problem code changed (the `work-ticket` skill is the repo's own, synced with sync-agent-skills.ps1)
