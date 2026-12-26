---
id: "3442"
title: "One spelling of identifiers: the US names beside deprecated UK ones, and a spelling check in api-text"
type: feature
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3438"]
nick_input: none
completed: 2026-11-28
---

# 3442 — One spelling of identifiers: the US names beside deprecated UK ones, and a spelling check in api-text

## Context

Split off 3438 at its size valve: its steps 3–5 (the ADR for one
spelling, the renames and the spelling check) and the part of its step 6
that follows them. 3438 gave the domain preludes and `cargo xtask
check-imports` (ADR-0161); 3413 gave `cargo xtask api-text`
(`crates/xtask/src/api_text.rs`) and its `--check`. The blind-spot audit
of 2026-11-23 (*Agent experience*, candidate 68) found that an agent
writes US spellings from memory, and each UK name it misses costs a Rust
compile round.

**What is true today** (checked 2026-11-27):

- The public names mix spellings. `Color`, `EngineColor`, `ColorSet`
  and `Colors` are US. Eight names are UK: `print_centred`
  (`crates/ui/src/screens.rs:44`, `frame/draw.rs:403`),
  `print_centred_styled` (`screens.rs:53`), `centre_x` (`screens.rs:37`),
  `centre` (`crates/ui/src/cinematic.rs:192`, `debug/camera.rs:125`),
  `centred_on` (`crates/ui/src/grid/camera.rs:21`), and the variants
  `NarrationAlign::Centred` (`dialogue/text_box/glyph.rs:26`),
  `Scroll::Centred` (`widgets/list.rs:20`) and `Rule::SharedColour`
  (`crates/assets/src/onebit.rs:523`). The `centre` family is used about
  246 times in 64 files outside `tickets/`.
- `shuyi_platform::prelude` exports `print_centred`; 3438's
  `shuyi::prelude::text` exports `print_centred_styled`.
- The precedent for a rename: 2226 kept `Lang::english` one release as a
  `#[deprecated]` alias of `source_text`, with one `#[expect(deprecated)]`
  test per alias, and needed no `Breaking:` line.
- Its milestone is MVP, since a rename after the release is a
  deprecation games see. Nick put it in the MVP on 2026-11-28 (`docs/decisions.md`, 2026-11-28, *the first release's guards*), and 2005 waits for it.

**The game** (pin `50472bbc`, `gh search code --repo
Zafnok/visions-of-shuyi`): `print_centred` in 8 files
(`crates/ui/src/screens/*/glyph.rs`), `centre_x` in 8, `centred_on` in 6
(`map_view/place.rs`, `screens/battle/mod.rs`), `NarrationAlign` in
`screens/dialogue/glyph.rs`. The old names stay as deprecated aliases, so
the game builds; its PR that moves the pin renames its calls, as each
deprecation warning points at one.

## Nick input

None. The spelling of identifiers is a technical choice, recorded in an
ADR.

## Scope

**In:**

- **One spelling.** US spelling for identifiers, matching `Color` and
  Rust's own crates; prose keeps the house spelling. A new ADR records
  it (the `write-adr` skill). Each of the eight UK names gets its US name
  (`print_centered`, `print_centered_styled`, `center_x`, `center`,
  `centered_on`, `NarrationAlign::Centered`, `Scroll::Centered`,
  `Rule::SharedColor`); the old name stays one release as a
  `#[deprecated(note = "renamed …")]` alias, as 2226 did. A variant's
  alias is an associated `const` (the three enums derive `PartialEq` and
  `Eq`, so it still matches in a pattern). Nothing in `crates/`,
  `templates/`, `examples/`, `site/` or `skills/` calls an old name but
  one `#[expect(deprecated)]` test per alias. `shuyi_platform::prelude`
  exports `print_centered` beside the deprecated `print_centred`, and
  `shuyi::prelude::text` `print_centered_styled` beside
  `print_centred_styled`. `check_text.rs`'s list of text sinks keeps both
  names (`crates/cli/src/check_text.rs:842`).
- **The spelling check** in `cargo xtask api-text --check`: no public
  item's name holds a UK spelling of `api_text::UK_SPELLINGS` (`centre`,
  `centred`, `colour`, `behaviour`, `normalise`, `initialise`, `favour`,
  `licence`), unless it is `#[deprecated]` (the index, `rustdoc_index`,
  reads the deprecation).
- **Public types** (ADR-0039): no new type. The renamed variants keep
  `NarrationAlign`'s `#[non_exhaustive]`; `Scroll` and `Rule` stay as
  they are. `grey` (`lighting.rs:78`) is not renamed: it is a US
  spelling too, and the list leaves it out.

**Out (do not do):**

- Removing an old name: a later release, by its own ticket.
- Renaming anything for taste beyond the UK spellings, or changing the
  house prose style.
- The preludes and the import check: 3438 (done).

**Estimated size:** about 900 lines (code 250, tests 150, call sites
400, docs 100), counted from the steps and doubled. The renames are
about 250 call sites, each a line removed and a line added.

## Implementation steps

1. **The ADR** for one spelling of identifiers (`write-adr`).
2. **The renames**: the US names, the deprecated aliases with their
   tests, every call site in this repository (`templates/` still passes
   `cargo xtask check-imports`), the preludes' new names, and
   `check_text.rs`'s list of text sinks.
3. **The spelling check** in `api_text.rs`'s `--check`, with
   `UK_SPELLINGS`, reading `#[deprecated]` from the rustdoc index.
4. **Docs** (the `document` skill): the book's *Games and screens* uses
   the new names; the shipped skills' text follows.

## Acceptance criteria

- [x] `print_centered`, `print_centered_styled`, `center_x`, `center`
      (both), `centered_on`, `NarrationAlign::Centered`,
      `Scroll::Centered` and `Rule::SharedColor` exist; each old name is
      `#[deprecated]`, gives what its new name gives (one
      `#[expect(deprecated)]` test each), and still matches in a pattern
      for the three variants.
- [x] No code in this repository calls an old name but those tests.
      `shuyi check` reads a text sink by either name.
- [x] `cargo xtask api-text --check` fails on a public, non-deprecated
      item named with a UK spelling, with its own message, and passes on
      this branch.
- [x] The ADR for one spelling is in `docs/adr/` and its README.
- [x] Completion notes: a `Behaviour:` line per renamed item (the old
      names warn), or, if the `api` job counts a deprecation as a semver
      finding, a `Breaking:` line with a `migration` block whose `find`
      lists the old names.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one `#[expect(deprecated)]` test per alias, comparing it with
  its new name (so mutation testing of the diff kills each alias's
  mutants).
- Unit: the spelling check on a fixture index.

## Completion notes

**What was done.**

- [ADR-0170](../../docs/adr/0170-identifiers-spelled-the-us-way.md):
  identifiers are spelled the US way, prose keeps the house spelling; a
  renamed item keeps its old name one release as a `#[deprecated]`
  alias (a function, a method, a `pub type`, or an associated `const`
  for a variant); a field, which can have no alias, is a break and keeps
  its file key with a serde `rename`, reading the US key as an `alias`.
- The ticket's eight names: `print_centered` (`shuyi_ui::screens` and
  `GlyphBuffer`'s method), `print_centered_styled`, `center_x`,
  `Pan::center`, `SceneCameraScreen::center`, `Camera::centered_on`,
  `NarrationAlign::Centered`, `Scroll::Centered` and
  `onebit::Rule::SharedColor`. The old names stay, deprecated, each with
  one `#[expect(deprecated)]` test that compares it with its new name;
  the variants' tests also `match` on the old constant.
  `shuyi::prelude` exports `print_centered` beside `print_centred`, and
  `shuyi::prelude::text` `print_centered_styled` beside
  `print_centred_styled`. `check_text.rs`'s sink test names both (its
  rule reads any `print…` call, so both were sinks already).
- Every call site in `crates/`, `templates/`, `examples/`, `site/`
  (the snippets, the tutorial's steps and their patches, the book) and
  `skills/` uses the new names; the open tickets that named an old name
  name the new one.
- `cargo xtask api-text --check` fails on a public item, not
  `#[deprecated]`, whose name holds a word of `api_text::UK_SPELLINGS`
  (`spellings`, `uk_spelling`, `us_name`), naming the US name, and for a
  field saying it is a break. Tested on a hand-written rustdoc index
  (`spelled`) and the fixture crate.

**Deviations.**

- The ticket listed eight UK names; the check, run on the crates, found
  eight more in `shuyi-assets`, which the ticket's grep had missed:
  `nine_slice::CentreFill`, `NineSlice::centre` and `with_centre`,
  `corners::Rim::colour`, `parts::ColourGroupDef` and the `colours`
  fields of `PartsDef`, `KindDef` and `Appearance`. They are renamed
  too, so the check passes on this branch: `CenterFill` and
  `ColorGroupDef` with deprecated `pub type` aliases, `with_center` with
  a deprecated `with_centre`, and the five fields with no alias (their
  `Breaking:` lines below). The files keep their keys (`colour:` in a
  corner recipe's rim, `colours:` in a part set, and what an
  `Appearance` is written as) and read `color:` and `colors:` too.
- The line numbers the ticket gave had moved (`GlyphBuffer::print_centred`
  was at `frame/draw.rs:403`, not 205); the items were the same.
- `SceneCameraScreen::centre` (`debug/camera.rs`) kept its private field
  `centre`: the check reads the public API alone, and the ticket's *Out*
  rules out renames for taste.

Breaking: shuyi-assets: `NineSlice::centre`, `Rim::colour`, `PartsDef::colours`, `KindDef::colours`, `Appearance::colours`: the fields are named `center`, `color` and `colors`; a game that reads or writes one by name renames it (the files are unchanged)

```migration
since: 0.1.0
what: Five fields of shuyi-assets are spelled the US way; a field has no deprecated alias, so a game that names one renames it.
old: NineSlice::centre, Rim::colour, PartsDef::colours, KindDef::colours, Appearance::colours
new: NineSlice::center, Rim::color, PartsDef::colors, KindDef::colors, Appearance::colors
before: |
  let fill = slice.centre;
  let [r, g, b] = rim.colour;
  for (key, rgb) in &look.colours {}
after: |
  let fill = slice.center;
  let [r, g, b] = rim.color;
  for (key, rgb) in &look.colors {}
find: [".centre", ".colour", ".colours"]
```

Breaking: shuyi-ui, shuyi-assets: `NarrationAlign::Centred`, `Scroll::Centred`, `onebit::Rule::SharedColour`: the variants are named `Centered`, `Centered` and `SharedColor`; the old names stay one release as deprecated constants, so a game's code and its `match` compile with a warning, and the game renames them (`cargo-semver-checks` counts a variant gone)

```migration
since: 0.1.0
what: Three variants are spelled the US way; the old names are deprecated constants that still match.
old: NarrationAlign::Centred, Scroll::Centred, Rule::SharedColour
new: NarrationAlign::Centered, Scroll::Centered, Rule::SharedColor
before: |
  let place = BoxPlace::new(frame, 3, 12).with_narration(NarrationAlign::Centred);
  let cursor = ListCursor::new(20).scrolling(Scroll::Centred);
  if problem.rule == Rule::SharedColour {}
after: |
  let place = BoxPlace::new(frame, 3, 12).with_narration(NarrationAlign::Centered);
  let cursor = ListCursor::new(20).scrolling(Scroll::Centered);
  if problem.rule == Rule::SharedColor {}
find: ["NarrationAlign::Centred", "Scroll::Centred", "Rule::SharedColour"]
```

Behaviour: shuyi-ui: `print_centred`, `print_centred_styled`, `centre_x`, `GlyphBuffer::print_centred`, `Camera::centred_on`, `Pan::centre` and `SceneCameraScreen::centre` are deprecated: renamed `print_centered`, `print_centered_styled`, `center_x`, `print_centered`, `centered_on` and `center`, and each old name warns
Behaviour: shuyi-assets, shuyi-ui: `CentreFill` (and `shuyi_ui::frame::slice::CentreFill`), `ColourGroupDef` and `NineSlice::with_centre` are deprecated: renamed `CenterFill`, `ColorGroupDef` and `with_center`
Behaviour: shuyi-platform: `shuyi::prelude` exports `print_centered` beside the deprecated `print_centred`, and `shuyi::prelude::text` `print_centered_styled` beside `print_centred_styled`
Behaviour: shuyi-assets: a part set reads its colour groups under `colors:` as well as `colours:`, a kind its rows likewise, an `Appearance` either key, and a corner recipe's rim its color under `color:` as well as `colour:`

**The game.** `gh search code --repo Zafnok/visions-of-shuyi` for each
old name: `print_centred` (24 files), `print_centred_styled` (10),
`centre_x` (7), `centred_on` (5), `NarrationAlign` (1), `centre(` (the
scene camera and its own world map's); none for `Scroll::Centred`,
`SharedColour`, `CentreFill`, `with_centre`, `ColourGroupDef`, a rim's
`colour` or a part set's `colours`. Its code builds at its next pin with
a deprecation warning at each call, which its pin PR renames; no field of
the `Breaking:` line is named there.

Game: nothing to adopt, the old names build at the next pin and each warning points its pin PR at a rename.

Book: the chapter *Frame and skins* (`site/content/learn/book/frame-and-skins.md`) names `print_centered`; *Games and screens* named none of the renamed items.

Skills: `shuyi-screen` and `shuyi-stage-grid` and the worked examples of `shuyi-screen` and `shuyi-cinematic` use the new names.

Size: 1,095 counted lines, under the cap; it would split cleanly at the `shuyi-assets` renames the check found (`CenterFill`, `ColorGroupDef` and the five fields), but the check can't pass on a branch without them.

Follow-ups: none
