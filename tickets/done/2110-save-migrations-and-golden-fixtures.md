---
id: "2110"
title: "Save migrations: a save format can read its older versions through typed steps, held by a kept file of each version"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["4316"]
nick_input: none
completed: 2026-12-30
---

# 2110 — Save migrations: a save format reads its older versions through typed steps

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6 and
Unreal 5.8. The others read old saved data after an update:

- Unreal remaps renamed classes and properties as old assets load (Core
  Redirects,
  `dev.epicgames.com/documentation/en-us/unreal-engine/core-redirects-in-unreal-engine`)
  and versions each system's data with `FCustomVersion`;
- Unity keeps a renamed field's data with `FormerlySerializedAs`;
- Bevy's `bevy_save` steps saved data through each version with a
  `Migrate` trait (`docs.rs/bevy_save`);
- Godot's guide to saving games says nothing about versions.

What Shuyi has (read on 2026-10-20):

- `crates/core/src/save.rs`: `SaveFormat` (`NAME`, `VERSION`) and
  `SaveHeader<F>`, which reads a save's version whatever the rest holds.
  A save with no `version` field is an error. Its module doc says a save
  of another version is "refused, never migrated" (from game ADR-0039).
- `crates/ui/src/input/bindings.rs`: `PlayerKeys::from_ron` reads
  `PLAYER_KEYS_VERSION` (2) and, by hand, version 1
  (`OLDEST_READABLE_VERSION` and a private `VersionOnly`). Any other
  version gives the default keys.
- `crates/ui/src/profiles.rs`: `Profiles::from_ron` refuses any version
  but `PROFILES_VERSION` (1), and `profiles::load` then rebuilds the list
  and saves it over the file it could not read.
- `crates/ui/src/ctx.rs`, `Ctx::load_settings`: settings that can't be
  read become the defaults with a warning, and the player's next change
  writes over them. Their saved form is the game's (`GameSettings::to_ron`
  and `from_ron`, `crates/ui/src/settings.rs`). The templates' form
  (`templates/*/crates/game/src/settings.rs`, the same file in both) has
  no version. 2511 (MVP) moves the blank template's form into the engine
  as `impl GameSettings for ()`, still with no version.
- One golden file: `crates/ui/src/input/bindings/saved_before_1106.ron`,
  which must load and save back byte for byte.
- Plans: 1121 (parked) gives the saved key bindings a new version:
  a step on the chain here, or by hand in `PlayerKeys::from_ron` if
  this isn't done (and this ticket moves it). 3017 (parked) keeps a
  profile's old `display.color` read by 4248's rule, with no version
  or `Migrate` (its Out). 3006 (done) found no palette form to
  migrate. 2724 (parked) makes visual novel saves survive patches, for
  its own format only. Nothing gives the engine one way to do it.
- `LevelProgress` (`crates/ui/src/screens/levels.rs`, version 1) reads
  another version, or a damaged text, as no progress at all.
- **From 4316 (done):** `SaveError`, `read_save` and `write_save` for the
  current version, `check_saved_forms`, and a kept save over `Storage`
  (`KeptSave`).
  They were in this ticket until the audit of 2026-12-21 split them out.

Why it matters:

- Visions of Shuyi is paid and will be patched. Under game ADR-0039 any
  change to a saved type makes every player's saves "from an incompatible
  version". The game wrote its own golden-file guard (game#0821). Whether
  the game's saves read their older versions is the game's call; this
  ticket gives it the means.
- **Wurmvor Idle waits for this** (`github.com/ibasho-corp/wurmvor-idle`).
  An idle game is one save kept for months. Its
  `crates/rules/src/save/migrate.rs` is a chain of its own, and its doc
  says that this ticket's `Migrate` replaces it. Its ADR-0007 has steps
  over `ron::Value`, and calls a frozen struct for each version heavy.
- The engine's own records have the flaw for every game on it: a change
  to the saved key bindings or profile list resets them, and settings a
  build can't read are lost at the player's next change. A player who
  opens an older build (a beta branch, a Steam Deck not yet updated, a
  cloud save synced from a newer build, 3037) loses them too.
- The end goal (2026-10-19, `docs/decisions.md`) is games made by
  agents. A fixture test is how an agent learns that its edit to a struct
  broke saves: tests are the review.

**Why typed steps, not a value tree.** A step over a value tree such as
`ron::Value` would tie the chain to RON (`AGENTS.md` rule 10), and RON's
`deserialize_any` keeps no struct or variant names (ron 0.12.2,
`src/de/mod.rs`: an identifier goes to `handle_any_struct` and is
dropped), so a "rename this variant" step can't be written over it. A
step that reads the old version into its own frozen Rust type and
converts it works with any serde format, keeps `shuyi-core` `no_std` with
serde only, and the compiler checks it. serde's `default` and `alias`
already cover an added or renamed field.

A save that holds no enum loses nothing in a value tree, and Wurmvor
Idle's is one. `upgrade` below takes any deserializer, so a game could
read a value from it and step from value to value. The ADR settles
whether that is a supported way.

## Nick input

None. The chain is opt-in, and the engine's own records are technical.
Whether Visions of Shuyi's saves read their older versions is the game's
choice (game ADR-0039); the game's ticket that adopts this asks Nick what
players keep after a patch.

## Scope

**As built:** the engine's own records, their copies and their fixtures went
to 4344 at the **Split:** point, and the chain is on `SaveFormat` itself,
with no `Migrate` trait (ADR-0287). The text below is the plan.

**In:**
- **`shuyi_core::save`** (`no_std`, serde only, no new dependency):
  - `SaveFormat` gains `const UNVERSIONED: Option<u32>`, defaulted to
    `None`: the version a save with no `version` field is read as, for a
    form saved before it had one (2511's `()` settings, or a game's own).
    `SaveHeader` reads a missing `version` as it. `None` keeps today's
    "missing field" error.
  - `trait Migrate: SaveFormat + DeserializeOwned`:
    - `const OLDEST: u32`, defaulted to `Self::VERSION`: a format that
      sets nothing reads only its own version, as today;
    - `fn upgrade<'de, D: Deserializer<'de>>(version: u32, from: D) ->
      Result<Self, D::Error>`: reads a save of an older `version` (from
      `OLDEST` to `VERSION - 1`) into that version's own frozen type
      and converts it, step by step, to this one. The value it returns
      is of this version: a `version` field in it says `VERSION`. The
      default is never called.
  - `SaveError` is 4316's. Its older version now means older than
    `OLDEST`.
  - `fn read_version<'de, F: Migrate, D: Deserializer<'de>>(version:
    u32, from: D) -> Result<F, SaveError>`: this version as it is, an
    older one through `upgrade`, any other refused.
  - The module docs: raise `VERSION` for any change to the saved form;
    keep each old type frozen in a `v<N>` module with its own
    `#[serde(rename)]`; an added `#[serde(default)]` field still gets a
    new version, read by `Self::deserialize`; `UNVERSIONED` is for a
    form that had no version. A doc test shows a chain of two steps. The
    "refused, never migrated" sentence goes.
- **4316's calls read the chain** (`shuyi_assets::ron`). `read_save`,
  the kept save and `check_saved_forms` read an older version of a format
  that has `Migrate`, through `read_version`. A format without it reads
  only its own version, and its code doesn't change. The check gains two
  rules:
  1. each fixture from `OLDEST` to `VERSION - 1` reads, and when a
     fixture of `VERSION` has the same `<what>`, the upgraded save equals
     it;
  2. each fixture below `OLDEST` is refused as too old, so dropping a
     version is a choice a test shows.
  A failure's last lines then also say that the old fixtures must still
  read, through `Migrate::upgrade`.
- **The engine's own records on it** (`shuyi-ui`):
  - `PlayerKeysFile` implements `SaveFormat` (`"PlayerKeys"`, 2) and
    `Migrate` (`OLDEST` 1: version 1 reads as the current type, whose
    `pad` is `#[serde(default)]`, with its `version` then set to 2).
    `PlayerKeys::from_ron` reads through `read_save`;
    `OLDEST_READABLE_VERSION` and `VersionOnly` go. Its repairs and
    their warnings stay. A new `PlayerKeys::read(text, def) ->
    Result<(Self, Vec<String>), String>`, which `from_ron` wraps, tells a
    whole refusal (`Err`) from a repair.
  - **Either order with 1121:** if 1121 is done, saved bindings are at
    its new `PLAYER_KEYS_VERSION`, and `from_ron` reads the older ones
    by hand: `PlayerKeysFile` takes that version, `Migrate` gets the
    step to it too, and the keybindings folder below gets a fixture of
    it; if not, nothing to do (1121 adds its step through `Migrate`).
  - `ProfilesFile` implements `SaveFormat` (`"Profiles"`, 1) and
    `Migrate`; `Profiles::from_ron` reads through `read_save`, and its
    error names both versions. (`profiles::migrate`, which moves keys
    from before profiles, is another thing and stays.)
  - **The engine's settings** (`impl GameSettings for ()` in
    `crates/ui/src/settings.rs`, from 2511): its saved form gets
    `version: u32` and implements `SaveFormat` (`"Settings"`, 1,
    `UNVERSIONED` 0) and `Migrate` (`OLDEST` 0: version 0 is the form
    as it stands when this ticket starts, frozen in a `v0` module and
    converted: 2511's fields and every field a settings ticket below
    added before this one, since a field `v0` lacks is dropped on
    upgrade). So a record a game wrote before this ticket still reads,
    and 2511's test of the blank template's record still passes.
  - **`LevelProgress`** (`"LevelProgress"`, 1) implements `Migrate` and
    reads through `read_save`, with a fixture folder of its own. A text it
    can't read is kept aside as below, not read as no progress.
    **Either order with 2878:** if 2878 is done, the form is version 2
    (the levels won and the levels opened), it reads version 1 by hand
    and it keeps a refused
    text with code of its own: move both onto `Migrate` and the copy
    below, with fixtures of both versions; if not, 2878 builds its
    version 2 on these.
  - **A record refused whole is kept aside.** When the settings, the key
    bindings or the profile list can't be read (unreadable, newer, or
    older than the oldest), `Ctx::load_settings`, `Ctx::load_player_keys`
    and `profiles::load` copy the text to `<key>-refused`
    (`settings-refused`, `keybindings-refused`, `profiles-refused`)
    before anything writes the key, with a warning naming the copy. A
    later refusal replaces the copy. The keys are valid `Storage` keys,
    and the two kept per profile pass `fits_every_profile`. The copy is
    a plain `Storage::write`, so 3045's flushed writes cover it.
  - **Fixtures of every version:** `crates/ui/tests/saves/keybindings/`
    (`v1_keys_only.ron`; `v2_before_1106.ron`, moved from
    `crates/ui/src/input/bindings/saved_before_1106.ron`, with its
    round-trip test pointed there; a v2 with buttons),
    `crates/ui/tests/saves/profiles/` (`v1_two_profiles.ron`) and
    `crates/ui/tests/saves/settings/` (`v0_changed.ron`, as `v0`
    writes it, with every field changed and a layout picked;
    `v1_changed.ron`, the same settings; `v1_default.ron`). The unit
    tests of the modules that own the file types run `check_saved_forms`
    over each folder. They read it with `std::fs::read_dir` under
    `CARGO_MANIFEST_DIR`, so a new file is picked up, behind
    `cfg(feature = "std")` as `cargo xtask check-no-std` asks. The file
    types derive `PartialEq` and `Debug` for the guard. A fixture stays
    while its version is read.
- **Either order with 4107:** if 4107 is done, add the copy of a refused
  list to the `profiles::load` it left, which writes nothing when the list
  or the listing of the keys can't be read; if not, nothing to do (4107
  keeps the copy and puts these records in its model).
- **The template's `AGENTS.md`** (`templates/shuyi-default/base/AGENTS.md`)
  gets a short "Saves" section: the engine checks its own settings, and a
  saved form of the game's own gets a `VERSION`, fixtures and a test that
  runs `check_saved_forms`. No part of the template has a settings file,
  so nothing else there changes.
- **From 3254 (done):** `bundle::engine_checks`
  (`crates/ui/src/storage/bundle/engine.rs`) refuses a settings record
  whose `version` is past `SETTINGS_RECORD_VERSION` (1) and reads one
  with none. The `()` form's `VERSION` here is what that constant follows,
  and the key bindings' check reads `PlayerKeys` itself.
- **From 4161 (done):** the engine writes its own settings for every game
  (ADR-0268, `crates/ui/src/settings/saved.rs`): the version, the fixtures
  and `Migrate` are on that one form, and a game's own part (`game`) keeps
  its own version. A record with no `game` field is from before, and
  `GameSettings::from_old_ron` reads the game's part of it: keep that for
  the unversioned form. Its fixtures are in
  `crates/ui/tests/fixtures/settings/`.
- **A limit to write in the docs:** a story sequence saved in the middle
  (`SequenceRunner`'s frame) holds indexes, so a cutscene that changed
  under a save goes on at the wrong place. Nothing here can see that. A
  game that changes one raises its save's `VERSION`.
- **An ADR** (the next free number in `docs/adr/`): saved forms read
  their older versions through typed steps, opt-in per format; the
  fixture guard; records refused whole are kept aside. It also settles
  whether a step may go from value to value for a save that holds no
  enum, as Wurmvor Idle's ADR-0007 does, and a doc test shows the answer:
  such a chain, or the same save moved up by typed steps. It replaces game
  ADR-0039's "refused, never migrated" as the engine's rule for saves.
  Packs stay refused (ADR-0023 §5).
- **From 2802 (done):** the book's chapter 7, "Saves and settings"
  (`site/content/learn/book/saves-and-settings.md`), gets a section on
  versions: `VERSION`, the `Migrate` steps and the `v<N>_*.ron`
  fixtures `check_saved_forms` checks, written from this ticket's ADR.
  Its *A save* section says today that another version is refused,
  never migrated: change it with the snippet (`site/snippets/src/saves.rs`).
- **From 1134 (done):** its `shuyi-test` skill
  (`skills/shuyi-test/SKILL.md`) gets a paragraph on saved forms (a save
  format's `VERSION`, its `Migrate` steps, the `v<N>_*.ron` fixtures
  `check_saved_forms` checks, and what the guard's failure asks);
  `check-skills` passes.
- **2111** leaves `SaveHeader` as it is (its Out): a game reads its own
  save's `made` with the rest. So `UNVERSIONED` is the only change to
  `SaveHeader`'s visitor, in either order.
- **From 2321 (done):** the `()` form (`EngineOnly` in
  `crates/ui/src/settings.rs`) and the toy's `File` save `frame_cap`
  (a `shuyi_ui::frame_cap::FrameCap`, `Fps(60)` or `Off`), read with
  `serde(default)`; so do hello-grid's `File`. It is in version 1 of
  each form here, and in the `()` form's version 0. (The grid
  template's `File` is gone: the templates take `()` for their
  settings.)
- **From 2342 (done):** the `()` form, the toy's and hello-grid's save
  `volumes` (a map of sound group to volume, `shuyi_ui::settings::Volumes`)
  and read the linear `music_volume` and `sound_volume` they wrote before
  (the `()` form's `voice_volume` too) with
  `shuyi_ui::settings::old_volume` and `read_old_volumes`, never writing
  them. That is in version 1 of each form here, and in the `()` form's
  version 0; a fixture of an old save (`music_volume: 35, sound_volume:
  80`) reads as `music` at 85 and `sfx` at 97.
- **From 2349 (done):** the saved forms hold `language:
  Option<String>` (the toy's and hello-grid's `File`, the engine's `()`
  form), written from `LangCode::as_str` and read with
  `language_from_text`: it is in version 1 of each form here, and in
  the `()` form's version 0. A missing `language` reads as `None`.
- **Either order with the settings fields of 3240, 2340, 3043 and 4630,
  and of the parked 2323, 2404 and 2408:** one that
  lands first is in version 1 of each form here, and in the `()`
  form's version 0. One that lands after raises the `VERSION` of each
  versioned form it changes and adds a fixture; the guard's failure
  says how.
- **From 4630 (done):** `Settings::show_frame_rate` is a field of the
  engine's one settings record (`crates/ui/src/settings/saved.rs`), so it
  is in version 1. A record without it reads it off.
- **Either order with 2747 and 2767** (both parked): if one is done,
  its saved form (2747's roster in `shuyi_rpg::roster`, 2767's `Meta`
  in `shuyi_core::meta`) joins the engine's own records here: it
  implements `SaveFormat` and `Migrate` (with one version, `OLDEST`
  stays the default), is read through `read_save`, and gets a
  `v1_*.ron` fixture and a `check_saved_forms` test in the crate that
  reads its text. If not, nothing to do: each uses them when it lands,
  as its own clause says.
- **Either order with 3054** (parked, leaderboards): if 3054 is done,
  its leaderboard file (`"Leaderboard"`, 1) implements `Migrate` here,
  with fixtures in `crates/ui/tests/saves/leaderboard/` and the guard
  run over them, like the records above; if not, nothing to do (3054
  does it when it lands).
- **For the game:** nothing breaks. `SaveFormat` gains a const with a
  default, so a game's impl compiles unchanged; `shuyi_core::save` and
  `shuyi_assets::ron` gain items; `PlayerKeys::from_ron` and
  `Profiles::from_ron` keep their signatures. The engine writes new
  `-refused` keys in a player's storage. Say so in the PR.
- **From 2138 (done):** save bundles are in `shuyi_ui::storage::bundle`.
  Its `FormatCheck` (`bundle.rs`) uses `read_save` and gains
  `Verdict::Migratable { from, to }` for an older version inside the
  chain (`Verdict` is `#[non_exhaustive]`, so the variant isn't a
  break), and its `apply` writes the migrated text: `PlanEntry` then
  holds the text to write, or `apply` migrates `Migratable` entries
  through the same chain. `apply` writes only `Ready` entries today.

- **Either order with 3276** (Save slots for every game; written 2026-11-28): 3276 builds beside this ticket and its scope says what it takes from here. If 3276 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3276 does its part when it lands).

- **Either order with 2786:** if 2786 is done, add a section on the
  migration chain and golden fixtures to `skills/shuyi-save/SKILL.md`
  and its worked example, and a `save_migrate` recipe
  (`examples/cookbook/examples/save_migrate.rs`, declared in its
  `Cargo.toml`, with its row in `examples/cookbook/README.md`) that
  shows one step; if not, nothing to do (2786 writes them from this
  ticket's work).

**Out (do not do):**
- `SaveError`, `read_save` for the current version, `check_saved_forms`'s
  first rules and the kept save: 4316.
- Wurmvor Idle's own move onto this: its ticket, at its pin bump.
- Packs: ADR-0023 §5 keeps them refused; bake again.
- Visions of Shuyi's own saves: the game adopts this in its own ticket,
  after Nick's answer.
- Asset files in older forms: 3017 keeps reading a profile's old
  `display.color` by 4248's rule, with no `Migrate` (its Out), and 3006
  changed no palette form; rewriting a game's files to the current form
  is 2517.
- A serde-traced shape hash (`serde-reflection`, `schemars`): the
  fixtures catch changes to the shapes they hold, with no dependency.
  ADR-0023's Alternatives keep it as an idea if fixtures prove too easy
  to get around.
- A value tree with rename, default and remove helpers (see Context).
- `TipsSeen` (`crates/ui/src/tips.rs`): one id per line, no shape to
  change, and an id the game drops is ignored. It gets no version.
- Versions for the settings forms of the toy (`crates/ui/src/toy.rs`)
  and hello-grid (`examples/hello-grid/src/settings.rs`): test and
  example code that no player's save holds.
- The stamp of the engine, game and content that made a save or a
  record (2111: a game puts its `Made` in its own save, and
  `SaveHeader` doesn't read it).
- Keeping the last good copy on every write, and flushed writes (3045).
- Binary saves; cloud sync (3037).

**Estimated size:** about 800 lines (code 300, tests 350, docs 150), the
fixtures aside.

**Split:** past 1,000 lines, the engine's own records (the key bindings, the profile list, the settings, their copies and fixtures) go in a second ticket. The chain lands first, since a game can use it alone.

## Implementation steps

1. Read `crates/core/src/save.rs`, `crates/assets/src/ron.rs`,
   `PlayerKeys::from_ron` and its tests, `Profiles::from_ron` and
   `profiles::load`, `Ctx::load_settings` and `Ctx::load_player_keys`,
   `impl GameSettings for ()` in `crates/ui/src/settings.rs`, 4316's
   calls, game#0821 (the game's guard), and Wurmvor Idle's `migrate.rs`
   and ADR-0007.
2. Write `UNVERSIONED`, `Migrate` and `read_version` in
   `shuyi-core`, with a toy format of three versions (a renamed field, a
   field split in two, a renamed enum variant) and a second toy whose
   first form had no version.
3. Teach `read_save`, the kept save and `check_saved_forms` the chain,
   tested on the same toys.
4. Move `PlayerKeysFile`, `ProfilesFile`, `LevelProgress` and the `()`
   settings onto it; add the keep-aside; add the fixtures.
5. Write the "Saves" section in the base part's `AGENTS.md`.
   Templates are outside `cargo fmt --all`: format them as CI's
   templates job checks them.
6. Write the ADR, settle the *Either order* clauses, and run the gates.

## Acceptance criteria

- [x] `shuyi-core` gains no dependency and still builds for
      `thumbv7em-none-eabihf` (CI's `no-std` job).
- [x] The toy format reads its v1 and v2 fixtures as v3, and refuses a
      v4 as `Newer` and a v0 as `TooOld`, each message naming both
      versions.
- [x] A format that sets no `OLDEST` refuses every other version, and
      one that sets no `UNVERSIONED` refuses a save with no `version`,
      as today.
- [x] Adding a `#[serde(default)]` field to the toy's current type
      without raising `VERSION` makes `check_saved_forms` fail with the
      message above (a test does it with a second type).
- [x] The ADR says whether a step may go from value to value, and its doc
      test passes.
- [ ] ~~The saved key bindings, profile list, level progress and `()`
      settings load from every fixture with no warning, and
      `v2_before_1106.ron` still round-trips byte for byte.~~ (not done:
      moved to 4344)
- [ ] ~~2511's test of a settings record written by the blank template
      before 2511 still passes: the record reads as version 0.~~ (not
      done: moved to 4344)
- [ ] ~~Settings, key bindings and a profile list of a newer version are
      copied to their `-refused` key before anything writes over them.~~
      (not done: moved to 4344)
- [x] The template's `AGENTS.md` has the "Saves" section, and a new game
      passes its tests (CI's templates job).
- [x] The ADR is written (ADR-0287); the adr-index bot lists it in
      `docs/adr/README.md` after the merge.
- [x] All gates in the `run-gates` skill pass (the fast ones here, the
      rest in CI).

## Tests required

- Unit: `read_version` for a current, older, newer, too old and
  unreadable save; a format with no `Migrate` through 4316's calls;
  `SaveHeader` on a save with no `version`, with and without `UNVERSIONED`; the guard's two new rules, passing and failing;
  the keep-aside for each of the four records.
- Property: a toy save of random values written at v1 reads at v3 as
  the v1-to-v3 conversion of those values.
- Fixtures: the engine's four folders.

## Completion notes

`SaveFormat` gained `OLDEST`, `UNVERSIONED` and `upgrade`, each with a
default, and `shuyi_core::save` gained `read_version` and
`SaveHeader::read`. `read_save`, `KeptSave` and `check_saved_forms` read
through them, and the check holds each kept file from `OLDEST` on to the
file of this version with the same `<what>`. A save bundle's older save is
`Verdict::Migratable`. ADR-0287 says why, and the book's saves chapter, the
`shuyi-test` skill and a new game's `AGENTS.md` show it.

Deviations:
- **No `Migrate` trait.** Rust can't ask whether a type has a trait, so
  `read_save` couldn't read a format's chain and leave a format without one
  as it is. Its items are on `SaveFormat`, with defaults.
- **The engine's own records went to 4344**, the ticket's own split. Found
  for it on the way: a settings record from before ADR-0268 may hold a
  `version` of the game's own.
- `check_saved_forms` compares two files' saves as written, not with `==`:
  a `PartialEq` bound would break games' calls.
- `apply` writes a bundle's older save as the bundle holds it, and the
  game's next read moves it up. Writing it upgraded needs `Serialize` on
  `FormatCheck`'s format, which would break the ones without it.
- `write_save` still refuses a save that names an older version, though
  that version may now read: its text is in the new form.
- A step from value to value is supported for a save with no enum: a doc
  test of `shuyi_core::save` shows one.
- The book's chapter was at its cap of words, so as many were cut from its
  save and bundle sections as the new one took.

Searched the game's code (`gh search code`) for `SaveFormat`, `SaveHeader`,
`is_current`, `FormatCheck`, `Verdict::`, `TooOld`, `read_save` and
`check_saved_forms`. Its three formats set no `OLDEST`, so each refuses what
it refused, and its import reads another `Verdict` as one it can't write.

Game: nothing to adopt, its saves stay at one version until a game ticket asks Nick what players keep after a patch (game ADR-0039)

Behaviour: shuyi-assets: the report of `check_saved_forms` says in one more sentence that an older save reads only through `OLDEST` and `upgrade`, and the text to add follows a full stop, not a colon

Formats: none, no file format changed: `SaveFormat` is a game's own

Follow-ups: 4344

Coordinated: 2323 (it drops its line in this ticket's file; `text_size` is named in 4344; both change the saves chapter in different sections, and whoever lands second merges)
Coordinated: 3345 (it changes the saves chapter's settings section only; whoever lands second merges)
Coordinated: 3848 (it changes `crates/assets/src/ron.rs`, this ticket only `ron/saves.rs`)
Coordinated: 3447, 3811, 4163, 4185 told, no overlap answered
