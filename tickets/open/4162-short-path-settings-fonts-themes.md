---
id: "4162"
title: "A game on the short path has its own settings, font table and color themes without rewriting how it starts"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: ["4161"]
nick_input: none
completed:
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

- [ ] A game on `BasicGame` adds a setting with a row in Options, and it is
      there at the next start. The change is the type, its default and the
      row.
- [ ] The template and the examples that use `()` compile unchanged.
- [ ] A second palette in the files shows in the Colors row, and picking it
      changes the frame.
- [ ] A broken font table or palette fails `cargo shuyi check` with its
      file and line. Under `--watch` it keeps the last good one.
- [ ] The book's section lists none of settings, fonts, themes and sounds.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: load and reload with each file present, missing and broken.
- Integration: the example headless over two starts on one storage.

## Progress

**Where it stands (handed over at a compaction, E2708).** The engine code
of steps 1 and 2 is written and type-checks; the new behaviour has no
tests of its own yet. Nothing of step 3 is started. No gate, clippy or
docs check has run.

Tests run on this code: `shuyi-ui`, `shuyi-platform`, `shuyi-app`,
`shuyi` and `snake` pass. `shuyi-cli`'s library tests had one failure of
1,811, `a_file_refused_in_play_fails_each_part_that_plays_to_it`
(`contract/verify/ship/tests.rs:280`), which passed when run alone
afterwards: cause not found, not known to be this change's or not. That
failure stopped `shuyi-cli`'s other test binaries, which have not run:
run `cargo test -p shuyi-cli --no-fail-fast` first.

Done:

- Settings: `P: GameSettings<Theme = ()> = ()` is the third parameter of
  `BasicData`, `BasicGame`, `BasicReload`, `BasicTools`, their aliases,
  `run_game`, `run_game_checked` and `run_dialogue_preview`.
- Scale: `BasicGame::data` fails when `P::DEFAULT_SCALE` isn't the
  engine's and `BasicGame::scale` is called too, naming both.
- Themes: each palette in `themes/` by its file's name, held to
  `palette.ron`'s colours; `Settings::named_theme`,
  `GameData::named_themes` and `named_theme`, `Ctx::refresh_palette`, and
  the ready-made row `OptionRow::theme` (labels `theme.<name>`,
  `theme.default`, else the bare name).
- Fonts: each proportional font under `fonts/`, its id its path without
  the extension.
- Reload of both folders, a new file in them included; a failed read
  keeps the last good one. Outcomes are named `THEMES_DIR`, `FONTS_DIR`.

Next, in order:

1. Tests of the above: load and reload with each folder present, missing
   and broken (`crates/ui/src/basic/tests.rs`), the scale said twice,
   `apply_theme` with a name picked, unknown and set back to none, the
   row's labels and picks, and `check` naming a broken theme's and font's
   file and line. CI's mutation testing wants one per new function.
2. The example, planned as Snake: `Prefs { dots: bool }` (floor dots
   drawn, skin only), an Options screen opened from the title, a theme
   file, and a `fonts/title` font made from its Terminus atlas (with a
   `THIRD_PARTY_ASSETS.md` row). Two starts on one storage; a pick
   changing the frame. Its text needs the options screen's keys (Hello,
   Grid's `files/en.ron` has them). Then its snapshots, `preview.png` and
   README's line count.
3. ADR-0284, reserved for this branch and already cited by the header of
   `crates/ui/src/basic.rs` and *Open questions* (its §2 themes, §3 the
   setting, §4 fonts): not written. It extends ADR-0036 §§4–5 and
   ADR-0268.
4. The book: *When a game outgrows the short path* in
   `games-and-screens.md` (its word cap in `tools/book-budget.ron` stays:
   cut words), `saves-and-settings.md`, and the `game_data` doc in
   `site/snippets/src/screens.rs`. `skills/shuyi-new-game/SKILL.md`'s
   long-form line, near its context cap. `docs/formats.md` if it applies.
5. Completion notes, archive, gates, pull request.

Learned:

- `run_game::<A, T>` with its types written out needs a third now
  (`crates/shuyi/src/lib.rs`'s test did): a `Breaking:` line. So do
  `Settings` literals without `..` (`named_theme`).
- A `Behaviour:` line: a short-path game that already has palettes in
  `themes/` or fonts in `fonts/` now has them read and checked. Search
  the game's repository first.
- A game's new font page picture needs a restart, like any new picture.
- Themes and fonts aren't baked: a bake doesn't see the bundle's names.

Shared files: the unmerged branch of 3811 changes the same three
`basic.rs` files (`BasicData::load_with`, a kept `formats` field that
reload reads); 2314, 4630 and 3254 change `settings.rs` or
`settings/saved.rs`; 3251, 3205, 2436 and 4132 `games-and-screens.md`;
4630, 2314, 2794 and 3387 `saves-and-settings.md`; 4627 `settings.rs`
(`Background`), `crates/app/src/lib.rs` and `saves-and-settings.md`.

Coordinated: 3613, 3784, 3852 and 4132 told before the first edit. 4132
adds one `PageHost` paragraph to `games-and-screens.md`; each writes its
own section and the second to land merges. 3784 changes the template's CI
files, which this ticket leaves alone. The items waiting on a merge were
not told, by the conductor's instruction; 2323, 3811 and 3848 have no
live worker. 4627 told us its files and was answered: each writes its own
part, the second to land merges.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*
