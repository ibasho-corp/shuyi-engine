---
id: "3560"
title: Each local gate and its CI job run the same commands, and the last embedded file CI calls website-only counts as code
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

# 3560 — Each local gate and its CI job run the same commands, and the last embedded file CI calls website-only counts as code

## Context

The retro of engine PRs #489–#680 (2026-11-28) found that what CI and the
local gates run is a hand-kept list that drifts from what the code reads.
Since then 4236 and 3991 (done) moved the path rules to `ci_classify` in
`scripts/ci-changes.sh`, and 4236 added the guard
`the_paths_the_crates_name_are_code` (`crates/xtask/src/ci_reuse.rs:788`).
It reads each path in a string literal of every crate but xtask, and of the
examples, so it covers `include_str!`, `include_bytes!` and `build.rs`'s
`.dir("…")`. Three gaps are left, read from the code on 2026-12-22:

- **One embedded file isn't `code`.**
  `crates/cli/src/contract/docs/corpus.rs` compiles in
  `site/data/engine-terms.toml`. The `crates` arm names it (for the `api`
  job, ticket 3413), and the `code` arm doesn't. So a pull request that
  changes only that file runs no `clippy` and no `test`. The guard misses
  it, because its `is_code` (`ci_reuse.rs:677`) accepts any output that is
  true.
- **The local rule for the gates that build games misses two root
  files.** `GAME_FILES` (`gates.rs:276`, ticket 3501) names neither the
  root's `clippy.toml` nor `rustfmt.toml`. The tutorial's steps have
  neither of their own, so `cargo fmt` and Clippy in a step read the
  root's. CI runs those jobs on every code diff, so only the local run
  misses the change.
- **A gate's steps drift from its CI job's.**
  `every_ci_job_is_a_gate_with_its_filter` compares job names and filters,
  never commands. #616 (ticket 3540) fixed one such drift in the `site`
  gate. Today:
  - the gate `no bpy` names the job `tickets`, as `no_bpy.rs`'s module doc
    and the `run-gates` skill do, and `ci.yml` has no `check-bpy` step. The
    rule still holds in CI, through the unit test
    `no_bpy::tests::this_repository_passes` in `xtask-tests`. What is wrong
    is the job's name, and that nothing would notice the test going;
  - `wasm` runs Clippy with `--features capture` where CI has
    `capture,link` (`gates.rs:619`, `ci.yml:399`), and no `cargo shuyi
    verify` (`ci.yml:393`);
  - `site` lacks `zola check --drafts`, `cargo xtask llms`
    (`ci.yml:2497`), `node site/tests/ron-paint.mjs` and `node
    site/tests/search.mjs`;
  - both `templates` gates lack `cargo shuyi verify` and `doctor`;
  - `modules` lacks the build of each feature alone and the outside module;
  - no gate runs `template-lines --check`, `check-targets`,
    `charter --check` or `ticket-commands --check`.

The `tickets` job has run its xtask steps as `cargo xtask-process` since
3963, so a match on `cargo xtask ` with a space finds none of them.

Nick's decision of 2026-11-28 (no required checks on `main` day to day)
makes a missed job on a pull request matter more: nothing re-checks it
before the release.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

Amended 2026-12-22 (audit): the scanner of embedded files is dropped, as
4236's guard does it, and the test of steps goes both ways over every
`cargo`, `bash`, `node` and `zola` command.

## Nick input

None.

## Scope

**In:**
- `site/data/engine-terms.toml` joins `ci_classify`'s `code` arm and stays
  in `crates`. `is_code` reads the `code` output alone, so 4236's guard
  fails on the next file of this kind.
- `GAME_FILES` gains `clippy.toml` and `rustfmt.toml`, and the
  `game_inputs!` text says so.
- `ci.yml`'s `tickets` job gets the step `cargo xtask-process check-bpy`,
  beside `check-siblings` (the light build has the command).
- A test that ties each CI job to the gates that name it and aren't
  `ci_only`, both ways:
  - each cargo command (`build`, `check`, `clippy`, `test`, `fmt`,
    `shuyi`, `xtask`, and `xtask-process`, read as `xtask`) and each
    `bash <path>.sh`, `node` and `zola` line of the job's `run:` lines
    is a step of one of its gates;
  - each such step of those gates is in the job.

  A list in the test names each exception with its reason (setup, an
  install, an upload, nextest in CI for `cargo test` here (ADR-0206), a
  step only a runner can do).
- Each drift above is fixed in the gate, or listed with its reason.
- **Either order with 4284:** if 4284 is done, a job's `cargo xtask gates
  --only <gate>` counts as all of that gate's steps, in order; if not,
  4284 teaches the test that.

**Out (do not do):**
- Running the gates from `ci.yml`'s own lines. The jobs use containers,
  matrices, `jq` and a `RUSTFLAGS` that rebuilds every dependency.
- A list of every embedded file with the line that embeds it (3970 does
  it).
- A narrower output that runs only `shuyi-cli`'s jobs for these files.
- Holding `builds_a_game` to every embedded folder: a Learn page changes
  the `docs` operation's answers, not whether a game builds.
- `check-context --game`: the local `cargo xtask check-context` counts
  those rows already.

**Estimated size:** about 400 lines (code 130, tests 230, docs 40), an
estimate from the steps.

## Implementation steps

1. `scripts/ci-changes.sh`: add `site/data/engine-terms.toml` to the
   `code` arm and its comment.
2. `ci_reuse.rs`: `is_code` returns the `code` output. That file was the
   one path only the `crates` rule read, so the `d` commit of `History`
   and `a_path_only_the_crates_rule_reads_ends_the_walk` now test what
   `a_code_change_reuses_nothing_and_supersedes_every_run_going` does:
   remove both, or give the test another output's path if one is left.
3. `gates.rs`: add the two names to `GAME_FILES` and `game_inputs!`, and
   to the table test of `builds_a_game`.
4. `ci.yml`: the `check-bpy` step.
5. Parse each job's `run:` lines beside `ci_jobs`, a `run: |` split into
   its lines with `\` continuations joined. From each line take its
   command: without `(cd … &&`, `NAME=value` words, redirects and the
   closing `)`. `cargo xtask-process` reads as `cargo xtask`.
6. The test `each_gate_and_its_job_run_the_same_commands`. Several gates
   share one job, so compare the job with the union of its gates' steps.
   For `xtask` and `shuyi`, compare the command's name and not its flags
   (`--base HEAD^1`, `--summary`); for the rest, compare the whole line.
   No order: the site gate's own test keeps that. The failure names the
   job, the gate and the command.
7. Run it. Fix each gate it fails, or list the exception; write each in
   the completion notes.
8. `run-gates` skill: the features of the `wasm` Clippy line where it
   quotes them, and one line that a test holds the gates to CI's steps.
   Run `pwsh -File scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] A diff of only `site/data/engine-terms.toml` classes as `code` (a
      test), and `the_paths_the_crates_name_are_code` fails with it taken
      out of the `code` arm (a test, as
      `the_guard_fails_a_page_the_classifier_calls_site` does).
- [ ] `builds_a_game("clippy.toml")` and `builds_a_game("rustfmt.toml")`
      are true; `builds_a_game("site/rustfmt.toml")` is false.
- [ ] `each_gate_and_its_job_run_the_same_commands` passes on the
      repository. On a fixture it fails, naming the job and the command,
      for each of: a job's step in no gate, a gate's step not in its job,
      and a Clippy line whose features differ.
- [ ] Taking `check-bpy` out of `ci.yml` fails it, naming the gate.
- [ ] Each drift the Context lists is fixed, or listed with a reason in
      the test and the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ci_reuse.rs`): the guard with the new path taken out.
- Unit (`gates.rs`): `builds_a_game` of the root files; the commands read
  from a `run:` line (a loop's `(cd … && cargo shuyi check)`, a
  continuation, a redirect, `xtask-process`); the test of step 6 over the
  repository and a fixture `ci.yml`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
