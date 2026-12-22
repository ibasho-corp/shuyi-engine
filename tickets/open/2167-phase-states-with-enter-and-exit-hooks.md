---
id: "2167"
title: "A stage's state machine in shuyi-core: Phase<S> with enter and exit hooks at one point a step, and Watched<S> for a thing's own state"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2167 — A stage's state machine in shuyi-core

## Context

[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§7 (ticket 2904) answers *enter and exit hooks when a state changes*
for both stores, with one rule: one transition point a step, exit
before enter, hooks in registration order, then things in id order.
Bevy has `State`, `NextState`, `OnEnter` and `OnExit`; Godot games
write a state machine of nodes. A turn game's phases (draw, main, end)
and a tick stage's (countdown, play, round over) need the same, and
today each game writes its own transition code.

The sketch is `research/ecs/src/sketches/hooks.rs` (a stage's state 45
code lines, a thing's state 22, with tests), in 2904's harness. Once
2705's last commit deletes the harness, read it at the commit
`docs/research/ecs.md` links.

It is a kit by the kit rule (ADR-0189 §4): generic over the world `W`
and the id, it names no `Arena`, `Id<T>`, `World` or `Entity`. 2155's
`State`, `NextState`, `OnEnter` and `OnExit` in `shuyi-ecs` wrap this
rule, with schedules as the hooks.

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::phase`**, a module of its own, `no_std` with `alloc`:
  - `Phase<S> { now: S, next: Option<S> }`: a stage's state and the one
    asked for. Step code, a command or a system sets `next`; nothing
    else changes `now`;
  - `Hooks<W, S>`: enter and exit hooks per state, each a `fn(&mut W)`,
    added at setup with `on_enter(state, hook)` and `on_exit(state,
    hook)`. Hooks are code: never saved, never hashed;
  - `Hooks::apply(&self, world: &mut W, phase: fn(&mut W) -> &mut
    Phase<S>)`: if `next` is set, swaps it into `now`, runs the old
    state's exit hooks, then the new state's enter hooks, each in the
    order added. A hook that sets `next` again is applied at the next
    point, never inside this one. A stage calls `apply` once, first in
    each step (tick games) or at the end of each command (turn games);
  - `Watched<S> { now: S, was: S }` for a thing's own state, with
    `take_change(&mut self) -> Option<(S, S)>`: the change since the
    last pass, `(old, new)`, catching `was` up;
  - the pass over many things stays the game's: an arena stage walks its
    things in id order and calls its hook for each change (15 lines in
    the sketch), and the module's docs show it.
- serde on `Phase<S>` and `Watched<S>`, so the state is hashed and
  saved with the stage.
- `Phase<S>` and `Watched<S>` are plain structs with public fields, left
  exhaustive and listed in `tools/exhaustive.ron` as `plain`;
  `Hooks<W, S>` keeps its fields private (ADR-0039).
- **No feature**, as 2166 says of its queue: a small generic a game that
  never names it doesn't compile.
- The module's docs: a turn game with three phases, and an arena stage
  whose things change state, each with the rule above.
- **The skill pack:** `skills/shuyi-stage-field/SKILL.md` and
  `skills/shuyi-stage-grid/SKILL.md` name `Phase` where they teach a
  stage's flow, in a line each.

**Out (do not do):**
- `State<S>`, `NextState<S>`, `OnEnter`, `OnExit`, sub-states and
  computed states in `shuyi-ecs`: 2155, blocked by this ticket, wraps
  this rule;
- the ECS's system over `Watched<S>`: 2155 or the game's own (21 lines
  in the sketch);
- the app's own states (menus, pause): the screen stack
  (`crates/ui/src/screen.rs`), unchanged;
- an event queue: 2166.

**Estimated size:** about 450 lines (code 120, tests 200, docs 130).

## Implementation steps

1. Read ADR-0189 §4 and §7, and the sketch
   `research/ecs/src/sketches/hooks.rs` with its tests.
2. Write `crates/core/src/phase.rs` from it, with doc examples.
3. Add it to `crates/core/src/lib.rs` and to the prelude if the prelude's
   rule takes it; list `Phase` and `Watched` in `tools/exhaustive.ron`.
4. Write the tests below.
5. Update the skills, then run the gates.

## Acceptance criteria

- [ ] A change runs the old state's exit hooks before the new state's
      enter hooks, each in the order added.
- [ ] A hook that asks for another state is applied at the next point,
      not inside the current one.
- [ ] An arena pass over `Watched` things calls its hook in id order.
- [ ] Two runs of a stage that changes phase and things' states give
      one hash list, and a stage saved to RON between steps and read
      back steps on with the same hashes.
- [ ] `shuyi-core` builds for `thumbv7em-none-eabihf` with it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: exit before enter; registration order; no `next`, no hooks; a
  hook asking for a state; `take_change`.
- Property: random requests over a few steps give the same hash twice.
- Snapshot / integration: the save-and-step-on test above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
