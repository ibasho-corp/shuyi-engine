---
id: "4162"
title: "A game on the short path has its own settings, font table and color themes without rewriting how it starts"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["4161"]
nick_input: none
completed: 2026-12-30
---

# 4162 — Settings, fonts and themes on the short path

## Context

Found by the audit of 2026-12-21. A new game starts on the short path
(ADR-0036): `BasicData` and `BasicGame` load its files and run it, and
the author writes only screens and rules. The first setting of its own
ends that. `BasicData` (`crates/ui/src/basic.rs`) fixes
`type Settings = ()`, and it gives no font table and no second palette.
`BasicGame` (`crates/platform/src/basic.rs`) has no builder for any of
them.

The book says so in *When a game outgrows the short path*
(`site/content/learn/book/games-and-screens.md`). Such a game writes its
own `GameData`, and calls `Ctx::new`, `Game::new` and `AppConfig` itself,
for one checkbox in its options. The section also lists "sounds", which
is wrong: `BasicData` reads `audio.ron`.

Blocked by 4161: without it, a short-path game with one setting would
have to save every engine setting by hand.

## Nick input

None.

## Open questions

- Q1 [technical] Where do more palettes live, and what names one? | default: `themes/<name>.ron` | settled by agent: ADR-0284, §2
- Q2 [technical] How is a theme picked by name saved, when `()`'s `Theme` is `()`? | default: a setting of the engine's, `Settings::named_theme` | settled by agent: ADR-0284, §3
- Q3 [technical] What is the font table, a list file or a folder? | default: every proportional font under `fonts/` | settled by agent: ADR-0284, §4
- Q4 [fact] Do 4163 and 2235 come first? | default: no | settled by doc: tickets/open/4163-short-path-languages.md

## Scope

**In:**
- **Settings.** `BasicData` and `BasicGame` take a settings type, `()` by
  default, so today's games compile as they are. `BasicReload` and
  `BasicTools` work with it, and the game's rows show in the Options
  screen.
- **Fonts.** A font table in the game's files, used when it is there.
- **Themes.** More palettes in the game's files, by name, when they are
  there. A ready-made Colors row for the Options screen lists them, and
  the pick is saved. Today a game with themes builds that row itself, as
  the toy does (`options.row.theme`).
- `cargo shuyi check` covers the new files: a wrong one is a problem with
  its file and line.
- One example uses all three on the short path, tested headless.
- The book's section drops these three and "sounds", and says how to add
  each.
- **Either order with 4163:** if 4163 is done, languages are already on
  the short path. If not, 4163 adds them, and the book's section keeps no
  line for them after it.
- **From 3240 (done):** `BasicGame::scale` stays the default of a game
  whose settings are `()` (its data answers `GameData::default_scale`
  with it), and a game with its own settings type says it there
  (`GameSettings::DEFAULT_SCALE`) or in the builder: both at once is an
  error that names them. This ticket adds that rule.
- **Either order with 2235:** if 2235 is done, its frames load beside these
  files in `BasicData`. If not, nothing to do.

**Out (do not do):**
- Languages: 4163.
- The window's scale: 3240 (done).
- Voices, and any other thing the book's section still sends to a
  `GameData` of the game's own.

**Estimated size:** about 750 lines (code 300, tests 300, docs 150).

**Split:** past 1,000 lines, settings land first and fonts and themes go in a second ticket.

## Implementation steps

1. The settings type through `BasicData`, `BasicGame`, `BasicReload` and
   `BasicTools`.
2. The font table and the palettes, read where `BasicData::load` reads the
   rest, and again on a reload.
3. `check`, the example, the book, and the `shuyi-new-game` skill.

## Acceptance criteria

- [x] A game on `BasicGame` adds a setting with a row in Options, and it is
      there at the next start. The change is the type, its default and the
      row.
- [x] The template and the examples that use `()` compile unchanged.
- [x] A second palette in the files shows in the Colors row, and picking it
      changes the frame.
- [x] A broken font table or palette fails `cargo shuyi check` with its
      file and line. Under `--watch` it keeps the last good one.
- [x] The book's section lists none of settings, fonts, themes and sounds.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: load and reload with each file present, missing and broken.
- Integration: the example headless over two starts on one storage.

## Completion notes

A game on the short path says its own settings as a type, and its color
themes and fonts are files, as ADR-0284 decides. Its start stays one call.

- `BasicData`, `BasicGame`, `BasicReload`, `BasicTools`, `run_game`,
  `run_game_checked` and `run_dialogue_preview` take a settings type,
  `()` until said. A scale said by both the settings and
  `BasicGame::scale` is an error of the game's files naming both.
- Each palette of `themes/` is a theme by its file's name. The pick is
  `Settings::named_theme`, and `OptionRow::theme` is the Colors row.
- Each proportional font under `fonts/` is in `ctx.game.fonts()`.
- Both folders reload under `--watch`, a file new in them included, and a
  broken one keeps the last good ones. `check` names a broken file and
  its line.
- Snake uses all three: an Options screen from its title (Up), a Paper
  theme, its floor's dots, and its title in a font of its own.

Tested by `crates/ui/src/basic/tests/folders.rs`, `platform`'s and
`cli`'s `basic` tests, and Snake's `tests/it/options.rs` (two starts on
one storage).

Notes:

- A `DEFAULT_SCALE` that repeats the engine's own can't be told from none,
  so with it `BasicGame::scale` holds and there is no error.
- Themes and fonts go into a release's pack as their text, not baked: a
  bake of the short path sees no file names (ADR-0284 §6).
- `shuyi-cli`'s `a_file_refused_in_play_fails_each_part_that_plays_to_it`
  failed once beside other tests, and passed alone and in a whole run
  after. It is 4743's (two tests sharing a scratch folder), not this
  change's.
- The estimate was 750 lines.

Size: 1,450 counted lines, one PR because the parts were finished and tested together: the settings, themes and fonts share the same signatures, the example uses all three, and a split would leave the first PR with no example

Breaking: shuyi-ui: Settings: a literal that names every field, with no `..`, names `named_theme` too

```migration
since: 0.1.1
what: The engine's settings hold the color theme picked by name.
old: Settings without named_theme
new: Settings with named_theme
before: |
  let Settings { text_speed, theme, game } = settings;
after: |
  let Settings { text_speed, theme, named_theme, game } = settings;
```

Breaking: shuyi-app, shuyi-platform, shuyi-cli, shuyi-ui: run_game, BasicGame, BasicData, BasicReload, BasicTools: code that writes out every type of `run_game` names a third, the settings (`()` for none)

```migration
since: 0.1.1
what: A short-path game's settings are a type of its own.
old: run_game::<A, T>
new: run_game::<A, T, P>
before: |
  let start = shuyi::app::run_game::<UiAction, Own>;
after: |
  let start = shuyi::app::run_game::<UiAction, Own, ()>;
find: ["run_game::<UiAction, Own>"]
```

Behaviour: shuyi-ui: a short-path game that has palettes in `themes/` or proportional fonts in `fonts/` has them read as it starts, and a broken one stops it and fails `check`

Searched the game's repository for `BasicData` and `BasicGame`: Visions of
Shuyi is on neither, so only the `Settings` line can touch it, where it
builds one whole.

Follow-ups: none

Coordinated: 3613, 3784, 3852 and 4132 told before the first edit (4132 adds a paragraph to `games-and-screens.md`; each its own part, the second to land merges)
Coordinated: 4627 (doc words in `BasicGame::background`; no shared piece)
Coordinated: 4628 (only `site/content/`; each its own part)
Coordinated: 4632 (`crates/app/src/lib.rs`: this ticket the signatures, 4632 the run loop; the second to land merges)
