---
id: "3520"
title: The grid kit, dialogue, cinematics and bots sit behind default-on features
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 3520 — The grid kit, dialogue, cinematics and bots sit behind default-on features

## Context

[ADR-0009](../../docs/adr/0009-modules-a-small-default-engine-and-opt-in-crates.md)
§1 says a part is a module "when a game that doesn't use it would
still pay for it", and "when in doubt, it is a module". But the same
section kept what the accepted ADRs had already placed in the default
crates ("This ADR doesn't move anything"). 2003 (done) built the
modules and kept "moving anything out of the default crates" out of
scope. So the first game's genre kits are compiled into every game,
and no open ticket plans to change that.

What a game always gets today (counted on this branch):

- **The grid kit**, `shuyi_ui::grid` (`crates/ui/src/grid.rs` and
  `crates/ui/src/grid/`): 9,972 lines.
- **Dialogue**, `shuyi_ui::dialogue`: 4,932 lines.
- **Cinematics**, `shuyi_ui::cinematic`: 853 lines.
- **Bots and threat areas** in the pure core: `shuyi_core::bots` and
  `shuyi_core::threat` (`crates/core/src/lib.rs:47` and `:58`), 8,230
  lines with their sub-modules, and their re-exports at the crate root
  (`lib.rs:64-85`).

None is behind a feature. `crates/ui/Cargo.toml` has `std`,
`debug-tools`, `storage-conformance`, `onebit-reference`, `raster`,
`toy` and `schema`; `crates/core/Cargo.toml` has `std`, `schema` and
`toy`. A real-time puzzle game pays for all of it in compile time, in
the API it reads (docs, agents' context) and in tactics words met
first. After the first release (2005) moving any of them is a break;
a default-on feature costs little now and nothing for a game that
keeps the defaults.

How the kits are reached from outside their modules (grep of
`crate::grid`, `crate::dialogue`, `crate::cinematic`, `bots::`,
`threat::` across `crates/`):

- `shuyi_ui::audio` (`audio.rs:51`) and `shuyi_ui::game` (`game.rs:25`)
  use `cinematic::millis`; `ease.rs:39` (a test) uses
  `cinematic::ease_in_out`.
- `shuyi_ui::debug::camera` (`debug/camera.rs:18`, `:23`) uses
  `cinematic::PanFrame` and `grid::picture::pixel_size`
  (`grid/picture.rs:92`), a size of a `GlyphBuffer` that is not
  grid-specific.
- `shuyi_ui::toy` (`toy.rs:38-42`, `toy/grid.rs`) and
  `text/hint_tests.rs` use dialogue and the grid kit; the kits' own
  tests use `crate::toy::grid`.
- `shuyi-platform`'s `BasicGame` (`crates/platform/src/basic.rs:21`,
  `:301-403`) has the dialogue preview, and `shuyi-app`'s `run_game`
  takes a `PreviewGame` (`crates/app/src/lib.rs:223`, `:910`).
- `shuyi-cli`'s playtest and autobalance operations use
  `shuyi_core::bots` (`crates/cli/src/game.rs:28`,
  `crates/cli/src/contract/autobalance.rs`).
- Only the bots use `threat` (`bots/fixtures.rs`), and `threat`'s
  `TacticsOrder` and `OrderHooks` are a planning bot's command order
  (`threat.rs:9-12`), so the two go behind one feature.
- `shuyi_core::character` (`CharacterId`, 12 lines) is used by the
  dialogue format in `shuyi-assets`; it stays.

The game turns the default features off. Its root `Cargo.toml` (pin
`50472bbcd3084555a61728a5d07518f720bd6514`) declares `shuyi-core`,
`shuyi-assets`, `shuyi-ui` and `shuyi-platform` with
`default-features = false` (lines 29-32). `gh search code --repo
Zafnok/visions-of-shuyi 'shuyi_ui::grid'` finds
`crates/ui/src/map_view.rs` and its sub-modules; `'shuyi_ui::dialogue'`
finds `crates/ui/src/dialogue.rs` and `crates/ui/src/screens/dialogue/`;
`'shuyi_core::bots'` finds `crates/bots/src/lib.rs` and
`crates/bots/src/playtest.rs`, whose manifest names
`shuyi-core = { workspace = true, features = ["std"] }`. So for the
game this is a break: each of those crates names the new features, and
the game's PR that moves the pin follows this one.

The API gate ([ADR-0038](../../docs/adr/0038-the-public-api-gate-a-listing-diff-and-semver-checks-on-every-pr-and-a-breaking-line-for-each-break.md))
lists each crate with the features in `API_CRATES`
(`crates/xtask/src/api.rs:110`). A new feature missing from that list
would make every gated item look removed.

The milestone is MVP: Nick put it in the MVP on 2026-11-28 (`docs/decisions.md`, 2026-11-28, *the first release's guards*), and 2005 waits for it.

## Nick input

None.

## Scope

**In:**
- Cargo features, each on by default in its crate:
  - `shuyi-core`: `bots`, over `bots` and `threat` and their root
    re-exports.
  - `shuyi-ui`: `grid`, `dialogue` and `cinematic`, over those modules
    and their re-exports. `toy` turns on `grid` and `dialogue`.
  - `shuyi-platform`: `dialogue`, turning on `shuyi-ui/dialogue`, over
    `BasicGame`'s dialogue preview.
  - `shuyi`: `grid`, `dialogue`, `cinematic` and `bots`, forwarding to
    the crates, in its `default` beside `std` and `app`.
- `shuyi-app` and `shuyi-cli` turn on what they use (`shuyi-app`: the
  dialogue preview; `shuyi-cli`: `bots`), so their API is unchanged.
- Each kit builds with `no_std` as today (the Playdate game uses the
  grid kit and dialogue), and the default engine builds with any one
  kit off.
- The three general helpers move out of the kits, keeping their old
  paths as re-exports under the kit's feature: `cinematic::millis` and
  `cinematic::ease_in_out` to `shuyi_ui::ease`, and
  `grid::picture::pixel_size` to `shuyi_ui::frame::glyph_buffer`.
- A new ADR amending ADR-0009 §1: a part of a default crate that some
  kinds of game don't use sits behind a default-on feature of that
  crate, forwarded by `shuyi`; a new such part gets its feature when it
  arrives; making it a module of its own stays a later choice, with
  its own ADR.
- No public type is added and none changes shape (ADR-0039 has nothing
  to settle). With the default features nothing a game names moves.
- API: a game that keeps `shuyi`'s defaults sees no change. A crate
  that names `shuyi-core`, `shuyi-ui`, `shuyi-platform` or `shuyi` with
  `default-features = false` loses the kits until it names their
  features: one `Breaking:` line and `migration` block per crate, as
  `tickets/README.md` says. The game's PR that moves the pin follows
  this one.

**From 3438 (done):** put its domain preludes behind the features too
(`shuyi::prelude::grid` behind `grid`, and every other prelude item
from a kit behind that kit's feature: the bots in `shuyi_core::prelude`
and `shuyi::prelude::test`). The preludes are in `shuyi_core::prelude`
(`crates/core/src/lib.rs`) and `shuyi_platform::prelude`'s `grid`,
`text`, `audio` and `test` modules (`crates/platform/src/lib.rs`),
ADR-0161.

**From 2872 (done):** add the new features to each crate's
`[package.metadata.docs.rs]` list with its `API_CRATES` entry, so its
test still holds them equal.

**Out (do not do):**
- Moving a kit into a crate of its own. The grid kit and dialogue use
  `shuyi-ui`'s frame, `Ctx` and screens, so such a crate sits on top
  of `shuyi-ui` and every path changes. That is the later choice the
  new ADR names, not this ticket.
- Feature-gating `shuyi-assets`' dialogue and cinematic file formats
  (`crates/assets/src/dialogue/`, about 3,800 lines; `cinematic.rs`,
  389). `shuyi-cli`'s `check` and `import` and `shuyi-platform`'s voice
  lines (`LineId`) read them whatever kit a game uses, and a format's
  feature is ADR-0007's plugin question.
- Regrouping `Ctx`'s 34 fields (`crates/ui/src/ctx.rs`). None of them
  belongs to the four kits: they are audio, device, session and debug
  facts.
- `shuyi_core::grid`, `path` and `character`: general, and used outside
  the kits.
- Shrinking a crate's line count. A build without the kits compiles
  less; the source is the same size (3517 measures sizes).
- Changing any template or `shuyi new`: they use `shuyi` with its
  defaults.

**Estimated size:** about 900 lines (code 350, tests 250, docs 300).

## Implementation steps

1. Read ADR-0009, ADR-0038 and ADR-0039;
   `crates/xtask/src/api.rs` (`API_CRATES`, `Features`),
   `crates/xtask/src/modules.rs` (`ENGINE_FEATURES`, line 68) and the
   `no-std` and `modules` gates in `crates/xtask/src/gates.rs`
   (lines 361-374).
2. **Move the helpers.** `millis` and `ease_in_out` from
   `crates/ui/src/cinematic.rs` (lines 155, 166) to
   `crates/ui/src/ease.rs`; `pixel_size` from
   `crates/ui/src/grid/picture.rs:92` to
   `crates/ui/src/frame/glyph_buffer.rs`. Leave `pub use` at the old
   paths. Point `audio.rs`, `game.rs`, `ease.rs`' test and
   `debug/camera.rs` at the new paths.
3. **`shuyi-core`.** In `crates/core/Cargo.toml`, `bots = []` with a
   comment in the style of the others, and `default = ["std",
   "bots"]`. In `lib.rs`, `#[cfg(feature = "bots")]` on `pub mod bots`,
   `pub mod threat` and their `pub use` blocks. The dev-dependency on
   itself (line 32) names `bots`.
4. **`shuyi-ui`.** `grid`, `dialogue` and `cinematic` in
   `crates/ui/Cargo.toml`, in `default`; `toy` adds `grid` and
   `dialogue`. Gate in `lib.rs` the three modules and
   `debug::camera` (with `cinematic`: its `SceneCameraView` holds a
   `PanFrame`) and `debug.rs`' `pub use camera::…`. Gate
   `text/hint_tests.rs` with `dialogue`. Write intra-doc links from
   one kit to another (`grid/picture.rs:2`, `cinematic.rs:247`,
   `screen.rs:60`, `debug.rs:17`) so `cargo doc` with that kit off
   warns of none: plain text, or a `cfg_attr` doc.
5. **`shuyi-platform`.** `dialogue = ["shuyi-ui/dialogue"]` in
   `default`. Gate the dialogue preview in `crates/platform/src/basic.rs`
   (the `DialogueFolder`/`DialoguePreview` imports, `preview_start`,
   `preview_game` and the drop hook at lines 301-403) and its tests.
6. **Backends and tools.** `shuyi-app` names
   `shuyi-platform/dialogue` and `shuyi-ui/dialogue`; `shuyi-cli`
   names `shuyi-core/bots` (a grep of `crates/cli/src` finds no path
   into the UI kits; it keeps `shuyi-ui`'s defaults anyway). The
   Playdate backend (`crates/playdate`) builds as it does.
7. **`shuyi`.** In `crates/shuyi/Cargo.toml`, the four features
   forwarding to the crates, and `default = ["std", "app", "grid",
   "dialogue", "cinematic", "bots"]`. Add them to `ENGINE_FEATURES` in
   `crates/xtask/src/modules.rs` with the comment that they are the
   default engine's kits, not modules.
8. **`examples/hello-grid`.** Its `shuyi` dependency
   (`Cargo.toml:81`, `default-features = false`) names `grid` and
   `dialogue`, which it uses (`src/map.rs`, `src/preview.rs`).
9. **The API gate.** Add the features to `API_CRATES`
   (`crates/xtask/src/api.rs:114-150`): `bots` to `shuyi-core`;
   `grid`, `dialogue`, `cinematic` to `shuyi-ui`; `dialogue` to
   `shuyi-platform`; the four to `shuyi`. Update the listing strings in
   `crates/xtask/src/api/tests.rs` (`UI_LISTING` and the core one,
   lines 1696-1761).
10. **The gates.** In `gates.rs`:
    - the `no-std` gate's thumbv7em builds of `shuyi-core` and
      `shuyi-ui` now build them without the kits; add a line that
      builds them with `--features bots` and `--features
      grid,dialogue,cinematic`, so the kits stay `no_std`;
    - its host test line runs the kits' tests too (`--features` as
      above);
    - the `modules` gate gets `cargo check` lines: `shuyi-ui` with
      `std` and each of its kits off in turn, `shuyi-core` with
      `std` and no `bots`, `shuyi-platform` with `std` and no
      `dialogue`, and `shuyi --no-default-features --features std`.
    Update the `run-gates` skill's table and CI's jobs for those gates
    to match (the gates test at `gates.rs:1266` lists them).
11. **The ADR** (`write-adr` skill), next free number (`cargo xtask
    next-id adr`), amending ADR-0009 §1; add "§1 amended by ADR-NNNN"
    to ADR-0009's status line and a row to `docs/adr/README.md`.
12. **Docs** (`document` skill): a paragraph in `docs/modules.md` on
    the default engine's kits and their features, outside the
    catalog's tables (`check-modules` reads the rows); the *Modules*
    section of `site/content/learn/book/games-and-screens.md`; each
    feature's comment in its `Cargo.toml`.
13. **Completion notes:** the `Breaking:` lines and `migration` blocks
    (step "API" of the Scope), and `cargo build --timings` of
    `shuyi-ui` with and without the kits, as a measured line.

## Acceptance criteria

- [x] `cargo check -p shuyi-ui --no-default-features --features std`
      builds with none of `grid`, `dialogue` and `cinematic`, and with
      each of them alone off.
- [x] `cargo check -p shuyi-core --no-default-features --features std`
      builds with no `bots` module and no `threat` module.
- [x] `cargo check -p shuyi-platform --no-default-features --features
      std` builds without the dialogue preview, and `cargo check -p
      shuyi --no-default-features --features std` builds.
- [x] The thumbv7em `no-std` builds pass both without the kits and with
      all of them.
- [x] With default features the public listing of each engine crate is
      the same as before: the PR's `api` job reports no item added or
      removed (the moved helpers keep their old paths too).
- [x] `shuyi_ui::ease::millis`, `shuyi_ui::ease::ease_in_out` and
      `shuyi_ui::frame::glyph_buffer::pixel_size` exist with every kit
      off, and `shuyi_ui::audio`, `game` and `debug` use them.
- [x] `cargo xtask check-modules` passes with the four new features of
      `shuyi`, and fails a fifth feature that names no catalog row and
      isn't in `ENGINE_FEATURES` (its test).
- [x] `examples/hello-grid` and every template part build and test
      as before.
- [x] The new ADR is accepted, and ADR-0009's status line and
      `docs/adr/README.md` name it.
- [x] Each break has a `Breaking:` line and a `migration` block in the
      completion notes.
- [x] The book's chapter is updated (2802), or the completion notes
      have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the moved helpers' tests move with them (`millis` of a
  negative and a non-finite time is 0; `ease_in_out` of 0, 0.5 and 1).
- Unit (`xtask`): `check-modules` accepts the four kit features and
  still fails an unknown one; the gates test lists the new steps; the
  `api` tests' listings name the new features.
- Integration: the gate builds above, each kit off in turn, on the host
  and on thumbv7em.
- Integration: `cargo test --workspace` unchanged with default
  features; `cargo test -p shuyi-ui --no-default-features --features
  toy` still runs the grid kit's and dialogue's tests.

## Completion notes

**What was done.**

- `shuyi-core`'s `bots` feature (on by default) gates `bots`, `threat`,
  their root re-exports and their items in `shuyi_core::prelude`; its
  dev-dependency on itself names it, so its tests always run.
- `shuyi-ui`'s `grid`, `dialogue` and `cinematic` (on by default) gate
  the three modules. `cinematic` also gates the debug screens' scene
  camera (`debug::camera`, its `pub use`, and `debug::glyph::paint_camera`),
  since `SceneCameraView` holds a `PanFrame`. `toy` turns on `grid` and
  `dialogue`; the toy field's `CAMERA` and `Field::camera` are behind
  `cinematic`. `text/hint_tests.rs` is behind `dialogue`. The
  dev-dependency on itself names `cinematic` too, so every kit's tests run
  with or without `std`.
- `millis` and `ease_in_out` moved to `shuyi_ui::ease`, `pixel_size` to
  `shuyi_ui::frame::glyph_buffer`, each with a `pub use` at its old path;
  `audio`, `game`, `debug::camera` and `ease`'s test use the new paths.
  Their tests moved with them (`millis` of a negative and a non-finite
  time is 0; `ease_in_out` at 0, 0.5 and 1 and its proptest), and
  `pixel_size` has one of its own.
- Doc links from one kit to another, and from the crate docs to a kit,
  are plain text or a `cfg_attr` doc: `cargo doc -D warnings` of
  `shuyi-core`, `shuyi-ui` (each kit off in turn, with `raster`) and
  `shuyi-platform` without the kits warns of nothing.
- `shuyi-platform`: `grid`, `dialogue` and `bots`, on by default (see
  the deviations). `shuyi`: `grid`, `dialogue`, `cinematic` and `bots`,
  forwarding to the crates, in its `default`.
- `shuyi-app` has a `dialogue` feature, on by default, over
  `run_dialogue_preview`, and asks `shuyi-ui` and `shuyi-platform` for
  `std` alone, so a game with `app` builds only the kits it names;
  `shuyi`'s `dialogue` forwards to it. Through `default`, the backend had
  turned every kit back on for every desktop game (CodeRabbit's review of
  the PR found it): `cargo tree -e features,normal -i shuyi-ui` of
  `hello-grid` now shows `grid` and `dialogue`, of `snake` `grid`.
  `shuyi-cli` names `shuyi-core/bots` and keeps the crates' defaults,
  every kit: a game's tools build has them, never its shipped one.
- `examples/hello-grid` names `grid`, `dialogue` and `bots`;
  `examples/snake` names `grid`.
- xtask: the features in `API_CRATES` and the `api` tests' listings;
  the four kits in `ENGINE_FEATURES`, with a test that they need no row
  and a fifth feature still fails; the `no-std` gate builds
  `shuyi-core --features bots` and `shuyi-ui --features
  grid,dialogue,cinematic` for thumbv7em, and `shuyi-platform` with
  `capture,grid,dialogue,bots`; the `modules` gate checks, warnings
  denied, `shuyi-ui` with no kit and with each off in turn,
  `shuyi-core`, `shuyi-platform` and `shuyi` with `std` alone, and `shuyi`
  with `std,app` (the backend without a kit); a gates
  test pins those steps. CI's `no-std` and `modules` jobs and the
  `run-gates` skill match.
- ADR-0173 amends ADR-0009 §1; ADR-0009's status line and the index
  name it. `docs/modules.md` has a paragraph on the kits, outside the
  tables; the book's *Modules* section says how a game drops one; each
  feature has its comment in its `Cargo.toml`; `shuyi`'s crate docs list
  them.

**Deviations.**

- `shuyi-platform` has `grid` and `bots` too, not only `dialogue`. Its
  prelude re-exports the grid kit (`prelude::grid`) and the bots
  (`prelude::test`), and a crate can't test another's feature, so those
  domains need features of its own. `shuyi`'s `grid` and `bots` forward
  to them.
- `examples/hello-grid` names `bots` as well as `grid` and `dialogue`:
  its stage screen and its tools use `Bot`, `Sides`, `RandomBot` and
  `Report`. `examples/snake` (`default-features = false`, `std`) names
  `grid`: it uses `shuyi::prelude::grid`. The ticket named neither.
- `prelude::grid` is behind `grid` whole, its map file types
  (`GridMap`, `MapText`, from `shuyi-assets`) included, as 3438's note
  asked.
- The no-std gate's host test line is unchanged: each crate's
  dev-dependency on itself names its kits, so `cargo test
  --no-default-features` already runs every kit's tests, and
  `--features` over four packages would only repeat that.
- `cargo test -p shuyi-ui --no-default-features --features toy` (Tests
  required) doesn't build, on `main` too (checked on `b5f697ce`):
  `frame/raster/card/tests.rs` names `Vec` and `String` without the
  `alloc` prelude. The no-std gate's host test hides it, since
  `shuyi-platform`'s dev-dependency names `link`, which turns `std` on
  for the whole run. Ticket 3583 fixes both. With `std`, `cargo test -p
  shuyi-ui --no-default-features --features std,toy` passes and runs 262
  unit tests of `grid` and `dialogue`.
- The docs.rs lists: 2842 landed without them, and 2872 (done while
  this PR was open) added `[package.metadata.docs.rs]` to each crate,
  held to `API_CRATES`. The kit features join the four crates' lists
  (shuyi-core, shuyi-ui, shuyi-platform, shuyi), and `cargo xtask
  docs-rs` of those four passes, labelling `grid` and `bots` pages with
  their feature. `shuyi-assets`' list gains `fuzz` too: 2020 put it in
  `API_CRATES` as 2872 wrote the lists, and `main` failed
  `each_crates_docs_rs_list_is_its_entry` at `873b44ff`.
- The listing adds 3 items, which the acceptance line said it wouldn't:
  the moved helpers at their new paths (`shuyi_ui::ease::millis`,
  `ease::ease_in_out`, `frame::glyph_buffer::pixel_size`), which the
  Scope asks for. `cargo xtask api`, run locally against `b5f697ce`,
  removes nothing from any crate's listing. Its semver findings
  (`shuyi-core` 156, `shuyi-ui` 22, `shuyi-platform` 10) are the kits'
  items missing from a build without the new features, since
  `cargo-semver-checks` builds both sides with only the features both
  manifests have: the break the `Breaking:` lines below name.

**Measured.** `cargo build --timings` of `shuyi-ui` alone (debug,
Nick's machine, shared with other builds, so noisy), three runs each,
alternating, `shuyi-core` the same in both: without the kits 9.47 s,
9.25 s, 7.58 s; with them 12.98 s, 7.74 s, 9.41 s. `cargo check`:
3.70 s and 4.38 s without, 4.62 s and 4.46 s with. The difference is
within this machine's noise for one crate; the kits' 15,700 lines
(and 8,200 in `shuyi-core`) are not compiled at all without their
features.

**API.** With the default features nothing a game names moves, and no
public type is added or changes shape. A crate that names one of these
crates with `default-features = false` loses the kits until it names
their features. The game does: its root `Cargo.toml` declares
`shuyi-core`, `shuyi-assets`, `shuyi-ui` and `shuyi-platform` with
`default-features = false`. `gh search code --repo
Zafnok/visions-of-shuyi` finds `shuyi_ui::grid` (`crates/ui/src/map_view*`,
`harness.rs`, `cinematic.rs`), `shuyi_ui::dialogue`
(`crates/ui/src/dialogue.rs`, `screens/dialogue*`, `story_preview.rs`),
`shuyi_ui::cinematic` (`crates/ui/src/cinematic.rs`),
`SceneCameraScreen` (`crates/ui/src/debug.rs`, `debug/scene_camera.rs`,
`screens/actions.rs`), `shuyi_core::bots` (`crates/bots`,
`crates/tools/src/playtest.rs`), `prelude::grid` and `prelude::test`
(`crates/ui`, `crates/tools`). Its pin move names `grid`, `dialogue`
and `cinematic` on `shuyi-ui`, `bots` on `shuyi-core` and the features it
uses on `shuyi-platform`.

Breaking: shuyi-core: `bots`, `threat`, their root re-exports and their items in `prelude`: behind the new `bots` feature, on by default; a crate that names `shuyi-core` with `default-features = false` adds `"bots"` to its features to keep them.

```migration
since: 0.1.0
what: The bots and the threat areas are behind shuyi-core's bots feature, on by default.
old: shuyi-core = { default-features = false }
new: shuyi-core = { default-features = false, features = ["bots"] }
before: |
  shuyi-core = { workspace = true, default-features = false, features = ["std"] }
after: |
  shuyi-core = { workspace = true, default-features = false, features = ["std", "bots"] }
```

Breaking: shuyi-ui: `grid`, `dialogue`, `cinematic`, `debug::SceneCameraScreen`, `debug::CameraLayout`, `debug::camera` and `debug::glyph::paint_camera`: behind the new `grid`, `dialogue` and `cinematic` features (the scene camera with `cinematic`), on by default; a crate that names `shuyi-ui` with `default-features = false` adds the kits it uses to its features.

```migration
since: 0.1.0
what: The grid kit, dialogue and cinematics are behind shuyi-ui's grid, dialogue and cinematic features, on by default; the scene camera is behind cinematic.
old: shuyi-ui = { default-features = false }
new: shuyi-ui = { default-features = false, features = ["grid", "dialogue", "cinematic"] }
before: |
  shuyi-ui = { workspace = true, default-features = false, features = ["std"] }
after: |
  shuyi-ui = { workspace = true, default-features = false, features = ["std", "grid", "dialogue", "cinematic"] }
```

Breaking: shuyi-platform: `prelude::grid`, the bots' items in `prelude::test` (`playtest`, `Change`, `BalanceSettings`, `autobalance` and the rest), and `BasicGame::preview_game`, `preview_start` and `preview_harness`: behind the new `grid`, `bots` and `dialogue` features, on by default; a crate that names `shuyi-platform` with `default-features = false` adds the ones it uses.

```migration
since: 0.1.0
what: The prelude's grid domain, its test domain's bots and BasicGame's dialogue preview are behind shuyi-platform's grid, bots and dialogue features, on by default.
old: shuyi-platform = { default-features = false }
new: shuyi-platform = { default-features = false, features = ["grid", "dialogue", "bots"] }
before: |
  shuyi-platform = { workspace = true, default-features = false, features = ["std"] }
after: |
  shuyi-platform = { workspace = true, default-features = false, features = ["std", "grid", "dialogue", "bots"] }
```

Breaking: shuyi-app: `run_dialogue_preview`: behind the new `dialogue` feature, on by default; a crate that names `shuyi-app` with `default-features = false` adds `"dialogue"` to keep it (a game through `shuyi` gets it with `shuyi`'s `dialogue`).

```migration
since: 0.1.0
what: run_dialogue_preview is behind shuyi-app's dialogue feature, on by default; shuyi's dialogue feature turns it on.
old: shuyi-app = { default-features = false }
new: shuyi-app = { default-features = false, features = ["dialogue"] }
before: |
  shuyi-app = { workspace = true, default-features = false }
after: |
  shuyi-app = { workspace = true, default-features = false, features = ["dialogue"] }
```

Breaking: shuyi: `ui::grid`, `ui::dialogue`, `ui::cinematic`, `core::bots`, `core::threat`, `prelude::grid`, the bots in `prelude::test` and `core::prelude`, and the dialogue preview: behind the new `grid`, `dialogue`, `cinematic` and `bots` features, in `default`; a game that keeps `shuyi`'s defaults changes nothing, and one with `default-features = false` names the kits it uses.

```migration
since: 0.1.0
what: The default engine's kits are features of shuyi, on by default; a game that turns the defaults off names the ones it uses.
old: shuyi = { default-features = false, features = ["std"] }
new: shuyi = { default-features = false, features = ["std", "grid"] }
before: |
  shuyi = { path = "../../crates/shuyi", default-features = false, features = ["std"] }
after: |
  shuyi = { path = "../../crates/shuyi", default-features = false, features = ["std", "grid"] }
```

Book: `site/content/learn/book/games-and-screens.md`, *Modules*, says what the kits are and how a game drops one.

Skills: none, no schema, template, format or problem code changes; the templates use `shuyi` with its defaults.

Sound parity: none, the give-up chain's edits (`tools/sound-parity/footprint.ron`) and the lines it keeps (`give_up::KEPT`, and CI's `sound-give-up` job) only follow `shuyi-app`'s lists gaining `dialogue`; the README names neither those lines nor the lists, and no gate's measure or budget changes.

Follow-ups: 3583

Nick: nothing to decide. A game that keeps `shuyi`'s defaults sees no change; the game, which turns the defaults off, names the kits in its pin-move PR, which follows this one.
