---
id: "3733"
title: "A ticket says how many agents its session uses: one by default, a handful for research and retro"
type: feature
milestone: "Engine: studio"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3733 — Agents per ticket

## Context

Nick, 2026-12-02 (`docs/decisions.md`, *the studio's layers serve the
engine too, and sessions talk while they work*, its rules on the loop):
"each ticket would get its own sub-session, potentially using multiple
agents per session (defaulted to not and only using rec model / effort,
but for research type tickets I find ultracode with a handful agents
[works] ok, and retro often needs a few agents too)".

A ticket's `model` and `effort` lines already pick the worker's model
(`tickets/README.md`); nothing says how many agents it may use.

**After 3758:** this ticket planned the run's cap too (the lower of the
user's agent count and what the machine can build at once, `shuyi work
cap`, cargo's jobs split among the running sessions, and a table of
roles). The orchestrator moved to Shuyi Crew (ADR-0210), and so did
that half: it is crew#0003. What stays here is the key a ticket's
frontmatter carries and what it tells the session that works the
ticket, which hold with or without Shuyi Crew. Shuyi Crew's planner
reads the key through the engine's ticket files (crew#3701), and the
engine never waits on it.

## Nick input

None.

## Scope

**In:**
- **`agents:` in a ticket's frontmatter**, optional, 1 by default, at
  most 8. It counts the worker itself: `agents: 4` is the worker and
  three sub-agents. The ticket lint (`crates/xtask/src/tickets/`)
  accepts it and refuses another value; `tickets/README.md` and
  `tickets/TEMPLATE.md` say what it means; the `write-ticket` skill
  says when to set it: a research ticket 3 to 5, the work of a skill
  that fans out by itself (`retro`) its own count.
- **Each open research ticket** (a title starting `Research:`) gets
  `agents: 4` unless its scope says one is enough.
- **The worker's instructions** in the `work-ticket` skill: with
  `agents: 1`, no sub-agents at all, the harness's own lookup agents
  included (each counts as an agent); with more, up to `agents − 1`
  sub-agents beside the worker, read-only unless the ticket's scope says
  otherwise. In Claude Code a fan-out of more than two runs as a
  workflow script, which the harness starts only on the user's opt-in;
  the skill says how the user's opt-in reaches a worker, checked
  against the harness's docs on the day. How deep sub-agents nest is
  the harness's own limit, never set in a skill.

**Out (do not do):**
- The run's cap, the machine's measure, cargo's jobs per worker and the
  roles' table: crew#0003, in Shuyi Crew.
- Anything that runs Shuyi Crew: a step that names it opens "If Shuyi
  Crew is installed," (`cargo xtask check-siblings`); this ticket needs
  none.
- Choosing a model per ticket: the `model` line already does.

**Estimated size:** about 300 lines (code 80, tests 80, docs and
skills 140).

## Implementation steps

1. The frontmatter field in the ticket lint, with its tests.
2. `tickets/README.md`, `tickets/TEMPLATE.md` and the `write-ticket`
   skill; set the field on the open research tickets.
3. The `work-ticket` skill's part; `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] The ticket lint refuses `agents: 0` and `agents: 9`, and accepts a
      ticket without the field.
- [ ] `tickets/TEMPLATE.md` and `tickets/README.md` show the field and
      its default.
- [ ] The `work-ticket` skill lets a ticket of `agents: 4` start at most
      three sub-agents, and one of `agents: 1` none.
- [ ] Each open `Research:` ticket has `agents:` set, or its scope says
      why one is enough.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint's field (absent, 1, 8, 0, 9, not a number).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
