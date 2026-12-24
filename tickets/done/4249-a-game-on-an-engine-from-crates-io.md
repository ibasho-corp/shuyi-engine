---
id: "4249"
title: "A game on an engine from crates.io: new names the released version, and modules and add work without a checkout"
type: feature
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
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

**A release's prebuilt program is a checkout build too.** The README's
install line (`install.sh`) installs the archive from `binaries.yml`, which
checks out the tag and runs `cargo build -p shuyi-cli --bin shuyi --release
--locked` (`binaries.yml:143-163`), with nothing that says it is a release.
The version can't tell: it moves only at a release (ADR-0152 §5), so `main`
keeps 0.1.0 after the tag. A worker who asks only "is this a crates.io
package?" gets `cargo install` users right and every user of the installers
wrong: their new games follow `main`. Nothing would show it before the tag,
as `binaries.yml`'s `install` and `setup` jobs and `release.yml`'s
`installs` (`:411`) never run `shuyi new`.

Amended 2026-12-22 (audit): the held `quad-alsa-sys` is gone from the scope (3079 removed it), the test's registry holds the outside crates too, the three kinds of build are named with their checks, and `created_with` keeps what a later plan needs. All of it must land before the first release's tag.

## Nick input

None.

## Open questions

- Q1 [fact] Does `{{engine.docs}}` link the engine's own `AGENTS.md`? | default: no | settled by doc: `docs/templates.md`, the placeholder table (never, 3791)
- Q2 [technical] Where does the commit of a build of `main` come from? | default: only from a checkout that can't move | settled by agent: ADR-0261 §1
- Q3 [technical] Where do the README and the skill of a module that is off come from? | default: the package of `shuyi` | settled by agent: ADR-0261 §4

## Scope

**In:**
- **`Engine` gains a released version**, and the template's dependency
  lines become `shuyi = "<version>"`. The default of a released build is
  the version `shuyi` itself was built as (the program can't know what is on
  crates.io, and the archives are built before the publish).
  - There are three kinds of build, and one source of truth:
    `crates/cli/build.rs` writes two compile-time values, the released
    version (or none) and the commit.
    1. From a crates.io package: `.cargo_vcs_info.json`, which cargo puts in
       the package's root, is there. Use its `git.sha1`. A dirty mark does
       not make it `main` (the step that fills the packaged folders may set
       it), and CI's package step fails when the sha is missing.
    2. A release archive: `binaries.yml`'s *Build shuyi* step sets
       `SHUYI_RELEASE_COMMIT` to the planned sha, only when `inputs.tag`
       isn't empty. The build script prints
       `cargo::rerun-if-env-changed=SHUYI_RELEASE_COMMIT`.
    3. Anything else is `main`, `cargo install --git --tag v0.1.0` too: its
       code may be newer than any release. It answers `main`.
  - `Engine` gets its default from those two values alone, and `shuyi
    --version` keeps its one line, which the workflows compare exactly.
  - A rehearsal has no tag, so it can force the released form (an input,
    for one).
  - `main`, a commit and a checkout stay, each asked for by name.
- **Checks of the released form.** Before the publish, `binaries.yml`'s
  `install` job runs `shuyi new probe --template grid --no-input` with this
  run's archive on each system: for a tag, `Cargo.toml` names `shuyi =
  "<version>"` and `playtest.yml` has a 40-digit ref; else both name `main`.
  This is the check that counts. After it, `release.yml`'s `installs` job on
  Linux also runs `cargo install --locked shuyi-cli`, then builds that game
  from crates.io and runs `cargo shuyi check`, `modules` and `add`.
- **`created_with` says what a second plan needs.** `CreatedWith`
  (`crates/cli/src/project.rs:188`) and `created_with`
  (`crates/cli/src/template/compose.rs:1029`) gain optional fields: `engine`
  (the release, the 40-digit commit, `main` with its commit when known, or
  `path`) and the `name`, `id` and storage folder the files were filled
  with. Today it keeps only the template, its version (1.0.0 all along) and
  the answers, so nothing can make the old files again. A game made by 0.1.0
  without them can't be updated later without being asked.
- **What else a game names the engine by**, for a released version:
  - `{{engine.docs}}`: the book and the guides at the tag, and
    `<site>/v<x.y>/llms-full.txt`, which 4250 puts there. Never the
    engine's own `AGENTS.md` (3791).
  - `{{engine_ref}}`, a workflow's `uses: …@`: the tag's commit.
    `check-pins` wants 40 digits, so a tag's name isn't enough.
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
  - A `[source]` replacement of crates.io replaces all of it, and
    `resolved_shuyi` (`catalog.rs`) runs a whole `cargo metadata`. So the
    folder holds the outside crates as well as the engine's, those of a
    module `add` turns on included, which the game's lock doesn't name
    before that. Nothing in the repository does this yet.
  - The game is one crate that depends on `shuyi`, not a full template.
  - On a machine where the outside crates can't be had offline, the test
    skips and says so. CI sets a variable that makes the skip a failure,
    as it sets `SHUYI_WORKSPACE_TESTS` for `builds.rs`' test.

**Out (do not do):**
- Putting files inside the crates' packages so that they build (4247).
  - **From 4247 (done):** the test's registry holds packages made as CI
    makes them: `cargo xtask package-files`, then `cargo package
    --allow-dirty` (ADR-0258). `shuyi-cli`'s package holds
    `docs/modules.ron` as `.package/files/modules.ron`; `shuyi`'s holds none.
- Moving a game from one version to the next (2523's skill, 2517's
  rewrite of files).
- `shuyi add <crate>@<version>` for an outside module (2526).
- Reading `created_with`'s new fields (4575 does it).
- Publishing anything (2005).

**Estimated size:** about 700 lines (code about 280, tests and workflow checks about 330, docs about 90).

## Implementation steps

1. Write the registry helper for tests: a directory source, named by a
   `[source]` replacement in the game's `.cargo/config.toml`. It holds
   what `cargo vendor` makes from the engine workspace's own `Cargo.lock`
   (every outside crate of every module, for every target), and the
   engine's packages from `cargo package`, unpacked, each with a
   `.cargo-checksum.json`. CI fetches the outside crates in a step before
   the tests; the test runs with `CARGO_NET_OFFLINE=true`. Put the
   folder's size and the step's time in the notes.
2. Make `modules` and `add` fail on it, then fix `engine_root` and
   `Catalog::read`.
3. Add the version to `Engine`, `source`, `engine_docs` and `engine_ref`,
   with `build.rs`'s two values, `created_with`'s fields and the workflow
   checks.
4. The ADR, `docs/contract.md`'s rows for `new`, `modules` and `add`, and
   the usage text.

## Acceptance criteria

- [x] On a game whose `shuyi` comes from a registry folder, `shuyi
      modules` lists every module the checkout's catalog lists, and
      `shuyi add` turns one on that was off, with its skill copied.
- [x] With one outside crate taken out of the folder, the same run fails
      naming that crate, and never reaches the network.
- [x] `shuyi new` on a released build writes a version dependency, docs
      links at that version and a 40-digit `uses:` ref. On a build of
      `main` it writes what it writes today.
- [x] A rehearsal of `binaries.yml` with the released form forced passes the
      `install` job's `shuyi new` check on each system.
- [x] A new game's `shuyi.ron` holds `created_with`'s `engine`, `name`, `id`
      and storage folder, and one without them still loads.
- [x] A game on a path or a commit gives the same answers as before.
- [x] An ADR amends ADR-0041 §4, and that ADR's status line links it.
- [x] The completion notes have a `Breaking:` line if a public item of
      `shuyi-cli` changed.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the default engine of each of the three kinds of build,
  and what the template writes for a version: the dependency lines,
  `{{engine.docs}}` and `{{engine_ref}}`.
- Property: none.
- Snapshot / integration: `new`, `modules` and `add` against the registry
  folder, with the network off.

## Completion notes

What was done:

- `crates/cli/build/released.rs` tells the three kinds of build apart, and
  `Engine`'s default reads its two values alone (ADR-0261 §1 and §2).
  `Engine::Release` holds a version and its tag's commit. New flags:
  `--engine-main` and `--engine-release <version>@<commit>`.
- `created_with` keeps `engine`, `name`, `id` and, when it isn't the id,
  `storage`.
- `cargo xtask package-files` also writes the module catalog into
  `crates/shuyi/.package/` (55 KB, 11 files), and `modules` and `add` read
  it when no checkout is around the `shuyi` crate cargo resolved.
- `scripts/check-new-game.sh` holds a new game to its `shuyi`'s engine: for
  the packaged `shuyi` in CI, for the archive on each system in
  `binaries.yml`, and for `cargo install`'s in `release.yml`, which then
  builds that game from crates.io.
- `binaries.yml` builds the released form for a tag, for its new `released`
  input (which `release.yml` always sets), and on a pull request. So this
  ticket's own pull request is the rehearsal with the form forced, with no
  draft made.

The test's registry folder: 345 outside crates and the engine's 18, 556 MB
unpacked. Making it took 28 s and the whole test 36 s, on Nick's machine
with the crates in cargo's cache.

Deviations:

- `{{engine.docs}}` links the book and the guides at the tag, not the
  engine's `AGENTS.md`: that file is for working on the engine (3791), and a
  test keeps it out of every new game.
- The registry test never makes the packages itself, as `package-files`
  writes into the checkout. It runs where `SHUYI_REGISTRY_TESTS` names their
  folder, and skips elsewhere, even where the outside crates could be had.
- `main`'s commit is kept only when cargo fetched the checkout. In a
  person's checkout the build script doesn't run at each commit, so a
  commit it wrote could be a wrong one.
- `created_with` leaves the four fields out for a commit that isn't the
  `shuyi`'s own, and for a checkout without them: an older reader refuses
  the whole file. 4575 reads what it can from the game's `Cargo.toml` and
  `app` there, or asks (written in 4575).
- ADR-0041's line naming ADR-0261 is the adr-index bot's to write, after the
  merge (ADR-0205).
- `release.yml`'s new steps on Linux after the publish run for the first
  time at the first tag. Nothing before it can have the crates on crates.io.

No break: `Engine`, `CreatedWith` and `Fill` are `#[non_exhaustive]`.

Behaviour: shuyi-cli: a `shuyi` from a release makes games on that release; one built from `main` still makes games on `main`
Behaviour: shuyi-cli: a new game's `shuyi.ron` has `engine`, `name`, `id` and `storage` in `created_with`, but for a game on an engine that may not read them
Behaviour: shuyi-cli: the command `new` prints names the engine always, `--engine-main` for `main`
Behaviour: shuyi-cli: `modules` and `add` read the `shuyi` the game's own dependency resolved to, and refuse a workspace whose members depend on two

Searched in the game's repository for `created_with`, `engine_root`,
`shuyi_cli::catalog` and `contract::new`: only its pin notes and its copy of
the `shuyi-new-game` skill name the first. It has no `created_with`.

Size: 1,630 counted lines, over by the review's fixes to code already finished and tested; the one clean split, the module catalog from `new`'s engine, would cut the registry test that runs both

Follow-ups: none
