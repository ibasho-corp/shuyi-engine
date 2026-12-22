---
id: "3836"
title: "Make Bakeable mean it bakes: SfxDef and TerrainTilesDef have no binary form, 7 kinds are unpinned, a sparse fixture hides a change, and same_in misreports NaN"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3836 — Make Bakeable mean it bakes

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`Bakeable` (`crates/assets/src/pack/bake.rs:30-32`) is blanket-implemented
for any `AssetKind + Serialize + DeserializeOwned + PartialEq + Debug`.
Its message says "a kind is `Bakeable` once it has" those traits. That
promises more than it keeps:

- **No binary form.** `SfxDef` (`crates/assets/src/sfx.rs:102` on) uses
  `#[serde(from = "RawSfxDef")]` and `skip_serializing_if` fields;
  `TerrainTilesDef` (`crates/assets/src/tileset/def.rs:40`, with
  `PropAt` at `:82` and `LayerDef`) does the same. postcard is not
  self-describing, so a skipped field shifts every byte after it and the
  value doesn't read back. **The counterexample:** baking any `SfxDef`
  with `vibrato: None` fails.
- **A false failure.** `same_in` (`bake.rs:113-141`) compares the
  source's and the pack's loads with `PartialEq`. A `NaN` `f32` (a
  `CinematicFile`'s `seconds`) is never equal to itself, so a bake of
  such a file fails with `PACK_DIFFERS` though both loads are the same
  bits.
- **Unpinned.** The binary-form snapshot (`crates/assets/src/pack/tests.rs:755-785`)
  and the fuzz `baked!` list (`crates/assets/src/fuzz.rs:179-200`)
  cover 20 kinds; 27 engine kinds are `Bakeable`.
- **Pinned by a sparse value** (3839, merged here). `pack::VERSION`
  covers the binary form of the engine's kinds and is bumped by hand. The
  snapshot is its one guard, and it holds one value a kind: five of
  `FontAtlasDef`'s nine fields are empty or `None` in it. A new field
  inside one of those moves no byte of the snapshot, so `VERSION` stays
  and an old pack reads wrong. And nothing stops a session from accepting
  a changed snapshot without a new `VERSION`.

`same_in` runs at bake time, so a game that bakes `SfxDef` gets a failed
bake, not a broken shipped pack: the bug is a promise that can't hold.
`GridMap` already solves the shape problem with a plain derive plus
`#[serde(with = "look_in_full")]` (`crates/assets/src/grid_map.rs:233`, `268`).

## Nick input

None.

## Scope

**In:**
- `SfxDef` and `TerrainTilesDef` (with `PropAt` and `LayerDef`) get a
  binary form: the RON shape moves to a text-only wrapper, and the asset
  type gets a plain derive. The RON text stays byte-identical.
- `same_in` compares the postcard bytes of the two loads.
- The snapshot and `baked!` cover all 27 `Bakeable` engine kinds, with a
  pack `VERSION` bump if pinning them needs one.
- A completeness test.
- **Full fixtures.** Each kind's pinned value fills every field, every
  `Option` with `Some` and every collection, and covers each enum variant
  (several values where one can't). A test walks each value with serde
  and fails on a `None` or an empty sequence the kind could fill.
- **A table of `VERSION` and the snapshot's hash** in the test: a changed
  snapshot under an unchanged `VERSION` fails.
- One bump of `VERSION` for all of this, and the rule in
  `docs/formats.md`'s pack section.
- **Either order with 3802:** if 3802 is done, add its tune kind to the
  completeness list and the snapshot; if not, nothing to do (3802 adds
  its kind to the list when it lands).

**Out (do not do):**
- Checking a baked value's rules on decode (3831).
- Fuzzing the round trip of every input (3837).
- Save migrations and save fixtures (2110).
- Tracing shapes with serde-reflection: ADR-0023 keeps it as an idea if
  full fixtures prove too easy to get around.

**Estimated size:** about 900 lines (code 250, tests 600, docs 50),
snapshots apart.

## Implementation steps

1. In `crates/assets/src/sfx.rs`, move the RON attributes (`from`,
   `skip_serializing_if`) to the text format's own wrapper, as `GridMap`
   does; `SfxDef` itself derives plainly. Same in
   `crates/assets/src/tileset/def.rs`.
2. In `crates/assets/src/pack/bake.rs`, give `same_in` a `Bakeable` bound
   and compare `postcard::to_allocvec` of both loads.
3. In `crates/assets/src/pack/tests.rs` and `crates/assets/src/fuzz.rs`,
   add the 7 missing kinds; bump `VERSION` if the snapshot moves for a
   kind already pinned.
4. Add a macro list of every engine `Bakeable` kind in the pack tests,
   and a test that reads `crates/assets/src` for `impl AssetKind for`
   and fails on a kind the list misses. For each listed kind, a postcard
   round-trip proptest.
5. Fill each kind's fixture, and add the walk that fails on an empty
   field.
6. Add `const SHAPES: &[(u32, u64)]`, each `VERSION` with the FNV hash of
   its snapshot's text, and its test. Bump `VERSION` once.

## Acceptance criteria

- [ ] An `SfxDef` with `vibrato: None` and a `TerrainTilesDef` bake and
      read back equal (fixed tests).
- [ ] The sfx and tileset write tests still pass: the RON text is
      unchanged.
- [ ] A `CinematicFile` with a `NaN` `seconds` bakes with no
      `PACK_DIFFERS` (fixed test).
- [ ] The snapshot and `baked!` list all 27 kinds.
- [ ] No pinned value has a `None` or an empty collection its kind could
      fill, and each enum variant is covered (the walk's test).
- [ ] Accepting a changed snapshot without a new `VERSION` row fails the
      table's test (tried once by hand, said in the completion notes).
- [ ] `docs/formats.md` states the rule.
- [ ] The completeness test fails when an `impl AssetKind for` is added
      without a list entry, and the per-kind round-trip proptests pass
      (the guard, `AGENTS.md` rule 14).
- [ ] The completion notes have a `Breaking:` line if `VERSION` moved
      (old packs must be baked again), and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: the three fixed cases above.
- Property: per kind, a generated value postcard-encodes and decodes to
  an equal value (bytewise equal re-encode for kinds with floats).
- Unit: the walk over each pinned value; the `VERSION`-to-hash table.
- Snapshot: the extended binary-form snapshot.

## Completion notes

*(Filled in by the session that completes the ticket.)*
