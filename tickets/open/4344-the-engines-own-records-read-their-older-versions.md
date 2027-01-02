---
id: "4344"
title: "The engine's own records read their older versions, and one it can't read is kept aside"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2110"]
nick_input: none
completed:
touches: ["crates/ui/src/ctx.rs", "crates/ui/src/input/bindings.rs", "crates/ui/src/profiles.rs", "crates/ui/src/screens/levels.rs", "crates/ui/src/settings/saved.rs"]
---

# 4344 — The engine's own records on the migration chain

## Context

Split out of 2110 at its **Split:** point. 2110 gave a `SaveFormat` its
chain: `OLDEST`, `UNVERSIONED` and `upgrade` (`crates/core/src/save.rs`,
ADR-0287), read by `read_save`, `KeptSave` and `check_saved_forms`. The
records the engine itself keeps for a player don't use it yet:

- `PlayerKeys::from_ron` (`crates/ui/src/input/bindings.rs`) reads
  `PLAYER_KEYS_VERSION` (2) and, by hand, version 1
  (`OLDEST_READABLE_VERSION` and a private `VersionOnly`). Any other
  version gives the default keys.
- `Profiles::from_ron` (`crates/ui/src/profiles.rs`) refuses any version
  but `PROFILES_VERSION` (1), and `profiles::load` then rebuilds the list
  and saves it over the file it could not read.
- `Ctx::load_settings` (`crates/ui/src/ctx.rs`): settings that can't be
  read become the defaults with a warning, and the player's next change
  writes over them. The record (`crates/ui/src/settings/saved.rs`,
  ADR-0268) has no version.
- `LevelProgress` (`crates/ui/src/screens/levels.rs`, version 1) reads
  another version, or a damaged text, as no progress at all.

So a change to one of these forms resets it for every player of every
game, and a player who opens an older build (a beta branch, a Steam Deck
not yet updated) loses it too. ADR-0254 §7 promises that a new version
reads the old one through a step.

## Nick input

None.

## Scope

**In:**
- **The key bindings.** `PlayerKeysFile` implements `SaveFormat`
  (`"PlayerKeys"`, 2, `OLDEST` 1): version 1 reads as the current type,
  whose `pad` is `#[serde(default)]`, with its `version` then set to 2.
  `PlayerKeys::from_ron` reads through `read_save`;
  `OLDEST_READABLE_VERSION` and `VersionOnly` go. Its repairs and their
  warnings stay. A new `PlayerKeys::read(text, def) -> Result<(Self,
  Vec<String>), String>`, which `from_ron` wraps, tells a whole refusal
  (`Err`) from a repair.
- **The profile list.** `ProfilesFile` implements `SaveFormat`
  (`"Profiles"`, 1); `Profiles::from_ron` reads through `read_save`, and
  its error names both versions. (`profiles::migrate`, which moves keys
  from before profiles, is another thing and stays.)
- **The settings.** The engine's one record (ADR-0268) gets `version:
  u32` and a `SaveFormat` (`"Settings"`, 1, `OLDEST` 0, `UNVERSIONED` 0).
  Version 0 is the record as it stands when this ticket starts, with
  every field a settings ticket added before it, frozen in a `v0` module.
  Careful: a record from before ADR-0268 may hold a `version` of the
  game's own (`crates/ui/tests/fixtures/settings/versioned_2.ron` and
  `versioned_5.ron`). It has no `game` field, and
  `GameSettings::from_old_ron` reads the game's part of it: tell it by
  that before its `version` is believed, and keep those fixtures reading.
- **`LevelProgress`** (`"LevelProgress"`, 1) keeps a text it can't read
  aside as below, not as no progress, and gets a fixture folder.
- **A record refused whole is kept aside.** When one of the four can't be
  read (damaged, newer, or older than the oldest), its text is copied to
  `<key>-refused` (`settings-refused`, `keybindings-refused`,
  `profiles-refused`, `progress-refused`) before anything writes the key,
  with a warning naming the copy. A later refusal replaces the copy. The
  keys are valid `Storage` keys, and the ones kept per profile pass
  `fits_every_profile`. The copy is a plain `Storage::write`, so no game
  key may name one: `LevelSelect::kept_as` documents and `debug_assert`s
  that its key is at most 44 bytes, so that `<key>-refused` still fits
  every profile, and doesn't end in `-refused`. That is a `Breaking:`
  line.
- **Fixtures of every version**, checked by `check_saved_forms` in the
  unit tests of the module that owns each type:
  `crates/ui/tests/saves/keybindings/` (`v1_keys_only.ron`;
  `v2_before_1106.ron`, moved from
  `crates/ui/src/input/bindings/saved_before_1106.ron` with its round-trip
  test pointed there; a v2 with buttons), `…/profiles/`
  (`v1_two_profiles.ron`), `…/progress/`, and `…/settings/`
  (`v0_changed.ron` with every field changed, `v1_changed.ron`, the same
  settings, and `v1_default.ron`). They are read with `std::fs::read_dir`
  under `CARGO_MANIFEST_DIR`, so a new file is picked up, behind
  `cfg(feature = "std")` as `cargo xtask check-no-std` asks.
- **Either order with the settings fields of 2404, 2408 and 3043**
  (and of 4630 and 2323, whose `show_frame_rate` and `text_size` are in
  `Settings`): one that
  lands before this is in version 1 and in the frozen version 0. One that
  lands after raises `VERSION` and adds a fixture: the check's failure
  says how.
- **Either order with 1121:** if it is done, saved bindings are at its new
  `PLAYER_KEYS_VERSION`: `upgrade` gets that step and the folder its
  fixture; if not, 1121 adds its step through `upgrade`.
- **Either order with 2878:** if it is done, the level progress is version
  2 and it keeps a refused text with code of its own: move both onto
  `upgrade` and the copy here, with fixtures of both versions; if not,
  2878 builds its version 2 on these.
- **From 4107 (done):** add the copy of a refused list to the
  `profiles::load` it left (in `rebuild`, for `Lost::Unreadable`), which
  writes nothing when the list or the keys can't be listed or read, and
  the copies to its model (`crates/ui/src/ctx/tests/failed_reads.rs`).
- The book's *How far the player got* and *Settings* sections
  (`site/content/learn/book/saves-and-settings.md`) say what happens to a
  record that doesn't read.

**Out (do not do):**
- The chain itself and a game's own saves: 2110.
- `TipsSeen` (`crates/ui/src/tips.rs`): one id a line, no shape to change.
- Versions for the settings of the toy (`crates/ui/src/toy.rs`) and
  hello-grid: no player's save holds them.
- Keeping a repaired binding's key: 4604.

**Estimated size:** about 700 lines (code 250, tests 380, docs 70), the
fixtures aside.

## Implementation steps

1. Read ADR-0287, ADR-0268, `crates/core/src/save.rs`,
   `crates/assets/src/ron/saves.rs` and the four readers above.
2. Move the key bindings and the profile list onto the chain, with their
   fixtures.
3. Version the settings record, telling a game's old `version` first.
4. Add the copy of a refused record, one function the four call.
5. Settle the *Either order* clauses, write the docs, run the gates.

## Acceptance criteria

- [ ] The saved key bindings, profile list, level progress and settings
      load from every fixture with no warning, and `v2_before_1106.ron`
      still round-trips byte for byte.
- [ ] A settings record with no `version` reads as version 0, and the
      fixtures in `crates/ui/tests/fixtures/settings/` read as before.
- [ ] Each of the four, of a newer version, is copied to its `-refused`
      key before anything writes over it (a test with `MemoryStorage`:
      load, change it, both texts kept).
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the copy for each of the four records, newer, damaged and too old;
  a second refusal replacing the first copy; a 44-byte progress key's
  copy under the largest profile; a `kept_as` key too long or ending in
  `-refused`; `PlayerKeys::read` telling a
  refusal from a repair.
- Fixtures: the four folders.

## Completion notes

*(Filled in by the session that completes the ticket.)*
