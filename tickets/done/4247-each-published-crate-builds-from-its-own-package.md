---
id: "4247"
title: "Every published crate builds from its own package, and CI proves it"
type: infra
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
---

# 4247 — Each published crate builds from its own package

## Context

Split out of 2005 on 2026-12-21, so that this work can start before the
release does (`D-2026-12-14.3`).

What crates.io gets is a crate's package: the files in its own folder
and nothing else. No engine crate has ever been compiled from one.
`.github/workflows/ci.yml`'s step *Package the engine crates together* and
`.github/workflows/release.yml`'s `package` job (`cargo publish --dry-run
--workspace --locked --no-verify`) both skip the build, and their comments
say it is for this ticket to turn on. `cargo publish` compiles each package
before it uploads it, so release day would find the missing files one at a
time.

It would find them in the wrong place too. `release.yml`'s `publish` job
gets the crates.io token first, then compiles xtask (`check-publish
--order`), then runs `cargo publish --workspace --locked` without
`--no-verify`. So the first build from the packages comes after the owner's
approval, and every dependency's build script and proc macro runs in the
one job that holds the token. ADR-0251 §1 says that everything that can
fail before the publish runs before it.

These are the files published crates read from outside their own folder
when they build, read on 2026-12-21. Tests and doc examples are left
out, since a package's build doesn't compile them.

- `crates/cli/build.rs`: `templates/shuyi-default`, `skills/`,
  `targets/`, `site/content/learn`, `site/snippets`, `site/tutorial` and
  `examples/`.
- `crates/cli/src/catalog.rs`: `docs/modules.ron` (`Concerns::embedded`)
  and `crates/shuyi/Cargo.toml`.
- `crates/cli/src/contract/docs/corpus.rs`:
  `site/data/engine-terms.toml`. `crates/cli/src/contract/docs.rs`:
  `site/data/how-do-i.toml`.
- `crates/cli/src/export/playdate.rs`:
  `crates/playdate/shim/shim.c`.
- `shuyi-cli`'s `notices.rs`: the root's `LICENSE-MIT` and
  `LICENSE-APACHE`, `crates/app`'s SDL license and `crates/assets`' CLDR
  license.
- `crates/app/src/facts.rs`: three profiles in `targets/`.
  `crates/playdate/src/backend.rs`: `targets/playdate.ron`.

Also: `cargo xtask check-publish --order` lists 18 crates. No crate's
folder holds a license file. Ten of the 18 have neither a README of their
own nor a `readme` line in `Cargo.toml`, so their crates.io page would be
empty.

No crate is held back: 3079 removed quad-snd and the root's
`[patch.crates-io]`, and all 18 crates package with `--locked`.

Amended 2026-12-22 (audit): `shuyi-app` and `shuyi` are compiled like the rest and the path rule for them is gone, and the release's `publish` job uploads without compiling.

## Nick input

None.

## Scope

**In:**
- **Every file a published crate reads when it builds is in its
  package.** Move or copy, file by file, whichever leaves one source of
  truth:
  - `targets/` goes into `shuyi-assets`, which owns `TargetProfile`.
    `shuyi-app`, `shuyi-playdate` and `shuyi-cli` read the profiles from
    that crate, not by a path into its folder.
    - **Either order with 3091:** if 3091 is done, `BUILTIN` and
      `builtin(id)` are in `crates/assets/src/target.rs`: move the folder
      and `BUILTIN`'s paths with it; if not, write both here (each
      profile's id and source, and a profile by its id), and 3091 adds
      `PlatformFacts::builtin` and moves the test files onto them.
  - `skills/` stays at the root, where the plugin's marketplace entry
    and the skill installers read it. So do `site/`, `examples/` and the
    docs' files. Their package copies are made, never edited by hand.
  - `templates/`: move them into `crates/cli`, or make a copy as for
    `skills/`. If they move, what reads them by path moves in the same
    PR: `check-toolchain`'s walk, `check-pins`, the two `directories`
    lists in `.github/dependabot.yml`, the `dependency-upkeep` skill's
    step 3 and the docs map's pair rows.
  - Hidden files are easy to lose. A test names one from each:
    `.cargo/`, `.github/`, `.devcontainer/devcontainer.json`, and
    `scripts/setup-linux.sh`.
- **CI's package step compiles the packages.** `--no-verify` goes, for
  every crate, from `ci.yml`'s step and from `release.yml`'s `package`
  job, with the comments that explain it. That build is this ticket's
  guard: a file read from outside a crate can't be there, so it fails.
  - `release.yml`'s `package` job installs only Rust today. Compiling
    `shuyi-app` needs ALSA's and udev's headers, so it runs
    `scripts/setup-linux.sh` first, as `ci.yml`'s `checks` job does.
  - The notes give the minutes this adds to `checks`, whose timeout is 45.
- **The job with the token compiles nothing.** `release.yml`'s `publish`
  runs `cargo publish --workspace --locked --no-verify`: `package` has
  built the same commit and lockfile, and `draft`, which `publish` needs,
  waits for it. `plan`, which builds xtask already, hands over
  `check-publish --order`'s list as an output, and the token step is the
  last before the upload. A re-run still leaves out the crates that are
  live.
  - A test reads `release.yml`: in the job that uses
    `crates-io-auth-action`, every `cargo publish` has `--no-verify` and no
    other `cargo` command runs; `package` has no `--no-verify`.
  - ADR-0251 gets one sentence on it.
- **`shuyi` works from its package.** Compiled from the unpacked
  package, in a folder outside any checkout, it answers `new`, `docs` and
  `modules`.
- **The metadata crates.io shows:** `description`, `keywords`,
  `categories`, `readme` and `documentation` for each published crate,
  and both license files in each package. `check-publish` fails a
  published crate that lacks one.
- **Each published crate's README says what the crate does.** crates.io
  shows the README inside the package, and a version can't be replaced, so
  the words must be right before the first release. Each README opens with
  one line on what the crate does today and, for an early one (`shuyi-net`,
  `shuyi-playdate`), what it doesn't do yet. The ten crates with none get a
  short one: that line, that a game names `shuyi`, and the link to the
  docs. `shuyi` and `shuyi-cli` use the root `README.md`, which passes as
  it is. A unit test checks that every published crate names a README, and
  that its first paragraph has none of these words, listed in the test:
  "revolutionary", "the first", "production-ready", "battle-tested",
  "community-driven", "contributions welcome", "faster than".

**Out (do not do):**
- Reading the published pages after the release (2862 does it).
- `shuyi modules` and `shuyi add` on a game whose engine comes from
  crates.io (4249).
  - **Either order with 4249:** if 4249 is done, its tests' registry
    stops passing `--no-verify`; if not, nothing to do.
- The release workflow's jobs but `plan`, `package` and `publish`.

**Estimated size:** about 650 lines (code about 150, tests about 160, docs and READMEs about 130, metadata and workflow about 210), moved and copied files aside.

## Implementation steps

1. Move `targets/` into `shuyi-assets` first. It is the only shared one.
   What reads the folder by path moves too: `GAME_FOLDERS` in
   `crates/xtask/src/gates.rs`, `crates/cli/src/mcp/forward/origin.rs`, the
   workflows and the docs' links.
2. Pick how `shuyi-cli`'s copies are made (a step before `cargo package`
   that fills a git-ignored folder `build.rs` reads when it is there, or
   files kept in the crate) and write it in ADR-0152 as an amendment.
3. Drop `--no-verify` in `ci.yml` and fix what the build finds, crate by
   crate.
4. `release.yml`'s `package`, `plan` and `publish`, and the test that
   reads them. 2005's rehearsal runs them.
5. The metadata, the licenses, the READMEs and their test.
6. The test that runs the packaged `shuyi`.

## Acceptance criteria

- [x] CI's package step and `release.yml`'s `package` job compile the
      package of every published crate, and neither says `--no-verify`
      (the PR's `checks` log shows all 18).
- [x] A path that leaves its crate, put as a trial into `crates/cli/src`
      and then into `crates/app/src`, fails CI's step.
- [x] `release.yml`'s `publish` job compiles nothing: the test fails when
      `--no-verify` is taken from it, added to `package`, or another
      `cargo` command joins the job.
- [x] `cargo package --list` of `shuyi-cli` names one skill's
      `SKILL.md`, a page of `crates/cli/errors/` and the template's four
      hidden or script files above.
- [x] `shuyi`, compiled from its package outside a checkout, answers
      `new`, `docs` and `modules`.
- [x] Each published crate's package has both licenses and a README,
      and its `Cargo.toml` has the five metadata fields.
- [x] Every published crate's README opens with what it does today, the
      early ones say what they don't do yet, and the README test fails a
      crate with no README and one with a listed word.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `check-publish` on a manifest with each field missing, and the
  check of `release.yml` on it and on the three bad copies above.
- Property: none.
- Snapshot / integration: CI's package step, and the packaged `shuyi`
  run in a temporary folder.

## Completion notes

Done on 2026-12-23. All 18 crates compile from their own packages, in a
folder outside the checkout, and CI does it on every pull request.
[ADR-0258](../../docs/adr/0258-packages-hold-what-their-build-reads.md) has
the choices, `docs/releasing.md` the use.

- **The profiles** are in `crates/assets/targets/`, embedded as
  `shuyi_assets::target::BUILTIN` and read with `builtin(id)`. Messages
  still say `targets/<id>.ron`.
- **What `shuyi-cli` embeds** is listed once, in
  `crates/cli/build/embedded.rs`. `cargo xtask package-files` copies it into
  `crates/cli/.package/` (503 files, 2.7 MB), which git ignores and the
  crate's `include` packages. The folder is hidden, so the repository's
  checks don't read the copies as docs or manifests. The package is 2.0 MB
  compressed; crates.io takes 10 MB.
- **The trials**, on Nick's machine: an `include_str!` of the root's
  `README.md` added to `crates/app/src/lib.rs`, then to
  `crates/cli/src/lib.rs`, failed the package step each time, in that
  crate.
- **The packaged `shuyi`** made a game, searched the docs and listed the
  modules from a temporary folder (`scripts/check-packaged-shuyi.sh`, a
  step of CI's `checks`). `modules` was asked on a game whose engine is the
  checkout: on one from crates.io it is 4249's.
- **The time this adds to `checks`:** 3 minutes
  ([run 51497422407](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51497422407)):
  the step took 3 min 0 s, against 3 s on `main` before, and the job 7
  minutes of its 45. Its log compiles all 18 crates.
- **Not run:** `release.yml`. A rehearsal makes a draft release and public
  attestations, so it is 2005's, as step 4 says. The new parts of its
  `package` job are CI's own commands, but `publish`'s download of the
  copies has run nowhere.

Deviations:
- The ticket asked for an amendment of ADR-0152 and a sentence in
  ADR-0251. An accepted ADR isn't edited, so both are ADR-0258, which names
  them. The `Governs:` lines of ADR-0008, 0012 and 0097 name the moved
  folder.
- Cargo calls files git ignores uncommitted changes, so the three package
  commands pass `--allow-dirty`. Each runs `git diff --exit-code HEAD`
  first. `.cargo_vcs_info.json` in `shuyi-cli`'s package says `dirty`, as
  4249 expects.
- `publish` packages `shuyi-cli` from the checkout too, so it needs the
  copies: the `package` job hands them over as an artifact.
- The license files are committed in each crate's folder, and
  `check-publish` holds them equal to the root's, so
  `tools/license-text-allow.txt` allows them.
- `templates/` stays at the root, with a copy like `skills/`.
- The `snippets` table leaves out `site/snippets/Cargo.toml`, which no page
  shows: a folder with a `Cargo.toml` is left out of a package.
- `shuyi-procgen`'s README says what it doesn't do yet too.

Size: 5,206 counted lines, 3,546 of them the two license files in 18 folders; the rest can't land apart, since CI's step only passes once every crate builds from its package
Guard: CI's step *Package the engine crates together* compiles every package outside the checkout, and `crates/xtask/src/workflows/packages.rs` fails a workflow that stops doing so
Follow-ups: none
Game: nothing to adopt, the engine's public API only gains `target::BUILTIN` and `target::builtin`, and the game names no file of `targets/` (searched `targets/desktop.ron`, `shuyi-engine/targets`, `include_str targets` and `engine_profiles` in its code: one call of `engine_profiles`, which is as it was)
Book: only its link to the profiles' folder; the line on `builtin` is in 3091's scope
Skills: none, no schema, template, format or problem code changed
Behaviour: shuyi-app: a game's program holds all seven target profiles, not three, about 4 KB more

Coordinated: told 3390, 3857, 4261, 4322 and 4514 before the first edit
(4514 owns the change-feed and `llms-full.txt` bullets of
`docs/releasing.md`, 4322 two passages of `crates/script/README.md`, 4261
the comments above `ci.yml`'s `sound-parity` job; whoever lands second
merges)
