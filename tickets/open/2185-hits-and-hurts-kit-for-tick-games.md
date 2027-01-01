---
id: "2185"
title: "Hits and hurts for tick games: hitboxes and hurtboxes by team, health, damage events, knockback and invulnerable steps, as a pure kit in `shuyi_core::hits`"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1122"]
nick_input: none
completed:
---

# 2185 — Hits and hurts for tick games

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo uses it for its foes and its boss (3622 and 3623).

> **Unparked** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.3): real-time work starts once 0.1.0 is out. It no longer waits for Shuyi Crew and Shuyi Studio. It waits for the release through the tickets in `blocked_by`.

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Every action game needs damage. The ticket for it, 2756 (the
shuyi-action module: "hits and hurts in real time, hitboxes and
hurtboxes by team, harm through …"), is a whole module over 1122, 2124
and 2142's stats: too much to stand between a shooter and its first hit.

This is 2756's pure core, split out: plain values and one resolve
function over 1122's boxes, with no stats, no module and no RPG maths.
2756 then builds its module on it, with 2142's pools: it calls `resolve`,
keeps round hitboxes on top, and puts its own `ActionMath` in place of
`damage`, `knock` and `Health`.

A sword's box is out for several steps. If the kit remembers nothing
between steps, a 10-step swing over a target with no invulnerable steps
hurts it 10 times, and each game writes the same memory to stop that. So
the kit keeps it: a swing or a shot is one *strike*, and a strike hits a
target once.

Amended 2026-12-22 (audit): a strike hits a target once, however many steps
they overlap, and 2756 builds on this kit without `shuyi-rpg`.

## Nick input

`None.`

## Scope

**In:**
- `crates/core/src/hits.rs`: `Hitbox { strike, rect, team, damage,
  knock }`, `Hurtbox { id, rect, team, invulnerable_steps }`, `Health {
  now, max }`, and a `TeamMask` that meets the way 1122's
  `CollisionLayers` do. The game gives the ids: a `StrikeId` for each
  swing or shot, and a `HurtId` that stays the target's from step to
  step.
- `resolve(hits, hurts, &mut struck) -> Vec<HitEvent>`: a strike hits a
  target once, even with two boxes on it in one step (the first in the
  slice counts). Events come in (`HurtId`, `StrikeId`) order, and each
  names both.
- `Struck`, the memory: a plain, serde, ordered set of (`StrikeId`,
  `HurtId`) in the game's state. `Struck::end(strike)` forgets a finished
  strike, so the state doesn't grow. A target that was invulnerable when
  a strike touched it isn't remembered: the strike can still hit it later.
  A hazard that hurts again and again gives a new strike each time.
- Invulnerable steps counted with `shuyi_core::timer` (2115).
- Knockback as a vector on the `HitEvent`. 1122's `Mover` has no
  velocity of its own (it moves by what it is given), so the game's
  controller adds the knockback to its velocity (3610's top-down
  controller does, and its test shows it).
- Fixed point only (2139's `Fx`, `FxVec2`); no float (the layers' float
  ban). Plain values, no arena or ECS (ADR-0004 §4's kit rule).
- New public types follow ADR-0039: `#[non_exhaustive]` with
  constructors that take no two neighbouring numbers (ADR-0151).


**Out (do not do):**
- Stats, modifiers and pools (2142). Skills and cooldowns (2757).
- Projectiles, and ending a shot on what it hits (2186). The HUD (4102). Sounds and shakes on a hit (the
  game plays them from events; 4104's juice).

**Estimated size:** about 1,000 lines (code 400, tests 450, docs 150).

## Implementation steps

1. Write the module doc with ADR-0004 §4's kit notes; add `crates/core/src/hits.rs` and export it.
2. Write `resolve` with team masks, `Struck` and the event order.
3. Add invulnerable steps and knockback, with unit tests.
4. Use it in 1119's tick example: a dot that hurts a second dot, with a replay golden.

## Acceptance criteria

- [ ] A hurtbox in its invulnerable steps gets no event (property test, 10,000 cases).
- [ ] A hitbox over one hurtbox for 10 steps, with 0 invulnerable steps,
      gives one event; a second strike gives a second one, and so does the
      same id after `Struck::end`.
- [ ] A strike that first touches an invulnerable target hits it on the
      first step it isn't.
- [ ] The same inputs give the same events and health on desktop and wasm32 (replay golden in CI's determinism job).
- [ ] `cargo xtask check-layers` passes: no float in the kit.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Unit and property tests in shuyi-core; a replay golden of the example.

## Completion notes

*(Filled in by the session that completes the ticket.)*
