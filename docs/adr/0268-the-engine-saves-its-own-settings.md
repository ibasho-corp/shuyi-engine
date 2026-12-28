# ADR-0268: The engine saves its own settings, and a game's own go in one field of the record

- **Status:** Accepted
- **Date:** 2026-12-28
- **Related tickets:** 4161 (this), 2110 (the record's version), 2511, 4162
- **Amends:** ADR-0036 §1 (`()`'s saved form is every game's, with the
  game's part beside it); ADR-0085 (a new setting needs no change of a
  game's `GameSettings::to_ron`, which is gone)
- **Governs:** `crates/ui/src/settings.rs`, `crates/ui/src/settings/`

## Context

`GameSettings` asked a game for `to_ron` and `from_ron` over the whole
`Settings` record. A game with one setting of its own copied every engine
setting by hand, and lost each one it left out, silently, at every start.
hello-grid left out `voices` and `layout`. Each new engine setting (2340,
3240) meant an edit of every copy.

The record is a file players keep (ADR-0254 §7), so a change to it must
read the records written before. Those hold the engine's fields and the
game's side by side, under any struct name (`Settings`, `Toy`) or none.
Visions of Shuyi's has a version and reads five of its own.

RON can't merge two structs into one record: `#[serde(flatten)]` writes a
map with string keys, and reads values without their struct and variant
names.

## Decision

1. **One record, the engine's.** `crates/ui/src/settings/saved.rs` holds
   the only list of the engine's fields to save. They stay at the top of
   the record, under the names they had. The game's theme is the field
   `theme`, and the game's own settings are the field `game`:

   ```ron
   (text_speed:Fast,…,flashing:true,theme:(),game:(look:Tiles))
   ```

   Writing takes `Settings` apart with no `..`, and reading builds it with
   none, so a new setting doesn't compile until it is saved.
2. **A game gives types, not a form.** `GameSettings` and its `Theme` are
   `Serialize + DeserializeOwned`. A game's own part has whatever form
   serde gives it, a version of its own included.
3. **The game's parts are read apart** from the engine's (as
   `ron::value::RawValue`). One that can't be read is at its default, with
   a warning, and the engine's settings are kept. `Settings::read` answers
   with the warnings; `Settings::from_ron` is an error if there is one.
4. **A record with no `game` field is an old one.** The engine reads its
   own fields and `theme` from it, and `GameSettings::from_old_ron` reads
   the game's from the same text. By default that is `Self` read from the
   record, unknown fields ignored, which fits a game whose fields kept
   their names. A game with versions, or that reads an engine setting its
   own way, overrides it. It is handed the text without the record's name.
   The engine's fields read bare or as an `Option` (`voices: Some(false)`):
   a game's old form may have written only those off their defaults.

## Consequences

- A new engine setting is one field in `Settings` and one in the record. No
  game changes, and no game can lose one.
- An older build of a game reads a new record: it ignores `theme: ()` and
  `game`, so the game's own settings are at their defaults there and the
  engine's are kept.
- `game:()` and `theme:()` are written for a game with neither. That keeps
  one rule for telling an old record.
- An old record whose game had a field of its own named `game` would be
  taken for a new one. No known game has one.
- An engine field that can't be read still puts the whole record at its
  defaults, as before. 2110 gives the record its version and its steps.

## Alternatives considered

- **Both parts side by side at the top, the texts joined:** the file would
  look as it did, but a game's field could take the name of an engine
  setting added later, and each would read the other's value.
- **`#[serde(flatten)]`:** not the RON a player reads, and it loses enum
  names on the way back.
- **Two storage keys:** no name could clash either, but a save of the
  settings would no longer be one write, and the ticket keeps one file.
- **A helper a game calls from its own `to_ron`:** a game could still
  forget it, which is the bug.
