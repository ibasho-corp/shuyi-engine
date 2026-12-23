---
id: "2108"
title: "An ECS stage in a game: a schedule run per command or per step, and an ECS example"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2107", "2179", "2181", "2005", "4328"]
nick_input: none
completed:
---

# 2108 — An ECS stage in a game

> **For 0.2.0** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.8): work on the ECS starts once 0.1.0 is out.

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
one of those. The schedule runs its systems one by one: the parallel
schedule is 4256's, blocked on this ticket.

**From 2904 (done):**
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§8 gives `EcsTickSim`'s steps.

**Two things ADR-0189 §8 leaves open**, read from the code:

- `World` is `Clone`, but an adapter also holds a `Schedule`, a `Vec` of
  `Box<dyn System>` with no `Clone` (`crates/ecs/src/schedule.rs`).
  `LookaheadPilot` needs `S: TickSim + Clone`, and `Schedule::run` takes
  `&mut self` where `TurnRules::check` has `&self`.
- A schedule can't refuse a command: systems that fail are 2155's, which
  waits for this ticket. So `TurnRules`' `Error`, `legal_commands` and
  `outcome` need another source.

Amended 2026-12-22 (audit): the Scope says how an adapter is cloned and
compared and where a refusal, the legal commands and the outcome come
from; 4328 blocks it, so the chapter and the skill teach the final query
API.

## Nick input

None.

## Scope

**In:**
- **Turn games:** an `EcsRules` adapter in `shuyi-ecs`, implementing
  `shuyi_core::TurnRules` (the crate depends on `shuyi-core` already).
  It is made from a world, a schedule and three plain functions of the
  game's:
  - `refuse(&World, &Command) -> Result<(), Error>`;
  - `legal(&World) -> Vec<Command>`;
  - `outcome(&World) -> Option<Outcome>`.

  `check` is `refuse` alone: no clone and no run of the schedule.
  `apply` calls `refuse`, then inserts the command as a resource, runs
  the schedule and drains the `Vec<Event>` resource the game names, as
  `EcsTickSim` does below. History and undo (`shuyi_core::history`) work on the world's dump or on a
  diff, whichever 2179's dump makes cheaper (measure).
- **An adapter's clone.** Both adapters take the schedule as a function
  that builds it, `fn() -> Schedule`, and a clone builds its own. A
  `Local` starts at its default in the clone, which its doc already asks
  a system to bear: the world's state never depends on one. Measure a
  pilot's decision on `ecs-garden`-sized worlds. If building the
  schedule shows there, `impl Clone for Schedule` is the other way: the
  hidden `System` trait (`crates/ecs/src/system.rs`) gains
  `clone_box(&self) -> Box<dyn System>`, and the `systems!` macro's
  `IntoSystem` impl asks `Func: Clone` of every system. That breaks a
  shipped crate (`Breaking:` line: a closure that captures a value that
  is not `Clone` is no longer a system), and a closure's captured values
  are then copied while its `Local`s start again.
  The solver clones the state too (`Solver`'s `expand`,
  `crates/core/src/search.rs`) and asks `Clone + Eq + Serialize` of it,
  so the adapters write `PartialEq`, `Eq` and `Serialize` over the
  `World` alone.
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
  the state's). `EcsTickSim` is `Clone` (above), so the pilots' search
  (`S: TickSim + Clone`, `crates/core/src/bots/tick.rs`), `TickRecord`
  and `replay`, and `TickDriver`'s rewind work on an ECS game
  unchanged; a test runs a pilot on a small tick world.
- **ADR-0189 §8 amended** (the `write-adr` skill): its last sentence
  says `check` runs the schedule on a clone; it says instead what
  `EcsRules` does, and how an adapter is cloned.
- **Views:** a system can build the frame's plain-data view from
  queries; the skin paints it as any other (`AGENTS.md` rule 9).
- **Luck. From 2114 (done):** each system that draws luck gets its own
  stream, made with `SimRng::fork(<system name>)` on the world's
  `SimRng` in schedule order before the systems run, so two such systems
  share no `SimRng`. 4256's parallel schedule relies on it.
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
  (`shuyi-ecs`, `EcsRules` and `ecs-garden`),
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
  components registered by name, a query that only reads is iterated
  (`for`, `iter`, `single`), and one that changes a part is visited with
  `for_each`.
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
- a system that refuses a command by failing, with the rollback, and
  `check` then running such a schedule on a cloned world (2155 does it);
- moving the kit or any existing example to the ECS;
- running systems on several threads: 4256.

**Estimated size:** about 1,500 lines (code 550, tests 450, example 350,
docs and skill 150).

**Split:** past 1,100 lines, split off the book's chapter and the
module's skill into a new ticket.

## Implementation steps

1. Write `EcsRules` over the game's three functions, its clone and its
   history. Amend ADR-0189 §8.
2. Write the tick adapter, cloned the same way.
3. Fork a stream for each system that draws luck, with its test.
4. Write the example, with its tests and web build, then the chapter,
   the skill and the catalog's rows.
5. Run the gates.

## Acceptance criteria

- [ ] `ecs-garden` plays natively and in the browser, and its replay
      test passes.
- [ ] Undo restores the world exactly (hash before equals hash after
      undo).
- [ ] A refused command leaves the world's hash as it was, and `check`
      accepts every command `legal_commands` lists on the example's
      states (property test over random play).
- [ ] An adapter and its clone, given the same commands or steps, keep
      equal hashes when a system has a `Local` buffer; a cloned
      `EcsTickSim` stepped 200 times beside its original shows it.
- [ ] Two systems that draw luck give the same draws when a third system
      that draws none is added between them.
- [ ] `EcsTickSim::hash` leaves the `TickInput` out, and a pilot plays
      a small tick world through `S: TickSim + Clone`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a command through `EcsRules`; a refused one; undo; a clone of
  each adapter with a `Local`.
- Property: the same commands over random schedules give the same hash
  twice, with two systems that draw luck.
- Integration: the example's harness and replay tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
