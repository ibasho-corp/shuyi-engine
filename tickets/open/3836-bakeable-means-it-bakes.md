---
id: "3836"
title: "Make Bakeable mean it bakes: five engine kinds fail their bake, 7 are unpinned, a sparse fixture hides a change, and same_in misreports NaN"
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
  with `vibrato: None` fails. `Motion::stills`
  (`crates/assets/src/target/motion.rs:47`) has the same attribute, so a
  game's kind that holds a `Motion` has the same fault.
- **Never equal to its source.** `SequenceFile` (`sequence.rs:110`),
  `QuestFile` (`quest.rs:104`) and `PictureSetDef` (`picture_set.rs:130`)
  each keep the source's line numbers in a private `#[serde(skip)]`
  `lines` field. The text reader fills it, the binary form leaves it out,
  and the derived `PartialEq` compares it. So by the code (not run) any
  such file with a step, a quest or a picture fails its bake with
  `PACK_DIFFERS`, though `docs/formats.md` says every engine kind can be
  baked. No game or example in this repository bakes one today.
- **A false failure.** `same_in` (`bake.rs:115-141`) compares the
  source's and the pack's loads with `PartialEq`. A `NaN` `f32` (a
  `CinematicFile`'s `seconds`) is never equal to itself, so a bake of
  such a file fails with `PACK_DIFFERS` though both loads are the same
  bits.
- **Unpinned.** The binary-form snapshot (`crates/assets/src/pack/tests.rs:754-786`)
  and the fuzz `baked!` list (`crates/assets/src/fuzz.rs:194-216`)
  cover 20 kinds; 27 engine kinds are `Bakeable`. The 7 left out are
  `English` (which every short-path game bakes), `SfxDef`,
  `TerrainTilesDef`, `PartsDef`, `PictureSetDef`, `QuestFile` and
  `SequenceFile`.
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

Amended 2026-12-22 (audit): three more kinds that never bake join (sequence, quest, picture set), with a decision on their line numbers, step 2 no longer needs a bound that wouldn't compile, and a bake the pack's reader would refuse to open fails at the bake.

## Nick input

None.

## Scope

**In:**
- `SfxDef` and `TerrainTilesDef` (with `PropAt` and `LayerDef`), and
  `Motion`, get a binary form: the RON shape moves to a text-only
  wrapper, and the asset type gets a plain derive. The RON text stays
  byte-identical.
- **Source lines are not part of an asset.** One crate-private newtype,
  `Lines<T>`, holds the `lines` of the three kinds; its `PartialEq` is
  always true. The cost, said in its doc and in `docs/formats.md`: a later
  problem of a baked sequence, quest or picture set (`sequence::check`,
  `quest::check`, `PictureSetDef::resolve`) names its file and no line.
- A baked kind's two loads are the same when `==` says so, or when their
  postcard bytes are equal (the `NaN` case). A file kept in a format of
  its own (`Bake::under_as`) keeps `==`: its kind need not be `Bakeable`
  (`OneBitPicture` isn't).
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
- **A bake that answers `ok` makes a pack the reader opens.** The reader
  refuses more than `MAX_FILES` (65,536) files, more than
  `MAX_UNPACKED_BYTES` (1 GiB) unpacked (`check_listing`,
  `crates/assets/src/pack.rs:673-690`) and a baked file over
  `MAX_BAKED_BYTES` (64 MiB, `pack.rs:136`, `:1414`). `Bake::bake`
  (`pack/bake.rs:514`) checks only `MAX_FIRST`, and `shuyi bake` drops the
  failed open twice (`load_time` and `spans_of`,
  `crates/cli/src/contract/bake.rs:291`, `:212`), so it answers `ok`.
  Check the three limits in `Bake::bake`, in a function over (path, size)
  pairs so that no test needs a gigabyte: the total names the limit and
  the five largest files, and a baked file is named at its source's path.
  `spans_of` returns `Index::read`'s error instead of an empty list. Raise
  `MAX_BAKED_BYTES` so that an `Image` of `image::MAX_SIDE` squared
  (4096 x 4096 x 4 = 67,108,864 bytes, exactly today's limit before its
  headers) fits, with a const assert tying the two.
- **Either order with 3802:** if 3802 is done, add its tune kind to the
  completeness list and the snapshot; if not, nothing to do (3802 adds
  its kind to the list when it lands).
- **Either order with 3848:** if 3848 is done, use the newtype it wrote
  for its rows' places as `Lines<T>`; if not, nothing to do (3848 uses
  `Lines<T>` for them).

**Out (do not do):**
- Letting a short-path game bake its own kinds (3849 does it).
- Checking a baked value's rules on decode (3831).
- Fuzzing the round trip of every input (3837).
- Save migrations and save fixtures (2110).
- Tracing shapes with serde-reflection: ADR-0023 keeps it as an idea if
  full fixtures prove too easy to get around.

**Estimated size:** about 1,150 lines (code 370, tests 720, docs 60),
snapshots apart.

**Split:** past 1,000 lines, split off the full fixtures and their walk
(step 5) into a new ticket.

## Implementation steps

1. In `crates/assets/src/sfx.rs`, move the RON attributes (`from`,
   `skip_serializing_if`) to the text format's own wrapper, as `GridMap`
   does; `SfxDef` itself derives plainly. Same in
   `crates/assets/src/tileset/def.rs` and `target/motion.rs`. Add
   `Lines<T>` and use it in `sequence.rs`, `quest.rs` and
   `picture_set.rs`.
2. In `crates/assets/src/pack/bake.rs`, `same_in` takes the comparison as
   a closure and keeps what is shared (the format's id, the two loads, the
   error). `KindOf<K>` passes `==` or equal `postcard::to_allocvec`;
   `InFormat<F>` passes `==`. `Bake::under_as` gains no bound.
3. In `crates/assets/src/pack/tests.rs` and `crates/assets/src/fuzz.rs`,
   add the 7 missing kinds, `English` first, each read from a real source
   file; bump `VERSION` if the snapshot moves for a kind already pinned.
4. Add a macro list of every engine `Bakeable` kind in the pack tests,
   and a test that reads `crates/assets/src` for `impl AssetKind for`
   and fails on a kind the list misses (`OneBitPicture` and
   `TerrainTiles` aren't `Bakeable`: they are its exceptions). For each
   listed kind, a postcard round-trip proptest over generated values, and
   the round trip of its source file, compared with `==`: a generated
   value has no lines, so it alone wouldn't see a skipped field.
5. Fill each kind's fixture, and add the walk that fails on an empty
   field.
6. Add `const SHAPES: &[(u32, u64)]`, each `VERSION` with the FNV hash of
   its snapshot's text, and its test. Bump `VERSION` once.
7. Check the reader's three limits in `Bake::bake`, raise
   `MAX_BAKED_BYTES` with its const assert, and make `spans_of` return
   `Index::read`'s error.

## Acceptance criteria

- [ ] An `SfxDef` with `vibrato: None` and a `TerrainTilesDef` bake and
      read back equal (fixed tests).
- [ ] A `SequenceFile`, a `QuestFile` and a `PictureSetDef`, each read
      from text with at least one entry, bake and pass `Bake::check`; a
      later problem of the baked one names its file (fixed tests).
- [ ] The sfx and tileset write tests still pass: the RON text is
      unchanged.
- [ ] A `CinematicFile` with a `NaN` `seconds` bakes with no
      `PACK_DIFFERS` (fixed test).
- [ ] The snapshot and `baked!` list all 27 kinds.
- [ ] No pinned value has a `None` or an empty collection its kind could
      fill, and each enum variant is covered (the walk's test).
- [ ] Accepting a changed snapshot without a new `VERSION` row fails the
      table's test (tried once by hand, said in the completion notes).
- [ ] Each of the three limits, passed by one, fails the bake with a
      message naming it, and a `MAX_SIDE` square `Image` bakes and reads
      back.
- [ ] `docs/formats.md` states the rule, and what a baked file's later
      problems leave out.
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

- Unit: the fixed cases above.
- Property: per kind, a generated value postcard-encodes and decodes to
  an equal value (bytewise equal re-encode for kinds with floats).
- Unit: per kind, the value of its source file does the same.
- Unit: the walk over each pinned value; the `VERSION`-to-hash table.
- Snapshot: the extended binary-form snapshot.

## Completion notes

*(Filled in by the session that completes the ticket.)*
