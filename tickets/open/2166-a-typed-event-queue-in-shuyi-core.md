---
id: "2166"
title: "A typed event queue in shuyi-core: Events<E> with a reader cursor, two buffers turned first in each step, in the hash and the save"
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

# 2166 — A typed event queue in shuyi-core

## Context

[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§7 (ticket 2904) answers *a typed event queue* for both stores, the
arena of plain structs and `shuyi-ecs`'s `World`: one store-free value
type in `shuyi_core`, which an arena stage keeps as a field and 2154's
`Messages<T>` wraps as a resource. Bevy has messages
(`MessageWriter`, `MessageReader`) and Godot has signals; a game here
that sends "this unit was hit" from one part of its step to another
writes its own `Vec` and its own clear today.

The sketch is `research/ecs/src/sketches/events.rs` (39 code lines,
with tests), in 2904's harness. Once 2705's last commit deletes the
harness, read it at the commit `docs/research/ecs.md` links.

It is a kit by the kit rule (ADR-0189 §4): it names no `Arena`, `Id<T>`,
`World` or `Entity`.

These events stay inside the state. `TickSim::step`'s `Vec<Event>` and
`TurnRules::apply`'s are what the screen plays; a game may copy one
queue's events into them, and that copy is the game's (2108's
`EcsTickSim` does it for one message type, ADR-0189 §8).

One thing changes from the sketch. Its `turn` is `self.last_step =
core::mem::take(&mut self.this_step)`, which frees one buffer and leaves
the other with no capacity, so a queue written every step frees a `Vec`
and grows another from empty each time (read from the code, not
measured).

Amended 2026-12-22 (audit): `turn` keeps both buffers' capacity, and
`read` moves the cursor event by event, as the sketch's does.

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::events`**, a module of its own, `no_std` with `alloc`:
  - `Events<E>`: the next event's number (a `u64`), and two buffers of
    `(u64, E)`: the last step's and this step's;
  - `write(&mut self, event: E)`: numbers the event in the order
    written and pushes it on this step's buffer;
  - `turn(&mut self)`: the one clear point. The last step's events go,
    and this step's become the last step's. A stage calls it first in
    each step (tick games) or first in each command (turn games), never
    at the end. It swaps the buffers and clears this step's, so a warm
    queue makes no heap call; the docs say each buffer keeps the most
    it ever held;
  - `Reader`: one reader's cursor, a `u64` newtype, `Copy`, `Default`;
  - `read(&self, reader: &mut Reader) -> impl Iterator<Item = &E>`: the
    events the reader hasn't seen, oldest first, across both buffers;
    it moves the cursor past each one as it is yielded, so a read
    stopped early leaves the rest unread. A reader after the writer in the
    step sees an event in the same step; a reader before it, in the
    next. A reader that skips a whole step misses that step's events,
    and the docs say so;
  - `len`, `is_empty`, `iter` (both buffers, oldest first, for a test or
    a debug readout).
- serde on `Events<E>` and `Reader` (`E: Serialize` and `Deserialize`),
  so a stage that keeps them in its state hashes and saves them, and a
  world read back from its text steps on the same.
- `Events<E>` and `Reader` are plain values: `Clone`, `Debug`,
  `PartialEq`, `Eq` when `E` is. `Events<E>` keeps its fields private and
  is built with `Default` or `new` (ADR-0039); `Reader` is listed in
  `tools/exhaustive.ron` as `private` if its field stays private, or
  made `#[non_exhaustive]`, whichever `cargo xtask api` asks.
- **No feature.** It is a generic of about 40 lines: a game that never
  names it compiles none of it, so ADR-0173's default-on feature buys
  nothing here.
- The module's docs: the two buffers, the clear point first in a step,
  and an arena stage keeping one queue and two readers as fields
  (ADR-0189 §7, *Arena*, 21 lines in the sketch).
- **The skill pack:** `skills/shuyi-stage-field/SKILL.md` and the turn
  game's skill, wherever they teach a step's events, name the queue in a
  line.

**Out (do not do):**
- `Messages<T>`, `MessageWriter<T>` and `MessageReader<T>` in
  `shuyi-ecs`: 2154, blocked by this ticket, wraps this type;
- copying a queue's events into `TickSim::step`'s or
  `TurnRules::apply`'s `Vec<Event>`: the game's, or 2108's `EcsTickSim`
  for one message type;
- observers, triggers and hooks (2154);
- a stage's state machine: 2167.

**Estimated size:** about 400 lines (code 90, tests 210, docs 100).

## Implementation steps

1. Read ADR-0189 §4 and §7, and the sketch
   `research/ecs/src/sketches/events.rs` with its tests.
2. Write `crates/core/src/events.rs` from the sketch, `turn` as a swap
   and a clear, with doc examples: a writer, a reader after it, a reader
   before it.
3. Add it to `crates/core/src/lib.rs` and to `shuyi_core::prelude` if the
   prelude's rule (its doc comment) takes it.
4. Write the tests below, and add the module to the `no-std` gate's
   build if it lists modules.
5. Update the skills, then run the gates.

## Acceptance criteria

- [ ] Two readers each see every event once, oldest first.
- [ ] A reader placed before its writer sees an event in the next step;
      one placed after it, in the same step.
- [ ] `turn` called first in each step drops the events of two steps
      ago and keeps the last step's.
- [ ] After two warm-up steps on the same queue, 100 steps that each
      write and read the same number of events make no heap call
      (`crates/core/tests/events_alloc.rs`, with `shuyi-alloc-count`, as
      `crates/sound/tests/mix_alloc.rs` counts).
- [ ] A read stopped after one event leaves the rest for the next read.
- [ ] A stage with a queue and two cursors, saved to RON between steps
      and read back, steps on with the same `state_hash` each step as
      the stage that never saved.
- [ ] `shuyi-core` builds for `thumbv7em-none-eabihf` with it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: write and read; two readers; a reader before and after its
  writer; `turn` twice drops the oldest.
- Property: random writes, turns and reads: each reader sees each event
  it was in time for exactly once, in write order.
- Snapshot / integration: the save-and-step-on test above, with two runs
  giving one hash list.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
