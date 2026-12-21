---
id: "2934"
title: "Research: Talos Engine and the AI game makers of late 2026 that 2924 missed, against Shuyi as it is and as planned, and a ticket for each gap that had none"
type: research
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: decision
completed: 2026-12-21
---

# 2934 — Research: Talos Engine and the AI game makers of late 2026

## Context

Nick, 2026-12-21: compare the engine, as it is and as planned, against
Talos Engine (`https://talosengine.ai/`) and the other new AI "vibe
coding" game engines that research 2924
([`docs/research/2924-agentic-engines.md`](../../docs/research/2924-agentic-engines.md),
2026-11-28) didn't cover, with five agents. His standing rule
(`docs/decisions.md`, 2026-11-28): assume nothing about Shuyi being
ahead, and every gap is one.

## Nick input

**Decision:** the report's section 5 asks him whether parked work that
keeps Shuyi behind (real-time games, the editor, 3D, generated art,
mobile, the profiler, accounts, hosting) should unpark. Ticket 2896 asks
whether the skill pack may be listed in public directories.

## Scope

**In:**
- Talos Engine in depth: what ships, what is promised, pricing.
- A sweep of hosted AI game makers and one of open-source agent-first
  engines, harnesses and benchmarks, each name grepped against `docs/`
  and `tickets/` so nothing 2924 covered is repeated.
- Shuyi's own map, today and planned, from the repository.
- A synthesis: a matrix, a ranked gap list checked against open tickets
  and recorded decisions, and questions for Nick.
- A ticket for each gap with no ticket and no decision against it.

**Out (do not do):**
- Installing or running any competitor.
- Unparking anything: that is Nick's.

## Implementation steps

1. Five agents: Talos; hosted makers; open-source; Shuyi's map; synthesis.
2. The report, `docs/research/2934-ai-engines-december-2026.md`.
3. The tickets (`write-ticket`), and the roadmap's section for them.

## Acceptance criteria

- [x] The report covers Talos and at least six products not in 2924.
- [x] Each gap names its open ticket, its parking, its decision conflict, or a new ticket.
- [x] A ticket for each gap with no ticket and no decision against it.
- [x] The questions for Nick are listed in the report's section 5.

## Tests required

- None (research): the ticket lint and the docs gates check the files.

## Completion notes

Five agents (Nick's count), at engine commit `a6eb06252`. The report is
`docs/research/2934-ai-engines-december-2026.md`. Talos Engine (Cadarn,
announced 2026-12-15, closed, invite-only, Windows) is the nearest to
Shuyi's own aim: an agent harness built into the engine, with a critic on
every write, a goal-walking playtester and desync tools. The largest gaps
it and the hosted makers (Astrocade, Google Playground, Pillowfort, Nilo,
Gambo) show are parked or conflict with a decision: real-time games
(D-2026-12-16.6), generated art and music (D-2026-12-14.9), hosting and a
gallery (D-2026-11-28.31), the editor, 3D and mobile. The report's
section 5 asks Nick about each.

No cold read ran on the new tickets: the five agents Nick allowed were
spent on the research, and each worker's §0 question pass runs at pickup.

Book: none, research only.
Skills: none, research only.

Follow-ups: 4064, 4065, 4066, 4067, 4068, 4069, 4314, 3388, 3854, 4154, 2896.
