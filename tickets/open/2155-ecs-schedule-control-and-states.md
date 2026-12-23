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

**A resource keeps no change tick today.** `Slot<T>`
(`crates/ecs/src/resource.rs`) is an `Option<RefCell<T>>`, and `ResMut`'s
`DerefMut` stamps nothing, so no condition can tell that a resource
changed. ADR-0189 §3 makes change ticks part of the dump and the hash (a
write waiting at a save would be lost otherwise), so adding them changes
both.

Amended 2026-12-22 (audit): resources get change ticks as a first step,
the split says what goes with the states, and `check` runs a schedule that
can fail.

## Nick input

None.

## Scope

**In:**
- **Change ticks on resources**, the first step:
  - a slot keeps a `column::Ticks` (added, changed) beside its value.
    `insert_resource` stamps both. `ResMut` stamps `changed` when it is
    written through, as `Mut` does, and a read through it stamps
    nothing. `World::resource_mut` takes `&self`; the `Cell` in `Ticks`
    allows it;
  - `clamp_ticks` and `World::clone` cover them, and `Res::is_changed`
    answers inside a system;
  - the dump gains `resource_ticks: {"clock": (added: 0, changed: 3)}`
    after `resources`, in the form 2181 leaves (2108 is blocked by it).
    A dump without the field, 0.1.0's, loads with each resource stamped
    at the dump's own tick, so nothing written before the save is
    missed. The pinned world hash changes: a `Breaking:` line;
  - the docs say that a resource written every step, a step's input for
    one, always reads as changed.
- **Run conditions:** `.run_if(cond)`, where a condition is a plain
  `fn(&World) -> bool` that reads resources only, plus `in_state(S)`,
  `resource_changed::<R>()` and `on_message::<T>()`.
  `resource_changed` also needs to know since when, so the schedule hands
  its own conditions the `SystemTicks` of the system they guard.
  **Either order with 2154:** if 2154 is done, add `on_message`; if
  not, nothing to do (2154 adds `on_message` beside its messages).
- **Sets:** named sets, ordered against each other with 2107's cycle
  check, a condition on a set applying to all its systems. It is asked
  for each system of the set, right before that system, with that
  system's last run: systems of one set may have run last at different
  steps, and none misses a change.
- **One-shot systems:** `world.register_system(name, system) ->
  SystemId`, stable across save and load because it is keyed by name;
  `Commands::run_system(id)` runs it at the command's next apply point.
- **Systems that fail:** a system may return `Result<(), EcsError>`. In
  a turn game an error refuses the whole command: the world rolls back
  to the command's start and the error is the refusal (2108's
  `EcsRules`). 2108's `EcsRules::check` runs no schedule: for a schedule
  with a system that can fail, this ticket makes `check` run it on a
  clone of the world too, so `check` and `apply` agree, with a test
  (`check` takes `&self`, so it builds its schedule with the function
  2108's adapters are given). In a tick game it is logged with the step and the step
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
- **Either order with 2192:** if 2192 is done, a set ordered after itself gives `ScheduleError::OrderedAfterItself`, as a system does, and its check of a loaded stamp's age covers `resource_ticks` too; if not, nothing to do (2192 gives a set's self-loop that error, and checks the resources' stamps, when it lands).

**Out (do not do):**
- script systems (2156). **Either order with 2156:** if 2156 is done, a
  script that runs out of steps fails through `EcsError` with a test; if
  not, nothing to do (2156 fails through `EcsError` when it lands).
- the app's own states (menus, pause): the screen stack, unchanged;
- custom executors and system piping: a follow-up if a game asks;
- run conditions that read the clock or input directly: a condition
  reads resources only, and input reaches the world as a step's input.

**Estimated size:** about 1,800 lines (code 880, tests 740, docs 180).

**Split:** past 1,000 lines, split off states (step 7, with `in_state`)
into a new ticket, blocked by this one and 2167. The rest needs nothing
of 2167. The estimate is already past the 1,500 lines a PR may have, so
plan for the split at the start.

## Implementation steps

1. Read ADR-0189 §3, §7 and §8, and 2107's, 2108's and 2167's code.
2. Add the change ticks to resources, the dump, the load and the hash.
3. Add conditions and sets to the schedule builder; reuse the cycle
   check.
4. Add the system registry and `run_system`.
5. Add `Result`-returning systems and the two error policies; add the
   rollback to `EcsRules`.
6. Add `Startup`.
7. Add `State`, `NextState`, the transition point, `OnEnter`/`OnExit`
   schedules, `in_state`, sub-states, computed states and
   `DespawnOnExit`.
8. Write the docs page: a card game's turn phases as a state.

## Acceptance criteria

- [ ] A system with a false condition doesn't run, and a set's
  condition stops all its systems.
- [ ] A system guarded by `resource_changed::<R>()` runs after a write of
  `R` and not after a read through `ResMut<R>`; two systems of one set
  that last ran at different steps each see the change once.
- [ ] A write made after its reader ran, saved and loaded before the next
  step, is still changed to that reader.
- [ ] A dump without `resource_ticks` loads, and every resource in it
  reads as changed once.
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

- Unit: a resource's stamps and their clamp, each condition, sets, the
  registry, both error policies, each kind of state.
- Property: random sequences of transitions give the same hash in the
  serial and parallel schedules.
- Snapshot / integration: a turn-phase fixture replayed from a record.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
