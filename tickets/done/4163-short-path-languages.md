---
id: "4163"
title: "A game on the short path gains a language by adding a folder"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 4163 — A short-path game gains a language by adding a folder

## Context

Found by the audit of 2026-12-21. The engine reads language packs
(`lang/<tag>/lang.ron` and `ui.ron`, `docs/formats.md`), lets the player
pick one (`OptionRow::language()`) and starts in the system's language. A
game made with `shuyi new` can use none of it:

- `BasicData` (`crates/ui/src/basic.rs`) builds
  `Lang::new(english, BTreeMap::new())` at load and at reload. The empty
  map is the packs. `BasicGame` has no method for a language.
- No example loads a pack. hello-grid gives an empty map too
  (`examples/hello-grid/src/loading.rs`, `Lang::with_source`).
- No page and no skill shows how. The functions that read a pack
  (`crates/assets/src/lang.rs`, `from_files`, `from_files_in`) want
  `PackRules`, whose `new` takes limits for dialogue lines and the list of
  dialogue tokens. A small game has neither.
- Those functions, and the pack's format (`LangPackRon`,
  `crates/assets/src/lang/formats.rs:155`), read the source's text from
  `lang/<source>/ui.ron`. A short-path game has it in `en.ron`, at the
  bundle's root.
- A release bakes the English, the palette and the font (`BasicData::bake`,
  `basic.rs:186`), and no pack. Each pack would be parsed and checked
  again at every start on the player's machine. In 2266's measure (a
  source and two packs of 833 texts each) a text costs about 29,000
  instructions, so a pack of 100 texts would cost about 3 million.

Visions of Shuyi wrote a 257-line loader of its own. 2352 (the engine's
own words in other languages) and 2353 (a debug language) don't cover
this.

Amended 2026-12-22 (audit): the packs are baked, the reader is told where
the source text is, and the skills to change are named.

## Nick input

None.

## Scope

**In:**
- One function in `shuyi_assets::lang` that reads a game's English and
  every pack under `lang/` from a bundle folder. The dialogue limits and
  tokens are optional. It takes the path of the source's text (`en.ron`),
  and parses that text once, not once a pack as `LangPackRon` does.
- `BasicData` uses it at load and at reload, so a pack in `files/lang/`
  just works and changes under `--watch`. A game with only `en.ron` works
  as today, byte for byte in its view.
- **A release bakes the packs.** `BasicData::formats` registers a
  `LangPackRon` that is told where the source's text is, and
  `Packed::<LangPack>`. `BasicGame::bake`
  (`crates/platform/src/basic.rs:442`) adds each `lang/<tag>/lang.ron` it
  finds: `BasicData::bake` sees no bundle, and `Bake::under` would take
  the `ui.ron` files for packs too.
- `BasicGame` can say which language the game is written in. English is
  the default.
- `cargo shuyi check` and `lang-status` read the same packs the game does.
- **The docs.** The book has a short "Add a language" section, on the
  example the test uses. In `site/data/how-do-i.toml`, the row of "show
  text" gives its translation phrases ("translate text", "language file",
  "localize") to a new row that goes there and also takes "translate my
  game".
- **The skills.** `shuyi-screen`'s step 3 (its text by key) gains a few
  lines: the folder and its two files, `cargo shuyi lang-status <tag>` for
  what is missing, `check`, and links to `shuyi-import-art`'s rows for the
  font's characters and a language's own picture. `shuyi-dialogue`'s *Keys
  and languages* says today that a short-path game has its English only:
  it says what a pack gives such a game instead.
- **Either order with 2351:** if 2351 is done, the engine's English lies
  beneath the game's in the new function too. If not, 2351 adds it in
  this one function, not in each `Lang::new`.
- **Either order with 2353:** if 2353 is done, the debug language is made
  from what this function reads. If not, 2353 adds it there.
- **Either order with 3845:** if 3845 is done, and it lays the files of
  the first frame first in the pack, the language packs join them. If
  not, nothing to do (3845 lays them).
- **Either order with 4156:** if 4156 is done, its check of the source's
  plurals moves from `read_english` into this function. If not, nothing to
  do (4156 puts it here).
- **Either order with 4162:** if 4162 is done, take languages off the
  book's list of what a game outgrows the short path for. If not, 4162
  leaves that line to this ticket.
- Step 1 of the book's project
  (`site/content/learn/book/box-pusher/01-new.md`, lines 126-127) says a
  game can be translated "by writing one more file like this one".
  `BasicData::load` builds `Lang::new(english.0, BTreeMap::new())`
  (`crates/ui/src/basic.rs:240`), so that is false today. With this ticket
  the sentence names the `lang/<tag>/` folder and links the new section.
- **Either order with 4193:** if 4193 is done, `check_key_placeholders`
  checks a game's English as messages: keep that check in the new reader
  and report no problem twice. If not, the reader takes the English through
  the message check of `english_and_places_from_source`
  (`crates/assets/src/lang.rs`), so a broken plural fails with its line.
- **Either order with 3059:** if 3059 is done, `BasicTools::bake` names the
  languages' folder (`GameBake::with_languages`) and
  `BasicData::first_language` answers from the pack's `lang_code()`, so
  `bake --lang` works on a short-path game with no code of its own; if not,
  nothing to do (3059 does both).

**Out (do not do):**
- Translating the engine's own words: 2352.
- Changing Visions' loader, or the pack format.
- Reading only the player's language at the start. `Lang` holds every
  pack today, and its status, its list of languages and its choice of one
  read them all. A ticket of its own, if a real game's start shows the
  need.
- Fonts for another script: 4162 gives the font table.

**Estimated size:** about 700 lines (code 250, tests 300, docs 150).

## Implementation steps

1. The function, with a pack that is broken, partly translated or of an
   unknown tag each giving the problems `from_files` gives today.
2. `BasicData`'s load and reload, and `BasicGame`'s method.
   `BasicReload` does nothing more for reloaded text today, as there were
   no packs whose wide letters could change (`basic.rs:395`): now it hands
   the context the new widths.
3. The formats and the bake.
4. The test on a new template game, then the book and the skills.

## Acceptance criteria

- [x] A test makes a game from the template and adds `lang/ja/` with its
      `lang.ron` and `ui.ron`. With no Rust changed, the title shows in
      Japanese when the system's language is Japanese.
- [x] In the same game, `OptionRow::language()` lists both languages and
      the pick is there at the next start.
- [x] The same game started from its baked pack shows the same text, and
      parses no RON of a language pack.
- [x] `cargo shuyi check` fails on a broken pack with its file and line,
      and `lang-status` counts what is not translated.
- [x] `{n, plural, one {# key}}` in `en.ron` fails `check` with its file
      and line.
- [x] Changing `ui.ron` under `--watch` changes the text on screen.
- [x] A game with no `lang/` folder has the same frames as before.
- [x] `shuyi docs "translate my game"` answers with the new section, and
      no skill says that a short-path game has English only.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5): it adds none.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the function with no pack, one, two, and a broken one, and with
  and without dialogue limits; with two packs, the source is parsed once.
- Integration: the template game above, headless, from its files and from
  its baked pack.

## Completion notes

A folder `files/lang/<tag>/` with its `lang.ron` and `ui.ron` is a language of
a game on the short path, with no Rust changed: read at load and at reload,
picked by the system's language or in the options, baked by a release, and seen
by `check` and `lang-status`.

- `shuyi_assets::lang::from_bundle` reads the source once and every pack under
  a folder, from their text or their baked form. Beside it: `EnglishRon`,
  `LangPackRon::unlimited` and `::source_file`, `pack_files`, `is_text_file`.
- `shuyi_ui`: `basic::LANG_DIR`, `BasicData::load_in` and
  `Ctx::refresh_languages`, which `BasicReload` calls.
- `shuyi_platform`: `BasicGame::written_in`, and the packs in
  `BasicGame::bake`.
- `crates/cli/tests/it/languages.rs` makes a game with `shuyi new`'s own code
  and plays its files, and their baked pack, headless.

**Deviations.**

- The integration test lays the new game's files under a small title and
  options screen of the test's: the made game's own Rust isn't compiled (a
  build of the engine for one test). The title it shows is the new game's text.
- A pack's `dialogue/*.ron` isn't checked on the short path: `BasicData` has no
  data text to check it against, so `.dlg` lines stay as written. The
  `shuyi-dialogue` skill says so.
- The tests and doc examples that load the template's `en.ron` read it with its
  `{{name}}` filled (`crates/ui/src/basic/template_en.ron`, held to the
  template by a test): unfilled, it isn't a message, and is now refused.
- `games-and-screens.md` was at its cap: its voices, plural and window
  paragraphs lose words said elsewhere.
- No ADR: this follows ADR-0036 (the short path's parts) and ADR-0007.

**For the merges with three finished branches**, read and not built. None has this ticket's code.

- 4162 (#1213) gives `BasicData`, `BasicGame` and `BasicTools` a settings type
  `P`. Git conflicts in `crates/ui/src/basic.rs`, `crates/platform/src/basic.rs`
  and `docs/formats.md`. Keep its `P` and its themes and fonts, and from here:
  `load` calling `load_in`, `read_languages` in place of its `read_english` and
  both `Lang::new(…, BTreeMap::new())`, the font read before the languages,
  `BasicData::<A, T, P>::bake` with the packs folded in, `written_in`, and
  `ENGLISH_RON => ctx.refresh_languages()` in `BasicReload`. Its list of the
  parts that grow in *When a game outgrows the short path* needs no line for
  languages: the page has *Add a language*. The page's word cap has 2 words
  left here: the merge has to cut some.
- 2558 (#1218) merges with no conflict (read, not built), but its
  `BasicTools::importers` reads `en.ron` with `Ron::<English>`: `import` would
  pass a broken message that the game refuses. Make it `EnglishRon::new()`.
- 3811 (#1224) conflicts in `crates/ui/src/basic.rs` and
  `crates/platform/src/basic.rs`: its `load_with` takes the game's formats as
  `load_in` takes the language it is written in, and `BasicGame::data` has to
  hand over both. Make one body with the two, `load`, `load_in` and `load_with`
  calling it; `reload` reads the languages with its kept formats.

Size: 1,576 counted lines, the reader, its use and their tests are one change: a
part alone would bake packs no game reads, or read packs no release bakes.

Behaviour: shuyi-assets: a problem of a key in the source's screen text and in a pack's `ui.ron` or `data.ron` names its line (`xx/ui.ron:3: "a.one": …`, was `xx/ui.ron: "a.one": …`); the game quotes one whole in `crates/content/src/lang/data_tests.rs`.
Behaviour: shuyi-ui, shuyi-platform: a short-path game's `en.ron` is checked as a language's screen text is: a text that isn't a message (`{n, plural, one {# key}}`), and a key with other than lowercase letters, digits, `_` and `.`, fail the load and `check`, where they loaded before.
Behaviour: shuyi-ui, shuyi-platform: a short-path game reads `lang/` in its files: a folder there is a language, and a file there that no language has is an error; `BasicGame::bake` bakes each pack.

Searched the game's code for the changed text (`text isn't a message`, `no such
key in the source language`) and for `BasicData`: one test quotes the first, and
the game isn't on `BasicData`.

No break.
Nick input: None.
Coordinated: 3811 (it owns `load_with` and the kept formats in `ui/src/basic.rs`; whoever lands second joins `load_in` and it, as above)
Coordinated: 3848, 3852 (`docs/formats.md`), 2323 (`skills/shuyi-screen/SKILL.md`): whoever lands second keeps both
Coordinated: 3345, 3447, 4185 told, no overlap answered
Follow-ups: 4747 (CI: a reuse hides failed mutants, found on this pull request)
