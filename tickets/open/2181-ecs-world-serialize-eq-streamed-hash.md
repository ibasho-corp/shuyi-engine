---
id: "2181"
title: "An ECS world works with lockstep, the dead-end solver and history, and its hash streams"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2005"]
nick_input: none
completed:
---

# 2181 — An ECS world works with lockstep, the dead-end solver and history, and its hash streams

> **For 0.2.0** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.8): work on the ECS starts once 0.1.0 is out.

## Context

Found by the retro of PRs #838–#941 (2026-12-14), its proposed ticket
3.1. `shuyi-ecs` (#907, 2107; its dump, load, hash and clone #934, 2179)
merged the same day as lockstep (#909, 1140) and the dead-end check
(#901, 2171), and none names the others. Checked on `main` at
`18d91cff`:

- **`World` is `Clone` and nothing else** (`crates/ecs/src/world.rs`:
  the struct at line 52, `impl Clone` at 63, `impl Default` at 96; no
  `Serialize`, `PartialEq` or `Eq` anywhere in the crate). The engine's
  turn tools need more of a game's rules type:
  - `LockstepSession<R>` needs `R: TurnRules + Serialize`
    (`crates/net/src/lockstep/session.rs:67`) and hashes the rules with
    `state_hash` at its start (line 74) and after each turn (178, 221);
  - the whole-state dead-end search needs `R: TurnRules + Clone + Eq +
    Serialize` (`Solver::new`, `crates/core/src/search.rs:455`; `solve`
    at 781, `check_no_dead_ends` at 814). The keyed one needs only
    `R: SearchKey + Clone` (`Solver::keyed`, 476; `solve_keyed`, 797);
  - a `History<R>` serializes only when `R: Serialize`
    (`crates/core/src/history.rs`, the `serde(bound)` at 28–31).
  So an ECS game's rules can't hold a `World` and use lockstep or the
  whole-state search, nor save its history.
- **The hash builds a tree.** `World::hash` (`crates/ecs/src/dump.rs:282`)
  is `state_hash` of `form()` (289–340), which sorts the columns and the
  resources into new `Vec`s, formats a JSON Pointer for every value
  before it is serialized (`format!` at 304 and 316, used only on an
  error), turns every value into a `value::Value` tree through
  `to_value` (`column.rs:179`, `resource.rs:104`), and asks each column
  for its order as a new `Vec` (`order`, `column.rs:169`). 2108 (open)
  hashes once per command and once per step (`EcsTickSim::hash`), so
  this cost lands on every step of an ECS game. No test counts the
  heap in `shuyi-ecs`.
- **Change ticks are kept by the system's name** (`last_runs`,
  `world.rs:60`; `Schedule::run`, `schedule.rs:375`). The builder's doc
  asks two schedules over one world to name their systems apart
  (`schedule.rs`, lines 126–129), and nothing checks it: two different
  systems named alike share one last run, so each sees `Added` and
  `Changed` since the other's run, silently. 2154 (open) keeps message
  cursors by system name too, and so inherits whatever guards the name.

[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§2 says the crate has "no dependency but `serde`". `value.rs` (442
lines) is the crate's own copy of serde's data model, there because a
column can't hand its value to a serializer whose type it doesn't know.
`erased-serde` does exactly that, so this ticket takes it and drops
`value.rs`, and amends §2.

The game is not touched: its pin (`shuyi-engine.rev`, `670e4f93`, of
2026-12-12) predates `shuyi-ecs`.

## Nick input

None.

## Scope

**In:**
- **`World: Serialize`**, writing exactly the dump's form (`dump.rs`'s
  module doc), every value through its own type's `Serialize`, with no
  tree in between. A column and a resource slot hand their value to an
  `erased_serde::Serializer` (`AnyColumn::save` and `AnyResource::save`
  become `serialize_value(&self, …, &mut dyn erased_serde::Serializer)`),
  and `form()` becomes a borrowing form whose parts serialize lazily.
  `World::dump` writes it with RON as today, and `World::hash` is
  `state_hash(self)`. The dump's text and the pinned hash stay
  (`a_world_hashes_as_pinned_on_every_target`, `crates/ecs/src/tests/dump.rs:109`,
  `dbc2513b388d62ce`).
  - **No heap call in the hash.** The columns and the resources are
    walked in name order from an index kept sorted at registration (not
    sorted per call); a column's order is an iterator, not a `Vec`; a
    value's path is formatted only when its `Serialize` fails, and the
    error still names it (`DumpError::at`, `/entities/3/pos`), through
    a side slot the serializing form fills on the first failure.
  - **`erased-serde`**, `0.4` (MIT OR Apache-2.0, checked with `cargo
    info erased-serde` on 2026-12-14: 0.4.11; and `cargo deny check`),
    `default-features = false, features = ["alloc"]`, and `std` through
    the crate's `std` feature. Add it to `shuyi-ecs`'s `outside` list in
    `tools/layers.ron` (line 215, with why). The ECS is already an
    opt-in module, and a game that turns it on needs this, so it is no
    toggle of its own (`AGENTS.md` rule 13); the PR gives how much a
    game with `ecs` grows (`cargo bloat` or the web package).
  - **Measured first (step 1):** whether erased-serde makes a heap call
    serializing a struct and a sequence into `state_hash`. If it does,
    the hash and the equality don't go through it: `shuyi-core` gains
    a public streaming hasher (`StateHasher`, `state_hash`'s `Hasher`
    made public with `write<T: Serialize>` and `finish`), each column a
    `hash_value(&self, entity, &mut StateHasher)`, and the pinned hash
    changes (a `Breaking:` line for the golden value, ADR-0038); `Serialize`
    still goes through erased-serde. Record which in the PR.
- **`value.rs` goes**, and its tests in `crates/ecs/src/tests/dump.rs` (423–497), once
  nothing uses it.
- **NaN.** `value.rs` writes every NaN as the one RON reads back, so a
  world hashes as its dump reads back
  (`every_nan_dumps_and_hashes_as_the_one_ron_reads_back`,
  `src/tests/dump.rs:284`). That moves into `shuyi-core`: `state_hash` hashes
  every `f32` NaN as `f32::NAN`'s bits and every `f64` NaN as
  `f64::NAN`'s (`hash.rs`, `serialize_f32` and `serialize_f64`, 189–199),
  and the test stays as it is. A `Behaviour:` line: a state holding an
  odd NaN hashes as one holding `NAN`.
- **`World: PartialEq + Eq`**: two worlds are equal when they dump
  alike, the change ticks included. `shuyi-core` gains `state_eq<T:
  Serialize + ?Sized>(a: &T, b: &T) -> Result<bool, HashError>`: whether
  the two serde forms are equal byte for byte, with at most one buffer
  of one form's bytes. The form is the one `state_hash` reads plus the
  names it skips (each struct field's and each variant's,
  `hash.rs` 240–311 and 399–408) and the kinds it writes alike that the
  dump keeps apart: a sequence (`[…]`) from a tuple (`(…)`), both
  `tag::SEQ` (`hash.rs` 269–275), and a newtype struct from its value.
  So a type that writes field `a` or field `b` with one value, or a
  custom `Serialize` that writes one state as a sequence and another as
  a tuple, which dump apart, is never equal; `state_hash` and its
  pinned output stay as they are. `World`'s
  `eq` is it, with a failure as part of the form: two worlds whose forms
  agree up to a value that refuses to serialize, and refuse there with
  the same message, are equal; one that refuses where the other doesn't
  is not. So a world holding a refusing value (`Refuses`,
  `src/tests/dump.rs:392`) equals itself and its clone, and `Eq` stays
  reflexive (the doc says so; the solver fails on its hash first). No
  component needs `PartialEq`, and a NaN in a component doesn't break
  `Eq`.
- **The solver's docs.** The change ticks move on every system's run,
  so the whole-state search rarely meets one world twice, and an ECS
  game's dead-end check runs keyed (`solve_keyed`,
  `check_no_dead_ends_keyed`) on a key it builds from its queries. The
  crate docs and `crates/ecs/README.md` say so, with a doc example.
- **A system name is one system's in a world.** The world records, for
  each system name it has run, the system's function type
  (`TypeId::of::<Func>()` and its `type_name`, through a hidden method
  of `System`). `Schedule::run` panics before running a system whose
  name the world records under another function, naming the name and
  both functions, and saying to give one of them another name. The
  records are not state: not in the dump, the hash or `Eq`; a clone
  copies them and a load keeps them. The same function under one name
  in two schedules is one system to the world, which the builder's doc
  (`schedule.rs`, 126–129) says. `Schedule::run`'s `# Panics` gains the
  case, and a `Behaviour:` line names it. 2154's cursors, kept by the
  same name, are covered with no work of its own.
- **Tests over the turn tools**, in `crates/ecs/tests/turns.rs`, with
  `shuyi-net` (no features) and `shuyi-alloc-count` (`global`) as
  dev-dependencies: a test-only `TurnRules` holding a `World` and a
  `Schedule`, a command inserted as a resource and the schedule run
  (not 2108's `EcsRules`, which this doesn't build).
- **ADR-0189 §2 amended** with the `write-adr` skill: `erased-serde` is
  the crate's second outside crate, and why `value.rs` went.
- **Either order with 2194:** if 2194 is done, a map's entries are sorted before they are hashed or dumped: keep that order in the streamed hash and the dump; if not, nothing to do (2194 sorts the entries in the stream this ticket writes).

**Out (do not do):**
- `World: Deserialize`: a world reads back only into one with its
  registrations (`World::load`). How a saved `History` of an ECS game
  reads back is 2108's (`EcsRules`, its *History* line);
- `EcsRules` and `EcsTickSim`: 2108; the parallel schedule: 4256;
- a ready-made search key over a world: a game's key says what its
  rules read, and the docs show one;
- a schema for `World` or `Entity` (`schemars`): the retro's 3.5, a
  ticket of its own;
- the bench scenario of an ECS step: 3375. **Either order with 3375:**
  if 3375 is done, give its `kit-ecs-step` scenario
  (`crates/cli/toy/bench/kit-ecs-step.bench.ron`) the budget 3375's
  table sets (its idle baseline plus 5,000,000), if 3375 left it
  ungated, and give its number before and after in the PR; if not,
  nothing to do (3375 gates it).

**Estimated size:** about 1,500 lines (code 450, tests 420, docs 150, and
`value.rs` with its tests, about 490, removed).

**Split:** past 1,100 lines, split off the system name check (step 6,
its tests and its `Behaviour:` line) into a new ticket.

## Implementation steps

1. Measure erased-serde: a scratch test serializing a nested struct
   through `erased_serde::Serialize` into `state_hash`, its heap calls
   counted with `shuyi-alloc-count`. Pick the path (*No heap call in
   the hash*).
2. `shuyi-core`: NaN in `state_hash`; `state_eq`; their tests and docs
   (and `StateHasher`, if step 1 says so).
3. `shuyi-ecs`: the sorted name index at registration; `serialize_value`
   on columns and slots; the lazy form; `impl Serialize for World`;
   `dump` and `hash` through it; the error's path on failure only.
4. Remove `value.rs` and its tests; `impl PartialEq, Eq for World`.
5. `tests/turns.rs` and the heap test.
6. The system name records and the panic, with tests.
7. ADR-0189 §2, the crate docs, `crates/ecs/README.md`, `layers.ron`.

## Acceptance criteria

- [ ] `World::dump` writes the same text as today for every existing
      test, and `a_world_hashes_as_pinned_on_every_target` passes
      unchanged (or, on step 1's fallback, the new hash is pinned and a
      `Breaking:` line names it).
- [ ] `World::hash` of a warm world of 1,000 entities with three
      components each and two resources makes no heap call
      (`crates/ecs/tests/hash_alloc.rs`, as
      `crates/sound/tests/mix_alloc.rs` counts: debug builds, this
      thread's calls).
- [ ] A value whose `Serialize` fails still fails `dump` and `hash`
      with `DumpError::at` naming its path
      (`a_value_that_refuses_to_serialize_fails_the_dump_and_the_hash_naming_it`
      passes unchanged).
- [ ] `state_hash(&world) == world.hash()`, and `state_hash` of a
      `World` equals that of its dump read back into a registered world
      (property test over random operation lists, as the dump's
      proptests make them).
- [ ] `world == world.clone()`; two worlds that dump alike are equal;
      a world one write apart is not; a world holding a NaN equals its
      clone; a world holding `Refuses` equals its clone and not the
      world without it; two worlds whose one component writes field `a`
      in one and field `b` in the other, with one value, are not equal.
- [ ] Two `LockstepSession`s over the test rules play ten commands and
      agree on every hash; a peer whose world was changed outside a
      command is caught as a desync.
- [ ] `solve` finds the shortest line of a small ECS puzzle, and
      `check_no_dead_ends_keyed` with a key built from queries finds its
      dead end.
- [ ] A `History` of the test rules serializes to RON (the world as its
      dump's form), and `rewind_to` gives a world equal to the one at
      that point.
- [ ] Two schedules running two different functions under one name over
      one world panic at the second's run, naming both; the same
      function under one name in two schedules, a rebuilt schedule, and
      a schedule run on a clone and on a loaded world don't.
- [ ] `tools/layers.ron` lists `erased-serde` for `shuyi-ecs` and
      `cargo xtask check-layers` and `cargo deny check` pass.
- [ ] ADR-0189 §2 is amended.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `state_eq` and NaN in `shuyi-core`; the error's path; the
  name records.
- Property: `Serialize` against the dump read back; `Eq` against the
  dump's text.
- Integration: `tests/turns.rs` (lockstep, solver, history) and
  `tests/hash_alloc.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
