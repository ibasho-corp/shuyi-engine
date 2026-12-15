---
id: "2169"
title: "Parked: Scenes for the arena: a small SceneStore trait over Arena<T> and World, Arena::insert_at, and several arenas in one scene file"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: blocked
blocked_by: ["2170", "2221"]
nick_input: none
completed:
---

# 2169 — Scenes for the arena

> **Parked** (ADR-0189 §6, ticket 2904, 2026-12-01): a shared store trait has no second real consumer today: the editor's tree reads the dump, no game on the arena asks for scenes, and 2705's columns stay inside their module. Nobody starts it until Nick unparks it, when a game on the arena asks for scenes or prefabs. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

## Context

[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§6 (ticket 2904) chose scenes for `shuyi-ecs` alone: 2221 writes the
`*.scene.ron` file, `SceneError`, `Remap` and `MapIds` in
`shuyi-assets` behind its `scene` feature, naming nothing of the ECS,
and the `World` side in `shuyi-ecs`. Until this ticket, an arena world's
scene is its serde dump, and its prefab is a function that builds
values.

This ticket is the other way the ADR measured, kept for when a game on
2170's `Arena<T>` wants Bevy's scenes and prefabs: saved with their ids,
instanced with new ids, the same file. The sketches are
`research/ecs/src/sketches/scenes_shared.rs` and `scenes_arena.rs`, in
2904's harness (once 2705's last commit deletes it, read them at the
commit `docs/research/ecs.md` links). Their counts, in code lines:

- the trait, the generic functions and the `World` impl: 82, against
  2221's 62 of `World`-only code (+20);
- the arena's impl: 38, and `Arena::insert_at`: 17;
- `Both<A, B>`, two arenas as one store: 47 a pair.

## Nick input

None (technical). Scheduling: parked, see above.

## Scope

**In:**
- **`SceneStore`** in `shuyi-assets`, beside 2221's file, behind its
  `scene` feature:
  `ids(&self) -> Vec<u64>` (in id order), `write(&self, id) ->
  Result<Parts, SceneError>`, `read(&mut self, at: Option<u64>, parts)
  -> Result<u64, SceneError>` (at an id when loading, at a new one when
  instancing), and `map_ids(&mut self, id, &Remap)`.
- **2221's save, load keeping ids and instance** become generic
  functions over `SceneStore` in `shuyi-assets`, and `shuyi-ecs`
  implements the trait for its `World` with its `SceneRegistry`.
  `Scene::from_world`, `load_into` and `instance` keep their signatures,
  so nothing a game wrote changes.
- **`impl SceneStore for Arena<T>`** in `shuyi-assets` (the orphan
  rule: the trait is there), for a `T` that is serde, `MapIds` and named
  (`Named`, a `const NAME: &str`, ADR-0084 §3): each entry has one part,
  named by its type, as 2221's file already allows.
- **`Arena::insert_at(id, value)`** in `shuyi_core::arena` (2170): puts
  a value at a free slot with the id's generation, or refuses an id
  taken. It keeps the free list as a fresh arena's would be after the
  same inserts.
- **`Both<A, B>`**: two stores as one, so one scene (a prefab of doors
  and rocks) describes both. The second store's mark can't be bit 63 of
  the id: an `Id<T>` is a `u64` with its whole `u32` generation in the
  high bits (2170, ADR-0189 §3), so a generation of `0x8000_0000` or more
  sets it, and the first store's id would read as the second's. How
  the store reaches the file is this ticket's to design, first: two
  arenas can hold the same `u64` id, so `SceneStore`'s `ids`, `write`,
  `read` and `map_ids` take the store with the id, and 2221's `Remap`
  (one table over the file's ids) becomes one table per store. The ADR
  this ticket writes, or its completion notes, record the shape.
  A reference from one arena's thing to another's is a typed `Id<T>`
  (2170), and `MapIds` for it reads that arena's half of the `Remap`.
- The module docs and the book's section on scenes (2221's, in chapter
  7, *Saves and settings*) get an arena world's scene beside the ECS's.

**Out (do not do):**
- a store trait for anything but scenes (a listing, a query): the tools
  read the dump (ADR-0189 §5, §7);
- 2705's `UnitTable` as a scene store: its columns stay inside their
  module (ADR-0015 §3);
- scenes based on other scenes, and prefab overrides (2294);
- reload of an arena scene in a running game: a follow-up if a game
  asks.

**Estimated size:** about 700 lines (code 200, tests 350, docs 150).

## Implementation steps

1. Read ADR-0189 §3, §6 and §7, the two sketches with their tests,
   2221's code and 2170's arena.
2. Move 2221's save, load and instance onto `SceneStore`; implement it
   for the `World`; check 2221's tests pass unchanged.
3. Add `Arena::insert_at` with its tests.
4. Implement `SceneStore` for `Arena<T>`, then `Both<A, B>`.
5. Write the docs and the book's section, then run the gates.

## Acceptance criteria

- [ ] The generic way writes, byte for byte, the file 2221's `World`
      code wrote before it (a test over 2221's fixtures).
- [ ] An arena saved to a scene and loaded keeping ids has the same ids
      and the same text dump. (Its next `insert` may differ from the
      saved arena's: a scene holds only live ids and parts, 2221, not
      the free slots and generations a save keeps in the arena's serde
      form.)
- [ ] A prefab of doors and rocks in two arenas, instanced twice, keeps
      each door pointing at its own pair's rock.
- [ ] `Arena::insert_at` refuses a taken id.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `insert_at`; each `SceneStore` method for the arena; `Both`'s
  id marking.
- Property: arena save, load, compare; instance twice, no shared ids.
- Snapshot / integration: the byte-for-byte test against 2221's file.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
