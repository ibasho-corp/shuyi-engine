---
id: "2187"
title: "Waves, encounters and bosses in phases for tick games: spawn scripts as data, phases by health, an emitter and a state machine per phase"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2143", "2185", "2186"]
nick_input: none
completed:
---

# 2187 — Waves, encounters and boss phases

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo uses it for its foes and its boss (3622 and 3623).

> **Unparked** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.3): real-time work starts once 0.1.0 is out. It no longer waits for Shuyi Crew and Shuyi Studio. It waits for the release through the tickets in `blocked_by`.

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

An action game's levels are encounters, and its climax is a boss that
changes how it fights as it is hurt. Spawners with aggro tables (2760)
sit deep in the ARPG chain. 2143 gives deterministic state machines,
which this builds on.

## Nick input

`None.`

## Scope

**In:**
- A `.waves.ron` asset kind: wave steps that spawn what, where and
  when, started by time or by an encounter trigger (1122's `Trigger`).
- A `BossPhases` table: health thresholds to a phase, each naming a
  2186 emitter and a 2143 state machine.
- Events in the scene: `wave_started`, `wave_cleared`, `boss_phase`,
  `boss_defeated`, so the HUD (4102), `verify --complete` (4002) and the
  graders read them through the contract.

**Out (do not do):**
- Spawners with aggro tables (2760). Navigation (2106). A level editor.

**Estimated size:** about 900 lines (code 350, tests 350, docs 200).

## Implementation steps

1. Add `crates/core/src/waves.rs` (pure) and the asset kind in `crates/assets` with its `Format`, fuzz-style test, golden row (`waves: ron`) and fuzz registry entry (ADR-0007, `docs/formats.md`'s *Fuzzing*).
2. Add the boss phase machine over 2143, with tests of thresholds crossed in either direction.
3. Put the events in the scene's data.
4. Document it in the stage-field skill.

## Acceptance criteria

- [ ] A boss crossing 66% and then 33% health emits `boss_phase` 2 and 3 exactly once each, even when healed back over a threshold.
- [ ] A wave file replays to the same spawn list (golden).
- [ ] The events appear in `scene` through the MCP contract (contract test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Unit tests; a replay golden; a contract test reading the scene's events.

## Completion notes

*(Filled in by the session that completes the ticket.)*
