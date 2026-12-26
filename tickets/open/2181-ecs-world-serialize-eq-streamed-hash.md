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
- **The hashed form is laid out for a reader.** For each entity it asks
  every column, held or not, and writes each part's name as text; then it
  writes every column again as `(id, added, changed)`. Counted from
  `dump.rs` and `hash.rs`: 1,000 entities with three components of two
  integers feed about 210 KB, of which 60 KB are the values. Written by
  column, each name once, the same facts take about 126 KB (1.6 times
  less), with one call a column in place of 3,000 or more. Time wasn't
  measured.
- **A skipped field leaves no mark.** `value.rs` records no field a
  component skips (its `fields!` macro has no `skip_field`, 187–210), so
  two worlds whose component `{ a: Option<u8>, b: Option<u8> }`, both
  skipped when `None`, holds `a: 3` in one and `b: 3` in the other dump
  apart and hash alike. `erased-serde` 0.4.11 passes `skip_field` on.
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

Amended 2026-12-22 (audit): the hash reads a form by column, so the pinned
hash moves once, it tells skipped fields apart, and the turn-tool tests say
how their rules are cloned.

## Nick input

None.

## Scope

**In:**
- **`World: Serialize`**, every value through its own type's
  `Serialize`, with no tree in between. A column and a resource slot hand
  their value to an `erased_serde::Serializer` (`AnyColumn::save` and
  `AnyResource::save` become `serialize_value(&self, …, &mut dyn
  erased_serde::Serializer)`), and `form()` becomes a borrowing form whose
  parts serialize lazily. It has two layouts, picked by
  `serializer.is_human_readable()`:
  - **readable** (RON): exactly the dump's form (`dump.rs`'s module doc).
    `World::dump` writes it as today, text unchanged, and `World::load`
    reads it;
  - **compact** (`state_hash`'s `Hasher` answers `false`, `hash.rs:319`):
    the slots, the free stack, the tick and the last runs; then the
    resources and the columns in name order, each name once. A column
    serializes itself whole, in one erased call: per place in dense
    order, its id, its two ticks packed in one `u64`, and its value.
    `World::load` can't read it, and the docs say so.
  `World::hash` is `state_hash(self)`, so lockstep, which hashes the
  rules, gets the compact form too. The pinned hash
  (`a_world_hashes_as_pinned_on_every_target`,
  `crates/ecs/src/tests/dump.rs:109`) moves once, with a `Breaking:`
  line. A `Behaviour:` line says that a component whose `Serialize` asks
  `is_human_readable` is now hashed in its compact form: `value.rs`'s
  recorder always answered `true`.
  - **No heap call in the hash.** The columns and the resources are
    walked in name order from an index kept sorted at registration (not
    sorted per call); a column's order is an iterator, not a `Vec`; a
    value's path is formatted only when its `Serialize` fails, and the
    error still names it (`DumpError::at`, `/entities/3/pos`), in both
    layouts, through a side slot the serializing form fills on the first
    failure.
  - **Skipped fields.** **Either order with 2188:** if 2188 is done, add
    the test that two worlds whose component skips a different field hash
    apart; if not, 2188 adds it, since its mark in `state_hash` is what
    tells them apart.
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
    made public with `write<T: Serialize>` and `finish`), and each column
    writes the same compact form to it; `Serialize` still goes through
    erased-serde. Record which in the PR.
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
- **`World: PartialEq + Eq`**: two worlds are equal when their compact
  forms are, names included. That form holds what the dump holds, so
  worlds that dump apart are unequal, the change ticks included. (A
  component whose `Serialize` writes less for machines than for readers
  is the one exception; the doc says so.) `shuyi-core` gains `state_eq<T:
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
  (not 2108's `EcsRules`, which this doesn't build). A `Schedule` has no
  `Clone`, and `solve` needs `R: Clone + Eq + Serialize`: the test's
  rules build their schedule again from a function when cloned, and
  compare and serialize by the world alone (2108 does the same for its
  adapters).
- **ADR-0189 §2 and §3 amended** with the `write-adr` skill:
  `erased-serde` is the crate's second outside crate, and why `value.rs`
  went (§2); the hash is `state_hash` of the compact form, not of the
  dump's (§3).
- **Either order with 2194:** if 2194 is done, `state_hash` takes a map's
  entries in any order, and the stream feeds it with no work here; if not,
  nothing to do (2194 changes `state_hash`). Either way nothing here sorts
  a component's map, and `Eq` compares it in its own order.

**Out (do not do):**
- a digest kept per column, so that an unwritten column isn't hashed
  again: every write path would have to clear it, and a missed one hides a
  desync. Give the hash's time in the PR; a follow-up can weigh it;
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

**Estimated size:** about 1,650 lines (code 530, tests 470, docs 160, and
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
   on columns and slots; the lazy form in its two layouts; `impl
   Serialize for World`; `dump` and `hash` through it; the error's path
   on failure only; the new pinned hash.
4. Remove `value.rs` and its tests; `impl PartialEq, Eq for World`.
5. `tests/turns.rs` and the heap test.
6. The system name records and the panic, with tests.
7. ADR-0189 §2 and §3, the crate docs, `crates/ecs/README.md`,
   `layers.ron`.

## Acceptance criteria

- [ ] `World::dump` writes the same text as today for every existing
      test.
- [ ] `a_world_hashes_as_pinned_on_every_target` pins the compact form's
      hash, on wasm32 too, and a `Breaking:` line names the change.
- [ ] A component that writes one thing for readers and another for
      machines dumps the first and hashes the second (a test), and the
      `Behaviour:` line names it.
- [ ] The hash's time on a world of 1,000 entities with three components
      each, before and after, is in the completion notes.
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
- [ ] ADR-0189 §2 and §3 are amended.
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
