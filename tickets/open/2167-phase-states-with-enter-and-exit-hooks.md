---
id: "2167"
title: "A stage's phases in shuyi-core: Phase<S> with enter and exit hooks at one point a step"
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

# 2167 — A stage's phases in shuyi-core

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

The sketch also has `Watched<S>`, for a thing's own state. That is left
out. 2143's `Machine<S>` holds the same (the state, and the one before)
and its `go` returns the change, so one thing's state has one type.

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
    each step (tick games) or at the end of each command (turn games).
- serde on `Phase<S>`, so the phase is hashed and saved with the stage.
- `Phase<S>` is a plain struct with public fields, left exhaustive and
  listed in `tools/exhaustive.ron` as `plain`;
  `Hooks<W, S>` keeps its fields private (ADR-0039).
- **No feature**, as 2166 says of its queue: a small generic a game that
  never names it doesn't compile.
- The module's docs: a turn game with three phases, with the rule above,
  and a small table of which to use: 2143's `Machine` for one thing's
  state (a guard, a shopkeeper), `Phase` for a game's phases, the screen
  stack for menus and pause.
- **ADR-0189 §7** is amended: a thing's own state is 2143's `Machine`,
  passed over in id order, in both stores.
- **Either order with 2143:** if 2143 is done, the table links its
  `Machine`, and its table's row on phases links here; if not, the table
  says that `Machine` comes with 2143, and 2143 adds the links.
- **The skill pack:** `skills/shuyi-stage-field/SKILL.md` and
  `skills/shuyi-stage-grid/SKILL.md` name `Phase` where they teach a
  stage's flow, in a line each.

**Out (do not do):**
- `State<S>`, `NextState<S>`, `OnEnter`, `OnExit`, sub-states and
  computed states in `shuyi-ecs`: 2155, blocked by this ticket, wraps
  this rule;
- a thing's own state, and the pass over many things in id order: 2143;
- the app's own states (menus, pause): the screen stack
  (`crates/ui/src/screen.rs`), unchanged;
- an event queue: 2166.

**Estimated size:** about 350 lines (code 90, tests 150, docs 110).

## Implementation steps

1. Read ADR-0189 §4 and §7, and the sketch
   `research/ecs/src/sketches/hooks.rs` with its tests.
2. Write `crates/core/src/phase.rs` from it, with doc examples.
3. Add it to `crates/core/src/lib.rs` and to the prelude if the prelude's
   rule takes it; list `Phase` in `tools/exhaustive.ron`.
4. Write the tests below.
5. Amend ADR-0189 §7, update the skills, then run the gates.

## Acceptance criteria

- [ ] A change runs the old state's exit hooks before the new state's
      enter hooks, each in the order added.
- [ ] A hook that asks for another state is applied at the next point,
      not inside the current one.
- [ ] Two runs of a stage that changes phase give one hash list, and a stage saved to RON between steps and read
      back steps on with the same hashes.
- [ ] `shuyi-core` builds for `thumbv7em-none-eabihf` with it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: exit before enter; registration order; no `next`, no hooks; a
  hook asking for a state.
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
