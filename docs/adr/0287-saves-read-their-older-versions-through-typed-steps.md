# ADR-0287: A save format may read its older versions, through steps in Rust types, and a kept file of each version holds it

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 2110 (this), 4316 (`read_save`, `KeptSave`,
  `check_saved_forms`), 4344 (the engine's own records), 2138 (bundles)
- **Extends:** ADR-0254 §7 (how a new version reads the old one)
- **Governs:** `crates/core/src/save.rs`, `crates/assets/src/ron/saves.rs`,
  `crates/ui/src/storage/kept.rs`, `crates/ui/src/storage/bundle.rs`

## Context

A save names the version of its format (`SaveFormat`), and a build refused
every version but its own. The rule came from game ADR-0039 ("refused,
never migrated"). It is safe, and it costs each player their saves at
every patch that changes a saved type. An idle game is one save kept for
months; Wurmvor Idle wrote a chain of its own over `ron::Value` (its
ADR-0007) because the engine had none.

Other engines read old data: Unreal's Core Redirects and custom versions,
Unity's `FormerlySerializedAs`, `bevy_save`'s `Migrate`.

What bounds an answer here:

- `shuyi-core` is `no_std` with serde alone, and formats are plugins
  (ADR-0007), so the chain can't be tied to RON.
- RON's `deserialize_any` gives no struct or variant names (ron 0.12.2,
  `src/de/mod.rs`, `handle_any_struct`), so a `ron::Value` of a save with
  an enum doesn't read back.
- `read_save`, `KeptSave`, `FormatCheck` and `check_saved_forms` take any
  `SaveFormat`, and a game's formats must compile and behave as they did.

## Decision

1. **Opt-in, on `SaveFormat` itself.** It gains three items with defaults:
   - `OLDEST`, the oldest version read, by default `VERSION`: a format that
     sets nothing refuses every other version, as before;
   - `upgrade(version, from)`, which reads a save of an older version and
     gives one of this version. The default is an error;
   - `UNVERSIONED`, the version a save with no `version` field is read as,
     by default `None`: refused.

   Every reader goes through `SaveHeader::check` (which versions) and
   `SaveHeader::read` (as it is, or through `upgrade`). A game with its own
   serde format calls `read_version`.
2. **A step is typed.** Each old version keeps its own Rust type, in a
   module named for it (`v1`), never changed again, with `From` to the next
   version. `upgrade` reads the save's version and runs the steps from
   there. The compiler checks each.
3. **A step over a value is supported, for a save with no enum.**
   `upgrade` takes any deserializer, so a game may read `ron::Value`, move
   it up and read `Self` from it, as Wurmvor Idle does. A save with an enum
   can't, and the compiler checks nothing of it, so typed steps are what
   the book and the skills teach. The engine ships no helper for renaming
   or removing in a value. Both ways are doc tests of `shuyi_core::save`.
4. **`VERSION` rises for any change of the form**, a field added with a
   default too: an older build that reads the new save would drop it.
5. **Kept files hold the chain.** `check_saved_forms` reads each file from
   `OLDEST` on and has it written back in this version. Where a file of
   this version has the same `<what>`, the two must be written as the same
   lines. A file below `OLDEST` must be refused, so a version dropped is a
   choice a game makes by raising a number.
6. **A write names this version.** `write_save` refuses a save whose
   `version` is an older one, though it might read: it is in the new form.
7. **A bundle's older save is `Verdict::Migratable`,** and `apply` writes
   its text as the bundle holds it. The game reads it later as it reads a
   save an older build left in its storage.
8. **Packs and session records stay refused** (ADR-0023 §5, ADR-0072):
   both are made again from their sources.

## Consequences

- A patch can change a saved type and keep the players' saves, with a
  frozen type and a `From` for each version kept.
- A game that opts in owes those types for as long as `OLDEST` stands.
- A format with an `upgrade` that forgets `OLDEST` still refuses older
  saves, and its kept files pass as too old. The book and the skill say to
  set both.
- `SaveError::TooOld` names the oldest version read, which is `VERSION`
  for a format with no chain.
- The chain can't see a saved index into a file that changed (a
  `SequenceRunner` in the middle of a cutscene). The module's docs say so.

## Alternatives considered

- **A second trait, `Migrate: SaveFormat`** (the ticket's plan): Rust can't
  ask whether a type has a trait, so `read_save` would need either a bound
  that breaks each format without one, or a twin of every reader
  (`KeptSave` and `FormatCheck` too).
- **Steps over a value tree with rename and remove helpers:** tied to one
  text format, and it loses enum names.
- **serde's `default` and `alias` alone:** they cover an added or a renamed
  field, not a split one or a change of meaning, and an older build can't
  tell the new form.
- **The bundle writes the upgraded text:** `FormatCheck` would need its
  format to be `Serialize`, which breaks the ones that aren't, to do early
  what the next read does.
