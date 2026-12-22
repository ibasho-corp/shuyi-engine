---
id: "2155"
title: "Schedule control and states in shuyi-ecs: run conditions, named sets, one-shot systems by id, systems that fail, and phase states with enter and exit systems"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2107", "2108", "2167"]
nick_input: none
completed:
---

# 2155 — Schedule control and states in shuyi-ecs

## Context

2107's schedule orders systems with `before` and `after` and runs every
system every time. 2108 runs it per command (turn games, through
`EcsRules`) or per step (tick games). The Bevy coverage audit of
2026-11-28 (`docs/ROADMAP.md`, *Bevy's game coverage*) found that an
ECS game split into phases needs more: a card game's draw, main, combat
and end phases, a tactics game's rounds, a roguelike's floor and shop.
Without it each game writes its own phase code around the schedule.

Bevy has:

- run conditions and system sets
  (`crates/bevy_ecs/src/schedule/condition.rs`, `set.rs`;
  `examples/ecs/run_conditions.rs`);
- one-shot systems registered and run by id
  (`crates/bevy_ecs/src/system/system_registry.rs`;
  `examples/ecs/one_shot_systems.rs`);
- fallible systems with an error policy
  (`crates/bevy_ecs/src/error/`; `examples/ecs/error_handling.rs`,
  `fallible_params.rs`);
- states with `OnEnter`, `OnExit`, sub-states, computed states and
  entities that despawn on exit (`crates/bevy_state/src/`;
  `examples/state/*.rs`, `examples/ecs/state_scoped.rs`).

The screen stack (`crates/ui/src/screen.rs`) stays the app's structure:
menus, pause and the game. This ticket is the rules' side, inside the
world, and it must keep the world's hash the same on every run.

**From 2904 (done):**
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§7 gives both stores one rule for a state change: one transition point
a step (first in the step, or at the end of a command), exit before
enter, hooks in registration order, then things in id order. 2167
builds it store-free in `shuyi_core` (`Phase<S>`, `Hooks<W, S>`), and a
thing's own state is 2143's `Machine<S>`; this ticket's states wrap
`Phase` and `Hooks`, with schedules as the
hooks. ADR-0189 wins where it differs from this ticket's shape.

## Nick input

None.

## Scope

**In:**
- **Run conditions:** `.run_if(cond)`, where a condition is a plain
  `fn(&World) -> bool` that reads resources only, plus `in_state(S)`,
  `resource_changed::<R>()` and `on_message::<T>()`.
  **Either order with 2154:** if 2154 is done, add `on_message`; if
  not, nothing to do (2154 adds `on_message` beside its messages).
- **Sets:** named sets, ordered against each other with 2107's cycle
  check, a condition on a set applying to all its systems.
- **One-shot systems:** `world.register_system(name, system) ->
  SystemId`, stable across save and load because it is keyed by name;
  `Commands::run_system(id)` runs it at the command's next apply point.
- **Systems that fail:** a system may return `Result<(), EcsError>`. In
  a turn game an error refuses the whole command: the world rolls back
  to the command's start and the error is the refusal (2108's
  `EcsRules`). In a tick game it is logged with the step and the step
  goes on. **Either order with 2168:** if 2168 is done, its transform
  system also returns a loop of parents as an `EcsError`, with a test;
  if not, nothing to do (2168 returns it through `EcsError` when it
  lands after this ticket).
- **Startup:** a `Startup` set run once from the game's `Start`.
- **States:** `State<S>` and `NextState<S>` as resources, over 2167's
  `Phase<S>`. A transition applies at one fixed point per command or
  step (in a tick game, the step's fixed start, 2108), running
  `OnExit(old)` then `OnEnter(new)` schedules, each in the order added;
  a transition asked for inside them applies at the next point. An
  entity's own state is 2143's `Machine<S>` in a component, with one
  system over it in id order. This ticket adds no third state type.
  **Either order with 2143:** if 2143 is done, the module docs show that
  system with a test; if not, nothing to do (2143's docs show the pass).
  Sub-states exist only while their parent
  state has a given value; computed states are pure functions of their
  sources. `DespawnOnExit(S)` removes tagged entities in `Commands`
  order. All of it is saved and hashed.
- New public types follow ADR-0039: `EcsError` is `#[non_exhaustive]`.
- **Either order with 2192:** if 2192 is done, a set ordered after itself gives `ScheduleError::OrderedAfterItself`, as a system does; if not, nothing to do (2192 gives a set's self-loop that error when it lands).

**Out (do not do):**
- script systems (2156). **Either order with 2156:** if 2156 is done, a
  script that runs out of steps fails through `EcsError` with a test; if
  not, nothing to do (2156 fails through `EcsError` when it lands).
- the app's own states (menus, pause): the screen stack, unchanged;
- custom executors and system piping: a follow-up if a game asks;
- run conditions that read the clock or input directly: a condition
  reads resources only, and input reaches the world as a step's input.

**Estimated size:** about 1,500 lines (code 750, tests 600, docs 150).

**Split:** past 1,000 lines, split off states (the last bullet) into a
new ticket.

## Implementation steps

1. Read ADR-0189 §7 and §8, and 2107's, 2108's and 2167's code.
2. Add conditions and sets to the schedule builder; reuse the cycle
   check.
3. Add the system registry and `run_system`.
4. Add `Result`-returning systems and the two error policies; add the
   rollback to `EcsRules`.
5. Add `Startup`.
6. Add `State`, `NextState`, the transition point, `OnEnter`/`OnExit`
   schedules, sub-states, computed states and `DespawnOnExit`.
7. Write the docs page: a card game's turn phases as a state.

## Acceptance criteria

- [ ] A system with a false condition doesn't run, and a set's
  condition stops all its systems.
- [ ] A one-shot system runs by id after a save and load.
- [ ] In a turn game, a system's error refuses the command and the
  world's hash equals the one before it.
- [ ] A transition from `Draw` to `Main` runs `OnExit(Draw)` then
  `OnEnter(Main)`, once, and removes the `DespawnOnExit(Draw)` entities.
- [ ] A computed state follows its source in the same command.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each condition, sets, the registry, both error policies, each
  kind of state.
- Property: random sequences of transitions give the same hash in the
  serial and parallel schedules.
- Snapshot / integration: a turn-phase fixture replayed from a record.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
