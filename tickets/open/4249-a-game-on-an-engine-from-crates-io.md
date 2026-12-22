---
id: "4249"
title: "A game on an engine from crates.io: new names the released version, and modules and add work without a checkout"
type: feature
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4249 — A game on an engine from crates.io

## Context

Split out of 2005 on 2026-12-21, so that this work can start before the
release does (`D-2026-12-14.3`).

After the first release, a new game names the engine by version. Nothing
in `shuyi` can do that today:

- `Engine` (`crates/cli/src/contract/new.rs`, about line 73) has three
  places to get the engine from: `Main` (the default), `Rev` and `Path`.
  None is a version. `source` writes a git or a path dependency, and
  `engine_docs` links a commit or the live site.
- `shuyi modules` and `shuyi add` call `catalog::engine_root`
  (`crates/cli/src/catalog.rs`, about line 485), which takes the folder
  two above the `shuyi` package the game resolved. `Catalog::read` then
  reads `docs/modules.ron` and `crates/*/Cargo.toml` there (ADR-0041 §4).
  That works for a path and for a git checkout. A crates.io package's
  folder holds that crate alone, so both would fail on every game made
  after the release. CI wouldn't see it: every test uses a path engine.

## Nick input

None.

## Scope

**In:**
- **`Engine` gains a released version**, and the template's dependency
  lines become `shuyi = "<version>"`. The default is the version `shuyi`
  itself was built as, once that version is on crates.io.
  - A `shuyi` built from a checkout of `main` still answers `main`: its
    code may be newer than any release. One place decides which of the two
    a build is, and a test covers both.
  - `main`, a commit and a checkout stay, each asked for by name.
- **What else a game names the engine by**, for a released version:
  - `{{engine.docs}}`: `AGENTS.md` at the tag, and
    `<site>/v<x.y>/llms-full.txt`, which 4250 puts there.
  - `{{engine_ref}}`, a workflow's `uses: …@`: the tag's commit.
    `check-pins` wants 40 digits, so a tag's name isn't enough.
  - The held `quad-alsa-sys` the root `[patch.crates-io]` names (ADR-0142,
    ADR-0203): the git source at the tag, since it is on no registry.
- **`modules` and `add` on a registry engine:**
  - `docs/modules.ron` ships in a published package. `shuyi`, the front
    door, fits.
  - The modules, with each one's README and skill, are found from what
    cargo resolved for the game, not under `crates/`. That includes the
    modules the game hasn't turned on, which `cargo metadata` lists only
    when their feature is on. Take those from `shuyi`'s own features and
    what its package ships.
  - A game on a path or a commit answers as it does today.
- **An ADR that amends ADR-0041 §4** with where the catalog comes from.
- **A local registry in the tests.** A game whose `shuyi` comes from a
  registry folder in a temporary directory, with no network, runs `new`,
  `modules` and `add`.

**Out (do not do):**
- Putting files inside the crates' packages so that they build (4247).
  - **Either order with 4247:** if 4247 is done, the test's registry
    holds the packages CI builds; if not, it holds packages made with
    `--no-verify`, and `shuyi` itself runs from the checkout.
- Moving a game from one version to the next (2523's skill, 2517's
  rewrite of files).
- `shuyi add <crate>@<version>` for an outside module (2526).
- Publishing anything (2005).

**Estimated size:** about 550 lines (code about 230, tests about 240, docs about 80).

## Implementation steps

1. Write the registry helper for tests: `cargo package` output and an
   index in a folder, named by a `[source]` replacement in the game's
   `.cargo/config.toml`.
2. Make `modules` and `add` fail on it, then fix `engine_root` and
   `Catalog::read`.
3. Add the version to `Engine`, `source`, `engine_docs` and `engine_ref`.
4. The ADR, `docs/contract.md`'s rows for `new`, `modules` and `add`, and
   the usage text.

## Acceptance criteria

- [ ] On a game whose `shuyi` comes from a registry folder, `shuyi
      modules` lists every module the checkout's catalog lists, and
      `shuyi add` turns one on that was off, with its skill copied.
- [ ] `shuyi new` on a released build writes a version dependency, docs
      links at that version and a 40-digit `uses:` ref. On a build of
      `main` it writes what it writes today.
- [ ] A game on a path or a commit gives the same answers as before.
- [ ] An ADR amends ADR-0041 §4, and that ADR's status line links it.
- [ ] The completion notes have a `Breaking:` line if a public item of
      `shuyi-cli` changed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the default engine of a released build and of a `main` build,
  and the three template values for a version.
- Property: none.
- Snapshot / integration: `new`, `modules` and `add` against the registry
  folder, with the network off.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
