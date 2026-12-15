---
id: "2108"
title: "An ECS stage in a game: a schedule run per command or per step, a parallel schedule on native with the same hashes, and an ECS example"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2107", "2179", "2181"]
nick_input: none
completed:
---

# 2108 — An ECS stage in a game

## Context

**From 2107 (done):** `crates/ecs` holds the store, the queries, the
access check when a schedule is built, resources, `Local<T>`, the change
ticks (each system's last run kept in the world by its name), `Commands`
with ids reserved as they are queued, and a `Schedule` built by
`Schedule::builder()` with `.after` and `.before`. A system's parameters
say what they borrow (`access::Access`, a hidden part of `Param`), which
the parallel schedule reads to find the systems that may run at once.
2107 split off the world's dump, load, hash and `World: Clone` into
2179, which this ticket now waits for too.

**Waits for 2181 too** (the retro of PRs #838–#941): it makes `World`
`Serialize` and `Eq` and its hash stream with no heap call. Without
it, `EcsRules` can't be `Serialize`, so it can't run under
`LockstepSession` or save its `History`, and `World::hash`, which this
ticket runs once per command and once per step, builds a tree of every
value each time. A world reads back only into one with its
registrations (`World::load`; 2181 gives no `Deserialize`), so
`EcsRules` reads a saved `History` back through it. An ECS game's
dead-end check runs keyed (`solve_keyed`): the change ticks move on
every run, so the whole-state search rarely meets one world twice.

2107 builds `shuyi-ecs`. This ticket puts it in a game: the state
changes only through commands (turn games) or inputs per step (tick
games), as `AGENTS.md` rule 5 says, so a schedule runs as the effect of
one of those. Bevy's homepage promises "a lock-free parallel
scheduler"; here it must give the same hash as running the systems one
by one, or it isn't allowed.

**From 2904 (done):**
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§3 gives the parallel schedule's rules and §8 `EcsTickSim`'s steps.
`bevy_ecs`'s multi-threaded executor kept the hashes on 24 threads, but
on 2904's workload it was slower than its single-threaded one at 1 000
and 10 000 units (59–72 µs a step against 24.3, and 368–381 against
257–266), its only parallel part being `par_iter_mut` in one system
([`docs/research/ecs.md`](../../docs/research/ecs.md), rule 7). So the
parallel schedule here is measured on this ticket's example before the
book recommends it.

## Nick input

None.

## Scope

**In:**
- **Turn games:** an `EcsRules` adapter in `shuyi-ecs` (behind its
  `ui` feature, depending on `shuyi-core`'s turn types) that applies a
  command by inserting it as a resource and running a schedule, and
  whose `check` runs it on a clone of the world (2179's `World:
  Clone`). History
  and undo (`shuyi_core::history`) work on the world's dump or on a
  diff, whichever 2179's dump makes cheaper (measure).
- **Tick games. From 2137 (done):** an `EcsTickSim`, implementing
  `shuyi_core::tick::TickSim`, holding a `World` and a `Schedule`. Each
  `step`, as ADR-0189 §8 lists it:
  1. puts the step's `TickInput` in the world as a resource, replacing
     the last one;
  2. runs the step's fixed start: a set of systems the schedule runs
     before any other, where a game turns its event queues (2166's
     `Events<E>::turn`) and applies a pending state change with its exit
     and enter hooks (2167's rule; 2154's messages and 2155's states put
     their own there when they land);
  3. forks each luck-drawing system's `SimRng` by name, in schedule
     order;
  4. runs the schedule, its commands applied at fixed points in schedule
     order. A transform pass (2168) is one of its systems, after the
     systems that move things and before those that read where things
     are;
  5. drains the world's outward events into the returned `Vec<Event>`:
     a `Vec<Event>` resource the game names, emptied each step;
  6. moves the change ticks on, so the next step's `Added` and `Changed`
     see only that step.

  `hash` is `World::hash()` without the `TickInput` (the record's, not
  the state's). `World` is `Clone` (2179), so the pilots' search
  (`S: TickSim + Clone`, `crates/core/src/bots/tick.rs`), `TickRecord`
  and `replay`, and `TickDriver`'s rewind work on an ECS game
  unchanged; a test runs a pilot on a small tick world.
- **Views:** a system can build the frame's plain-data view from
  queries; the skin paints it as any other (`AGENTS.md` rule 9).
- **A parallel schedule:** a `parallel` feature, native only, on
  `std::thread::scope` with no `rayon`. Without `unsafe`, 2107's
  `RefCell` per column becomes a lock per column under the feature. The
  web build and the Playdate run the serial schedule. ADR-0189 §3's
  rules:
  1. each system's access (the columns and resources it reads and
     writes) is known when the schedule is built. **A system with
     `Commands` conflicts with every system that reads or writes a
     component or a resource**, since its spawns, despawns, inserts and
     removes change what they see and a closure command gets the whole
     world, resources included, **and with every other system with
     `Commands`**,
     since each reserves ids from the one allocator. Two systems that
     conflict and aren't ordered (`.before`, `.after` or the order
     added) are a build error naming both;
  2. only systems with no conflict run at the same time. Commands are
     applied at the same points and in the same order as in the serial
     schedule, never in the order threads finish. A deferred spawn
     reserves its id when its system runs (2107); two systems with
     `Commands` never run at once, so ids are reserved in schedule
     order and are the same;
  3. luck as below;
  4. no resource or component holds interior mutability (atomics, a
     `Mutex`, a `Cell`) two systems can share: the module's docs say
     so;
  5. no parallel iteration inside a system.

  A property test runs random schedules both ways and compares hashes.
  The example's command is timed serial and parallel, and the book says
  when parallel helps (and that on 2904's workload it didn't).
  Systems that draw luck: **from 2114 (done):** each such system gets
  its own stream, made with `SimRng::fork(<system name>)` on the world's
  `SimRng` in schedule order before the systems run, in both the serial
  and the parallel schedule. They then share no `SimRng` and may run
  together, and the property test includes two such systems.
- **An example, `examples/ecs-garden/`:** a turn game on a grid where
  each turn plants grow, spread and are eaten, with a few hundred
  entities and five systems. It has a harness test, a replay test,
  and the web build. **From 2801 (done):** `pages.yml`
  builds every example whose `shuyi.ron` has a `web` section, and fails
  one with no card: add `site/content/examples/ecs-garden.md` (its
  title and two lines as its `description`), as `hello-grid.md` is.
- **From 2802 (done):** add the book's chapter "An optional ECS"
  (`site/content/learn/book/`, `extra.part = "chapters"`,
  `extra.chapter = 11`, `weight = 110`, between chapter 10's and the
  appendices') after its last chapter, *Tools for agents*
  (`shuyi-ecs`, `EcsRules`, the parallel schedule and `ecs-garden`),
  its code from `site/snippets/` through the `snippet` shortcode, and
  add an entity of `shuyi-ecs` to the row of appendix A's table
  (`from-another-engine.md`, *Coming from another engine*) that maps a
  node, a GameObject and a Bevy entity, linked to the new chapter.
  The page's table is drawn from `site/data/engine-terms.toml` (3413,
  done): write the entity words of that row there, with the paths they
  name; `cargo xtask api-text --check` checks the paths. The chapter
  says when an ECS fits (many things that mix their parts) and when the
  arena is faster (a few hundred things of a few kinds, ADR-0189 §1),
  and that code written for Bevy doesn't paste in: no derive,
  components registered by name, queries iterated with `for_each`.
  **Either order with 2168:** if 2168 is done, the chapter says where
  its transform pass runs in a step, with a snippet; if not, nothing to
  do (2168 adds that paragraph).
- **The module's skill**, `skills/shuyi-ecs/SKILL.md` (ADR-0009 §4,
  ADR-0189 §1), which a game gets when it turns `ecs` on: registering
  components and resources by name, systems as functions, the
  iteration order rule, the access check's refusal and how to split a
  system, and what differs from Bevy. 2107 found no ticket writing it.
- **The catalog:** with the example passing CI, set `shuyi-ecs`'s
  answer in `docs/modules.ron` and its row in `docs/modules.md` to
  `ready` (2107 added both as `building`); the wizard of `shuyi new`
  then asks the *Game state* concern, which it skips while `ecs` is the
  one answer not ready (its `skipped`).

**Out (do not do):**
- messages from 2154 collected as a command's or a step's events.
  **Either order with 2154:** if 2154 is done, `EcsRules` and
  `EcsTickSim` may name one message type whose messages become the
  command's or the step's `Vec<Event>`, with a test; if not, nothing to
  do (2154 adds that option to `EcsRules` and `EcsTickSim`).
- moving the kit or any existing example to the ECS;
- the parallel schedule on the web (no threads there today).

## Implementation steps

1. Write `EcsRules`, with history.
2. Write the tick adapter.
3. Write the parallel schedule (ADR-0189 §3) and its property test, with
   a forked stream for each system that draws.
4. Write the example, with its tests and web build.
5. Run the gates.

## Acceptance criteria

- [ ] `ecs-garden` plays natively and in the browser, and its replay
      test passes.
- [ ] Undo restores the world exactly (hash before equals hash after
      undo).
- [ ] The parallel and serial schedules give the same hash over 1 000
      random schedules (property test).
- [ ] Two conflicting systems left unordered, one of them with
      `Commands`, fail the schedule's build with both names, and so do
      two systems with `Commands` that touch no component, and a
      system with `Commands` beside one that only reads a resource.
- [ ] `EcsTickSim::hash` leaves the `TickInput` out, and a pilot plays
      a small tick world through `S: TickSim + Clone`.
- [ ] The example's command is timed serial and parallel, and the book
      gives both numbers.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a command through `EcsRules`; undo.
- Property: parallel equals serial, with two systems that draw luck.
- Integration: the example's harness and replay tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
