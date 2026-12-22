---
id: "4247"
title: "Every published crate builds from its own package, and CI proves it"
type: infra
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4247 — Each published crate builds from its own package

## Context

Split out of 2005 on 2026-12-21, so that this work can start before the
release does (`D-2026-12-14.3`).

What crates.io gets is a crate's package: the files in its own folder
and nothing else. No engine crate has ever been compiled from one.
`.github/workflows/ci.yml`'s step *Package the engine crates together*
(the only `cargo package` in CI) runs with `--no-verify`, and its comment
says why: "the packages build only once 2005 moves templates/, targets/
and skills/ into them". `cargo publish` compiles each package before it
uploads it, so release day would find the missing files one at a time.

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

Two crates can't be compiled from their packages yet. `shuyi-app` pulls
in quad-snd and CPAL, which both say `links = "alsa"`, and only the
root's `[patch.crates-io]` settles it (ADR-0142, ADR-0152). `shuyi`
depends on `shuyi-app`. `cargo tree` with every feature shows that no
other published crate, `shuyi-cli` included, reaches either one.

## Nick input

None. quad-snd goes before the release (3079, `D-2026-12-21.2`), and this
ticket works in either order with it.

## Scope

**In:**
- **Every file a published crate reads when it builds is in its
  package.** Move or copy, file by file, whichever leaves one source of
  truth:
  - `targets/` goes into `shuyi-assets`, which owns `TargetProfile`.
    `shuyi-app`, `shuyi-playdate` and `shuyi-cli` read the profiles from
    that crate, not by a path into its folder.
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
- **CI's package step compiles the packages.** `--no-verify` goes for
  every crate but `shuyi-app` and `shuyi`. Those two keep it, in a
  command of their own, with the reason (the two `links = "alsa"`) in the
  step's comment. That build is this ticket's guard: a file read from
  outside a crate can't be there, so it fails.
- **What the build can't see:** `shuyi-app` and `shuyi` aren't compiled,
  so the guard misses them. `cargo xtask check-publish` fails when their
  `src/` or `build.rs` has an `include_str!`, `include_bytes!` or
  `shuyi_embed` path, outside tests, that leaves the crate's folder. It
  goes when they join the compiled step.
- **`shuyi` works from its package.** Compiled from the unpacked
  package, in a folder outside any checkout, it answers `new`, `docs` and
  `modules`.
- **The metadata crates.io shows:** `description`, `keywords`,
  `categories`, `readme` and `documentation` for each published crate,
  and both license files in each package. `check-publish` fails a
  published crate that lacks one.

**Out (do not do):**
- What the crates' READMEs say (2862). A crate with none gets three
  lines: what it is, that a game names `shuyi`, and the link to the docs.
- `shuyi modules` and `shuyi add` on a game whose engine comes from
  crates.io (4249).
  - **Either order with 4249:** if 4249 is done, its tests' registry
    stops passing `--no-verify`; if not, nothing to do.
- Turning `publish` on and the release workflow (4250). CI keeps its
  `sed` and `--allow-dirty` until then.
  - **Either order with 4250:** if 4250 is done, take the `--no-verify`
    out of `release.yml`'s dry run, for every crate but `shuyi-app` and
    `shuyi`; if not, nothing to do (4250's dry run compiles the packages).
- Removing the old sound library (3079).
  - **Either order with 3079:** if 3079 is done, nothing says
    `links = "alsa"` twice: `shuyi-app` and `shuyi` join the compiled
    step, and `check-publish`'s path rule above isn't needed; if not,
    3079 moves them there and removes the rule.

**Estimated size:** about 600 lines (code about 200, tests about 150, docs about 60, metadata and workflow about 190), moved and copied files aside.

## Implementation steps

1. Move `targets/` into `shuyi-assets` first. It is the only shared one.
2. Pick how `shuyi-cli`'s copies are made (a step before `cargo package`
   that fills a git-ignored folder `build.rs` reads when it is there, or
   files kept in the crate) and write it in ADR-0152 as an amendment.
3. Drop `--no-verify` and fix what the build finds, crate by crate.
4. The metadata, the licenses and the short READMEs.
5. The test that runs the packaged `shuyi`.

## Acceptance criteria

- [ ] CI's package step compiles the package of every published crate
      but `shuyi-app` and `shuyi`, and the step says why those two wait.
- [ ] A path that leaves its crate, put into `crates/cli/src` as a
      trial, fails the step. One put into `crates/app/src` fails
      `check-publish`.
- [ ] `cargo package --list` of `shuyi-cli` names one skill's
      `SKILL.md`, a page of `crates/cli/errors/` and the template's four
      hidden or script files above.
- [ ] `shuyi`, compiled from its package outside a checkout, answers
      `new`, `docs` and `modules`.
- [ ] Each published crate's package has both licenses and a README,
      and its `Cargo.toml` has the five metadata fields.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `check-publish` on a manifest with each field missing, and on a
  source line whose path leaves the crate, in a test and outside one.
- Property: none.
- Snapshot / integration: CI's package step, and the packaged `shuyi`
  run in a temporary folder.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
