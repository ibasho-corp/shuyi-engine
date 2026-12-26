---
id: "3518"
title: "A throwaway module built outside the workspace uses the extension API before it freezes, and an ADR decides how the extension traits are versioned"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3518 — A module from outside the workspace tries the extension API, and the extension traits' versioning is decided

## Context

Found by the blind-spot audit of 2026-11-23 (its findings "the extension
API is frozen at the first release before any outside crate has used
it", high, and "one version for every crate means each engine minor
release breaks every third-party crate", medium).

**No crate outside this repository has used the extension API.**
[ADR-0040](../../docs/adr/0040-modules-join-a-running-game-a-library-first-a-module-trait-with-declared-hooks-and-state-by-type-on-the-context.md)
gives outside crates these ways in:

- `Module<G: GameData>` (`crates/ui/src/module.rs:33`), with `Install`
  (`hook`, `state`, `debug_entry`, lines 186, 195 and 213), `Hook`, and
  `Ctx::module_state` / `module_state_mut` (`crates/ui/src/ctx.rs:541`
  and 546);
- the format registry: `AssetKind` and `Format`
  (`crates/assets/src/format.rs:61` and 79), `Formats::register` (721)
  and `Formats::register_import_settings` (781).

`grep -rn "impl.*Module<" crates examples` finds two impls outside test
files, both in this workspace: `DialogueFolder`
(`crates/ui/src/dialogue/preview/folder.rs:111`) and Hello, Grid's
`HotPalette` (`examples/hello-grid/src/hot_palette.rs:35`). The others
are in `tests.rs` files. In `docs/modules.md` every module is parked or
planned, apart from the formats `shuyi-assets` carries.

The outside path is planned only after the release. 2526 (outside
modules in `shuyi add`) has `blocked_by: ["2003", "2005"]`, and 2552
(`shuyi module new`) has `blocked_by: ["2526"]`. Nick's rule of 2026-11-14
(`docs/decisions.md`, *no run of breaking versions after the MVP*) puts
every planned break before 2005. So the first outside author finds the
gaps after the freeze, and each fix is a breaking release. Bevy's
`Plugin` and Godot's GDExtension were shaped by outside crates.

**One version for every crate.** 2005's version-policy ADR plans "one
version for `shuyi` and all `shuyi-*` crates", and 2028 says "All crates
share one version". The root `Cargo.toml` has `version = "0.1.0"` under
`[workspace.package]`, and every crate takes `version.workspace = true`.
`Module` lives in `shuyi-ui`. So an outside module names the whole of
`shuyi-ui` to name `Module`, `Ctx` and `GlyphBuffer`. A break anywhere in
`shuyi-ui`, `shuyi-assets` or `shuyi-platform` raises the shared 0.x
minor, and every outside module is then incompatible until its author
publishes again. Bevy has this problem: most third-party plugins break
on each minor, and their READMEs keep compatibility tables. Lockstep 0.x
still works (Bevy's ecosystem lives with it), but the choice has to be
made before 2005. Splitting the traits into a crate of their own after
the release would itself be a break.

The audit proposed a throwaway module. This ticket keeps it as a CI
check instead of deleting it: a probe that is gone guards nothing, and
building it costs one step in the existing `modules` job. It is still
throwaway in the sense that it is never published, never an engine
feature, and nothing in a game uses it.

The milestone is MVP: Nick put it in the MVP on 2026-11-28 (`docs/decisions.md`, 2026-11-28, *the first release's guards*), and 2005 waits for it. Each friction ticket it files that
breaks the API goes in 2005's `blocked_by` too, with milestone MVP;
the others are After MVP.

## Nick input

`None.`

## Scope

**In:**
- **An outside module and a game that uses it**, in
  `tools/outside-module/`, which is not a workspace member (its own
  `[workspace]` table, like 2020's `fuzz/`):
  - `probe-module/`, a crate `shuyi-probe` that is generic over any
    game (`impl<G: GameData> Module<G>`). It installs a hook
    (`before_update` and `draw_over`), keeps state on the `Ctx`
    (`Install::state`, read back with `Ctx::module_state`), and adds a
    debug entry (`Install::debug_entry`). It adds an asset kind with a
    `Format` and an `ImportSettings`, registered through
    `Formats::register` and `Formats::register_import_settings`. It
    has `[package.metadata.shuyi]` as ADR-0041 §2 says, a README in
    ADR-0009 §4's order, and a skill in `skill/SKILL.md`
    (ADR-0041 §5).
  - `probe-game/`, a small game that it did not write. It installs the
    module with `Game::with_module`, loads one file of the module's
    format, and is driven by the `Harness` in a test. No window.
  - Both name the engine as an outside author would:
    `shuyi = { git = "https://github.com/ibasho-corp/shuyi-engine", ... }`.
    The CI step and the local command point that at the checkout with
    `--config 'patch."https://github.com/ibasho-corp/shuyi-engine".<crate>.path=...'`,
    so the files never hold a path into this repository.
- **A CI step** in the `modules` job (`.github/workflows/ci.yml`, the
  job at line 1104). It builds and tests `tools/outside-module` against
  the checkout, and runs `cargo fmt --check` and `cargo clippy` there.
  `cargo fmt --all` and the workspace's clippy don't reach a crate
  outside the workspace. The step is in a job `ci-result` already
  needs, so `ci-result`'s list doesn't change.
- **A friction list.** Each thing an outside crate can't do, or does
  awkwardly, is recorded: a `pub(crate)` item it needs, a type it must
  name from a deep path, a generic it can't satisfy, a `fn` pointer
  where it needs a closure, a feature it must turn on that it shouldn't,
  a second copy of an engine crate in the graph. Each item is fixed
  here if it is a few lines and breaks nothing, or filed as a ticket
  (the `write-ticket` skill). Each filed ticket says whether it breaks
  the API.
- **An ADR on how the extension traits are versioned** (the `write-adr`
  skill). It decides between:
  1. a small crate of extension traits (for example `shuyi-ext`, or the
     traits kept at the bottom of `shuyi-core` and `shuyi-assets`) with
     its own semver track and a promise to break less often than the
     engine. The old paths stay as `pub use`, so no game breaks;
  2. one version for every crate, with each outside module saying which
     engine versions it supports, in its metadata and in a table in its
     README.

  It names the traits it covers, at least `Module`, `Hook`, `Install`,
  `DebugEntry`, `AssetKind`, `Format`, `ImportSettings` and `Platform`.
  The `Exporter` trait (`crates/cli/src/export.rs`) is one of the
  extension traits decided here; 3335 versions only its own
  outside-exporter protocol (`PROTOCOL = 1`). It says how the friction list fed the choice. It cites 2005's version
  policy rather than restating it.
- **If the ADR chooses the split crate,** this ticket moves the traits
  and leaves `pub use` at the old paths. Before moving them, search the
  game for what it implements:
  `gh search code --repo ibasho-corp/visions-of-shuyi 'impl Module'` and
  `'impl Format'`, with the engine revision the game pins
  (`gh api repos/ibasho-corp/visions-of-shuyi/contents/shuyi-engine.rev`).
  The completion notes name what the search found. A moved trait that
  needs no change in a game gets a `Behaviour:` line, not a `Breaking:`
  one. New public types follow ADR-0039: one that may grow is
  `#[non_exhaustive]` with a constructor.
- **A new engine crate** (only with the split) adds its line to
  `tools/layers.ron` in this PR (`AGENTS.md` rule 5).
- **Either order with 2005:** if 2005 is done, the ADR amends 2005's
  version-policy ADR, and a split crate is a 0.x break under that
  policy (a `Breaking:` line and a `migration` block), even with the
  `pub use` paths, if the move changes anything a game names; if not,
  nothing to do here (2005's version-policy ADR cites this ADR and
  follows its choice).
- **Either order with 2526:** if 2526 is done, the CI step adds the
  module to the game with `shuyi add --path` in place of an edited
  `Cargo.toml`, and the ADR's choice 2 uses 2526's metadata read; if
  not, nothing to do (2526 tests `shuyi add --path` on
  `tools/outside-module/probe-module` and reads the engine versions it
  supports as this ADR says).
- **Friction tickets:** each one that breaks the API is filed with
  milestone MVP and added to 2005's `blocked_by` (Nick's answer of
  2026-11-28); each one that doesn't is After MVP. The completion
  notes list them, each saying whether it breaks the API.
- **Either order with 3519:** if 3519 is done, the throwaway outside
  module also adds one module tool (`ModuleTool`, through
  `GameTools::module_tools`) and one option row (`Install::option_row`),
  and the friction list names any friction with them; if not, nothing
  to do (3519 adds them, and its own test module covers them).

**Out (do not do):**
- `shuyi add` of a crate from outside this repository, and the ADR that
  extends ADR-0009 for it: 2526.
- A scaffold for outside modules (`shuyi module new`) and a demo game:
  2552.
- Contract operations, importers, bake steps and settings rows from
  modules, and a backend conformance harness: 3519.
- An exporter from an outside backend: 3335. It versions its own
  protocol.
- Putting the genre kits behind default-on features: 3520.
- A golden row for the probe's format. It is not an engine format, so
  ADR-0007's fixture rule doesn't apply.
- Publishing the probe, or naming it in `docs/modules.ron`.

**Estimated size:** about 1,100 lines (code 500, tests 250, docs 350).

**Split:** past 1,000 lines, split off steps 6 and 7 (moving the traits
into a crate of their own, if the ADR chooses it) into a new ticket.

## Implementation steps

1. Write `tools/outside-module/` with its own `[workspace]`, and
   `probe-module/` and `probe-game/` as in the Scope. Name the engine by
   its git URL. Add the folder to the root `Cargo.toml`'s
   `[workspace] exclude` if cargo needs it.
2. Write the local command in `tools/outside-module/README.md`: the
   `cargo test --manifest-path ... --config 'patch...'` line that points
   the git dependency at the checkout.
3. Add the CI step to the `modules` job: build, test, `cargo fmt
   --check` and `cargo clippy -- -D warnings` on `tools/outside-module`.
4. In `probe-module`'s tests, parse its `[package.metadata.shuyi]` with
   `shuyi_cli::catalog::ModuleInfo` (`crates/cli/src/catalog.rs:155`, a
   dev-dependency), so its metadata is the shape the catalog reads.
5. Keep the friction list as you go. Fix the small, non-breaking items
   in this PR. File a ticket for each of the others.
6. Write the ADR on the extension traits' versioning, citing the
   friction list.
7. If it chooses the split crate: search the game, move the traits,
   leave `pub use` at the old paths, add the crate to
   `tools/layers.ron`, and update `docs/modules.md` and the crates'
   docs.
8. Document the probe and the ADR's rule (the `document` skill): a
   short section in `docs/modules.md` on what an outside module can use
   today, and which engine versions it should name.

## Acceptance criteria

- [x] `tools/outside-module/` is outside the workspace. `cargo metadata
      --no-deps` at the root lists neither `shuyi-probe` nor
      `probe-game`.
- [x] The module is generic over `G: GameData`, and installs a hook,
      state on the `Ctx` and a debug entry.
- [x] Its asset kind loads in `probe-game` through
      `Formats::register`, with its import settings read through
      `Formats::register_import_settings`.
- [x] `probe-game`'s `Harness` test shows the module's state read by a
      screen through `Ctx::module_state`, its debug entry listed in the
      debug menu, and its hooks named in `Game::modules()`.
- [x] No manifest or source file under `tools/outside-module/` names a
      path into the repository's `crates/` (CI's step checks every
      `.toml` and `.rs` there); the command in its README and skill names
      them as the patch's targets, as step 2 asks.
- [x] CI's `modules` job builds and tests it, and checks its formatting
      and clippy lints.
- [x] The completion notes list each friction point, with the fix or
      the ticket filed for it, and whether that ticket breaks the API.
- [x] An ADR in `docs/adr/` decides between a crate of extension traits
      and one version with stated compatibility, and names the traits
      it covers.
- [ ] ~~If the traits move, every old path still compiles (a test in
      `probe-module` uses one old path), and the new crate has its line
      in `tools/layers.ron`.~~ (not done: dropped, ADR-0192 moves no
      trait)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: in `probe-module`, its format decodes a small file, refuses a
  broken one with an error, and its metadata parses as a `ModuleInfo`.
- Integration: `probe-game`'s `Harness` test (state, debug entry,
  hooks, the loaded asset).
- Snapshot / integration: none beyond the above; the frame the module
  draws over is checked by reading the scene or the state, not cells
  (`AGENTS.md` rule 9).

## Completion notes

**What was done.**

- `tools/outside-module/`, a workspace of its own (no `exclude` needed
  in the root's `Cargo.toml`: it is under no member's glob). Both crates
  name the engine by its git URL; the CI step and the README's command
  point it at the checkout with `--config 'patch...'` for `shuyi`,
  `shuyi-cli` and `shuyi-platform`.
  - `probe-module` (crate `shuyi-probe`): `impl<G: GameData> Module<G>
    for Probe`, with `before_update` and `draw_over` declared, a
    `ProbeState` on the context and a debug entry that starts its count
    over; `ProbeDef`, an `AssetKind` read from `.probe` files by
    `ProbeText` (a `TextFormat`), with the import settings `Shout`
    (section `shout`); `shuyi_probe::formats` registers both. Its
    `[package.metadata.shuyi]` (ADR-0041 §2), a README in ADR-0009 §4's
    order with an *Engine versions* table, and `skill/SKILL.md`
    (ADR-0041 §5). Six unit tests: the format decodes a small file,
    refuses broken ones with each error's line, loads with a folder's
    settings, joins `Formats::standard()`; the metadata parses through
    `shuyi_cli::catalog::ModuleCrate::read`; `catalog::skill_of` finds
    its skill.
  - `probe-game`: a game of its own action set, whose own part is
    `files/greeting.probe` (with `greeting.probe.meta` turning `shout`
    on), read with the module's formats; it installs `Probe` with
    `Game::with_module`. Four Harness tests: hooks, state and debug entry
    in `Game::modules()`; the asset read through the format and the
    settings; a screen reading `Ctx::module_state` the frame the hook
    counted; the debug menu (F2) listing the module's entry first, which
    Enter runs.
- CI: a step *The outside module* in the `modules` job: a grep that
  fails on a `.toml` or `.rs` there naming `crates/`, then `cargo fmt
  --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`,
  with the root's `Cargo.lock` copied in and `--target-dir target`.
- ADR-0192 decides one version for every crate, extension traits
  included (choice 2), and names `Module`, `Hook`, `Install`,
  `DebugEntry`, `AssetKind`, `Format`, `TextFormat`, `ImportSettings`,
  `Platform` and `Exporter`. ADR-0009, ADR-0040 and ADR-0041's `Status:`
  lines say it extends them.
- `docs/modules.md`: *Modules from outside the engine*.

**The friction list.**

1. The debug screens couldn't be found by type: `DebugMenuScreen`,
   `DebugViewScreen` and `GlyphSamplerScreen` had no `as_any`, so
   `Harness::screen` gave `None` and a test read the menu as cells.
   **Fixed here** (three `as_any`s, `crates/ui/src/debug.rs` and
   `debug/view.rs`; `SceneCameraScreen` had one), with the test
   `every_debug_screen_is_found_by_its_type`. No break.
2. `Install::debug_entry` takes a `fn` pointer, and `BasicGame::modules`
   a `fn()` that gets nothing, so neither carries what the game loaded:
   the probe's entry reads its state from the context, and the probe
   game can't install `Probe::new(def)` on the short path. **3284,
   breaks the API**: MVP, in 2005's `blocked_by`.
3. A game on the short path shows no debug menu: `BasicGame::game` uses
   `GameHooks::default()`, and `UiAction`'s set leaves `Debug` out by
   design (a keymap naming it is refused). The probe game wrote its own
   action set and built its `Game` with `Game::new`, as Hello, Grid
   does. **3285, no break**: After MVP.
4. A game on the short path can't add a module's formats or import
   settings: `BasicData::formats()` is fixed, and `BasicTools::bake`
   checks every `.meta` with it, so the probe game's `shout` section
   would fail its bake (found by reading the code; the probe game reads
   its own part with its own `Formats`, and has no bake). **3811, no
   break** as planned (it says how it becomes MVP if `Own` must change):
   After MVP.
5. A hand-written `Layer::table` out of order lost a file silently:
   listed by `files_under`, missed by `bytes` (binary search), so the
   import-settings check said `Unexpected end of RON` of a good file.
   **3812, a bug, no break**: After MVP.
6. The extension API is under five paths (`shuyi::ui::debug`,
   `shuyi::assets`, `shuyi::assets::format`,
   `shuyi::assets::import_settings`, the prelude), and a game's tests
   name `shuyi-platform` for the Harness, `shuyi` having no `harness`
   feature. **3595, no break**: After MVP.
7. Met, and nothing to change: cargo clones the engine's git repository
   once even when every crate of it is patched (rust-cache keeps
   `~/.cargo/git`); `ImportSettings` needs the module to depend on serde
   itself, at the engine's major; a module answers no concern of
   `docs/modules.ron` (its `answers` is empty: 2526 plans concerns
   outside the catalog). No ticket: cargo's behaviour, and serde 1 is the
   engine's for good.

Nothing met: a `pub(crate)` item the module needed, a generic it
couldn't satisfy, a feature it had to turn on that it shouldn't (it
builds `shuyi` with its defaults off), a second copy of an engine crate.

**Deviations.**

- The ticket's line numbers had moved (it was 10 days old):
  `Ctx::module_state` is at `ctx.rs:663` and 668, `AssetKind`, `Format`,
  `Formats::register` and `register_import_settings` at `format.rs:70`,
  94, 902 and 962, and the `modules` job at `ci.yml:1507`. The names held.
- The criterion *No file under `tools/outside-module/` names a path into
  `crates/`* contradicted step 2 (the README holds the `--config
  'patch...'` command, which names `crates/<crate>`): it now says no
  manifest or source file, which CI's step checks.
- The lock: `tools/outside-module/Cargo.lock` is not committed. The CI
  step and the README copy the root's in first, so the third-party
  crates are the workspace's versions and nothing goes stale on a
  Dependabot bump.
- ADR-0192's choice 2 states the engine versions in the module's `shuyi`
  dependency requirement and its README's table, not in a new field of
  `[package.metadata.shuyi]`: cargo enforces the requirement, and a
  second copy would drift. 2526's clause says so.
- `probe-game` builds its `Game` with `Game::new` and a debug hook of its
  own, and has an action set of its own, for frictions 2 and 3.

**Search of the game** (pin `81ff016`, 2026-12-03): `gh search code
--repo ibasho-corp/visions-of-shuyi 'impl Module'` finds
`crates/ui/src/hot.rs`; `'impl Format'` finds
`crates/content/src/formats.rs`; `'debug_entry'`, `'impl TextFormat'`
and `'ImportSettings'` find nothing; `'DebugMenuScreen'` finds the
game's own `crates/ui` and docs. No trait moved, so nothing there
changes.

No break.

Behaviour: shuyi-ui: `Harness::screen::<DebugMenuScreen<G>>()`, and the
same for `DebugViewScreen` and `GlyphSamplerScreen`, finds the screen on
top (`Screen::as_any` gives it), where it gave `None`.

Book: none, the outside module's path (an outside crate, its `shuyi`
requirement, its README table) is in `docs/modules.md` until 2526 and
2552 give it commands a book chapter can teach; the `as_any`s change
nothing the book shows.

Skills: none, no schema, template, format or problem code of the engine
changed; the probe's own skill is in its package.

Coordinated: 3351 (both write `docs/ROADMAP.md`'s list, which `cargo
xtask roadmap` rewrites; nothing to agree). Told 3570 and two other
sessions, with no overlap.

Follow-ups: 3284, 3285, 3595, 3811, 3812
