---
id: "4724"
title: "The pages a release freezes say what is true once it is out, and a tag is refused while one doesn't"
type: infra
milestone: MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: sign-off
completed: 2026-12-24
---

# 4724 — The texts a release freezes, and their guard

## Context

Split out of 2005 on 2026-12-24 (`D-2026-12-14.3`): the ticket lint takes
a ticket's work only when the ticket is done, and 2005 is done after the
publish, while these texts must be on `main` before the tag. The work is
2005's *The texts, before the tag* and *A guard at the tag*, as its audit
of 2026-12-22 wrote them.

A tag fixes three copies of the texts: crates.io's pages of `shuyi` and
`shuyi-cli` (the README), the Learn pages and skills inside the 0.1.0
program, and the Release's `llms-full.txt`. Each said that the engine isn't
released.

## Nick input

**Sign-off:** this pull request merges on Nick's go for the release alone,
as the last one before the release commit. The quick start's `cargo install
--locked shuyi-cli` gets an empty placeholder until the publish.

## Scope

**In:**
- The texts, worded to hold on both sides of the tag: `README.md`, the
  book's quick start and *Before you start*, `site/content/_index.md`,
  `site/llms-header.md`, `skills/shuyi-new-game/SKILL.md`, the template's
  `Cargo.toml.tmpl`, `docs/repository.md` and `CONTRIBUTING.md`.
- 2654's hole named in five places (`D-2026-12-23.3`).
- `cargo xtask check-install --release`, run by `release.yml`'s `plan` job:
  an error on a tag, a warning in a rehearsal.

**Out (do not do):**
- The install scripts, which change after the publish, and everything else
  of 2005.

## Acceptance criteria

- [x] None of the pages listed says that the engine isn't released, and the
      quick start installs `shuyi-cli` from crates.io.
- [x] `shuyi-net` and `shuyi-server` name 2654's hole in their docs, their
      READMEs and the skill.
- [x] `cargo xtask check-install --release` passes here, and a unit test
      fails it on each phrase and on a `--git` install outside the quick
      start's *Build the tools from source*.
- [x] `release.yml`'s `plan` job runs it (a test reads the workflow).

## Tests required

- Unit: each phrase, a phrase broken over two lines, a game's own "first
  release", the `--git` line in and out of its section, the repository
  itself, and the workflow's step.

## Completion notes

Done as 2005 planned it, with these deviations:

- The quick start's *Build the tools from source* keeps the repository's
  line too, for code newer than the latest release. It also works between
  this merge and the publish, when the crates.io line doesn't.
- The guard finds a phrase broken over two lines, since two of the pages
  broke theirs so. A game's own "first release" is allowed by its file and
  its words, not by a whole file.
- The new step of `release.yml` ran green in a rehearsal on this branch, at
  `2833311fa` ([run 51639155133](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51639155133)).
  Its error on a tag has not run.

Follow-ups: none

Behaviour: shuyi-cli: a new game's `Cargo.toml` has another comment over the engine's crates, and its `shuyi-new-game` and `shuyi-net` skills other words

Coordinated: 4222 (it moves other lines of `crates/xtask/src/main.rs` and `usage.txt`; whoever lands second merges)
