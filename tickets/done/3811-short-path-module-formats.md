---
id: "3811"
title: "A game on the short path adds its modules' formats and import settings, which its data, bake and check read with"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 3811 — A game on the short path adds its modules' formats and import settings

## Context

Found by 3518's outside module (`tools/outside-module/`). A module's
`[package.metadata.shuyi]` names "the function a game's `formats()`
calls to add the module's formats" (`formats`, ADR-0041 §2;
`shuyi_probe::formats` registers a format and a section of import
settings). A game on the short path (ADR-0036) has no `formats()` to
call it from:

- `BasicData::formats()` (`crates/ui/src/basic.rs`) is a fixed list;
- `BasicTools::bake` (`crates/cli/src/basic.rs`) hands the bake
  `BasicData::<A, T>::formats()`, and `Bake::bake` runs
  `formats.check_import_settings(bundle)` over every `.meta` file
  (`crates/assets/src/pack/bake.rs`), so a file of the module's section
  (the probe game's `greeting.probe.meta`, `(shout: (shout: true))`) is
  "a section no one registered", and a release export of the game
  fails.

The probe game reads its own part with a `Formats` of its own in its
`Own` function, which works at run time and leaves the bake to fail.

Not a break: a method is added; a game that doesn't call it sees nothing
change.

This is the one place a short-path game says which formats it reads. Two
other tickets need the same answer: `import` (2558) and the drawing of a
picture (3808). They read it from here, or a game would register a format
once for each and find the missed one only when that path fails.

**A game's own files that name pictures.** `own` gets only the `Bundle`
(`crates/ui/src/basic.rs:67`), not the `ImageTable` the load builds just
before it. It can build one itself: `ImageTable::load` and `load_with` are
public (`crates/assets/src/image.rs`), and an `ImageId` is the picture's
path. So a skin file with a wrong picture name can fail in `own`, where
`check` and `run --watch` see it, at the cost of reading the sizes twice.
Nothing says so today, and a game that reads such files at its first draw
instead gets neither.

Amended 2026-12-22 (audit): one place builds a game's formats for its data,
bake, `import` and pictures, `Own<T>` keeps its signature, and its docs
show how `own` checks a file that names pictures.

## Nick input

`None.`

## Scope

**In:**
- `BasicGame::formats(add: fn(&mut Formats) -> Result<(), RegisterError>)`,
  none unless said. The game keeps `add`, and hands it to whoever asks.
- **One place builds the set:** a second method of `BasicGame` (its name
  is this ticket's to choose) gives `BasicData::formats()` with `add` run
  on top. An error `add` gives is a problem of the load and of the bake,
  never dropped. Every place that makes a short-path game's formats today
  uses it: `BasicGame::data`, `BasicTools::bake`, and
  `BasicTools::one_bit_skin` (`crates/cli/src/basic.rs`), which reads the
  palette and the pattern map.
- `BasicData::load`, `reload` and `formats` are public and keep their
  signatures. A second constructor takes the built `Formats`, and the data
  keeps them for `reload`; `BasicGame::data` calls that one.
- `Own<T>` keeps its signature. A game's own function that reads a file
  of the module asks the game for the set (`crate::game()` in the
  template). If `own` is to be handed the set instead, prefer a way that
  breaks nothing: a second constructor whose own reader takes
  `(&Formats, &Bundle)`, beside today's `Own<T>`.
- **Pictures in a game's own part.** The doc of `Own` says that a file
  naming a picture is resolved by building an `ImageTable` in `own`, and
  shows it. A test does the same with an icon file.
- The probe game calls `BasicGame::formats(shuyi_probe::formats)`, and
  its test bakes its files with `BasicTools` (`shuyi-cli` as a
  dev-dependency) without an error.

- **From 2558 (done):** `BasicTools::importers` builds the short path's
  importers, then runs `with_importers`' function: run the function given
  to `BasicGame::formats` on the importers' `formats` between the two, so
  a format registered there isn't registered again.
- **Either order with 3808:** if 3808 is done, `basic_config`
  (`crates/app/src/lib.rs`) gives `AppConfig` the game's formats, and
  `BasicTools::picture` paints with them; if not, 3808 does both when it
  lands.

**Out (do not do):**
- Baking a game's or a module's own kinds into the pack
  (`BasicGame::bakes`), and registering their `Packed<K>` in the set: 3849
  does it, on top of this ticket's formats.
- `shuyi add` writing the call into a game: 2526.
- **Either order with 2571:** if 2571 is done, its check reads the
  formats this adds; if not, nothing to do here (2571 reads the
  `GameBake`'s formats, which this fills).

## Implementation steps

1. Add the two methods and the data's second constructor, and use the
   set in every place the scope names.
2. Tests in `crates/platform/src/basic/tests.rs` and
   `crates/cli/src/basic/tests.rs`: a game with a module's format and
   section loads and bakes; without the call the bake names the section.
3. The probe game.

## Acceptance criteria

- [x] A short-path game that adds a module's formats bakes a `.meta`
      file of the module's section without an error (test).
- [x] Without the call, the bake's error names the section (test).
- [x] A toy picture format registered once, with `BasicGame::formats`,
      loads into the game's `images`, bakes, and passes `check --baked`
      (test).
- [x] A game's `own` that builds an `ImageTable` refuses an icon file
      naming a missing picture, with the file and line, and an edit of the
      icon file reloads the own part (test).
- [x] The public API check finds no break.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two bake cases; the data's load and reload with the module's
  format; an `add` that fails.
- Integration: the probe game's bake.

## Completion notes

- `BasicGame::formats(add)` keeps `add`; `BasicGame::format_set()` is the
  one place that builds the set (`BasicData::formats()` with `add` run on
  top), and `BasicGame::added_formats()` hands `add` itself to a caller
  that starts from other formats. An error `add` gives is a
  `ContentError` of the files' layer, naming `BasicGame::formats`.
- `BasicData::load_with(bundle, console, own, formats)` is the second
  constructor; the data keeps the set and `reload` reads with it.
  `Own<T>` is unchanged, and its doc shows the check of a file that names
  pictures.
- `BasicTools::bake` and the one-bit skin read with `format_set()`.
- The probe game calls `.formats(shuyi_probe::formats)`, reads its own
  part with `format_set()` and bakes with `BasicTools` in its test.
  `docs/modules.md` says a short-path game adds a module's formats.
- 2558 landed first: `BasicTools::importers` runs `added_formats()` on the
  importers' `formats` after the short path's and before `with_importers`'
  function (test). An error of `add` isn't said there, where nothing can
  carry it: the load and the bake say it.
- 3808 and 2571 were not on `main`: their clauses that named this ticket
  now say what each does.
- The book's line is inside a sentence of *A format of your own*, with a
  few words cut beside it: the page's cap is 4,400.

For whoever merges second:

- 4162: `BasicGame` and `BasicData` gain the settings parameter `P`, so
  `format_set` calls `BasicData::<A, T, P>::formats()`; the body of
  `load` is in `load_with`, so its themes and fonts are read there with
  the caller's `formats`; `reload` reads them with `&self.formats.0`; in
  `BasicGame::data` its scale check stays before `format_set`.
- 4163: its `load_in` body goes into `load_with`, which keeps `formats`
  and takes its `source` as a separate argument.

Skills: none, no schema, template, format or problem code changed.

Follow-ups: none

Coordinated: the course was told before the first edit; 4163
(af394eb28b79874d7) agreed this ticket owns `load_with`, the kept
`formats` and `format_set()`. 2247 shares the book's page: whoever lands
second keeps both texts under the page's cap.
