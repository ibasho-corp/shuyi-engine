---
id: "2185"
title: "Parked: Hits and hurts for tick games: hitboxes and hurtboxes by team, health, damage events, knockback and invulnerable steps, as a pure kit in `shuyi_core::hits`"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["1122"]
nick_input: none
completed:
---

# 2185 — Hits and hurts for tick games

> **Parked** (Nick, 2026-12-16, `docs/decisions.md`, D-2026-12-16.6): genre coverage waits until Shuyi Crew and Shuyi Studio are fully ready, so the sprint of 2026-12-15's free movement, its action kit and its 3D slice pause. Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Every action game needs damage. The ticket for it, 2756 (the
shuyi-action module: "hits and hurts in real time, hitboxes and
hurtboxes by team, harm through …"), waits on 1119, 1122, 2124 and
2745 (the shuyi-rpg module), and 2745 waits on 2142 (stats). That is
four xhigh tickets before a shooter can hurt anything.

This is 2756's pure core, split out: plain values and one resolve
function over 1122's boxes, with no stats, no module and no RPG maths.
2756 then builds its module on it, and keeps 2745 for its pools (the
sprint's ticket PR added 2185 to 2756's `blocked_by`).

## Nick input

`None.`

## Scope

**In:**
- `crates/core/src/hits.rs`: `Hitbox { rect, team, damage, knock }`,
  `Hurtbox { rect, team, invulnerable_steps }`, `Health { now, max }`,
  a `TeamMask` that meets the way 1122's `CollisionLayers` do, and a
  pure `resolve(hits, hurts) -> Vec<HitEvent>`: each pair at most once
  a step, events in (hurt id, hit id) order.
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
- Projectiles (2186). The HUD (4102). Sounds and shakes on a hit (the
  game plays them from events; 4104's juice).

**Estimated size:** about 900 lines (code 350, tests 400, docs 150).

## Implementation steps

1. Write the module doc with ADR-0004 §4's kit notes; add `crates/core/src/hits.rs` and export it.
2. Write `resolve` with team masks, the once-a-step rule and the event order.
3. Add invulnerable steps and knockback, with unit tests.
4. Use it in 1119's tick example: a dot that hurts a second dot, with a replay golden.

## Acceptance criteria

- [ ] A hurtbox in its invulnerable steps gets no event (property test, 10,000 cases).
- [ ] The same inputs give the same events and health on desktop and wasm32 (replay golden in CI's determinism job).
- [ ] `cargo xtask check-layers` passes: no float in the kit.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Unit and property tests in shuyi-core; a replay golden of the example.

## Completion notes

*(Filled in by the session that completes the ticket.)*
