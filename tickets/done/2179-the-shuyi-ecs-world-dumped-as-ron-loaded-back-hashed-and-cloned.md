---
id: "2179"
title: "The shuyi-ecs world dumped as RON, loaded back, hashed and cloned"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2107"]
nick_input: none
completed: 2026-12-13
---

# 2179 — The shuyi-ecs world dumped as RON, loaded back, hashed and cloned

## Context

**From 2107 (done):** `crates/ecs` (`shuyi-ecs`) holds the store, the
queries, the resources, the change ticks, the commands and the schedule
that [ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
chose. 2107 split off at its size valve the part of its step 4 that makes
the world state: its dump, its load, its hash and `World: Clone`. This
ticket builds them. **If ADR-0189 differs from a line below, the ADR
wins.**

What 2107 left for it, in `crates/ecs/src/`:

- `World::register::<T>` and `register_resource::<T>` already ask
  `T: Serialize + DeserializeOwned + Clone + 'static`, so the dump, the
  load and the clone add no bound. The registered columns sit behind
  `column::AnyColumn` (registration order, each with its name): its
  save, load and clone go there, as `drop_value` and `clamp_ticks` did.
  Resources are `resource::Resource` (name, boxed `RefCell<T>`), in
  registration order: they need the same three, behind a trait of their
  own.
- `entity::Entities` is the allocator: each slot's generation and live
  bit, and the free stack. A slot whose generation would pass `u32::MAX`
  is retired, not freed (as `shuyi_core::Arena` does), so a dead slot off
  the free stack is whole only at generation `u32::MAX`.
- The change ticks: `World::tick`, each column's `Ticks { added, changed
  }` in dense order, and each system's last run in `World::last_runs`,
  by the system's name. A tick is clamped at each multiple of
  `change::CHECK_EVERY`, so it needs no other state.
- `Local<T>` lives in the system, not the world, and stays out of all of
  this (its doc says so).

## Nick input

None.

## Scope

**In:**
- **`World::dump()`**: the world as RON text (ADR-0189 §3), its lines
  ended by `\n` (through `shuyi_assets::ron::to_string_pretty`, ticket
  3575). It holds the allocator (each slot's generation and live bit,
  and the free stack), the change tick, each system's last run by name,
  the resources by name, **the entities by id, each with its parts by
  name** (`/entities/12/pos/x` as a JSON Pointer: a part's value sits
  under its name, with no wrapper), and each column's dense order as a
  list of ids with each one's `added` and `changed` ticks, so a loaded
  world iterates, spawns and hashes as the saved one would. Components
  and resources are written through their serde derives by the names
  given at registration (ADR-0084 §3), with no reflection.
- **`World::load`**: reads a dump into a world with the same types
  registered under the same names. It checks the allocator (each free
  index below the slots' count, listed once, not live; every dead slot
  free or retired at the last generation; a part on a dead entity; a
  column order that lists an entity without the part, or misses one)
  and refuses a broken one with an error naming what is wrong, never a
  panic or two entities on one id. A name no type is registered under is
  an error naming it.
  - Without the `ron` crate in `shuyi-ecs` (its one outside crate stays
    `serde`): `shuyi_assets::ron_text::parse` gives each value's span,
    and `shuyi_assets::parse_ron::<T>` reads each part's text as its
    type. Add `shuyi-assets` to `shuyi-ecs`'s engine crates in
    `tools/layers.ron`, with why.
- **`World::hash()`**: `shuyi_core::state_hash` of the dump's serde form
  (not of its text, so it needs no RON writer); every registered
  component and resource is in it, with no opt-in per component.
- **`World: Clone`**, through a clone per registered type, for the
  pilots' `S: TickSim + Clone` and `EcsRules`' `check` on a clone (2108,
  ADR-0189 §8).
- The dump's layout in the crate's docs and its README, and a line in
  `docs/formats.md` if the docs map asks one for a text the engine
  writes.

**Out (do not do):**
- scenes (2221) and a component's remap of the ids it names (2221's
  `MapIds`);
- running a schedule in a stage, the parallel schedule and the example
  (2108).

## Implementation steps

1. Read ADR-0189 §3 and `crates/ecs/src/` as 2107 left it.
2. Add save, load and clone to `AnyColumn` and to a resource trait, and
   write the dump's serde form and the hash.
3. Write the RON text and the load from it, with the allocator's and the
   columns' checks.
4. Add `World: Clone`.
5. Run the gates.

**Estimated size:** about 1,100 lines (code 550, tests 450, docs 100).

**Split:** past 900 lines, split off `World: Clone` (step 4) into a new
ticket blocked by this one.

## Acceptance criteria

- [x] The same spawns, systems and despawns give the same hash in two
      runs and in the web build (a test in CI's wasm job).
- [x] `World::dump` then `World::load` gives an equal world (property
      test over random worlds).
- [x] A world loaded from its dump iterates, spawns the next entity
      and hashes as the saved world does (the raw hash, not only the
      entities).
- [x] A write by a system that runs after its reader, saved before the
      reader's next run, is still `Changed` to that reader after a
      load.
- [x] `World::load` refuses an allocator with a free index out of
      range, listed twice or live, a dead slot neither free nor retired,
      and a part or a column order that disagrees with the allocator,
      each with an error and no panic.
- [x] A clone of a world dumps as the world does, and changing one
      leaves the other as it was.
- [x] The crate still depends on nothing outside the workspace but
      `serde`, and builds for `thumbv7em-none-eabihf`.
- [x] All gates in the `run-gates` skill pass, mutation testing in CI
      included.

## Tests required

- Unit: the dump's layout (a golden text of a small world); each refusal
  of a broken dump; a name no type is registered under.
- Property: dump and load round trip over random worlds; hashes equal
  across two runs of random command lists; a clone dumps as its world.

## Completion notes

What was done:

- `crates/ecs/src/value.rs`: a value's serde form, kept (`Value`, and a
  `Serializer` that records it). Each column and resource hands the dump
  its values through it, since the dump can't name their types; its own
  `Serialize` makes the same calls again, so RON writes a part as it
  writes the part's type, and the hash reads the same form. A test
  holds both equal over every kind of value serde has.
- `crates/ecs/src/dump.rs`: `World::dump` (RON through
  `shuyi_assets::ron::to_string_pretty`, two levels a line an item so
  each entity is one line, ended by `\n`), `World::hash`
  (`shuyi_core::state_hash` of the same form), `World::load` (read by
  `ron_text::parse`'s spans and `parse_ron`, every check in the scope,
  the world left as it was on an error), `DumpError` and `LoadError`
  (`Shape`, `Unregistered`, `Broken`, each with a JSON Pointer).
- `AnyColumn` gained `order`, `save`, `empty`, `load` and `clone_box`;
  resources became `Slot<T>` behind `AnyResource` (`save`, `load`,
  `empty`, `clone_box`); `Entities::from_parts` checks an allocator;
  `World: Clone`.
- `tools/layers.ron`: `shuyi-ecs` may depend on `shuyi-core` and
  `shuyi-assets`; its one outside crate stays `serde`.
- Docs: the crate's README (*The world's state*, the layout), the crate
  doc, and a line in `docs/formats.md`'s *Untrusted files* (*Read, but
  not fuzzed here*) for `World::load`.

Deviations:

- **The value tree** (about 440 lines) wasn't in the estimate. The
  hash is of the dump's serde form, not its text, and a column can't
  hand a generic `Serializer` through `dyn`, so each value is recorded
  once as a `Value` that RON and the hash both read. No ticket: it is
  the dump's own serde form.
- **The dump's layout**, as the ticket left open: the top-level fields
  are `slots` (`(generation, live)` each), `free`, `tick`, `last_runs`,
  `resources`, `entities` and `columns`; an entity's parts and a
  column's order are maps keyed by name (a string), not structs, so a
  part's name is in the hash, which leaves a struct's field names out.
- **A slot held for a deferred spawn** (seen only inside a schedule's
  commands) makes `dump` and `hash` a `DumpError` naming the slot: the
  spawn's bundle and its command are in no dump, so no dump is written
  mid-commands (CodeRabbit's review).
- **Names in name order:** a dump writes resources, parts and columns by
  name, not in registration order, so a world that registers the same
  types in another order dumps and hashes alike (CodeRabbit's review).
- **Review (CodeRabbit):** `load` reads the text with RON first, whose
  limit of 128 refuses a deep nesting before `ron_text::parse`, which has
  none, can run out of stack; and a NaN records as `f32::NAN` or
  `f64::NAN`, the one RON reads back, so a world hashes as its dump loads.
  A field or variant RON writes as a raw identifier (`r#triangle-list`)
  doesn't load until `ron_text` reads raw identifiers: 3819 does that.
  A Unicode one (`café: 1`) doesn't load either, as `ron_text` reads
  ASCII names only: 3821, written here, makes `ron_text` read every
  identifier `ron` writes, with a property test over the class.
- **Review (CodeRabbit, third):** `load` swaps every column and resource
  in before it drops the old ones, so a value whose drop panics leaves
  the world loaded whole (a test in `tests/unwind.rs`); `Clone`'s doc
  says a clone taken inside a schedule's commands isn't dumped.
- **Review (CodeRabbit, fourth):** `load` checks every entity and
  column order before it builds any value, so a dump refused for its
  shape drops no value (one whose drop panics can't turn the
  `LoadError` into an unwind; a test in `tests/unwind.rs`).
- **Not split at `World: Clone`:** see `Size:` below.

Size: 1,989 counted lines, the split point's `World: Clone` is about 60 lines of the 1,284 of code, finished and tested; moving it to a ticket of its own wouldn't bring the PR under 1,500. The rest is the dump, the load and the hash, which need the value tree together.

Follow-ups: 3821

Coordinated: 3773 (both write `docs/formats.md`, in different sections: 2179 adds a bullet under *Untrusted files*, #919 changes one sentence on editing a RON file; whoever lands second merges `main` and keeps both)

Coordinated: 2644 (both write `docs/formats.md`: 2179 adds a bullet under *Untrusted files*, #932 changes the promise for lockstep's messages under *Untrusted files*; whoever lands second merges `main` and keeps both)

Coordinated: 2180 (both write `docs/formats.md`: 2179 adds a bullet under *Untrusted files*, 2180 a row of the formats table and a check line; whoever lands second merges `main` and keeps both)

Coordinated: 2273 (both write `docs/formats.md`: 2179 adds a bullet under *Untrusted files*, 2273 a part under *3. Writing back*; whoever lands second merges `main` and keeps both)

No break: every item is new.

Book: none, `shuyi-ecs` has no chapter of the book yet; its README holds the dump's layout, and 2108's example brings it into a stage.

Skills: none, the dump is no asset format, schema or template of the skill pack.

Behaviour: none, the crate is unreleased and no game uses it (`gh search code --repo ibasho-corp/visions-of-shuyi shuyi_ecs`: no hit).
