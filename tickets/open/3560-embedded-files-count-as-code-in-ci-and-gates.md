---
id: "3560"
title: Every file a crate builds in counts as code, in CI's path filter and in the local gates, and each local gate runs its CI job's steps
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3560 — Every file a crate builds in counts as code, in CI's path filter and in the local gates, and each local gate runs its CI job's steps

## Context

The retro of engine PRs #489–#680 (2026-11-28) found three places where
what CI and the local gates run is a hand-kept list that has drifted
from what the code reads. Each was checked again at `b5f697ce`:

- **CI's path filter misses files `shuyi-cli` compiles in.**
  `.github/workflows/changes.yml`'s classifier (the `classify` step,
  lines 104–116) sends a path to `code` only through the arm at line
  112, or the catch-all at 115. A path under `site/` that the arm
  doesn't name is `site: …` (website-only), and `*.md` is `docs: …`. Yet:
  - `crates/cli/src/contract/docs.rs:159` is
    `include_str!("../../../../site/data/how-do-i.toml")`;
  - `crates/cli/src/contract/docs/corpus.rs:165` is
    `include_str!("../../../../../site/data/engine-terms.toml")`;
  - `crates/cli/build.rs:53-56` embeds `site/content/learn/` (less
    `book/guides/**` and `errors/**`) through `shuyi_embed`, which
    `corpus.rs:24` reads as the `docs` operation's Learn pages. Those
    pages are `.md`, so they class as docs, and the rest of the folder
    as site;
  - `crates/cli/src/notices/tests.rs:316` reads `THIRD_PARTY_ASSETS.md`
    (a test, classed as docs).

  So a pull request that changes only one of these runs no `clippy` and
  no `test` of `shuyi-cli`, though the `docs` operation's answers (and
  their tests) change. `site/data/engine-terms.toml` is in the `crates`
  arm (line 106, for the `api` job, ticket 3413), but not in `code`.
  Nothing checks the arm against what the crates embed. The local gates
  read the same classifier at run time (`gates::classify`,
  `crates/xtask/src/gates.rs:585`), so they miss the same files.
- **The local rule for the gates that build games misses two root
  files.** `builds_a_game` (`gates.rs:229`) reads `GAME_FOLDERS` and
  `GAME_FILES` (`gates.rs:192-203`, ticket 3501). Neither names the
  root's `clippy.toml` or `rustfmt.toml`. The tutorial's steps
  (`site/tutorial/NN-*/`) have neither file of their own
  (`git ls-files` finds only the root's and the template's), so
  `cargo fmt` and Clippy in a step, and in its copies under
  `target/exercises/<step>/` (`crates/xtask/src/exercises.rs:8`),
  read the root's. A change to either runs no `exercises` or
  `tutorial-tries` gate locally. CI runs them on every code diff, so
  only the local run misses it.
- **A local gate's steps drift from its CI job's.** #616 (ticket 3540)
  found that the local `site` gate lacked the copy scripts that CI's
  `site` job runs before `zola check`, and added
  `the_site_gate_runs_every_copy_script_before_zola_check`
  (`gates.rs:1145`). That test covers one gate and one kind of step.
  `gates.rs` already ties each `ci.yml` job to a gate by name and its
  `if:` to an output of `changes.yml` (`gates.rs:1619`), but not a
  gate's steps to its job's `run:` lines.

Nick's decision of 2026-11-28 (no required checks on `main` day to day)
makes a missed job on a pull request matter more: nothing re-checks it
before the release.

**From 4236 and 3991 (done):** the path rules live in `ci_classify` in
`scripts/ci-changes.sh`, and its `code` arm already names
`site/content/learn/`, `site/data/how-do-i.toml` and
`THIRD_PARTY_ASSETS.md`. Of the files above, only
`site/data/engine-terms.toml` still isn't `code`. Read `changes.yml`
above as that script: the workflow only declares the outputs.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

## Nick input

None.

## Scope

**In:**
- `ci_classify`'s `code` arm (`scripts/ci-changes.sh`) names
  `site/data/engine-terms.toml`, and keeps it in `crates`. The header
  comment says why (files a crate compiles in).
- A test in `crates/xtask` that lists every file a crate compiles in
  and fails when `ci_classify` would not class it as `code`:
  - each `include_str!` and `include_bytes!` with a literal path in a
    `.rs` file under `crates/`, resolved against that file's folder;
  - each `shuyi_embed::Table::new(…).dir("…")` in a `build.rs`,
    resolved against its crate's folder, as a folder (any path under
    it, less its `.skip(…)` globs, must class as `code`; check one file
    of each kind the folder holds, as the tracked files under it).
  A path that escapes the repository, or one inside `crates/` itself,
  needs no arm (the catch-all and `crates/*` hold it); the test still
  runs them through the classifier.
- `GAME_FILES` gains `clippy.toml` and `rustfmt.toml`, and the
  `game_inputs!` text says so.
- A test that ties each gate that runs locally to its `ci.yml` job: every
  `run:` step of the job that is a `bash <path>.sh` or a `cargo xtask
  <command>` is among the gate's `steps`, in the same order, unless a
  list in the test names it with a reason (setup, an install, an upload,
  a step CI alone can run). The site gate's test of #616 then becomes a
  case of it, or is kept beside it.

**Out (do not do):**
- A narrower output that runs only `shuyi-cli`'s jobs for
  these files. They join `code`; if the extra full runs cost too much,
  3508's budget shows it first.
- Holding `builds_a_game` to every embedded folder. The five gates
  that build games (ticket 3501) need a game's inputs, and a Learn page
  or `site/data` changes the `docs` operation's answers, not whether a
  game builds; CI's `code` covers them.
- Changing what any gate or job runs, other than the steps the new
  test finds missing (each one found is added to the local gate, or
  listed with its reason).
- The `crates` output (the `api` job's filter).

**Estimated size:** about 800 lines (code 150, tests 500, docs 150).

## Implementation steps

1. `scripts/ci-changes.sh`: `site/data/engine-terms.toml` sets `code` too.
   Add a paragraph to the header comment: "`code` holds every file a
   crate compiles in (`include_str!`, `include_bytes!`, the `shuyi_embed`
   tables of a `build.rs`), checked by `embedded_files_class_as_code`."
2. Add `crates/xtask/src/embeds.rs`, `pub(crate) fn embedded(root:
   &Path) -> Result<Vec<Embedded>, String>`: walk the tracked `.rs`
   files under `crates/` (`git ls-files`, as `paths.rs` does), find each
   `include_str!("…")` and `include_bytes!("…")` with a literal string
   (skip one built with `concat!` or `format!`, such as
   `crates/xtask/src/guides.rs:53`'s doc text: only literals in code, not
   in `//` or `///` lines), and each `.dir("…")` after a
   `shuyi_embed::Table::new` in a `build.rs`, with its `.skip("…")`
   globs. Resolve each against its file's or crate's folder and make it
   relative to the root with `/` separators.
3. In `gates.rs`'s tests, `embedded_files_class_as_code`: for each
   embedded file, and for each tracked file under an embedded folder not
   matched by its skips, `ci_classify` gives `code=true` (through
   whatever `gates.rs` runs it with today). The failure lists every path
   with the file and line that embeds it, and says to add it to the `code`
   arm of `scripts/ci-changes.sh`.
4. `gates.rs`: `GAME_FILES` gains `"clippy.toml"` and `"rustfmt.toml"`
   (the array's length becomes 8), and `game_inputs!` names "the root's
   clippy.toml and rustfmt.toml". Add both to the existing table test of
   `builds_a_game`.
5. Parse `ci.yml`'s jobs' steps: a `ci_steps(ci_yml) -> BTreeMap<String,
   Vec<String>>` beside `ci_jobs` (`gates.rs:688`), each job's `run:`
   lines, a multi-line `run: |` split into its lines.
6. The test `each_local_gate_runs_its_jobs_steps`: for each gate in
   `GATES` that is not `ci_only`, take its job's run lines that start
   with `bash ` and end in `.sh`, or start with `cargo xtask `. Each must
   be in the gate's `steps` (the same command, flags allowed to differ
   only where a list in the test says why, as `--site site`), and those
   found must be in the job's order. A constant `CI_ONLY_STEPS: &[(job,
   step, why)]` lists the rest. Run it, and fix each gate it fails by
   adding the step, or list it with its reason; write each in the
   completion notes.
7. `run-gates` skill, *What runs where*: one line that the path filter
   and the gates' steps are tested against what the crates embed and
   what CI runs (this ticket). Run `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] A pull request that changes only `site/data/how-do-i.toml`,
      `site/data/engine-terms.toml`, a page under `site/content/learn/`
      or `THIRD_PARTY_ASSETS.md` classes as `code` (a test of
      `classify` over each, and the `detect` job's log on this PR shows
      the arm).
- [ ] `embedded_files_class_as_code` passes, and fails when
      `site/data/engine-terms.toml` is taken out of the arm (checked by hand, in the notes), and
      on a fixture `include_str!` of a `site/` file no arm names.
- [ ] A string inside a `//` comment or a doc comment is not read as an
      embed (a fixture).
- [ ] `builds_a_game("clippy.toml")` and `builds_a_game("rustfmt.toml")`
      are true; `builds_a_game("site/rustfmt.toml")` is false.
- [ ] `each_local_gate_runs_its_jobs_steps` passes; taking
      `bash site/copy-shots.sh` out of the `site` gate fails it, naming
      the job and the step.
- [ ] Each step the test found missing is added or listed with a reason
      in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`embeds.rs`): literals found in code, skipped in comments and in
  `concat!`; a `build.rs` table's folder and its skips; paths made
  relative with `/`.
- Unit (`gates.rs`): `embedded_files_class_as_code` over the repository;
  `classify` of each new arm's paths; `builds_a_game` of the two root
  files; `each_local_gate_runs_its_jobs_steps` over the repository and
  over a small fixture `ci.yml` with a step missing from a gate.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
