---
id: "4104"
title: "Juice presets: named impacts (hit, kill, pickup, boss hit, explode) that combine a shake, a flash, a particle burst, a sound and a hit-stop, and honour reduced motion"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2340", "4153", "2103", "4155"]
nick_input: none
completed:
---

# 4104 — Juice presets

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

The pieces of game feel land in the sprint: shake and flash (2340, 4153),
particles (2103), hit-stop (2123), sound presets. Without one call that
combines them, agents skip the feel, or hand-roll shakes and flashes
that ignore the player's settings.

## Nick input

`None.`

## Scope

**In:**
- A `.juice.ron` of named impacts; one call from a screen or a stage
  triggers the set.
- 2340's reduced-motion, shake-strength and flash settings respected.
- 4155 first: it makes a small shake move the frame at all, which the
  presets are tuned against.
- **Either order with 2123:** if 2123 is done, impacts may hit-stop; if
  not, 2123 adds it.
- Five defaults in the template.

**Out (do not do):**
- Camera feel (2362). Screen effects (3237).

## Implementation steps

1. Add the asset kind in `crates/assets` with its `Format`, fuzz-style test, golden row (`juice: ron`) and fuzz registry entry (ADR-0007), and the trigger in shuyi-ui.
2. Ship the five defaults in the template.
3. Write scene tests that an impact's parts are present, and absent under reduced motion.

## Acceptance criteria

- [ ] Under reduced motion no shake or flash is drawn and the sound still plays.
- [ ] An impact shows in a frame-png golden.
- [ ] `shuyi check` validates impact names.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Scene and golden tests; a settings test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
