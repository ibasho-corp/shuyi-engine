---
id: "3595"
title: "An outside module names the extension API by one path, and a game's tests get the Harness from shuyi"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3595 — An outside module names the extension API by one path, and a game's tests get the Harness from `shuyi`

## Context

Found by 3518's outside module (`tools/outside-module/`), which names
the engine by its front door alone, `shuyi` (ADR-0009 §6). Two things it
named awkwardly:

- **Deep paths.** `shuyi::prelude` has `Module`, `Hook` and `Install`,
  but the rest of the extension API is under four other paths:
  `shuyi::ui::debug::DebugEntry`, `shuyi::assets::{AssetKind, Format,
  TextFormat, Formats, AssetPath, DecodeCx}`,
  `shuyi::assets::format::RegisterError` and
  `shuyi::assets::import_settings::ImportSettings`. A game's side
  adds `shuyi::ui::{ScreenHook, debug::DebugMenuScreen}` to wire a debug
  menu. The prelude's domains (ADR-0161) give a game's screens one path
  each (`prelude::grid`, `prelude::text`, `prelude::audio`,
  `prelude::test`); a module's author has none.
- **A second engine crate for the Harness.** `prelude::test::Harness` is
  behind `shuyi-platform`'s `harness` feature, and `shuyi` has no feature
  that turns it on. So the probe game names `shuyi-platform` in its
  `[dev-dependencies]` (the template names `shuyi-cli`, which turns it
  on), a second engine crate beside the front door, whose version must
  match `shuyi`'s.

Both are additive: a new domain and a new feature break nothing.

Amended 2026-12-22 (audit): the domain holds only what the base prelude
lacks (ADR-0161, "an item has one prelude"), so a module globs both, and
the Harness's feature stays in dev-dependencies.

## Nick input

`None.`

## Scope

**In:**
- A domain `shuyi::prelude::module` (ADR-0161): what writing a module
  needs beside the base prelude, from the traits ADR-0192 lists and the
  types in their signatures: `DebugEntry`, `AssetKind`, `Format`,
  `TextFormat`, `Formats`, `AssetPath`, `DecodeCx`, `ImportSettings`,
  `RegisterError`. The rest a module names is in `shuyi::prelude` already
  and isn't repeated: `Module`, `Hook`, `Install`, `ContentError`, `Ctx`,
  `GameData`, `GlyphBuffer`, `Transition`, `EngineColor`.
- A feature `harness` on `shuyi`, `["shuyi-platform/harness"]`, not on
  by default, listed beside `std` and `app` as no module, so `cargo
  xtask check-modules` doesn't ask a catalog row for it.
- The probe crates (`tools/outside-module/`) use both. The module names no
  engine crate but `shuyi`, and `shuyi-cli` in its `[dev-dependencies]`
  (the catalog's reader in its test). The game names `shuyi` alone, with
  `harness` in its `[dev-dependencies]` entry and not in the
  `[dependencies]` one. The workspace's `shuyi-platform` line goes, with
  the `--config` patches for it in `ci.yml`, the README and the skill.
- The book's chapter on modules names the domain, and says that a game
  turns `harness` on in its `[dev-dependencies]`.

**Out (do not do):**
- Moving any trait: ADR-0192 keeps them where they are.
- The template's dependencies: it keeps `shuyi-cli` for its tools.

## Implementation steps

1. The domain in `crates/platform/src/lib.rs`'s prelude, re-exported by
   `shuyi::prelude`.
2. The feature in `crates/shuyi/Cargo.toml`, and its line where
   `check-modules` lists the features that are no module.
3. The probe crates.
4. The book.

## Acceptance criteria

- [ ] `use shuyi::prelude::*;` and `use shuyi::prelude::module::*;` are
      the only engine imports in
      `tools/outside-module/probe-module/src/lib.rs`.
- [ ] `probe-game`'s `[dev-dependencies]` name `shuyi` with `harness` and
      no other engine crate; its `[dependencies]` entry doesn't name
      `harness`.
- [ ] `cargo xtask check-modules` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The probe crates' own tests, in CI's `modules` job, are the test of
  both.

## Completion notes

*(Filled in by the session that completes the ticket.)*
