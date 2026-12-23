---
id: "4104"
title: "Juice presets: named impacts (hit, kill, pickup, boss hit, explode) that combine a shake, a flash and a sound in one call, under the player's motion and flashing settings"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4155"]
nick_input: none
completed:
---

# 4104 — Juice presets

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

The first pieces of game feel exist: `Ctx::shake` and `Ctx::flash` (2340
and 4153, done) and sound cues. Particles and hit-stop join them in either
order (Scope). Without one call that combines them, agents skip the feel,
or hand-roll effects.

The engine already applies the player's settings to every shake and flash
(`Effects::play`, `crates/ui/src/game/effects.rs`): reduced motion drops
shakes and leaves flashes, the shake strength scales a shake, and the
flashing setting, when off, holds a flash to `GENTLE_FLASH`. The presets
add no rule of their own.

Amended 2026-12-22 (audit): particles are an either-order part and no blocker, and the criteria follow the engine's rule, under which reduced motion stops shakes and not flashes.

## Nick input

`None.`

## Scope

**In:**
- A `.juice.ron` of named impacts; one call from a screen or a stage
  triggers the set.
- It calls `Ctx::shake` and `Ctx::flash`, and reads no setting itself.
- 4155 first: it makes a small shake move the frame at all, which the
  presets are tuned against.
- **Either order with 2103:** if 2103 is done, an impact may name an
  emitter, and the five defaults have their bursts; if not, 2103 adds both.
- **Either order with 2123:** if 2123 is done, impacts may hit-stop; if
  not, 2123 adds it.
- Five defaults in the template.

**Out (do not do):**
- Camera feel (2362). Screen effects (3237).

## Implementation steps

1. Add the asset kind in `crates/assets` with its `Format`, fuzz-style test, golden row (`juice: ron`) and fuzz registry entry (ADR-0007), and the trigger in shuyi-ui.
2. Ship the five defaults in the template.
3. Write tests that an impact's parts are present, and what is left of them under each setting.

## Acceptance criteria

- [ ] Under reduced motion, or with the shake strength at 0, nothing shakes, and the flash and the sound still play.
- [ ] With flashing off, no impact's flash is stronger than `GENTLE_FLASH`.
- [ ] An impact shows in a frame-png golden.
- [ ] `shuyi check` validates impact names.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Scene and golden tests; a test for each of the three settings.

## Completion notes

*(Filled in by the session that completes the ticket.)*
