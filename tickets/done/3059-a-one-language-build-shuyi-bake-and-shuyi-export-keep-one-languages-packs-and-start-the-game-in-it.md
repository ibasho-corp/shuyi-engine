---
id: "3059"
title: "A one-language build: shuyi bake --lang and shuyi export --lang keep one language's packs and start the game in it"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2226", "2349", "2278", "3004"]
nick_input: none
completed: 2027-01-01
---

# 3059 — A one-language build

## Context

- **The game ticket.** game#1049
  ([`1049-playdate-one-build-per-language.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1049-playdate-one-build-per-language.md)):
  one Playdate build per language, side by side on one device, each
  starting in its language. Its bundle per language "uses the engine's
  language layers". It isn't a blocker: the game's ticket waits for
  this one.
- **The promise.** 2278 gives a pack's folder its own copies of files
  (`lang/<tag>/files/<path>`), and 2349 (the player's language, done)
  `FirstLanguage::Fixed` for a build that ships one language. It says a
  one-language build "ships a layer without the other packs' folders".
  Its Out left making that layer (a `--lang` flag on `shuyi bake`, or a
  choice in `shuyi export`) to a ticket of its own: this one.
- **The job:** a developer bakes or exports a build that carries one
  language, and the languages its tag falls back to, and the game
  starts in it.
- **Friction:** no friction review: a missing feature.
- **The generic shape:** a pack baked with only the language folders on
  one tag's chain. The pack records that tag, so the game answers
  `FirstLanguage::Fixed` from it.
- **Outside tactics:** a word puzzle game on a handheld with a small
  package budget, sold as one build per language; a visual novel whose
  title pictures and signs are drawn per language, where each
  language's `files/` copies weigh more than its text.
- **Shuyi today** (read 2026-10-24; the pack and the exports re-read
  2026-12-22):
  - `shuyi bake [--target <id>] [--out <file>]`
    (`crates/cli/src/contract/bake.rs`, from 2204) bakes every file of
    the bundle the game's `GameTools::bake(target)` returns
    (`GameBake { bake, bundle, formats }`, `crates/cli/src/game.rs`).
    `Bake::bake` (`crates/assets/src/pack/bake.rs`) walks
    `bundle.files_under("")`.
  - The pack's index holds `PackInfo { stamp, target, content }`
    (`crates/assets/src/pack.rs`; `pack::VERSION` was 33 on 2026-12-22,
    and other work raises it). `content` is `bundle.fingerprint()` of the
    bundle it was baked from (`Bake::bake`, `pack/bake.rs`), and a game's
    stamp
    (`GameTools::made`, `shuyi_core::Made`) holds the same fingerprint.
    `shuyi replay` refuses a record made with other content
    (`crates/cli/src/contract/replay.rs`). The game opens its pack
    itself (`Pack::open`, as Hello, Grid's `Hello::from_pack` does), so
    it can read `Pack::info`.
  - `Bundle` (`crates/assets/src/bundle.rs`) reads layers of `'static`
    files. `Layer::leaving_out` names files a layer lacks on purpose; it
    removes none. Nothing hides a folder of a bundle.
  - The game's languages come from `GameTools::lang()` (`GameLang`, for
    `lang-status`): a `Lang` with every pack. 2226 gives `Lang::chain`,
    `Lang::source_lang`, `LangCode::parse`, and pack folders named by
    canonical tags.
  - `shuyi export <target>` (3004, done) runs the target's check and
    its exporter (`crates/cli/src/export.rs`). A `--release` export of a
    desktop or web target whose package has a `packed` feature bakes
    `<package>.pack`, proves it with `bake --check` and ships it
    (`ExportCx::packs` and `bake_pack`, 3300, done). A new game's package
    has the feature. A debug export, or a package without it, embeds the
    game's files. The Playdate's exporter (3010, done) always bakes a
    pack, in `Exporter::prepare`.
  - A package is named `<program>-<version>-<target>`, with the edition
    before the target for an edition's (`ExportCx::base`). An edition with
    a `content` folder is baked by a second tool program, handed the
    arguments `content_args` writes (`contract/bake.rs`).
  - A game on the short path (`BasicData`, `crates/ui/src/basic.rs`) has
    its English and, from 4163 (done), the packs in `lang/`.

Amended 2026-12-22 (audit): rewritten on today's exports, which ship packs
already, on today's pack version and on the packages' names with editions.

## Nick input

None. Which languages a game builds alone, and how it names each build
in a store, are the game's.

## Scope

**In:**

- **A bundle without some folders.** `Bundle::without(self, dirs:
  Vec<String>) -> Self`: this bundle with every file under `dirs` gone,
  in every layer. `bytes`, `file`, `has`, `files_in`, `files_under`,
  `test_part`, `load_each` and `fingerprint` see none of them
  (`fingerprint`, in `bundle/fingerprint.rs`, walks each layer's files
  itself, so it skips them there too). A folder is a whole
  path segment: hiding `lang/pt` keeps `lang/pt-BR/ui.ron`. `Bundle`'s
  fields are private, so this is additive. It builds without `std`, as
  the rest of the file does.
- **The folders off a language's chain.**
  `shuyi_assets::lang::folders_off_chain(languages: &str, lang: &Lang,
  code: &LangCode) -> Vec<String>`, pure: `<languages>/<tag>` for every
  pack of `lang` that isn't on `lang.chain(code)`, in tag order.
  - The source's folder is never one: every chain ends at it, and it
    holds the keys' own text.
  - With packs `fr`, `pt` and `pt-BR`: `pt-BR` gives `lang/fr`; `pt`
    gives `lang/fr` and `lang/pt-BR`.
  - The game's debug language is a pack like any other: off the chain,
    it goes.
- **The pack says its language.**
  - `PackInfo::lang: Option<String>`: the canonical tag the pack was
    baked for (`shuyi bake --lang`), if any, and
    `PackInfo::lang_code(&self) -> Option<LangCode>`.
  - The index changes, so `pack::VERSION` becomes the number after the
    one in `pack.rs` on the day, and the snapshot of the binary form is
    updated. A pack baked before is refused with "bake it again", as any other
    version is.
  - **The content of a one-language pack** is the fingerprint of what
    it carries: `Bake::bake` already writes `bundle.fingerprint()`, and
    the bundle it is handed is `bundle.without(…)`. So it differs from
    the full bundle's, and from another language's pack's. A game that
    ships it stamps its records and saves with that content (the
    fingerprint of a bundle over the pack is `PackInfo::content`), so
    `shuyi replay` on the full build refuses a record made on the `ja`
    build as made with other content, and runs it with `any_stamp`.
    That is on purpose: the files differ. `docs/formats.md` says so.
  - `PackInfo` is `#[non_exhaustive]` already (**from 2085 (done)**,
    built with `PackInfo::new`): its new field starts at `None` there.
  - `Bake::bake_for_language(&self, formats, bundle, target:
    Option<&str>, lang: &LangCode) -> Result<Baked, Vec<ContentError>>`
    bakes as `Bake::bake` does and records `lang`. `bake` keeps its
    signature and records none.
- **The game names its languages' folder.**
  `GameBake::with_languages(self, dir: impl Into<String>) -> Self` and
  the field `GameBake::languages: Option<String>` (`lang`). This is
  additive: `GameBake` is `#[non_exhaustive]` with `GameBake::new`. A
  game that doesn't say can't be baked for one language.
- **From 4163 (done)** (languages for a game on the short path):
  `BasicTools::bake` names the languages' folder (`basic::LANG_DIR`) and
  `BasicData::first_language` answers from the pack's `lang_code()`, so
  such a game bakes and starts in one language with no code of its own (a
  layer made of a pack keeps its content's fingerprint and not its other
  info: carry the tag there).
- **`shuyi bake --lang <tag>`.**
  - `BakeInput::lang: Option<String>`, read with `LangCode::parse` (any
    case, `_` for `-`). A tag that doesn't parse is `WRONG_ARGUMENTS`
    (exit 2), with `TagError`'s words.
  - The bake takes the game's `GameBake` for the target, as today, and
    the game's `Lang` from `GameTools::lang()`. It refuses:
    - a game whose `GameBake` names no languages' folder, with
      `NOT_OFFERED` and a line on `GameBake::with_languages`;
    - a tag that isn't the source and whose chain holds no pack, with a
      new code `language` (the next free `SH3nnn`, with its row in
      `codes.rs` and its page in `crates/cli/errors/`). The message
      names the game's languages: `no pack for de or its parents; the
      game's languages are en, fr, ja`.
  - Then it bakes `bundle.without(folders_off_chain(…))` with
    `Bake::bake_for_language`. The load times run on that same bundle.
  - `bake --check --lang <tag>` proves the pack against that same reduced
    bundle, and refuses a pack of another language. Without it the check
    would report every folder left out as missing.
  - `content_args` hands `--lang` on, so an edition's `content` folder is
    baked for the language too, and not whole in silence.
  - With `--target`, the bundle is the game's for that target, every
    layer of it. A target layer's copy of an off-chain language's file
    goes too, since a path is the same in every layer.
  - The default file is `target/shuyi/<target or game>-<tag>.shuyipak`
    (`playdate-ja.shuyipak`).
  - `PackMade` gains `lang: Option<String>` and `without: Vec<String>`
    (the folders). The text says `for playdate in ja` and lists the
    folders left out.
  - The MCP `bake` tool takes `lang` from the input's schema, with no
    code of its own.
- **Starting in the build's language.** The language reaches the game
  through the pack it opens. A game answers `GameData::first_language`
  with `FirstLanguage::Fixed(code)` when `pack.info().lang_code()` gives
  one, and with its usual policy otherwise. The docs of
  `FirstLanguage` (`crates/ui/src/settings.rs`) show those lines.
  - The game's `Lang`, loaded from that pack, holds only the source and
    the packs on the chain. So 2349's `languages_offered`, and the
    options row built on it, offer only what shipped.
  - A player who picks another of them keeps it: `Settings::language`
    comes first, in 2349's order.
- **`shuyi export <target> --lang <tag>`** (3004's operation):
  - `--lang` in its arguments and `lang` in its input, kept in
    `ExportCx::lang`. `ExportCx::bake_pack` puts it in its `BakeInput`,
    beside `target` and `content`, for the bake and for the check after
    it.
  - `ExportCx::base` ends in `-<tag>`, after the edition and the target
    (`<program>-<version>-<edition>-windows-ja`), and every file named
    from it follows, the `.debug` file too. So builds for two languages
    sit side by side in one `--out` folder.
  - `export-report.json` gains `lang` and the folders left out.
  - A desktop or web export that ships no pack (`ExportCx::packs` is
    false: a debug export, or a package with no `packed` feature) refuses
    `--lang` with the `language` code before anything is built: the files
    are built into the program, and their folders can't be left out. The
    message says to export with `--release` and a `packed` feature
    (`docs/formats.md`, *The pack*).
- **From 3010 (done):** the Playdate's exporter (`PLAYDATE` in
  `crates/cli/src/export/playdate.rs`) takes no `--lang`. It bakes the
  game's pack in `Exporter::prepare`, through the contract's `bake` with
  the input `bake_input` gives, and writes `pdxinfo` in `pdxinfo()`. This
  ticket gives it `--lang`: `bake_input` carries it. It bakes the
  `playdate` pack for that language, as `bake --target playdate --lang`
  does, and names the `.pdx` per language as the other
  exports do. Its `pdxinfo` is per language too: `bundleID`
  is the game's id with the tag after a dot, in lower case
  (`com.example.game.ja`), and `name` is the game's name with the tag
  in brackets (`Game (ja)`). Check the SDK's docs for the characters a
  bundle id may hold, and record it. Builds for two languages then sit
  side by side on one device, and each keeps its saves in its own data
  folder. A unit test reads the `pdxinfo` of a `--lang ja` export, and
  `docs/targets/playdate.md` says how to make one build per language.
- **The schemas.** `bake`'s and `export`'s input and answer change
  together: `cargo shuyi schema --out crates/cli/schemas`, and their
  line in `versions.json` (`docs/contract.md`, *The schemas*).
  `contract::VERSION` rises only if `cargo xtask contract` finds a
  break (ADR-0150).
- **Docs.**
  - `docs/formats.md`, *The pack*: the language in the info, the new
    `pack::VERSION`, and a one-language pack: what it keeps, its
    content fingerprint, and how the game starts in it.
  - `docs/contract.md`: the `bake` and `export` rows with `--lang`, the
    `language` code, and the `bake` row of the game's tools table
    (`GameBake::with_languages`).
  - The module docs of `contract/bake.rs`.
- **For the game:**
  - `pack::VERSION` up by one, so its packs are baked again.
  - A one-language build's records and saves carry that build's
    content, not the full bundle's.
  - `PackInfo` gains a field, additively: it is `#[non_exhaustive]`
    since 2085. The completion notes carry a `Breaking:` line for each
    break CI's `api` job finds (ADR-0038), and one for the pack's
    format (`pack::VERSION`).
  - `GameBake::with_languages` is additive. A game that bakes one
    language per build calls it in its `GameTools::bake`, and answers
    `first_language` from the pack.
  - The game's PR that moves the pin follows this one, and builds
    game#1049 on it.

**Out (do not do):**

- A command-line language switch for a shipped game (as Unity's
  command-line selector): a ticket of its own when a game asks.
- One-language builds of a game that ships its loose files, built into
  the program: such an export refuses `--lang` (above). A ticket of its
  own when a game asks.
- Leaving out the source language: every chain ends at it.
- Some languages in one build but not all (`--lang ja --lang zh-Hans`):
  a ticket of its own when a game asks. `FirstLanguage::Fixed` takes
  one.
- A store or launcher name the game writes per language (the Playdate's
  `name` gets the tag only): a ticket of its own when a game asks.
- `check --baked --lang`: a test here proves a one-language pack equal
  to its sources, and `check --baked` keeps proving the whole pack.
- Releases from a tag that build one package per language: a game that
  wants them runs `export --lang` once per language.

**Estimated size:** about 1,000 lines (code 380, tests 460, docs 160).
**Split:** past 1,000 lines, split off `export --lang` (step 6, with the
Playdate's `pdxinfo`) into a new ticket blocked by this one; `bake --lang`
and the start in its language stand alone.

## Implementation steps

1. Read 2349's result (`FirstLanguage`, `GameData::first_language`,
   `languages_offered`) and 2278's (a pack's `files/`); 2226's `Lang::chain`,
   `Lang::source_lang` and `LangCode::parse`; and 3004's `export`
   operation, its `Exporter` trait and `ExportCx::bake_pack`. Read
   `crates/cli/src/contract/bake.rs`, `crates/assets/src/pack.rs`, `pack/bake.rs` and `bundle.rs`.
2. Add `Bundle::without`, with its tests in
   `crates/assets/src/bundle.rs`.
3. Add `lang::folders_off_chain` in `crates/assets/src/lang.rs`.
4. Add `PackInfo::lang` and `lang_code`, the next
   `pack::VERSION` and `Bake::bake_for_language`. Update the snapshot
   of the binary form (`cargo insta review`) and the tests that build a
   `PackInfo` (`crates/assets/src/pack/tests.rs`).
5. Add `GameBake::with_languages`, then `--lang` in `contract/bake.rs`:
   `BakeInput`, `parse_args`, `usage`, `out_file`, `content_args`,
   `check_file`, `PackMade` and `text`. Add the `language` code with its
   row and page. Give the fake game of `contract/fake.rs` a languages' folder with packs `fr`, `ja`,
   `pt` and `pt-BR`, a `files/` copy in `ja`, and a `lang()` that loads
   them.
6. Add `--lang` to `export` as above.
7. Regenerate the schemas and add their line to `versions.json`.
8. Write the docs. Run the gates.

## Acceptance criteria

- [x] `Bundle::without(vec!["lang/fr".into()])` gives no
      `lang/fr/ui.ron` through `bytes`, `has`, `files_in` and
      `files_under`, in any layer; hiding `lang/pt` keeps
      `lang/pt-BR/ui.ron` (unit tests).
- [x] With packs `fr`, `pt` and `pt-BR`, `folders_off_chain` gives
      `["lang/fr"]` for `pt-BR`, `["lang/fr", "lang/pt-BR"]` for `pt`,
      and every pack's folder for the source (unit tests).
- [x] `shuyi bake --lang ja` on the fake game writes
      `target/shuyi/game-ja.shuyipak`. It holds the source's folder and
      `lang/ja/` with its `files/` copy, and nothing under `lang/fr/`,
      `lang/pt/` or `lang/pt-BR/`. Its answer lists those folders, and
      the pack's `Pack::info().lang` is `ja` (test in
      `contract/bake/tests.rs`).
- [x] `--lang JA` gives the same pack as `--lang ja`; `--lang 7` exits
      2 with `WRONG_ARGUMENTS`; `--lang de` gives the `language` code
      and names the game's languages; a game with no languages' folder
      gives `NOT_OFFERED` (tests).
- [x] `bake --lang ja --check` finds no difference in the pack `bake
      --lang ja` wrote, and refuses the one `bake --lang fr` wrote (unit
      test); `content_args` holds `--lang` (unit test).
- [x] A pack of the version before is refused with "bake it again", and
      the snapshot of the binary form holds the new index.
- [x] The `ja` pack's `Pack::info().content` equals
      `bundle.without(folders).fingerprint()` and differs from the full
      bundle's `fingerprint()`; a hidden file's bytes changed leave it
      the same (unit tests).
- [x] A `Ctx` whose game loads its `Lang` from the `ja` pack, and
      answers `first_language` from `PackInfo::lang_code`, starts in
      `ja`; `languages_offered` gives the source and `ja` only
      (integration test in `crates/ui/tests/it/`).
- [x] A release export's `ExportCx::bake_pack` with `lang` `ja`, on the
      fake game with a `packed` feature, writes the one-language pack and
      proves it; `ExportCx::base` ends in `-ja`, after the edition and the
      target; the report has `lang`. With no `packed` feature, or in a
      debug export, `--lang` is refused with the `language` code (unit
      tests).
- [x] The schemas have their line in `versions.json`, and
      `contract::VERSION` rose only for a break (`cargo xtask contract`
      passes).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Bundle::without` (each reader, the segment boundary, every
  layer); `folders_off_chain` along chains; `PackInfo::lang` written and
  read back; `bake --lang`'s arguments, refusals, default file and
  answer; the export's name per language, and its refusal.
- Integration: a one-language pack read back equals its sources
  (`Bake::check`); a game started from it is in its language and offers
  only what shipped.
- Snapshot: the pack's binary form at the new version.

## Completion notes

`shuyi bake --lang <tag>` and `shuyi export <target> --lang <tag>` make a
build in one language. The pack (version 36) records the tag, its layer
says it (`Layer::in_language`, `Bundle::language`), and a game on the short
path starts in it with no code of its own. The Playdate's `pdxinfo` names
the language in its `name` and `bundleID`; the SDK (3.1.2, *Inside
Playdate*) asks for reverse DNS notation and lists no other rule, which
`docs/targets/playdate.md` records.

Deviations:

- `bake` and `export` only gain fields, so `contract::VERSION` stays and
  `versions.json` has no new line (`docs/contract.md`, *The schemas*).
- A few input descriptions of `bake` and `export` are shorter, to keep the
  MCP tool list under its budget.
- The PR passes 1,000 counted lines: `export --lang` was finished and
  tested with `bake --lang`, so it stays here and no ticket takes it.
- `bake --check` refuses a pack of another language whether the check
  names a language or none.

Breaking: shuyi-assets: pack format: `pack::VERSION` is 36, so a pack baked before is refused; bake it again

```migration
since: 0.1.1
what: A pack is version 36 and records the language it was baked for, so a pack baked before is refused.
old: pack version 35
new: pack version 36
before: |
  (a .shuyipak file baked before this change)
after: |
  cargo shuyi bake
```

Behaviour: shuyi-ui: a game on the short path whose pack was baked for one language starts in it (`BasicData::first_language`)
Book: updated (`site/content/learn/book/saves-and-settings.md`).
Skills: updated (`shuyi-ship`).
Game: game#1049
Coordinated: no peers told (the conductor's instruction)
Follow-ups: none
