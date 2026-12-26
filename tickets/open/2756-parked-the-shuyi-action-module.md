---
id: "2756"
title: "The shuyi-action module: hits and hurts in real time, hitboxes and hurtboxes by team, harm through the game's math, knockback and invulnerable steps"
type: feature
milestone: "Engine: action RPGs"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1122", "2124", "2185", "2142", "2003"]
nick_input: none
completed:
---

# 2756 — The shuyi-action module: hits and hurts in real time

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0034](../../docs/adr/0034-action-rpgs-a-hero-in-real-time-loot-rolled-from-affix-tables-skills-with-cooldowns-and-packs-of-monsters.md)
§1–§3. Every real-time fighting game asks the same questions each step:
which hitbox touches which hurtbox, of which team, for the first time
this swing; what harm it does; which way the target is knocked; how
long it can't be hit again. The answers' numbers are the game's; the
bookkeeping is the engine's.

**Who uses it** (ADR-0033 §17's bar for engine work): action RPGs,
beat-'em-ups, platformers with enemies, twin-stick shooters, action
roguelites, top-down Zelda-likes.

It builds on 2137 (the tick simulation), 2139 (`Fx`) and 2170 (the
arena), all done, and on:

- 1122 (bodies and movers);
- 2185 (the pure kit in `shuyi_core::hits`: rect boxes by team,
  `resolve`, knockback and invulnerable steps). This module calls
  `resolve` and adds strikes, circles, pools and the game's math. It
  searches for no overlaps of its own;
- 2124 (its rule for a circle and a box);
- 2142 (`shuyi_core::stats`: `Stats` with pools and timed effects, so
  harm lands on a pool the game named);
- 2003 (module duties).

It needs nothing of `shuyi-rpg`: a platformer with enemies has no party
and no sheet. ADR-0034 §1 says the crate depends on `shuyi-rpg` for
sheets, pools and abilities. That was written before 2142 put pools in
the core. Abilities come with 2757, which adds the dependency then.

A hit may ask for hit-stop (2123's `Freeze`): see *Hit-stop from a
hit* in the scope.

Amended 2026-12-22 (audit): built on 2142's pools instead of `shuyi-rpg`, and on 2185's `resolve` instead of a second overlap search.

## Nick input

None.

## Scope

**In:**
- **The crate** `crates/action` (`shuyi-action`), with ADR-0009 §4's
  duties: depends on `shuyi-core` and `shuyi-assets` only; an
  empty `draw` feature (2762 fills it); metadata `kind`/`action-rpg`,
  `serves` top-down free and isometric; its `tools/layers.ron` line
  (pure, no floats); the `action` feature of `shuyi`; the catalog row
  (building, 2756, 2757, 2760–2762, 2764); the `action-rpg` answer of
  `kind` in `docs/modules.ron`; the README's first two sections; the
  skill (**from 1134, done**): `skills/shuyi-action/SKILL.md` in the
  pack's form, saying what this ticket built. It has no worked example
  yet, so its `metadata` has `waits_for: "2764"`: 2764 gives it its
  worked example and drops its id.
  2003's catalog has no building status (`shuyi_cli::catalog::Status`
  is ready, planned or parked): if it still has none, add
  `Status::Building`, named `building`, with its doc, the `status` line
  of `docs/modules.ron`'s header, *How to read it* in `docs/modules.md`
  and the `modules` schema (no break: `Status` is
  `#[non_exhaustive]` since 2086, done).
- **An amendment of ADR-0034 §1** (the `write-adr` skill): the crate
  depends on the core's stats (2142), and on `shuyi-rpg` from 2757 on.
- **`Hits`** in `shuyi_action::hit`: `step(world, bodies, &mut log) ->
  Vec<Hit>`:
  - it places each body's boxes in the world as 2185's `Hitbox` and
    `Hurtbox`, in body-id order, and calls `shuyi_core::hits::resolve`
    once. This crate defines no second box type. Teams, layers and
    invulnerable steps are 2185's;
  - **strikes:** a `StrikeId` is one swing or one missile, and a target
    is hit once per strike. `step` keeps, beside the list it hands to
    `resolve`, each hitbox's strike, so the hit id of a `HitEvent` names
    its strike. Read 2185's completion notes first: if its kit remembers
    strikes itself, use that; otherwise `Hits` keeps the set of (strike,
    target) and drops the pairs already in it. A strike that ends is
    forgotten;
  - **circles:** 2185's boxes are rects. A round hitbox (2757's areas,
    auras and missiles have a radius) goes into `resolve` as the rect
    round it, and its events are kept only where the circle overlaps the
    hurtbox, by the rule of 2124's `overlap_circle` (shared, not copied:
    make 2124's test of a circle and a box public if it isn't). A
    hurtbox is always a rect.
- **The game's numbers**: `trait ActionMath` with `harm(attacker,
  target, strike, rng) -> Harm { pool: PoolId, amount, effects }` (the
  effects are 2142's `EffectId`s), `avoid_chance(...) -> u8`,
  `knockback(...) -> FxVec2`, `invulnerable_steps(...) -> u16`, with
  defaults for tests that name no stat. It replaces the numbers of
  2185's `Hitbox` (`damage`, `knock`) and its `Health`, which this
  module doesn't read: the crate's docs say so.
- **Hit-stop from a hit. Either order with 2123:** if 2123 is done, add
  `ActionMath::hit_stop(attacker, target, strike) -> u16` (default 0).
  Each `Hit` carries it, and a sim that keeps 2123's `Freeze` holds it
  for that many steps (a hold during a hold keeps the longer one), with
  a test; if not, nothing to do (2123 adds it).
- **Results as events**: `ActionEvent::{Hit, Avoided, Fell, Knocked}`,
  harm taken from the target's `Stats` pool and its effects applied
  (2142). `Knocked` carries the knockback, and the game's controller adds
  it to its velocity, as 2185 says: 1122's `Mover` has none of its own.
- Determinism: the same seed and inputs give the same events and hash
  (a replay test over 600 steps of two teams fighting).

**Out (do not do):**
- skills and projectiles (2757), spawners and aggro (2760), moving to a
  pointed place (2761), the HUD (2762);
- the game's formulas;
- physics bodies (1128) as targets.

## Implementation steps

1. The crate, its duties and the ADR's amendment.
2. `Hits::step` over 2185's `resolve`, with strikes.
3. Circles.
4. `ActionMath`, events, harm on a `Stats` pool, knockback, hit-stop.
5. The replay test, its test controller adding the knockback.

## Acceptance criteria

- [ ] A strike hits a target once, however many steps they overlap.
- [ ] Bodies of the same team never hit each other.
- [ ] A target is not hit during its invulnerable steps.
- [ ] A round hitbox whose rect touches a hurtbox's corner, but whose
      circle doesn't, hits nothing.
- [ ] A body knocked toward a wall by the test controller never ends
      inside it (1122's mover resolves the move).
- [ ] `crates/action` defines no hitbox or hurtbox type and doesn't
      depend on `shuyi-rpg` (`tools/layers.ron`, `check-layers`).
- [ ] If 2123 is done: a hit whose `hit_stop` is 6 holds a test sim's
      `Freeze` for 6 steps.
- [ ] The replay test gives the same hash list twice, and on wasm32.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: strike memory, circles, teams, invulnerability, harm on a pool.
- Integration: the replay test; the golden hashes on native and wasm32.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
