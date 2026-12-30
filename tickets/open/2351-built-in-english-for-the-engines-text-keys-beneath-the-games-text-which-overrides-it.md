---
id: "2351"
title: "Built-in English for the engine's text keys, beneath the game's text, which overrides it"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2351 — Built-in English for the engine's text keys

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8. Engines bring the words of their own screens:

- Godot's built-in controls, such as `FileDialog`, show their own
  English without the game writing it
  (https://docs.godotengine.org/en/stable/tutorials/i18n/internationalizing_games.html).
- Unreal keeps the engine's own text in a localization target of its
  own (`Engine`), apart from a game's targets.
- Bevy's 2D template, `bevy_new_2d`, comes with its title, settings and
  pause menus already worded.

Shuyi today (checked 2026-10-21):

- The engine's screens name **87 text keys** in its own code: constants
  such as `NOT_MAPPED_TEXT` and `PROFILE_NUMBERED_TEXT`
  (`crates/ui/src/ctx.rs:40` and `:52`), `CAPTURE_PROMPT`
  (`crates/ui/src/screens/key_bindings.rs:105`), the constants of
  `screens/options.rs`, `screens/profiles.rs`,
  `screens/layout_picker.rs`, `widgets/name_entry.rs` and `screens.rs`
  (`TEXT_BOX_HELP`), and literals in the ready-made rows
  (`OptionRow::text_speed` and the others in `screens/options.rs`,
  `TextSpeed::key` in `crates/ui/src/settings.rs`). All start with
  `keys.`, `text_box.`, `options.`, `key_bindings.`, `layout_picker.`,
  `profile.` or `name_entry.`, and 3275's overlays
  (`screens/run.rs`) add the seven keys of `pause.` and `over.`.
- Three prefixes came later or were missed in that count (read from the
  code, 2026-12-22): the level select's four `levels.*`
  (`screens/levels.rs`), the dialogue preview's `preview.*`
  (`dialogue/preview.rs` and `preview/view.rs`), and `crank.unfold`
  (`CRANK_HINT`, `crates/ui/src/game.rs`), the one key with English of
  its own in the code (`CRANK_HINT_ENGLISH`). A list of prefixes kept by
  hand misses the next one too, so the test below finds an unknown one.
- The engine has no words for them that a game can use.
  `Lang::text` (`crates/assets/src/lang.rs:229`) returns the bare key
  when the game's English lacks it, and `Ctx::text`
  (`crates/ui/src/ctx.rs:369`) panics in debug builds.
- So every game copies them by hand. `examples/hello-grid/files/en.ron`
  holds 84 of the 87. The template's base
  (`templates/shuyi-default/base/crates/game/files/en.ron`, which every
  game made with `shuyi new` starts from) copies the three `keys.*`
  and leaves out `profile.numbered`, so a new game's first profile is
  called "profile.numbered" (`numbered_profile`,
  `crates/ui/src/ctx.rs:859`).
- The words exist, for the engine's tests only:
  `crates/ui/src/toy/en.ron` (read at `crates/ui/src/toy.rs:367`) has
  83 of the keys, and the toy's `ENGLISH` array (`toy.rs:339`) the
  other four. The file's header says a game's own language files give
  them their words.
- Each engine ticket that adds a row puts its English in two files
  (2321, 3240). The tickets that add engine keys have an either-order
  clause with this ticket: 2340, 3043 and 4630, and the parked
  2366, 2404, 2408 and 3054. So do 2226, 2353 and 2511. 2342 and 2349
  (done) added four, below.

Why it matters:

- **The game first.** Visions of Shuyi has every key in its English
  today, so nothing changes for it. But each new engine row or screen
  needs new English in the game before it shows, at every pin bump.
  With this ticket the engine's words show until the game writes its
  own.
- **Other games** get the options, Key bindings and profiles screens
  without copying about 85 lines, and an agent can't forget a key.
- **The end goal** (Nick, 2026-10-19, `docs/decisions.md`): a game made
  "in not too many LOC".

The engine's other languages are 2352 (parked, a question for Nick).
This ticket is English only.

Amended 2026-12-22 (audit): added the `levels.`, `preview.` and `crank.`
keys, and a test that fails on an engine key with a prefix it doesn't
know.

## Nick input

None.

## Scope

**In:**
- **The engine's English:** `crates/ui/lang/en/ui.ron`, a map of key to
  text in the shape of a game's `en/ui.ron` (`docs/formats.md`). It is
  not a new format: it is read with
  `shuyi_assets::lang::english_from_source`. It holds exactly the keys
  the engine's own code names (as many as the test finds on the day),
  **moved** from `crates/ui/src/toy/en.ron` and the toy's `ENGLISH` array
  with the same words, so the toy's snapshots stay the same. The four
  `levels.*` and the `preview.*` keys are in the toy's `en.ron` too;
  `crank.unfold` takes `CRANK_HINT_ENGLISH`'s words, which stays for a
  game that doesn't take the engine's English.
  `shuyi_ui::text::engine_english() -> BTreeMap<String, String>` reads
  it (`include_str!("../lang/en/ui.ron")` in `crates/ui/src/text.rs`;
  it works without `std`). If the file doesn't parse it panics with the
  file's errors, through `unwrap_or_else(|e| panic!(..))` as `Toy::new`
  does (the workspace lints warn on `unwrap` and `expect`). A test keeps
  it parsing. **Either order with 2383:** if 2383 is done, its talk
  screen's `talk.next` is one of the keys the engine's code names: give
  it its English here with the others. If not, nothing to do (2383 adds
  it here once this is done, by its own clause). **From 3275 (done):**
  its overlays' keys (`pause.title`, `pause.resume`, `pause.quit`,
  `pause.help`, `over.again`, `over.title`, `over.help`, the constants
  of `shuyi_ui::screens::run`) are among the keys the engine's code
  names: move their English here from the template's
  `base/crates/game/files/en.ron` (and from `examples/snake/files/en.ron`
  and `crates/ui/src/toy/en.ron`, where the game's own English is the
  same).
- **Beneath the game's English, in `shuyi_assets::lang`:**
  - `merged_english(engine: &BTreeMap<String, String>, game:
    BTreeMap<String, String>) -> BTreeMap<String, String>`: every key
    of both, with the game's text where both have it;
  - `Lang::with_engine_english(self, engine: BTreeMap<String, String>)
    -> Self`: merges `engine` into the `Lang`'s own English map,
    beneath the game's keys. So `has`, `english`, `text` and `status`,
    and anything else that walks that map (2350's scan, 2353's
    `with_pseudo`), see the merged English. A private
    `BTreeSet<String>` in `Lang` remembers the keys only the engine's
    English has;
  - `Lang::is_engine(&self, key: &str) -> bool`: the key's English is
    the engine's (the game's English doesn't have it);
  - packs: `from_files_with_engine(engine, files, data, display,
    rules)`, with `from_files` calling it with an empty map, and
    `LangPackRon::with_engine_english(self, engine) -> Self` beside
    `with_data`. A pack's `ui.ron` is checked against the merged
    English, so a pack may translate an engine key that the game's
    English never writes.
  - All of it is new API, and `Lang` and `LangPackRon` already have
    private fields. A game that calls none of it works exactly as
    today.
- **`Ctx::text`'s debug message** says how to get the engine's words:
  build the `Lang` with `with_engine_english(shuyi_ui::text::engine_english())`.
- **`lang-status`** (`crates/cli/src/lang_status.rs`): the keys whose
  English is the engine's (`Lang::is_engine`) get their own part,
  `Part::Engine`, headed "engine screen text", after the game's screen
  text. `--only engine` shows it alone; `--only ui` shows the game's
  screen text alone. The parse error and both usage lines
  (`crates/cli/src/lib.rs:66` and `:245`) name `engine`.
  - **From 2086 (done):** `Part` is `#[non_exhaustive]`, so the new
    variant is no break.
- **The users:**
  - the toy (`Toy::new`, `crates/ui/src/toy.rs:451`) builds its `Lang`
    with `with_engine_english`. Its debug pack (`DEBUG_UI`, which
    translates `keys.arrows`) is checked against `merged_english`. The
    header of `toy/en.ron` says what is left in it: the toy's own keys;
  - hello-grid: `Hello::load_from`
    (`examples/hello-grid/src/lib.rs:180`) builds its `Lang` (line 222)
    with `with_engine_english(shuyi_ui::text::engine_english())`, and
    `files/en.ron` drops each engine key whose words equal the engine's.
    Its comments say which engine keys it keeps and why. It
    keeps its own words for `profile.title` ("Profiles") and
    `profile.question.delete`, which shows that a game's key wins;
  - the template (`templates/shuyi-default`). Every game it makes loads
    its text through `BasicData::load` (`crates/ui/src/basic.rs`, 2511,
    its `Lang::new`), stage or not, so the call goes there. The base's
    `en.ron` drops the three `keys.*` lines, and any `pause.*` or
    `over.*` line equal to the engine's. The stages' `en.ron` hold no
    `keys.*`. `layout.arrows` stays: it names their keymap's layout
    (`files/keymap.ron`). This also gives a new game's first profile
    its name, "Player 1". A game that lacks
    `preview.note.no_scenes_drop` then shows the engine's drop note, so
    `a_game_whose_text_lacks_the_drop_note_shows_the_folders`
    (`crates/platform/src/basic/tests.rs`) changes to expect it.
- **An ADR** (the next free number, `write-adr` skill): the engine's
  screens bring their own English beneath the game's; the game's key
  wins; the engine's keys are exactly those its code names; a game opts
  in with one call, since a `Lang` is the game's and `Ctx` has no
  globals; how this sits with ADR-0020 (labels are keys).
- `docs/formats.md`, its **A language pack** bullet: one sentence on
  `LangPackRon::with_engine_english`. The skills that tell a game to
  write the engine's keys (`skills/shuyi-screen`, the level select;
  `skills/shuyi-dialogue`, the preview) say it need only write the ones
  it words itself.
- **Either order:**
  - **4163:** if 4163 is done, one function in `shuyi_assets::lang` reads
    a game's English and its packs: lay the engine's English beneath the
    game's there, not at each `Lang::new`. If not, 4163 does.
  - **4083:** if 4083 is done, move the English of its title menu and
    credits here too. If not, nothing to
    do: 4083 then finds the engine's English and copies no text.
  - **4588:** if 4588 is done, `examples/hello-grid/files/en.ron` has
    `over.again`, `over.title` and `over.help`: drop those equal to the
    engine's with the others. If not, nothing to do: 4588 then adds
    none.
  - **Either order with 3872:** if 3872 is done, a pack's entry for a
    key the source lacks is listed as unused and refuses nothing, so the
    test and the acceptance box that say the plain `from_files` and
    `LangPackRon` refuse a pack's engine key ("no such key in English")
    expect the key in `LangStatus::unused` instead. If not, nothing to do
    (3872 changes that test).
  - **2511** (done): `BasicData::load` builds its `Lang` with
    `with_engine_english`, as the bullet above says.
  - **From 2226 (done)** (language tags and a source language the game
    declares): the engine's English sits beneath the game's source text
    whatever language the game declares (`Lang::source_lang`), and the
    lookups that fall back to the source (`Lang::text` after the packs
    along `Lang::chain`) fall back to it last.
  - **From 3218 (done):** `profile.message.too_many` is a plural message
    in `crates/ui/src/toy/en.ron` and `examples/hello-grid/files/en.ron`
    (`There can be at most {n, plural, one {# profile} other {#
    profiles}}.`): the engine's `ui.ron` takes that form, and the test
    that every text of the toy's English parses
    (`toy::tests::every_english_text_is_a_message`) reads that file.
  - **3047** (parked, crash reports; adds four engine keys:
    `options.row.crash_reports`, `options.value.ask`,
    `options.value.always`, `options.value.never`): if it is done, they
    are in the toy's `en.ron`, and this PR moves them into the engine's
    file with the rest. If not, nothing to do (3047 puts them straight
    in the engine's file).
  - **From 2321 (done):** its three keys, `options.row.frame_cap`
    ("Frame rate"), `options.value.fps` ("{n} FPS") and
    `options.value.unlimited` ("Unlimited"), are in the toy's `en.ron`
    and hello-grid's. This PR moves them into the engine's file with the
    rest, and hello-grid drops them.
  - **From 2342 (done):** `options.row.master_volume` ("Master
    volume"), `options.row.ui_volume` ("Menu sounds") and
    `options.row.voice_volume` ("Voice volume") are in the toy's
    `en.ron`. This PR moves them into the engine's file with the rest.
  - **From 2349 (done):** `options.row.language` ("Language", the
    label of `OptionRow::language`) is in the toy's `en.ron`. This PR
    moves it into the engine's file with the rest.
  - **From 2346 (done):** `name_entry.grid.page` ("Page", the name
    grid's Page cell) is in the toy's `en.ron` and hello-grid's. This
    PR moves it into the engine's file with the rest.
  - **From 3240 (done):** `options.row.scale` ("Picture"),
    `options.value.sharp` ("Sharp pixels") and `options.value.fill`
    ("Fill the screen") are in the toy's `en.ron` and hello-grid's. This
    PR moves them into the engine's file with the rest.
  - **2340, 3043 and 4630** (each adds engine keys): any done first put
    its English in the toy's `en.ron`, and some in hello-grid's too. This PR moves
    those keys into the engine's file with the rest, and hello-grid
    drops the ones whose words equal the engine's. Any done after puts
    its English straight in the engine's file.
  - **From 2323 (done):** `options.row.text_size` ("Text size") is in the
    toy's `en.ron` alone. This PR moves it into the engine's file.
  - **From 4630 (done):** `options.row.show_frame_rate` ("Show frame
    rate") is in the toy's `en.ron` and hello-grid's. This PR moves it
    into the engine's file with the rest.
  - **2404** (parked: hold or toggle, and the input timings set by the
    player) adds engine keys too: if it is done first, its rows' keys
    are in the toy's `en.ron`, and this PR moves them with the rest; if
    not, nothing to do (2404 puts them straight in the engine's file).
  - **Either order with 3201** (a credits screen; adds `credits.title`,
    `credits.group.{music,sound_effects,art,fonts,software}`,
    `credits.entry`, `credits.help.rolling`, `credits.help.stopped`): if
    3201 is done, those keys are in the toy's `en.ron`, and this PR moves
    them into the engine's file with the rest and adds `credits.` to the
    engine prefixes the test collects; if not, nothing to do (3201 puts
    them straight in the engine's file).
  - **2353** (a pseudo-language): if it is done, a test builds a `Lang`
    with `with_engine_english` and then `with_pseudo`, and the pseudo
    pack has an entry for an engine-only key; `with_pseudo`'s doc says
    to call it after `with_engine_english`. If not, 2353 covers the
    merged map.
  - **2330** (UI declared in a `.ui.ron`): if it is done and an engine
    screen's text keys now sit in a `.ui.ron` under `crates/ui`, the
    integration test also collects those keys, so the engine's file
    keeps them. If not, 2330 extends this test when it moves the
    screen.
  - **From 2006 (done):** the root `shuyi.ron`'s `check_keys.assets`
    gets `crates/ui/lang`, and `cargo run -q -p shuyi-cli -- lint`
    passes on it.
  - **From 2802 (done):** the book's chapter 6
    (`site/content/learn/book/games-and-screens.md`, *Text by key*) gets
    a paragraph on the engine's words beneath the game's and on
    overriding one. It says today that the keys the engine names
    (`keys.not_mapped`, …) must be in the game's file: change that line,
    and the book's `site/snippets/files/en.ron` if it no longer needs
    them.
  - **Either order with 4073** (`check` draws every screen and names each
    missing text key): if 4073 is done, its test also shows that an
    engine key the game's file lacks is no error; if not, nothing to do
    (4073 reads the merged English when it lands).
  - **2227** (parked, PO files): if it is done, `write_po` writes a
    key whose English is the engine's (`Lang::is_engine`) with
    `#: engine` in place of the game's `ui.ron`; if not, nothing to do
    (2227's clause does it).

- **Either order with 3276** (Save slots for every game; written 2026-11-28): 3276 builds beside this ticket and its scope says what it takes from here. If 3276 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3276 does its part when it lands).
- **Either order with 4080** (the six default moves can be rebound): if
  4080 is done, `UiAction` names six keys of its own,
  `key_bindings.action.up`, `.down`, `.left`, `.right`, `.confirm` and
  `.cancel`. They are the engine's: move their English here from the
  template's `en.ron` and the examples'. If not, nothing to do (4080 puts
  them in the engine's file).

**Out (do not do):**
- The engine's words in other languages (2352, parked).
- Keys a game names, which stay the game's: `key_bindings.action.*` (a
  `KeyRow`'s label; but for 4080's six of `UiAction`, above), `key_bindings.dialogue_log` (a `RowGroup::Shared`
  heading), `layout_picker.legend.*`, layout names from the keymap file
  (`layout.arrows`, `layout_picker.right_handed`), and the labels of
  rows the game adds (`options.row.key_bindings`, `options.row.theme`,
  `options.row.layout`, `options.row.look`, `options.help.none`). A
  ready-made `OptionRow::key_bindings()` is not this ticket.
- The `dialogue.*` keys in the toy's and hello-grid's `en.ron`. The
  text box view takes words (`SkipView`, `WaitView::log_hint` in
  `crates/ui/src/dialogue/text_box.rs`), and the screen that fills it
  is the game's, so they are the game's keys and stay where they are.
- Deleting the game's copies of the engine's keys: a game PR after its
  pin moves, if Nick's game wants the engine's words.
- The tutorial's `levels.*` lines (`site/tutorial/06-levels` to
  `10-ship`): its chapter 6 teaches a game to word the select itself, and
  its try `menu-words` (`site/tutorial/tries.toml`) edits one of them.
- Checking that a game's own code names only keys its English has
  (`check-text` counts literals; it doesn't resolve keys).

## Implementation steps

1. Read ADR-0020, `crates/assets/src/lang.rs`,
   `crates/assets/src/lang/formats.rs`, `crates/cli/src/lang_status.rs`,
   `crates/cli/src/lib.rs` (lines 60 to 70 and 239 to 260) and
   `crates/ui/src/toy.rs` (lines 339 to 478). Check which of
   2226, 2330, 3240, 2340, 2353, 2511, 3218,
   and 3043 are done.
2. In `shuyi_assets::lang`, write `merged_english`,
   `Lang::with_engine_english`, `Lang::is_engine`,
   `from_files_with_engine` and `LangPackRon::with_engine_english`,
   with their tests.
3. Create `crates/ui/lang/en/ui.ron` by moving the engine's keys out of
   `crates/ui/src/toy/en.ron` and the toy's `ENGLISH`. Write
   `shuyi_ui::text::engine_english()` and the integration test in
   *Tests required* (`mod engine_english;` in
   `crates/ui/tests/it/main.rs`).
4. Build the toy's `Lang` with it, and update `toy/en.ron`'s header.
5. Change `Ctx::text`'s debug message.
6. Add `Part::Engine` to `lang-status`, its `--only engine`, the parse
   error and the two usage lines.
7. Move hello-grid and `BasicData::load` to the call, and trim
   hello-grid's and the template base's `en.ron`. Add the template's
   profile test.
8. Write the ADR and the line in `docs/formats.md`; do the either-order
   items that apply.
9. Run the gates, the templates job's commands included.

## Acceptance criteria

- [ ] `crates/ui/lang/en/ui.ron` holds exactly the text keys the
      engine's code names: the string literals that start with an
      engine prefix (`keys.`, `text_box.`, `options.`, `key_bindings.`,
      `layout_picker.`, `profile.`, `name_entry.`, `pause.`, `over.`,
      `levels.`, `preview.`, `crank.`) in the non-test,
      non-toy code under `crates/ui/src`, leaving out comments,
      `#[cfg(test)]` items and literals with a `{` in them. No key
      missing, none extra (a test, both ways).
- [ ] In the same code, a literal shaped like a text key (lower-case
      words joined by dots) under no known prefix fails the test, which
      names the file and the literal. A scratch source text with
      `"newscreen.title"` shows it.
- [ ] The toy's `en.ron` and `ENGLISH` hold none of the engine file's
      keys, every toy test passes, and no frame snapshot changes.
- [ ] With `with_engine_english`, a key both have gives the game's text,
      a key only the engine has gives the engine's, `is_engine` says
      which, and a pack's `status` lists an engine key it lacks as
      missing.
- [ ] A pack that translates an engine key the game's English lacks
      loads through `from_files_with_engine` and
      `LangPackRon::with_engine_english`, and is refused as today
      ("no such key in English") through `from_files` and
      `LangPackRon` without them.
- [ ] `lang-status` shows the "engine screen text" part, `--only engine`
      and `--only ui` split the two, and its usage lines name `engine`.
- [ ] hello-grid's `en.ron` has no line equal to the engine's, and its
      snapshots don't change.
- [ ] A blank game and a grid game made by `shuyi new` name their first profile
      "Player 1", and the CI templates job passes.
- [ ] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [ ] The ADR is merged. The PR says what changes for the game:
      nothing breaks in `shuyi-assets` or `shuyi-ui`, `lang_status::Part`
      gains a variant (no break: it is `#[non_exhaustive]` since 2086),
      and the game may later delete its copies.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`shuyi-assets`): `merged_english` (game wins, union of keys);
  `with_engine_english` over `has`, `english`, `text` and `status`;
  `is_engine`; `from_files_with_engine` and
  `LangPackRon::with_engine_english` accepting a pack entry for an
  engine key, and the plain ones refusing it.
- Unit (`shuyi-ui`): `engine_english()` parses and isn't empty; each
  public text-key constant (`NOT_MAPPED_TEXT`,
  `options::TITLE` and the rest) is in it.
- Unit (`shuyi-cli`): `parse_args` reads `--only engine`; a
  `lang-status` report with an engine key missing from a pack, and with
  `--only engine`.
- Integration: `crates/ui/tests/it/engine_english.rs` reads the `.rs`
  files under `CARGO_MANIFEST_DIR/src` and collects the string
  literals that start with an engine prefix. It skips `tests.rs`,
  `*_tests.rs`, `tests/`, `grid/testing.rs`, `toy.rs` and `toy/`,
  comments, and each `#[cfg(test)]` item from the attribute to the end
  of its braces, as `check-keys` does (`settings.rs`'s test module
  builds `format!("options.value.{name}")`). It also skips a literal
  with a `{` in it. It checks the keys it found are exactly the keys of
  `crates/ui/lang/en/ui.ron`. It also collects every other literal
  shaped like a text key, `word.word` in lower case, and fails on one
  that is neither under an engine prefix, nor a file's name by a known
  extension (`en.ron`, `keymap.ron` in `basic.rs`), nor on a short list
  of exceptions, each with its reason. It is under `tests/`, so
  `cargo xtask check-no-std` (which reads `src/`) doesn't see its
  `std::fs`.
- Snapshot: the toy's and hello-grid's frame snapshots, unchanged.
- Template: in the base's `crates/game/tests/it/main.rs`
  (`templates/shuyi-default/base`), which every kind of game gets, a fresh
  harness's first profile (`h.ctx().profiles().all()[0].name`) is
  "Player 1".

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
