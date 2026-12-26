---
id: "4162"
title: "A game on the short path has its own settings, font table and color themes without rewriting how it starts"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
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

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*
