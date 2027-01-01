# ADR-0284: A short-path game has a settings type, and its color themes and fonts are folders of its files

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 4162 (this), 4161, 3240, 4163
- **Extends:** ADR-0036 §4 (`BasicData` takes a settings type, and reads
  `themes/` and `fonts/`); ADR-0036 §5 (so does `BasicGame`); ADR-0268 §1
  (`named_theme`, a new setting of the engine's); ADR-0178 (a font table
  read from a folder)
- **Governs:** `crates/ui/src/basic.rs`, `crates/platform/src/basic.rs`,
  `crates/cli/src/basic.rs`, `crates/ui/src/screens/options.rs`

## Context

A game on the short path (ADR-0036) writes screens and rules, and nothing
of how it starts. `BasicData` fixed `Settings = ()`, and had one palette
and no font table. One checkbox in the options meant a `GameData`, a
`Ctx`, a `Game` and an `AppConfig` written by hand.

`GameSettings::Theme` is an enum of the game's code, so a theme needs Rust
as well as a palette. `()`'s has one value, so it can't hold a pick.

## Decision

1. **The settings are a type.** `BasicData`, `BasicGame`, `BasicReload`
   and `BasicTools` take `P: GameSettings<Theme = ()> = ()` as their last
   parameter. `Theme = ()` is asked for since the themes are files (§2): a
   game with an enum of themes writes its own `GameData`. Its settings'
   `DEFAULT_SCALE` and `BACKGROUND` hold. A `DEFAULT_SCALE` other than the
   engine's and a `BasicGame::scale` are an error of the game's files that
   names both.
2. **A theme is a palette in `themes/`,** named by its file's name:
   `themes/night.ron` is `night`. Only the folder itself is read. Each has
   exactly the colours `palette.ron` names (`palette::theme_problems`),
   and `palette.ron` is the first theme, `default` to the player.
3. **The pick is a setting of the engine's,** `Settings::named_theme:
   Option<String>`, written only once picked. `GameData::named_themes` and
   `named_theme` give the themes, with defaults of none, so a long-form
   game may have them too. It goes before `Settings::theme`. A name the
   game no longer has stays saved, and draws the palette `Settings::theme`
   gives (`GameData::theme_def`), else the first one, which is always the
   short path's.
   `OptionRow::theme()` is the Colors row. It shows the text
   `theme.<name>`, or the bare name.
4. **A font is a file anywhere under `fonts/`** that a proportional font's
   format claims. Its id is its path without the extension
   (`fonts/title`), as every asset id is. Two files of one id are an
   error. The pages are found beside it, in the image table.
5. **Both folders are optional and reload.** A file new in a folder is
   read too, and a palette that changed checks the themes again. A failed
   read keeps the last good folder whole. A font's new page picture needs
   a restart, as any new picture does.
6. **Neither is baked.** A pack holds their text: `BasicData::bake` lists
   paths without seeing the bundle.

## Consequences

- A setting on the short path is its type, its default and its row; a
  theme or a font is a file, with no Rust.
- Code that writes out every type of `run_game::<A, T>` names a third.
- A short-path game that already kept palettes in `themes/` or fonts in
  `fonts/` for its own use has them read and checked now.
- A theme can't leave a colour out to keep the first palette's.

## Alternatives considered

- **A list file of themes or fonts:** a second place to name each file,
  and a file left off it would be silently unused.
- **`Theme` as a string type of the short path's:** `Theme` must be
  `Copy` and enumerable by the game's code, which a name from a file is
  not.
- **The pick saved in the game's own settings:** every game would write
  the field and the row again, which is what the ticket removes.
- **`BasicGame::settings::<P>()`, a builder:** the first screen's type
  already names the settings, so the type must be known when the game is
  made.
