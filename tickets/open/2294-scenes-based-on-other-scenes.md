---
id: "2294"
title: "Scenes based on other scenes: a scene file that inherits a base and overrides its entities' fields by id and JSON Pointer, and instances that patch their prefab, resolved at load and at bake"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2221"]
nick_input: none
completed:
---

# 2294 — Scenes based on other scenes

## Context

2221 saves and loads an ECS world as a `*.scene.ron` file, keeping its
ids, spawning instances with new ids, and reloading when the file
changes. The Bevy coverage audit of 2026-11-28 (`docs/ROADMAP.md`,
*Bevy's game coverage*) found what level-designed games build on top of
that: prefab variants. A goblin archer is the goblin with a bow and 12
hit points; a room is the base room with one door moved. Bevy's BSN
scenes inherit other scenes and patch them
(`crates/bevy_scene/src/scene_patch.rs`, `resolved_scene.rs`;
`crates/bevy_bsn/src/parse.rs`; `examples/scene/bsn.rs`).

Here there is no macro language. An override names an entity by its `id`
and a value inside that entity's `components` by one of
[ADR-0084](../../docs/adr/0084-one-description-of-a-games-types.md)'s
JSON Pointers, with the meaning 3417's `ron_text::apply` gives it.
Resolving is deterministic, so the baked pack is checked equal to the
resolved text (ADR-0007).

Why the id and not one pointer from the file's root: 2221 writes an
entity as `(id: 1, components: { "Pos": (..) })` in a list, with no name,
and `ron_text` reads a list's segment as an index
(`crates/assets/src/ron_text.rs`, *Pointers*). With
`/entities/0/components/Pos/x`, an entity inserted at the top of a base
would move every variant's override to another entity, and `check` would
pass wherever that one has the same component. 2221 keeps an entity's id
when it saves, so an id is stable.

Amended 2026-12-22 (audit): overrides are keyed by entity id, and the
resolved scene is printed by `shuyi import --print`, not by a new
subcommand of `shuyi scene`.

## Nick input

None.

## Scope

**In:**
- **A base:** a top-level `base: "room.scene.ron"` and overrides keyed
  by the base entity's `id`: `set: { 1: { "/Pos/x": 12 } }`, a map from
  a pointer inside that entry's `components` to its new value. `add` and
  `remove` are keyed by id too, for a component of an entity or a whole
  entity.
- **Instances:** an entry `(instance: "goblin.scene.ron", set: { 1: {
  "/Stats/hp": 12 } })` spawns a prefab with its overrides applied. The
  ids are the prefab file's, before 2221 gives the instance new ones.
- **Resolution:** bases resolved depth first, overrides applied in file
  order, at load and at bake: each finds its entry by id, then edits it
  with `ron_text::apply`. The result is a plain scene, the same as
  writing it out by hand.
- **Printing it:** `shuyi import <file> --print` prints the resolved
  scene. For that, bases are resolved inside the format's `decode`, which
  reads them through `DecodeCx`, and the scene kind registers a text
  writer with `import` (without one `--print` gives Rust's debug form,
  `KindOf::read` in `crates/cli/src/contract/import.rs`). No
  `shuyi scene resolve`: `shuyi scene` plays the game and answers its
  scene (`docs/contract.md`).
- **Checks:** `shuyi check` reports an id the base lacks, a pointer that
  names nothing, a value of the wrong type, a cycle of bases, and an
  entity a variant adds under an id its base has too (the base may have
  gained it later), each with the file, the line and the entity.
- **Reload:** an edited base re-resolves every scene and instance built
  on it (2220's reload).
- **From 3417 (done):** `ron_text::Pointer` reads ADR-0084 §5's pointers
  into a RON text, and `ron_text::apply` replaces, adds, removes and
  moves values at them, keeping comments: apply a text's overrides
  through them. **From 3773 (done):** the contract's `patch` operation
  (`crates/cli/src/contract/patch.rs`) reads RFC 6902 ops into the same
  `ron_text` edits. A scene's loader never links `shuyi-cli`: it applies
  its overrides with `ron_text::apply` itself, so an override and a
  `patch` op mean the same edit.
- New types follow ADR-0039; errors are `ContentError`s with a line.

**Out (do not do):**
- parameterised templates (a prefab with named parameters): a follow-up
  if a game asks;
- prefabs in the arena of plain structs (1119, parked);
- an editor for scenes (2506, parked).

**Estimated size:** about 1,100 lines (code 500, tests 450, docs 150).

**Split:** past 900 lines, split off instances (the second bullet) into
a new ticket.

## Implementation steps

1. Read 2221's scene format and loader, ADR-0084, 3417's
   `ron_text::apply`, and how 3773's `contract/patch.rs` reads its ops
   into edits.
2. Add `base`, `set`, `add` and `remove` to the format and its schema.
3. Write resolution with the cycle check.
4. Add instances.
5. Add the checks, the scene kind's text writer for `import --print`, and
   the bake's equality test.
6. Re-resolve on reload.
7. Write the docs page: a goblin and its archer variant. It says a
   base's ids are part of what its variants depend on: don't renumber
   them.

## Acceptance criteria

- [ ] A scene with a base and one `set` resolves to the base with that
  one value changed, equal to a hand-written fixture.
- [ ] An entity inserted in the base before entity 1 leaves a variant's
  override on entity 1.
- [ ] An id the base lacks, a pointer that names nothing, and an added
  entity whose id the base has too each fail `shuyi check` with the file,
  line and entity.
- [ ] `shuyi import <file> --print` prints a variant's resolved scene, and
  that text reads back as the same scene.
- [ ] Two scenes that are each other's base fail with a cycle error.
- [ ] Editing a base's value changes every instance on the next reload.
- [ ] The baked pack's scene equals the resolved text.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each override kind, the cycle check.
- Property: resolving then writing then resolving again changes
  nothing.
- Snapshot / integration: the bake's equality; reload of a base.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
