---
id: "2765"
title: "Turn order by speed: an energy schedule where faster actors act more often, with ties broken by a fixed rule"
type: feature
milestone: "Engine: roguelikes"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2765 — Turn order by speed

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found on 2026-10-22 when Nick asked for roguelikes again and the
backlog was checked for gaps
([ADR-0033](../../docs/adr/0033-dungeon-crawlers-a-labyrinth-of-cells-and-walls-a-view-as-plain-data-skins-from-lines-to-3d-and-a-party-of-any-size.md)
§17's bar). 2735's roguelike moves every foe once per hero command, in
the order they were placed. Most roguelikes let a fast creature act
twice for a slow one's once: each actor gains energy by its speed each
tick of game time and acts when it has enough. Tactics games with a
charge time (Final Fantasy Tactics) and some crawlers' battles order
turns the same way.

**Who uses it**: roguelikes, tactics games with charge time, turn-based
battles ordered by speed, and simulation games with actors on different
clocks.

It is pure bookkeeping in `shuyi-core`; no other ticket is needed first.

Amended 2026-12-22 (audit): `next` answers `None` when nobody can act, where the first text had no answer.

## Nick input

None.

## Scope

**In:**
- **`Schedule<K>`** in `shuyi_core::schedule`, over the game's actor
  keys `K: Ord + Copy`:
  - `add(key, speed: u16)`, `remove(key)`, `set_speed(key, speed)`;
  - `next() -> Option<K>`: advances game time to the moment an actor's
    energy reaches the threshold (a setting, default 100, 0 refused by
    the constructor), and returns it. It is `None`, and no time passes,
    when no actor is at the threshold and none has a speed above 0: the
    last foe is gone, or everyone left is stunned;
  - it jumps, never steps tick by tick: the least `ceil((threshold -
    energy) / speed)` over the actors with a speed (0 for one already at
    the threshold), then `speed * ticks` added to each. One call is one
    or two passes over the actors, whatever the numbers;
  - an actor at speed 0 keeps its energy and gains none;
  - the caller then calls `spent(key, cost)` with its action's cost
    (default the threshold), so a quick action costs less. A cost of 0
    is an error, since the same actor would act forever. A cost over the
    threshold leaves the energy below zero, so it is an `i64`;
  - `next` again before `spent` returns the same actor, and no time
    passes;
  - ties: the actor with the most energy first, then by a fixed rule:
    the order added (default) or the key's order;
  - `time()`: the game time so far;
  - integer only, no floats; `hash()`; serialisable for the save.
- A doc test with a hero at speed 100 and a foe at 200 acting twice per
  hero turn.
- 2735 needs no change: its foes keep their simple order, and 2768
  moves the roguelike template onto this schedule.

**Out (do not do):**
- what speed means for a game (its numbers);
- real-time turn bars drawn on screen (a game's or a skin's).

## Implementation steps

1. `Schedule` and its tie rules.
2. Tests and the doc test.

## Acceptance criteria

- [ ] Over 10 000 actions, an actor at twice another's speed acts
      twice as often (exactly, with the default threshold).
- [ ] An empty schedule, and one whose actors all have speed 0, give
      `None`, and `time()` doesn't move.
- [ ] `next` twice without `spent` gives the same actor; `spent(key, 0)`
      and a threshold of 0 are refused.
- [ ] Ties follow the documented rule (tests).
- [ ] The same adds and costs give the same order and hash.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: speeds, costs, ties, removal mid-round.
- Property: no actor waits more than `threshold / speed + 1` ticks of
  game time between actions with the default cost. For random speeds and
  costs, the order and `time()` equal those of a tick-by-tick schedule
  written in the test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
