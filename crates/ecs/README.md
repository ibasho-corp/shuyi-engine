# shuyi-ecs

An ECS for a stage of many things that mix their parts, as in Bevy:
entities, components as plain structs, queries with filters, resources,
change detection, commands and a schedule of plain functions
([ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)).
A component is any `'static` serde type that is `Clone`, with no trait of
the engine's and no derive: a game registers each under its name,
`world.register::<Pos>("pos")`, so a kit's struct is a component as it
is. Everything it does is deterministic: ids come back last freed first,
a query's order is a function of the world's spawns, despawns, inserts
and removes (`Query`'s doc states the rule), and the schedule runs one
system at a time, in an order fixed when it is built. It is built for
turn and fixed-tick games, and claims them once its example (2108)
passes CI.

## What it is not for

- **A few hundred things of a few kinds.** A stage that picks nothing
  keeps them as plain structs in `shuyi_core::Arena<T>` (a turn game, in
  its state struct): it is faster, and its state is its serde form. On
  ticket 2904's workload the arena's step took half this crate's at
  1 000 units.
- **An army at the scale of a real-time strategy game.** That is
  `shuyi-rts`'s columns (2705, parked).
- **Code written for Bevy, pasted in.** There is no derive, components
  are registered by name, and queries iterate with `for_each`, not an
  iterator: an iterator lending `&mut` across two columns needs
  `unsafe`, which every engine crate forbids.
- **A system that reads one column while another of its queries changes
  it.** Queries borrow whole columns, so the schedule refuses such a
  system when it is built, even when the queries' filters keep them
  apart: split it in two.
- **Running a schedule in a stage.** That comes with 2108 (a stage's
  ECS, the parallel schedule and the example).

## What it costs

- **Size:** about 18 KB of `.wasm` (ticket 2904's harness of the same
  design added 17,715 bytes to a small game's web build;
  `docs/research/ecs.md`). This crate's own measure comes with its
  example (2108).
- **Dependencies:** `serde` alone outside the engine (MIT OR
  Apache-2.0), which every game has already, and the engine's
  `shuyi-core` and `shuyi-assets`, which every game has too. It builds
  without `std`, for the Playdate too.

## How to start

Turn it on (`shuyi add ecs`, or the `ecs` feature of `shuyi`), then:

```rust
use serde::{Deserialize, Serialize};
use shuyi::ecs::{Query, Schedule, World};

#[derive(Clone, Serialize, Deserialize)]
struct Pos(i32);
#[derive(Clone, Serialize, Deserialize)]
struct Vel(i32);

fn step(mut moving: Query<(&mut Pos, &Vel)>) {
    moving.for_each(|(mut pos, vel)| pos.0 += vel.0);
}

let mut world = World::new();
world.register::<Pos>("pos").register::<Vel>("vel");
world.spawn((Pos(0), Vel(2)));
let mut schedule = Schedule::builder().add("step", step).build()?;
schedule.run(&mut world);
```

## The world's state

A world's whole state is one RON text, `world.dump()?`, its lines ended
by `\n` on every system. `world.load(&text)?` reads it back into a world
with the same types registered under the same names; `world.hash()?` is
`shuyi_core::state_hash` of the same form, so every registered component
and resource is in it with no opt-in; and `world.clone()` copies each
value through its type, for a search or a check on a copy.

```ron
(
    slots: [
        (generation: 0, live: true),
        (generation: 1, live: false),
        (generation: 0, live: true),
    ],
    free: [
        1,
    ],
    tick: 4,
    last_runs: {
        "watch": 1,
    },
    resources: {
        "arrivals": (2),
    },
    entities: {
        0: {"pos": (x: 1, y: 2), "vel": (3)},
        2: {"pos": (x: 0, y: 0)},
    },
    columns: {
        "pos": [(id: 0, added: 0, changed: 3), (id: 2, added: 4, changed: 4)],
        "vel": [(id: 0, added: 0, changed: 0)],
    },
)
```

- `slots` and `free` are the allocator: each slot's generation and
  whether an entity holds it, in index order, and the free stack, the
  next to reuse last. A dead slot off the free stack is retired, at the
  last generation.
- `tick` and `last_runs` are the change tick and each system's last run
  by its name, so a write a reader hasn't seen yet is still `Changed`
  to it after a load.
- `resources` holds each resource that holds a value, by its name.
- `entities` holds each live entity by id (the `u64` an `Entity` saves
  as: the generation high, the index low), in index order, with its
  parts by name. A part's value sits under its name, written through its
  own serde derive: `/entities/0/pos/x` as a JSON Pointer.
- `columns` holds each component's dense order with each value's
  `added` and `changed` ticks, so a loaded world visits, spawns and
  hashes as the saved one would.

Names are written in name order, so the order types are registered in
changes no dump and no hash. A world is dumped between a schedule's
runs: inside its commands, while a deferred spawn waits, `dump` and
`hash` are an error.

`load` checks the allocator, that each part is on a live entity and that
each column's order lists exactly the entities with that part; it refuses
a broken dump, or a name no type is registered under, with a `LoadError`
naming where (a JSON Pointer), and leaves the world as it was.

## Beside the arena

The arena is the default answer to *Game state*; this is the other. A
stage uses one store, and a game may use the arena in one stage and the
ECS in another. Kits name neither (ADR-0189 §4): a kit's struct is a
field of an arena struct or a component as it is, so moving a stage
between them rewrites the stage's own steps as systems, and nothing of
the kits.
