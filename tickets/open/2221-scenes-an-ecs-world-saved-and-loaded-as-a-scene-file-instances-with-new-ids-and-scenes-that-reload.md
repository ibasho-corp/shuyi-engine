---
id: "2221"
title: "Scenes: an ECS world saved and loaded as a scene file keeping its ids, instances with new ids, and scene files that reload in a running game"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2107", "2179", "2220", "2907", "2005"]
nick_input: none
completed:
---

# 2221 — Scenes

> **For 0.2.0** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.8): work on the ECS starts once 0.1.0 is out.

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): every feature
on Bevy's homepage. Bevy's scenes: "create, save, and load ECS worlds";
loading keeps entity ids, "useful for save games"; instancing makes
linked copies with new ids (prefabs); changes to scene files apply to
running apps.

2179's `World` dumps to RON and loads back (2107 split it off). This ticket makes
that an asset kind with a format, as ADR-0007 asks of every kind:
standard text first, an optimized form derived and tested equal.

**From 2904 (done):**
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§6 chose scenes for `shuyi-ecs` alone, with no store trait, and found
what the sketches in `research/ecs/src/sketches/` (`scene_file.rs`,
`registry.rs`, `scenes_ecs_only.rs`, 168 code lines with tests) show
below: where the parts live, why saves go through `World::dump()`, and
how an `Entity` field is written. The arena's side is 2169 (parked).

## Nick input

None.

## Scope

**In:**
- **`Scene`**, an `AssetKind`, and its format `*.scene.ron`:
  ```ron
  Scene(
    entities: [
      (id: 1, components: { "Pos": (x: 3, y: 4), "Door": (to: 2) }),
      (id: 2, components: { "Pos": (x: 9, y: 4) }),
    ],
    resources: { "Weather": Rain },
  )
  ```
  Components by registered name (a `SceneRegistry` built on 2107's
  registration, `world.register::<T>("pos")`, and ADR-0084 (2907's):
  the name is the one given at registration (its §3), a component is
  written and read back through its serde derives, its shape is its
  `JsonSchema` in the tools, and a path into it is a JSON Pointer (§5),
  with no model of the registry's own); an unknown name is an error
  naming the file, the entity and the name.

  **The file names nothing of the ECS**, so a later scene of 1119's
  arena reads the same file and adds no second format. An entry is an
  `id` (a `u64`, as in the example) and its parts by registered name.
  An arena thing would be one part, named by its type. Archetypes and
  storage stay out of the file, and so does a generation as a field of
  its own: the `u64` is the whole id, so loading keeps it.
  **Where the parts live** (ADR-0189 §6): the file, `SceneError`,
  `Remap` (the table from the file's `u64` ids, old to new) and the
  `MapIds` trait are in `shuyi-assets`, behind a `scene` feature of its
  own, as a format is (ADR-0007; its default as ADR-0173 says), naming
  nothing of the ECS. `SceneRegistry`, `Scene::from_world`, `load_into`,
  `instance` and `MapIds` for `Entity` are in `shuyi-ecs`. No store
  trait: 2169 (parked) adds one when a game on the arena asks for
  scenes, and changes nothing a game wrote here.
  An `Entity` inside a component serializes as the same `u64` as an
  entry's `id` (the generation in the high 32 bits, the slot in the low
  32, ADR-0189 §3), so a file's references read like its ids.
- **Saving:** `Scene::from_world(&World, filter)` writes the entities
  and resources a filter picks, in id order, so the text is stable.
- **Loading keeps ids:** `scene.load_into(&mut World)` puts each entity
  at its id. A scene keeps the live ids, not the allocator's free slots
  and generations, so a world loaded from a scene spawns its next entity
  at another id than the world that saved it. **So a save goes through
  `World::dump()`** (2179), which holds the allocator, through
  `Storage` as saves are today in `shuyi_core::save`, and the module
  docs say why.
- **Instancing gives new ids:** `scene.instance(&mut World) ->
  InstanceId` spawns fresh entities. A component field of type `Entity`
  is remapped to the new ids through the `MapIds` trait, which maps
  through `Remap`, so the same table serves 2169's arena scenes. There
  is no derive (ADR-0189 §2): a component that holds an `Entity`
  implements `MapIds` by hand (a line a field), the trait's default does
  nothing, and registration keeps each type's remap function as it keeps
  its save and load (`research/ecs/src/sketches/registry.rs`). So a door
  still points at its partner. Instances may nest (a
  scene names another by path).
- **Reload:** a `Hot<Scene>` (2220) and `World::reload_instance`: in
  debug builds, a changed scene file despawns its instance's entities
  and spawns the new ones at the same ids, keeping components the
  scene doesn't name (a component added at run time stays).
- **Packs:** the pack format (ADR-0023) bakes scenes, and the equality
  test covers a scene fixture.
- **From 2802 (done):** the book's chapter 7, *Saves and settings*
  (`site/content/learn/book/saves-and-settings.md`), gets a section on
  scenes: a world saved to a `*.scene.ron` file, loaded back with its
  ids, and instanced with new ids, with its snippets in
  `site/snippets/`. A save goes through `World::dump()`, which keeps
  the allocator and the change ticks, and the section says so: a scene
  doesn't, so a game resumed from one may spawn other ids.

**Out (do not do):**
- scenes based on other scenes, and prefab instances with overrides:
  2294, blocked by this one;
- relations between entities (2153). **Either order with 2153:** if 2153
  is done, the scene writes only a relation's forward side and rebuilds
  the reverse side on load, with a round-trip test; if not, nothing to
  do (2153 adds that rule to this format).
- an editor for scenes: the editor research (2506, parked) decides
  whether one of its panels edits `*.scene.ron` files, and writes its
  ticket;
- scenes for the arena of plain structs: 2169 (parked, blocked by 2170
  and this ticket), which reads this same file through this same remap
  over a small `SceneStore` trait. Until then the arena keeps its serde
  dump (ADR-0189 §6);
- Tiled or LDtk map objects read as a game's own types (2232, parked).
  Spawning them into an ECS world through `SceneRegistry` and
  `MapEntities` is a follow-up of 2232, written when a game on the ECS
  asks.

## Implementation steps

1. Read ADR-0189 §3 and §6 and its sketches (`scene_file.rs`,
   `registry.rs`, `scenes_ecs_only.rs`), 2179's dump and load, 2220's
   `Hot`, ADR-0023 and ADR-0084.
2. Write `SceneRegistry`, the format and its errors.
3. Write saving, loading with ids, and instancing with remapping.
4. Add reload and the pack test.
5. Run the gates.

## Acceptance criteria

- [ ] A world saved to a scene and loaded into an empty world has the
      same entities, ids and components (property test). The test
      compares those, not the allocator: a scene keeps live ids, not
      free slots (ADR-0189 §6).
- [ ] Two instances of a scene with a door pair point each door at its
      own partner.
- [ ] Editing a scene file in a running test (2220's headless script)
      changes the instance and keeps a run-time component.
- [ ] A broken scene file's error names the file, entity and component.
- [ ] A load or an instance that fails (an id taken, an unknown name,
      a part that doesn't read) leaves the world as it was: every id
      and part is checked before the first spawn, and a retry of the
      fixed scene succeeds. (Neither 2904 sketch does this yet:
      `scenes_ecs_only.rs` spawns before it checks, and
      `scenes_shared.rs` checks one entry before spawning it, so a bad
      second entry leaves the first spawned. 2221 checks the whole
      scene, every entry's id and parts, before its first spawn.)
- [ ] The pack's equality test passes with a scene.
- [ ] The scene file, `SceneError`, `Remap` and `MapIds` are in
      `shuyi-assets` behind its `scene` feature, the `World` side in
      `shuyi-ecs`, and the module docs show the file's shape with no
      field only an ECS has.
- [ ] An `Entity` field in a scene file is the same `u64` as the entry's
      `id` it names.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each error; remapping; nested instances.
- Property: save, load, compare; instance twice, no shared ids.
- Fuzz-style: random bytes never panic the format (ADR-0007).

## Completion notes

*(Filled in by the session that completes the ticket.)*
