---
id: "3902"
title: "Before the first release, shuyi-assets' growable types are under ADR-0039: its `open` types moved or argued"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3556"]
nick_input: none
completed: 2026-12-05
---

# 3902 — Before the first release, shuyi-assets' growable types are under ADR-0039: its `open` types moved or argued

## Context

3556 (done) did ADR-0195's first part: the constructor check reads
`Result<Self, _>`, `Option<Self>` and `private` types, the deprecated
aliases are gone, and the errors, outputs, events and problems and the
contract's answers moved under ADR-0039. It split the rest one crate a
ticket, as its **Split** said, at 1,500 counted lines: this ticket is
`shuyi-assets`'.

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
(amending ADR-0039's *When*): before a crate's first release, every
exhaustive public struct and enum is either **moved** under ADR-0039
(`#[non_exhaustive]` and a constructor that takes no two neighbouring
numbers, ADR-0151; or private fields with `#[must_use]` setters, kind 8)
or **argued** (`plain`, `closed` or `private` in `tools/exhaustive.ron`,
with a `//` comment above its line saying why it can't grow, in words a
reader can check). Nick's decision of 2026-11-14 (*no run of breaking
versions after the MVP*, quoted in 2005's Context) is why: each type
that ships exhaustive and grows later is a major version.

**The open types**, as `tools/exhaustive.ron` lists them under `open`
when 3556 merged: 59 paths, 53 names:

`Action`, `Baked`, `Base`, `ChoiceOption`, `ChordDef`, `CornersAt`,
`CrankDef`, `Credit`, `CreditEntry`, `CreditGroup`, `CreditRef`,
`Credits`, `DecodeCx`, `Entry`, `GridMap`, `KeyGroup`, `LangFile`,
`Layer`, `LayerDef`, `Legend`, `Lighting`, `Limits`, `Line`,
`LineEntry`, `LineKind`, `Lines`, `LoadFile`, `Method`, `MusicLine`,
`MusicTrack`, `Names`, `Orphan`, `PackFile`, `PackSources`,
`PaletteDef`, `Parsed`, `ParsedScene`, `PartLines`, `PatternMapDef`,
`Places`, `RepeatDef`, `Rule`, `Scene`, `SidesAt`, `SourceText`,
`TextBoxAt`, `TileLayer`, `Tip`, `TipLimits`, `TipRules`, `TipTable`,
`VoiceClip`, `VoiceManifest`.

Read the list again from the file when you start: a PR that grew a type
in between moved it already.

**What the game builds** (3556's coordination and search, 2026-12-03):
`LayerDef` in its `crates/content/src/tileset.rs` (a field type,
`Vec<LayerDef>`), and many of the file types (`PaletteDef`,
`VoiceManifest`, `Credits`) are read from its files, which a move
doesn't change (ADR-0039 kind 5: a new field is `#[serde(default)]`).
`ImageRect`, `Picture` and `Borders` are `plain` already (kind 1) and
stay: the game builds all three by literal.

## Nick input

None. Nick decided on 2026-11-14 that a release brings no run of
breaking versions; how the types meet it is technical.

## Scope

**In:**

- Every `open` type of `shuyi-assets`, at each of its paths, moved or argued
  (ADR-0195), the errors and the answers first if any are left.
- Each constructor added follows ADR-0151, and each name is US-spelled
  (ADR-0170, `cargo xtask api-text --check`).
- The book's chapter on public types and `skills/`' text on building
  engine types, where they show a type built by literal that now has a
  constructor (the `document` skill).

**Out (do not do):**

- The engine's own `_` arms beyond what the build needs: 2097.
- Splitting `shuyi-cli` into a contract crate: 3517.
- Traits (ADR-0039 kind 7) and struct-like enum variants (kind 6's last
  sentence).
- Pruning duplicate re-export paths: each path is moved or argued as it
  is.

**Estimated size:** about 1,600 lines (code 750, tests 450, data 200, docs 200), counted from the steps and doubled.

**Split:** past 1,500 lines, finish the module in progress and open the PR; split the modules not yet done into a new ticket, `blocked_by` this one, milestone MVP, added to 2005's `blocked_by`.

## Implementation steps

1. For each name, at each of its paths: grep `tickets/open`
   (`grep -rnw '<Name>' tickets/open`): a ticket that adds a field or a
   variant now adds it to a `#[non_exhaustive]` type, and needs no change.
2. Decide moved or argued, by ADR-0039's kinds: a view, a config, an
   input, a report or a kind of thing grows; a value whose fields are its
   whole meaning, or a closed set, may be argued. Argue a type only with a
   reason a reader can check.
3. A moved type: `#[non_exhaustive]`, and a constructor when another crate,
   a template, an example, a snippet, a skill or a game builds it (ADR-0039
   kinds 2 to 4; ADR-0151 for its arguments, which `cargo xtask api`
   checks against `tools/constructors.ron`). Fix each literal and each
   exhaustive match in other crates, `templates/`, `examples/`,
   `site/snippets` and `skills/`, adding only the `_` arms the build needs
   (2097 checks the engine's own arms after the MVP).
4. Take each moved path out of the crate's `open` list, and move each
   argued one to its kind with its comment. At the end the crate's
   `open` list is gone.
5. Write a `Breaking:` line and a `migration` block for every break of
   the public API a moved type makes, whether or not the game uses it
   today (one line per crate where one sentence covers them, as
   `tickets/README.md` allows). Then search the game at the pin the PR
   sees (`gh search code --repo ibasho-corp/visions-of-shuyi '<Name>'`,
   or a checkout's `git grep` at `origin/main`): each literal, each
   struct pattern without `..` (in a `let`, or an arm of a match that has
   a `_` arm too), and each match of a moved enum without a `_` arm, it
   writes is a `find` of its block. Code that still compiles after the
   move (a value built by a function, a pattern with `..`) is none.

## Acceptance criteria

- [x] `shuyi-assets` has no `open` list in `tools/exhaustive.ron`.
- [x] Each type that left `open` for `plain`, `closed` or `private` has a
      `//` comment above its line saying why.
- [x] Each moved type a game builds has a unit test building it through
      its constructor (so its mutants die).
- [x] Completion notes: a `Breaking:` line with a `migration` block for
      each break a moved type makes, the game's literals and matches as
      its `find`s.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one test per moved type that a game builds, building it through
  its constructor.
- Integration: `crates/ui/tests/it/growing_types.rs` (or the crate's own
  `tests/`) gains a case for a moved enum a game matches, with its `_`
  arm.

## Completion notes

**What was done.**

- **All 53 names moved, at 55 types** (two `Layer`s, two `Lines`), each
  at every path `tools/exhaustive.ron` listed (59): each is
  `#[non_exhaustive]` (ADR-0039 kinds 2 to 6). None was argued: each is a
  file as written (`PaletteDef`, `LayerDef`, `VoiceManifest`, the keymap's
  settings), an input (`DecodeCx`, `LangFile`, `PackSources`, `TipRules`),
  a report or a view (`Baked`, `Orphan`, `TextBoxAt`) or a set that may
  gain a member (`CreditGroup`, `MusicLine`, `LineKind`, `onebit::Rule`),
  and each grows when the engine learns more of it. `shuyi-assets` has no
  `open` list.
- **Constructors, for what the game, the workspace or a test builds** (the
  game's search below), each with a test in
  `crates/assets/tests/it/growing_types.rs` that builds it from outside the
  crate and reads back every field: `Lighting::new`, `PaletteDef::new`,
  `PatternMapDef::new`, `Names::new`, `Credits::new`, `CreditEntry::new`,
  `credits::Places::new`, `lang::LangFile::new`,
  `lang::PackSources::new` with `with_data` and `with_dialogue`,
  `dialogue::Scene::new`, `dialogue::ChoiceOption::new` with `with_line`,
  `dialogue::Lines::new`, `dialogue::PartLines::new`,
  `grid_map::GridMap::new` with `with_legend` and `with_look`,
  `tileset::TileLayer::new` with `with_sides`, `tip::TipLimits::new` with
  `with_title_chars` and `with_how_lines`, `tip::TipRules::new`,
  `tip::TipTable::new`, `voice::VoiceClip::new`, `voice::VoiceManifest::new`,
  `keymap::ChordDef::new`, `keymap::CrankDef::new`, `keymap::RepeatDef::DEFAULT`
  with `with_delay_ms` and `with_interval_ms`, `bitmap::convert::Method`'s
  `with_curve`, `with_stretch`, `with_levels` and `with_lines`, and
  `bitmap::convert::Lines::darker_by` with `with_dark`.
- **ADR-0151:** `RepeatDef`'s two times and `convert::Lines`' two
  brightnesses could be swapped, so each starts from a constant or a
  named constructor and takes the other through a `with_` method, as
  `StickDef` does. `TipLimits::new(line_chars, text_lines)` is a width
  then a height, as `DialogueLimits::new`, and is listed in
  `tools/constructors.ron`. `PackSources::new(info, ui)` takes two
  `(path, text)` pairs, whose paths read apart at the call site as two
  strings do (`xx/lang.ron`, `xx/ui.ron`).
- **The workspace:** `shuyi-ui` (its toy, its input state, the sprite
  skin's ground and its tests), `shuyi-cli` (the private files' credits and
  its tests) and `shuyi-playdate`'s tests build through the constructors;
  the ground's match of `tileset::Layer` gained the `_` arm the build
  needed, and the input state's `RepeatDef` pattern a `..`. No template,
  example, snippet, skill or eval builds or matches a moved type: `cargo
  check --workspace --all-targets` passes, and a grep of `templates/`,
  `skills/`, `site/` and `evals/` found no literal.
- **`crates/assets/tests/it/growing_types.rs`** also matches
  `CreditGroup`, `Option<MusicLine>` and `tileset::Layer` with a `_` arm,
  as the game's credits screen, dialogue screen, story preview and
  tileset do.
- **The game's search** (step 5): `git grep` of the game's `origin/main`
  at `f22288e8` (2026-12-05). It builds `Scene`, `ChoiceOption`, `Names`,
  `Lighting`, `PaletteDef`, `CreditEntry`, `Credits`, `Places`,
  `LangFile`, `PackSources`, `dialogue::{Lines, PartLines}`, `GridMap`,
  `VoiceClip`, `TipLimits`, `TipRules`, `TipTable`, `ChordDef`,
  `CrankDef`, `RepeatDef`, `convert::{Lines, Method}` and `bundle::Layer`
  (by update from another layer) by literal, and matches `CreditGroup`
  (`crates/ui/src/screens/credits.rs`), `Option<MusicLine>`
  (`crates/ui/src/screens/dialogue.rs`, `crates/ui/src/story_preview.rs`)
  and `tileset::Layer` (`crates/content/src/tileset.rs`) with no `_` arm.
  Its `KeyGroup` and `Action` are its own, not the sample's. It reads
  `LayerDef`, `VoiceManifest` and `Credits` from files, which a move
  doesn't change.

**Deviations.** None from the steps. The ticket's `## Nick input` stays
none: no product question came up.

Book: none, no chapter of the book builds or matches a moved `shuyi-assets` type (searched `site/content/learn` and `site/snippets`).

Formats: none, the formats and the registry only gained `#[non_exhaustive]` on `MusicTrack`, `DecodeCx` and `Limits`: what each format reads, and how a format is registered, are unchanged.

Playdate: none, only a test of the Playdate backend's crank changed, to build its `CrankDef` with `CrankDef::new`: the backend and its page are unchanged.

Skills: none, no schema, template, format or problem code changed, and no skill builds a moved type by literal (searched `skills/`; `shuyi-balance-bots`' knob clones a `GridMap` and assigns its features, which still compiles).

Breaking: shuyi-assets: the file types, inputs, reports and views left exhaustive are `#[non_exhaustive]`: `audio::{Credit, CreditRef, MusicTrack}`, `bitmap::convert::{Lines, Method}`, `bundle::{Layer, LoadFile}`, `credits::{CreditEntry, CreditGroup, Credits, Places}`, `dialogue::{ChoiceOption, Line, Lines, MusicLine, Parsed, ParsedScene, PartLines, Scene, TextBoxAt}`, `format::{DecodeCx, Limits}`, `grid_map::{GridMap, Legend}`, `keymap::{ChordDef, CrankDef, RepeatDef}`, `keymap::sample::{Action, KeyGroup}`, `lang::{Entry, LangFile, LineEntry, LineKind, Orphan, PackSources, SourceText}`, `lighting::Lighting`, `names::Names`, `onebit::{Base, PatternMapDef, Rule}`, `pack::{Baked, PackFile}`, `palette::PaletteDef`, `tileset::{CornersAt, Layer, LayerDef, SidesAt, TileLayer}`, `tip::{Tip, TipLimits, TipRules, TipTable}` and `voice::{VoiceClip, VoiceManifest}`: a game builds them through their constructors and `with_` methods, or copies one and assigns its fields, and matches the enums with a `_` arm.

```migration
since: 0.1.0
what: A dialogue scene and a reply are built with Scene::new and ChoiceOption::new; a reply's id is given with with_line.
old: "Scene { id, steps } and ChoiceOption { tone, text, line, steps }"
new: Scene::new(id, steps) and ChoiceOption::new(tone, text, steps).with_line(line)
before: |
  let reply = |text: &str, line: &str| ChoiceOption {
      tone: "plain".into(),
      text: text.into(),
      line: LineId::new(line),
      steps: vec![],
  };
  let scene = Scene {
      id: "t".into(),
      steps,
  };
after: |
  let reply = |text: &str, line: &str| {
      ChoiceOption::new("plain", text, vec![]).with_line(LineId::new(line))
  };
  let scene = Scene::new("t", steps);
find: ["ChoiceOption {", "Scene {"]
```

```migration
since: 0.1.0
what: A names table, the credits and a credit are built through their constructors.
old: "Names { names }, Credits { entries } and CreditEntry { group, title, author, license, source }"
new: Names::new(names), Credits::new(entries) and CreditEntry::new(group, title, author, license, source)
before: |
  let names = Names {
      names: pairs.iter().map(|&(id, name)| (id.to_owned(), name.to_owned())).collect(),
  };
  c.game.content.credits = Credits { entries };
  let entry = CreditEntry {
      group,
      title: title.into(),
      author: "Ann".into(),
      license: "CC0-1.0".into(),
      source: format!("https://example.org/{title}"),
  };
after: |
  let names = Names::new(
      pairs.iter().map(|&(id, name)| (id.to_owned(), name.to_owned())).collect(),
  );
  c.game.content.credits = Credits::new(entries);
  let entry = CreditEntry::new(group, title, "Ann", "CC0-1.0", format!("https://example.org/{title}"));
find: ["Names {", "Credits { entries }", "CreditEntry {"]
```

```migration
since: 0.1.0
what: The lights, a palette and a pattern map are built from their maps with new.
old: "Lighting { lights }, PaletteDef { colors } and PatternMapDef { roles, ..PatternMapDef::default() }"
new: Lighting::new(lights), PaletteDef::new(colors) and PatternMapDef::new(roles)
before: |
  let lights = Lighting {
      lights: [("noon".to_owned(), Light::PLAIN)].into(),
  };
  let palette = PaletteDef {
      colors: pairs.iter().map(|&(n, c)| (n.to_owned(), c)).collect(),
  };
after: |
  let lights = Lighting::new([("noon".to_owned(), Light::PLAIN)].into());
  let palette = PaletteDef::new(pairs.iter().map(|&(n, c)| (n.to_owned(), c)).collect());
find: ["Lighting {", "PaletteDef {"]
```

```migration
since: 0.1.0
what: The keymap's chord window and crank notch are built with new, and the key repeat from RepeatDef::DEFAULT with its with_ methods.
old: "ChordDef { window_ms }, CrankDef { notch_degrees } and RepeatDef { delay_ms, interval_ms }"
new: ChordDef::new(u32), CrankDef::new(u16) and RepeatDef::DEFAULT.with_delay_ms(u32).with_interval_ms(u32)
before: |
  assert_eq!(k.crank, CrankDef { notch_degrees: 30 });
  assert_eq!(k.chord, ChordDef { window_ms: 80 });
  assert_eq!(
      k.repeat,
      RepeatDef {
          delay_ms: 300,
          interval_ms: 55
      }
  );
after: |
  assert_eq!(k.crank, CrankDef::new(30));
  assert_eq!(k.chord, ChordDef::new(80));
  assert_eq!(k.repeat, RepeatDef::DEFAULT.with_delay_ms(300).with_interval_ms(55));
find: ["CrankDef { notch_degrees", "ChordDef { window_ms", "RepeatDef {"]
```

```migration
since: 0.1.0
what: A tip box is built with TipLimits::new(line_chars, text_lines) and its with_ methods, the tips' rules with TipRules::new, and a tip table with TipTable::new.
old: "TipLimits { text_lines, line_chars, title_chars, how_lines }, TipRules { limits, widths, placeholder, face_problem, default_face } and TipTable { tips }"
new: TipLimits::new(usize, usize).with_title_chars(usize).with_how_lines(usize), TipRules::new(limits, widths, placeholder, face_problem, default_face) and TipTable::new(tips)
before: |
  pub const LIMITS: TipLimits = TipLimits {
      text_lines: MAX_TEXT_LINES,
      line_chars: MAX_LINE_CHARS,
      title_chars: MAX_TITLE_CHARS,
      how_lines: MAX_HOW_LINES,
  };
  let rules = TipRules {
      limits: LIMITS,
      placeholder: &placeholder,
      face_problem: &face_problem,
      default_face: DEFAULT_FACE,
      widths: &crate::font::widths(),
  };
  let mut game = TipTable {
      tips: vec![tip("own_start", TipTrigger::FirstBattleStart)],
  };
after: |
  pub const LIMITS: TipLimits = TipLimits::new(MAX_LINE_CHARS, MAX_TEXT_LINES)
      .with_title_chars(MAX_TITLE_CHARS)
      .with_how_lines(MAX_HOW_LINES);
  let rules = TipRules::new(
      LIMITS,
      &crate::font::widths(),
      &placeholder,
      &face_problem,
      DEFAULT_FACE,
  );
  let mut game = TipTable::new(vec![tip("own_start", TipTrigger::FirstBattleStart)]);
find: ["TipLimits {", "TipRules {", "TipTable {"]
```

```migration
since: 0.1.0
what: The files a loader reads are built through their constructors (a credits file's places, a languages' file, and a pack's sources with with_data and with_dialogue).
old: "Places { audio_manifest, private_root }, LangFile { path, source } and PackSources { info, ui, data, dialogue }"
new: Places::new(&str, &str), LangFile::new(&str, Option<&str>) and PackSources::new(info, ui).with_data(data).with_dialogue(dialogue)
before: |
  let places = Places {
      audio_manifest: &audio_manifest,
      private_root: bundle::PRIVATE_DISPLAY_ROOT,
  };
  let files = files.map(|(path, source)| LangFile {
      path,
      source: Some(source),
  });
  let sources = PackSources {
      info: ("xx/lang.ron", INFO),
      ui: ("xx/ui.ron", "[]"),
      data: Some(("xx/data.ron", data_ron)),
      dialogue: dialogue.to_vec(),
  };
after: |
  let places = Places::new(&audio_manifest, bundle::PRIVATE_DISPLAY_ROOT);
  let files = files.map(|(path, source)| LangFile::new(path, Some(source)));
  let sources = PackSources::new(("xx/lang.ron", INFO), ("xx/ui.ron", "[]"))
      .with_data(("xx/data.ron", data_ron))
      .with_dialogue(dialogue.to_vec());
find: ["Places {", "LangFile {", "PackSources {"]
```

```migration
since: 0.1.0
what: A grid map is built with GridMap::new(name, tiles, features), its legend and look given with with_legend and with_look.
old: "GridMap { name, tiles, features, legend, look }"
new: GridMap::new(name, tiles, features).with_legend(legend).with_look(look)
before: |
  grid_map::print(&GridMap {
      name: map.name.clone(),
      tiles: map.tiles.clone(),
      features,
      legend: legend.clone(),
      look: look.clone(),
  })
after: |
  grid_map::print(
      &GridMap::new(map.name.clone(), map.tiles.clone(), features)
          .with_legend(legend.clone())
          .with_look(look.clone()),
  )
find: ["GridMap {"]
```

```migration
since: 0.1.0
what: A voice clip is built with VoiceClip::new, and a manifest with VoiceManifest::new.
old: "VoiceClip { line, variant, spoken, direction, voice, made_by }"
new: VoiceClip::new(line, variant, spoken, direction, voice, made_by)
before: |
  let clip = VoiceClip {
      line: LineId::new(c.line),
      variant: c.variant,
      spoken: c.spoken,
      direction: c.direction,
      voice: c.voice,
      made_by: c.made_by,
  };
after: |
  let clip = VoiceClip::new(
      LineId::new(c.line),
      c.variant,
      c.spoken,
      c.direction,
      c.voice,
      c.made_by,
  );
find: ["VoiceClip {"]
```

```migration
since: 0.1.0
what: Where a scene's steps are is built with dialogue::Lines::new and PartLines::new.
old: "PartLines { line, lines: Lines { steps, blocks } }"
new: PartLines::new(line, Lines::new(steps, blocks))
before: |
  PartLines {
      line,
      lines: Lines {
          steps: steps.to_vec(),
          blocks: vec![],
      },
  }
after: |
  PartLines::new(line, Lines::new(steps.to_vec(), vec![]))
find: ["PartLines {", "lines: Lines {"]
```

```migration
since: 0.1.0
what: A one-bit picture method is built from Method::BAYER or another method with its const with_ methods, and its dark lines with convert::Lines::darker_by and with_dark.
old: "Method { curve, lines: Some(LINES), ..STYLE_A } and Lines { contrast, dark }"
new: STYLE_A.with_curve(f32).with_lines(Lines) and Lines::darker_by(f32).with_dark(f32)
before: |
  const LINES: Lines = Lines {
      contrast: 0.3,
      dark: 0.15,
  };
  pub const STYLE_A_LINES: Method = Method {
      curve: LIGHTER,
      lines: Some(LINES),
      ..STYLE_A
  };
  pub const STYLE_F_LINES: Method = Method {
      levels: 5,
      ..STYLE_A_LINES
  };
  pub const BATTLE_BACKDROP: Method = Method {
      stretch: 0.0,
      ..STYLE_A
  };
after: |
  const LINES: Lines = Lines::darker_by(0.3).with_dark(0.15);
  pub const STYLE_A_LINES: Method = STYLE_A.with_curve(LIGHTER).with_lines(LINES);
  pub const STYLE_F_LINES: Method = STYLE_A_LINES.with_levels(5);
  pub const BATTLE_BACKDROP: Method = STYLE_A.with_stretch(0.0);
find: ["Method {", "Lines {"]
```

```migration
since: 0.1.0
what: A bundle layer made from another is copied and its fields assigned, not built by update.
old: "Layer { private, test, ..*folder }"
new: "let mut layer = *folder; layer.private = ..; layer.test = ..;"
before: |
  Some(folder) => Layer {
      private: layer.private,
      test: layer.test,
      ..*folder
  },
after: |
  Some(folder) => {
      let mut from = *folder;
      from.private = layer.private;
      from.test = layer.test;
      from
  }
find: ["..*folder"]
```

```migration
since: 0.1.0
what: A match of a moved enum keeps a `_` arm (CreditGroup, MusicLine, tileset::Layer and the rest; the game's are in crates/ui/src/screens/credits.rs, crates/ui/src/screens/dialogue.rs, crates/ui/src/story_preview.rs and crates/content/src/tileset.rs), and a pattern of a moved struct ends in `..`.
old: "match group { CreditGroup::Music => .., .., CreditGroup::Software => .. }"
new: "match group { CreditGroup::Music => .., .., CreditGroup::Software => .., _ => .. }"
before: |
  match group {
      CreditGroup::Music => "credits.group.music",
      CreditGroup::SoundEffects => "credits.group.sound_effects",
      CreditGroup::Art => "credits.group.art",
      CreditGroup::Fonts => "credits.group.fonts",
      CreditGroup::Software => "credits.group.software",
  }
  match &music {
      Some(MusicLine::Cue(cue)) => ctx.audio.play_music(cue),
      Some(MusicLine::Stop) => ctx.audio.stop_music(),
      None => {}
  }
  match layer {
      Layer::Corners(_) => "corners",
      Layer::Tiles(_) => "tiles",
  }
  let RepeatDef { delay_ms, interval_ms } = keymap.repeat();
after: |
  match group {
      CreditGroup::Music => "credits.group.music",
      CreditGroup::SoundEffects => "credits.group.sound_effects",
      CreditGroup::Art => "credits.group.art",
      CreditGroup::Fonts => "credits.group.fonts",
      CreditGroup::Software => "credits.group.software",
      _ => "credits.group.other",
  }
  match &music {
      Some(MusicLine::Cue(cue)) => ctx.audio.play_music(cue),
      Some(MusicLine::Stop) => ctx.audio.stop_music(),
      Some(_) | None => {}
  }
  match layer {
      Layer::Corners(_) => "corners",
      Layer::Tiles(_) => "tiles",
      _ => "other",
  }
  let RepeatDef { delay_ms, interval_ms, .. } = keymap.repeat();
find: ["let RepeatDef { delay_ms, interval_ms } ="]
```

Coordinated: no peers (`cargo xtask tickets peers` listed none to tell)

Follow-ups: none
