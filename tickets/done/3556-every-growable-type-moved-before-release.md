---
id: "3556"
title: "Before the first release, the constructor check reads `Result<Self>`, `Option<Self>` and private-field types, no item ships deprecated, and the errors and the contract's answers are under ADR-0039"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3556 — Before the first release, the constructor check reads `Result<Self>`, `Option<Self>` and private-field types, no item ships deprecated, and the errors and the contract's answers are under ADR-0039

## Context

The retro of PRs #489–#680 (2026-11-28, *public API*, problems 1 and 2)
found two holes in how
[ADR-0039](../../docs/adr/0039-public-types-that-can-grow-non-exhaustive-config-and-views-with-constructors-plain-values-left-open.md)
and [ADR-0151](../../docs/adr/0151-constructors-take-no-two-neighbouring-numbers.md)
are held, both on the way to the first release (2005).

**The `open` types.** 2096 (#672) made `cargo xtask api` hold every
exhaustive public struct and enum to `tools/exhaustive.ron`, under a
kind: `plain`, `closed`, `private` or `open`. `open` means "may grow and
hasn't moved yet"; the list only shrinks, and each type moves "in the
PR that grows it". ADR-0039's *When* says that before a crate's first
release only the types *an open ticket plans to grow* move at once
(2082 to 2086, Nick's decision of 2026-11-14, *no run of breaking
versions after the MVP*, quoted in 2005's Context). Every other `open`
type ships in 0.1 exhaustive, and its first new field or variant is a
major version of its crate: the run of breaking versions that decision
rules out.

Counted on 2026-11-28 at `b5f697ce` (a script over the file's `open:`
lists): **350 `open` paths, 258 distinct type names** (264 counting a
name once per crate):

| Crate | Paths | Names |
| ----- | ----- | ----- |
| `shuyi-cli` | 115 | 106 |
| `shuyi-ui` | 130 | 79 |
| `shuyi-assets` | 62 | 56 |
| `shuyi-core` | 36 | 16 |
| `shuyi-embed` | 2 | 2 |
| `shuyi-net` | 2 | 2 |
| `shuyi-platform`, `shuyi-playdate`, `shuyi-script` | 1 each | 1 each |

- **The contract's answers**: 42 of `shuyi-cli`'s names are under
  `shuyi_cli::contract::` (`DocsOutput`, `SfxOutput`, `DoctorOutput`,
  `EventsOutput`, `LintOutput`, `ModulesOutput`, …), each the typed
  answer of one operation, which grows with its operation.
- **Errors, outputs, events and problems**: 24 names, among them
  `shuyi_assets::{PackError, Problem}`,
  `shuyi_cli::{LoadError, ExportError, AppProblem, TargetProblem,
  Problem}`, `shuyi_ui::{BindError, FitProblem, ProfileError,
  StorageError}` and `shuyi_playdate::SdkEvent`. An error enum grows a
  variant whenever a new way to fail is found.
- **Added in the retro's window**, after ADR-0039 and before 2096's
  check existed, so grandfathered as `open` (dated by `git blame` of
  each definition): about 20 names, among them `ScaleMode` (2333, #541),
  `SfxOutput` (2277, #582), `DocsOutput`, `HowRow`, `Row`, `Found`,
  `Chunk`, `Page` and `Section` (3412), `LayerDef`, `CornersAt` and
  `SidesAt` (2243), `Roster` and `DotsSim` (2614), `Walk` and `Written`
  (2215, #527), `Question`, `Named` and `Target` (the wizard, 2502 and
  3424) and `Identity` (3049).

**The constructor check.** 3503's check
(`crates/xtask/src/api/constructors.rs`) fails a constructor that takes
two neighbouring numbers a caller could swap. It judges a `pub fn` only
when it is in a `#[non_exhaustive]` type's block (`constructors`,
`in_growing`, lines 54–80) and returns `Self` or its own type's path
(`function`, `returns_self`, lines 148–154). So these escape:

- returning `Result<Self, _>` or `Option<Self>`:
  `PcmFormat::new(rate: u32, channels: u32, limits)`
  (`crates/sound/src/pcm.rs:97`), `Capture::new(every: u32, count:
  u32)` (`crates/cli/src/frame_png.rs:91`), `LoopRegion::new(start_ms:
  u32, end_ms: u32)` (`crates/assets/src/audio.rs:497`), and a grep of
  `crates/` for such a signature finds more (each is judged only if its
  type is `#[non_exhaustive]` or `private`): `mix::Region::new(start:
  u64, end: u64)` (`crates/sound/src/mix.rs:95`),
  `ImageInfo::checked(width, height)` (`crates/assets/src/image.rs:74`),
  `bitmap::convert::Rgba::new(width, height, pixels)`
  (`crates/assets/src/bitmap/convert.rs:39`) and
  `frame::onebit::Image::new(width, height, data, mask)`
  (`crates/ui/src/frame/onebit.rs:269`);
- a kind-8 type (private fields, listed `private`), which is not
  `#[non_exhaustive]`: `Samples::new(rate: u32, channels: u32,
  samples)` (`crates/ui/src/audio/samples.rs:54`, `shuyi_ui::audio::Samples`
  is `private`), `Grid::from_cells(width: u16, height: u16, cells)`
  (`crates/core/src/grid.rs:100`).

**The game** (pin `230080db`, `gh search code --repo
ibasho-corp/visions-of-shuyi`, 2026-11-28): it names many `open` types, so
each move is a break it sees. `LayerDef` in
`crates/content/src/tileset.rs` (a field type, `Vec<LayerDef>`),
`PlaytestReport` and a `Found::Rate { … }` pattern in
`crates/tools/src/playtest.rs`, `NineSlice::new` in
`crates/content/src/frames.rs`, `ScaleMode` in its
`docs/engine/pins.md` and `tickets/open/1320-…`, `shuyi_cli::contract` in
`crates/tools/src/skirmish.rs` and `crates/tools/src/game_tools/tests.rs`.
A move breaks a game only where it builds the type by literal, matches
an enum without `_`, or destructures a struct without `..`; each such
place is a `find` of the move's `migration` block.

## Nick input

None. Nick decided on 2026-11-14 that a release brings no run of
breaking versions; how the types meet it is technical.

## Scope

**In:**

- **The constructor check reads more.** In
  `crates/xtask/src/api/constructors.rs`:
  - `function` reads a return of `Result<Self, _>`, `Option<Self>` and
    the same with the type's own path, as well as `Self`;
  - `constructors` judges the functions of a `#[non_exhaustive]` type and
    of a type `tools/exhaustive.ron` lists as `private` (kind 8), read
    with `exhaustive.rs`'s own parser, not a second one;
  - the module's doc and `tools/constructors.ron`'s header say so.
  - Optional: two neighbouring `bool`s are swappable too (`swappable`,
    kind `bools`). Take it if it finds fewer than about ten, each fixed
    or allowed; otherwise leave it and say so in the completion notes.
- **Each constructor it then finds** is fixed (a named constructor, a
  `with_<field>`, or a type that names the argument, such as
  `Channels` for `PcmFormat`'s channels) or allowed in
  `tools/constructors.ron` with why (a width then a height; a start then
  an end may be one, if the type's doc says so).
- **Every `open` type moved or argued.** Each of the 258 names, at each
  of its paths, either:
  - moves under ADR-0039: `#[non_exhaustive]` and a constructor that
    takes no two neighbouring numbers (ADR-0151), or private fields with
    `#[must_use]` setters (kind 8), and its paths leave
    `tools/exhaustive.ron`; or
  - is argued: it moves to `plain`, `closed` or `private`, with a `//`
    comment above its line saying why it can't grow (its fields are its
    whole meaning; the set is closed; no game builds it).
  Errors, outputs and events, and the contract's answers, go first:
  they are the ones that grow. At the end every crate's `open: [...]` is
  empty, and `crates/xtask/src/api/exhaustive.rs` refuses an `open` key
  at all (the kind is gone from the file's header, its parser and
  ADR-0039).
- **ADR-0039 amended** (`write-adr`, an amendment, not a new ADR): its
  *When* says every exhaustive type, not only those an open ticket
  plans to grow, is under the ADR or argued before a crate's first
  release; its *How it is held* drops the `open` kind and names the
  wider constructor check.
- **Public types** (ADR-0039): this ticket adds no new type; it moves
  existing ones. Each constructor it adds follows ADR-0151.
- **What the game sees.** Each moved type is a break: a `Breaking:`
  line in the completion notes (one per type, or one per crate's types
  where a single sentence covers them, as `tickets/README.md`'s form
  allows) and a `migration` block whose `find` lists the literal or the
  match a game writes. The game's PR that moves the pin follows; the
  game's uses found above are the first `find`s to check.
- **3442 is done** (#687, ADR-0170). Every name this adds (a
  constructor, a `with_` setter) is US-spelled, and its `api-text
  --check` holds it. The types 3442 renamed (`CenterFill`, `ColorGroupDef`,
  `Scroll::Centered`, `Rule::SharedColor`) are moved or argued under
  their new names.
- **The first release ships no deprecated item.** 3442 kept each old
  UK name one release as a `#[deprecated]` alias (ADR-0170): `CentreFill`,
  `ColourGroupDef`, `with_centre`, `print_centred`, `centre_x`,
  `centred_on` and the rest (`git grep -n '#\[deprecated' crates`).
  Nothing is released yet, so an alias protects no game but ours, which
  pins by git. This ticket deletes every alias 3442 added, and
  the preludes' old names (`shuyi::prelude::print_centred`). It
  amends ADR-0170: before the first release a rename has no alias,
  only a `Breaking:` line and a `migration` block; after it, ADR-0170's
  one release of alias holds. The files' keys that read the UK
  spelling too (`colour:`, `colours:`) stay, since a file isn't
  compiled. The game moves off the old names at its pin bump: its uses
  of `print_centred`, `centre_x` and `centred_on` are the `find`s
  (`gh search code --repo ibasho-corp/visions-of-shuyi print_centred`).

**Out (do not do):**

- The engine's own `_` arms on the enums this moves naming every
  variant: 2097 (After MVP) checks that on nightly. Add the `_` arms
  the build needs, nothing more.
- Splitting `shuyi-cli` into a contract crate: 3517. The moved types
  keep their paths here.
- Traits (ADR-0039 kind 7) and struct-like enum variants (the last
  sentence of kind 6), as 2096 left them.
- Pruning duplicate re-export paths of one type: each path is moved or
  argued as it is.

**Estimated size:** about 7,000 lines (code 3,200, tests 2,000, data
1,100, docs 700), counted from the steps and doubled: about 130 types
moved at about 20 lines each (the attribute, a constructor, its doc, the
literals in other crates and tests that become calls), the rest argued
at a line or two, `tools/exhaustive.ron` rewritten (486 lines), the
check about 300 with its tests, the ADR and the migration blocks.

**Split:** past 1,500 lines, finish the step in progress and open the
PR; split the crates not yet done into new tickets, one per crate
(`shuyi-ui`, `shuyi-assets`, `shuyi-cli`'s non-contract types, then
`shuyi-core` and the small crates together), each `blocked_by:
["3556"]` and milestone MVP, and add each to 2005's `blocked_by`. The
last of them removes the `open` kind (step 7). Steps 1–3 always stay in
this ticket.

## Implementation steps

1. **The check.** Widen `function`'s `returns_self` to `Result<Self, _>`
   and `Option<Self>` (and the own-path forms), and `constructors` to
   the `private` types of `tools/exhaustive.ron` (pass the parsed file
   in from `api.rs`, where `exhaustive::check` already reads it). Unit
   tests in `crates/xtask/src/api/tests.rs` beside 3503's.
2. **Its findings.** Run `cargo xtask api`; fix or allow each
   constructor it now fails, starting with the seven named in the
   Context (`PcmFormat::new`, `Capture::new`, `LoopRegion::new`,
   `Samples::new`, `Grid::from_cells`, and whichever of the grep's others
   the check reaches).
3. **ADR-0039's amendment**, and the header of `tools/exhaustive.ron`.
4. **Errors, outputs, events and problems** (the 24 names), then the
   contract's 42 answers: each `#[non_exhaustive]`. An error or answer
   built only inside its own crate needs no constructor; one a game or
   another engine crate builds gets one. Fix each literal and exhaustive
   match in other crates, `templates/`, `examples/`, `site/snippets`
   and `skills/`.
5. **The rest, crate by crate**: `shuyi-core`, `shuyi-assets`,
   `shuyi-ui`, `shuyi-cli`, then the small crates. For each name, grep
   `tickets/open` (`grep -rnw '<Name>' tickets/open`); a ticket that adds
   a field to it now adds it to a `#[non_exhaustive]` type, which needs
   no change to that ticket. Argue a type only with a reason a reader
   can check.
6. **The completion notes**: a `Breaking:` line and `migration` block
   per break, with `find` from the game's uses (search the game again
   at the pin the PR sees).
7. **The `open` kind removed** from `exhaustive.rs`, its tests and the
   file, once every list is empty. Only the head's file refuses an
   `open` key: `check` still reads the base's with a reader that takes
   its `open` lists, since the base (`main`) has them until this PR
   merges.
8. **Docs** (the `document` skill): the book's chapter on public types
   and `skills/`' text on building engine types, where they say a type
   is built by literal.

## Acceptance criteria

- [x] `git grep -n '#\[deprecated' crates` finds no alias 3442 added, and
      ADR-0170 says a rename before the first release keeps no alias.
- [x] `cargo xtask api` fails a constructor of a `#[non_exhaustive]` or
      a `private`-listed type that returns `Result<Self, _>` or
      `Option<Self>` and takes two neighbouring integers, floats or
      tuples of one type (a unit test for each return and each kind).
- [x] `PcmFormat::new`, `Capture::new`, `LoopRegion::new`,
      `Samples::new` and the other findings are each fixed or in
      `tools/constructors.ron` with why.
- [x] If the Split was not used: `tools/exhaustive.ron` has no `open`
      list, and `exhaustive.rs` fails a file that has one (a unit test).
      If it was: the crates this PR did have no `open` list, the PR names
      the split tickets, and the last of them carries this criterion
      (and step 7) word for word.
- [x] Each type that left `open` for `plain`, `closed` or `private` has
      a comment saying why.
- [x] ADR-0039 says every exhaustive type is under it or argued before
      a crate's first release.
- [x] Completion notes: a `Breaking:` line with a `migration` block for
      each moved type a game can build or match.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the constructor check on fixture listings: `Result<Self, E>`,
  `Option<Self>`, the own-path forms, a `private` type's function, and
  a `Result<Self, _>` without a pair (not reported).
- Unit: if the Split was not used, `exhaustive.rs` refuses an `open` key
  in the head's file and still reads a base's file that has one; if it
  was, the last split ticket carries this test.
- Unit: one test per moved type that a game builds, building it through
  its constructor (so the mutants of each constructor die).
- Integration: the existing `crates/ui/tests/it/growing_types.rs` gains
  a case for a moved enum a game matches.

## Completion notes

**What was done.**

- **The check** (`crates/xtask/src/api/constructors.rs`): `constructors`
  reads every struct's and enum's functions, each with the types whose
  blocks list it (`owners`) and whether one is `#[non_exhaustive]`;
  `check` judges those of a `#[non_exhaustive]` type or of a type
  `tools/exhaustive.ron` lists as `private`, read by
  `exhaustive::private` with the file's own parser and passed in from
  `api.rs`. `function` takes a return of `Self`, the type's own path, or
  a `Result` or an `Option` of either (any path ending `Result`, so a
  crate's `Result<Self>` alias too). The optional part is in: two
  neighbouring `bool`s are kind `bools`, and the listings have none.
- **Its findings**, 20: four fixed, sixteen allowed in
  `tools/constructors.ron` with why.
  - `PcmFormat::new(rate, Channels, limits)`: the type that names the
    channels, as the ticket suggested.
  - `Capture::new(count)` and `Capture::every(every)`.
  - `HurryClock::new()` (the text box's numbers) with `with_delay` and
    `with_factor`.
  - `Noise::new(kind, period)` (one octave, gain 50, a file's defaults)
    with `with_octaves` and `with_gain_percent`, each checked.
  - Allowed: a width then a height (`Rgba::new`, `ImageInfo::checked`,
    `Grid::filled`, `Grid::from_cells`, `TileSet::new`,
    `GoalDistance::new`, `GlyphBuffer::new`, `onebit::Image::new`,
    `TextBox::new`), an x then a y (`toy::Dot::new`), a corner then a
    size (`Layout::fitted`), a start then an end that returns `None`
    swapped (`LoopRegion::new`, `mix::Region::new`), a rate then a
    channel count that fails swapped (`Samples::new`, `Samples::from_u8`),
    and the output backend's own `Boundary::new`.
- **No deprecated item ships**: 3442's aliases are deleted, with their
  tests, the preludes' `print_centred` and `print_centred_styled`, and
  `check_text`'s two old sink names.
- **ADR-0195** amends ADR-0039 (*When*, *How it is held*) and ADR-0170
  §2. Both old ADRs' `Status:` lines name it. `tools/exhaustive.ron`'s
  and `tools/constructors.ron`'s headers say what changed.
- **Step 4**: the 24 errors, outputs, events and problems and the
  contract's 42 answers are `#[non_exhaustive]`, at 59 paths. Each is
  built only in its own crate, so none needed a constructor or a fixed
  literal. `shuyi-playdate`'s `open` list is gone. `growing_types.rs`
  matches `ProfileError` and `StorageError` with a `_` arm, as the
  game's import does.
- **The split** (the ticket's **Split**): at 1,371 counted lines after
  step 4, the other crates went to 3901 (`shuyi-ui`), 3902
  (`shuyi-assets`), 3903 (`shuyi-cli` outside the contract) and 3904
  (`shuyi-core` and the small crates). 3904 waits for the other three
  and carries step 7 and its criterion and test word for word. All four
  are milestone MVP and in 2005's `blocked_by`. Block `35xx` was full,
  so they open `39xx` (`tickets/README.md`).

**Deviations.**

- **ADR-0195 instead of amending ADR-0039 and ADR-0170 in place**: the
  `write-adr` skill records an amendment as a new ADR with an `Amends:`
  line and the old ones' `Status:` lines, and never rewrites an accepted
  decision.
- **2226's aliases went too** (`lang::ENGLISH`, `LangCode::english`,
  `Lang::english`, and their `.cargo/mutants.toml` entry): the ticket's
  heading says the first release ships no deprecated item, and the
  reason is the same.
- **Ticket 3754 was written here**, at Nick's word. Asked to "ask all
  running sessions" about growable types, this session messaged all 32
  local ones: some had already merged, and some were the game's chats.
  Nick said both are wrong by default, and asking other repositories
  should be a toggle that is off. 3754 is on the studio's track (3730
  and 3731 name it back).
- **Ticket 3755 was written here**, at Nick's word too. While `main`
  was red (below), several sessions asked Nick which of them would fix
  it, though one already was. 3755 gives a shared failure one owner: a
  claim on `origin`, `wontfix`, the others waiting on it, and the gates
  naming who fixes it.
- **`main` was red** on `sound_parity::tests::giving_up_covers_all_the_chain_added`:
  #808 (3361) and #809 (3597) both added `docs/targets/desktop.md`'s
  two edits to `tools/sound-parity/footprint.ron`. #815 (3753) fixed it,
  and this branch waited for it, since the pre-push hook refused the
  push. This branch's own share of that test (the sound crates'
  allowances in `tools/constructors.ron`) is covered by a `Cut` there.

Coordinated: 2139 (#800 adds `plain` lines to `tools/exhaustive.ron`; the second to land keeps both)
Coordinated: 2522 (#797 adds `Bridge` to shuyi-cli's `private` list; the second to land keeps it)
Coordinated: 2616 (#796, merged first, adds a `shuyi-server` section; this PR keeps it at its merge of `main`)
Coordinated: 3286 (#811: `TileView` moves in 3901, which carries an **Either order with 3286** clause; 3286 writes the other side)
Coordinated: 3518 (#804: `GameHooks` and `ScreenHook` move in 3901, whose Context names the outside module's probe)
Coordinated: 3752 (#813: a `fix wait` run of 3755 counts as a waiter of the fix's item; whichever of #813 and this PR lands second writes the **Either order** clause on both sides)

Breaking: shuyi-sound: `PcmFormat::new`: the channels are a `Channels`, not a count.

```migration
since: 0.1.0
what: A PCM format takes its channels as a Channels, so a rate and a count can't swap.
old: PcmFormat::new(u32, u32, &Limits)
new: PcmFormat::new(u32, Channels, &Limits)
before: |
  let format = PcmFormat::new(44_100, 2, &limits)?;
after: |
  let format = PcmFormat::new(44_100, Channels::Stereo, &limits)?;
  // or, from a file's count: Channels::from_count(count)?
```

Breaking: shuyi-cli: `frame_png::Capture::new`: it takes the count alone; `every` spaces the frames.

```migration
since: 0.1.0
what: A capture takes its count in `new` and its spacing in `every`, so the two can't swap.
old: Capture::new(every, count)
new: Capture::new(count)?.every(every)
before: |
  let capture = Capture::new(3, 8)?;
after: |
  let capture = Capture::new(8)?.every(3)?;
```

Breaking: shuyi-ui: `hurry::HurryClock::new`: it takes no argument; `with_delay` and `with_factor` set the two numbers.

```migration
since: 0.1.0
what: A hurry clock starts with the text box's numbers, and each is set by name.
old: HurryClock::new(delay, factor)
new: HurryClock::new().with_delay(delay).with_factor(factor)
before: |
  let clock = HurryClock::new(0.5, 2.0);
after: |
  let clock = HurryClock::new().with_delay(0.5).with_factor(2.0);
```

Breaking: shuyi-procgen: `noise::Noise::new`: it takes the kind and the period; `with_octaves` and `with_gain_percent` set the rest.

```migration
since: 0.1.0
what: Noise settings take their octaves and gain by name, each checked.
old: Noise::new(kind, period, octaves, gain_percent)
new: Noise::new(kind, period)?.with_octaves(octaves)?.with_gain_percent(gain_percent)?
before: |
  let noise = Noise::new(NoiseKind::Value, 16, 4, 40)?;
after: |
  let noise = Noise::new(NoiseKind::Value, 16)?.with_octaves(4)?.with_gain_percent(40)?;
```

Breaking: shuyi-ui, shuyi-assets, shuyi-platform, shuyi: the UK-spelled aliases of ADR-0170 are gone: `print_centred`, `print_centred_styled`, `centre_x`, `GlyphBuffer::print_centred`, `Camera::centred_on`, `Pan::centre`, `SceneCameraScreen::centre`, `NarrationAlign::Centred`, `Scroll::Centred`, `CentreFill`, `NineSlice::with_centre`, `onebit::Rule::SharedColour`, `ColourGroupDef`, and the preludes' `print_centred` and `print_centred_styled`.

```migration
since: 0.1.0
what: The UK-spelled names of 3442's renames are gone; write the US names.
old: print_centred, print_centred_styled, centre_x, Camera::centred_on, Pan::centre, SceneCameraScreen::centre, NarrationAlign::Centred, Scroll::Centred, CentreFill, NineSlice::with_centre, Rule::SharedColour, ColourGroupDef
new: print_centered, print_centered_styled, center_x, Camera::centered_on, Pan::center, SceneCameraScreen::center, NarrationAlign::Centered, Scroll::Centered, CenterFill, NineSlice::with_center, Rule::SharedColor, ColorGroupDef
before: |
  print_centred(buf, 2, "Paused", fg, bg);
  let cam = Camera::centred_on(target, w, h, view);
after: |
  print_centered(buf, 2, "Paused", fg, bg);
  let cam = Camera::centered_on(target, w, h, view);
find: ["print_centred(", "centred_on("]
```

Breaking: shuyi-assets: `lang::ENGLISH`, `LangCode::english` and `Lang::english` are gone (2226's aliases).

```migration
since: 0.1.0
what: English is no longer named apart; the source language is the game's own.
old: lang::ENGLISH, LangCode::english(), Lang::english(key)
new: Lang::source_lang(), LangCode::default(), Lang::source_text(key)
before: |
  let text = lang.english("menu.start");
after: |
  let text = lang.source_text("menu.start");
find: [".english("]
```

Breaking: shuyi-assets, shuyi-ui, shuyi-playdate, shuyi-cli: the errors, problems and events are `#[non_exhaustive]`: `pack::PackError`, `onebit::Problem`, `input::BindError`, `input::fit::FitProblem`, `profiles::ProfileError`, `storage::StorageError`, `sdk::SdkEvent`, `app_info::AppProblem`, `contract::Problem`, `export::ExportError`, `skills::Problem`, `template::LoadError`, `contract::target::TargetProblem`; a `match` on one needs a `_` arm.

```migration
since: 0.1.0
what: An error, a problem or an event can gain a variant or a field, so a match on one has a `_` arm.
old: match e { ProfileError::NameEmpty => …, /* every variant */ }
new: match e { ProfileError::TooMany => …, _ => … }
before: |
  match e {
      StorageError::InvalidKey(_) => "key",
      StorageError::Backend(_) => "disk",
  }
after: |
  match e {
      StorageError::InvalidKey(_) => "key",
      StorageError::Backend(_) => "disk",
      _ => "other",
  }
```

Breaking: shuyi-cli: the contract's answers are `#[non_exhaustive]`: `AutobalanceOutput`, `BakeOutput`, `DocsOutput` (`Hit`, `HowRow`, `Row`, `corpus::Chunk`, `Page`, `Section`, `index::Found`), `DoctorOutput`, `ExplainInput`, `ExplainOutput`, `Explained`, the export plan's types (`ExportPlan`, `ExportResult`, `FoundMark`, `Given`, `Host`, `MarkKind`, `PlannedExport`, `RecipientCopy`, `RecipientFound`, `Signing`), `ImportOutput`, `Imported`, `LintInput`, `LintOutput`, `lint::Finding`, `lint::Ran`, `ModulesInput`, `ModulesOutput`, the wizard's `Named` and `Target`, `ReplayRun`, `SceneAsk`, `SfxOutput`, `target::Profile`, `TargetReport`, `codes::Class` and `mcp::StopOutput`; build one by its function, read its fields, and match with `..` or `_`.

```migration
since: 0.1.0
what: The contract's answers can gain fields and variants, so a game reads them and builds none by literal.
old: LintInput {}
new: LintInput::default()
before: |
  let answer = lint::lint(&cargo, &project, &LintInput {});
after: |
  let answer = lint::lint(&cargo, &project, &LintInput::default());
find: ["LintInput {}"]
```

Behaviour: shuyi-cli: `frame_png --every 0 --count 0` (both out of range) names the count's error now, not the every's.

Book: none, the book builds none of these types by literal: its saves chapter returns `StorageError::Backend(…)` values, which still compile, and no chapter calls the changed constructors or the deleted aliases (`grep` of `site/content/learn` and `site/snippets`).

Skills: none, no schema, template, format or problem code changed. The pack's skills (`skills/`) name none of the changed items. The repository's `work-ticket` and `write-ticket` skills now describe the wider check and ADR-0195.

Templates: none, `template::LoadError` became `#[non_exhaustive]`, and the template format and its composer are unchanged.

Playdate: none, `sdk::SdkEvent` became `#[non_exhaustive]`, and the exporter, the backend and what a Playdate game does are unchanged.

Sound parity: none, `sound_parity/mixer.rs` only builds a `PcmFormat` the new way (`Channels::from_count`), and the gates measure what they did.

Game: nothing to adopt but names. Searched at its `origin/main` `bd3769bf` (pin `81ff016f`) with `git grep`: it calls none of the deleted aliases (each `Centred` it writes is its own `MenuPlace::Centred`), matches `ProfileError` with a `_` arm, builds `StorageError` and `PackError` only as values, and builds none of the contract's answers by literal. Its pin move needs no change for this PR.

Follow-ups: 3754, 3755, 3901, 3902, 3903, 3904
