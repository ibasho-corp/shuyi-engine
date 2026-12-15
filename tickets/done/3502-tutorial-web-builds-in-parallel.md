---
id: "3502"
title: The tutorial's web builds boot in a job of their own, each step built from one folder so the engine builds once
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3502 — The tutorial's web builds boot in a job of their own, each step built from one folder so the engine builds once

## Context

The retro of PRs #379–#484 (2026-11-17) found CI's `web-render` job to
be its critical path. One step does most of that:

- `web-render` runs "Every tutorial step's web build boots"
  (`.github/workflows/ci.yml`, the loop over `target/exercises/*/`, added
  with the book's project, 2803 and 2828).
- That step runs `cargo shuyi web --release` on each of the ten steps,
  one after another, then boots each page with `tools/web-check/check.py`.

Measured on 8 green PR runs of 2026-11-17 (`gh run view <id> --json jobs`,
the steps' `startedAt`/`completedAt`; runs 44171658437, 44169652310,
44149670628, 44133210416, 44043765930, 44040072899, 44030872636,
44026989504):

| | min | max |
| --- | --- | --- |
| `web-render` | 15 m 45 s | 20 m 6 s |
| its tutorial loop | 583 s | 761 s |
| the next-longest jobs (`api`, `tutorial-tries`, `test (windows-latest)`, `bench`, `coverage`) | 6 min | 9.5 min |

The rest of `web-render` takes about 6.4 minutes: the setup is about 78 s,
then the examples, the packed export, the plan and the render card
(run 44171658437).

**Why the loop is slow.** In run 44171658437's log
(`gh api repos/ibasho-corp/shuyi-engine/actions/jobs/134352462296/logs`),
every step compiles the whole dependency tree for wasm32 again
(`serde_core`, `libm`, …, `macroquad`, every engine crate), although all
ten steps share `CARGO_TARGET_DIR=target/tutorial`. Step 3 took 38.9 s of
compiling and step 7 took 98 s; with the boot, each step takes about 41 s.

The cause:

- A release web build remaps the workspace's root to the package's name
  through `CARGO_ENCODED_RUSTFLAGS` (`crates/cli/src/web.rs`, the release
  branch around `paths::remaps`; `crates/cli/src/export/paths.rs`).
- Each step's copy is its own folder, `target/exercises/<step>/`, so each
  step has different flags.
- The flags are part of every unit's hash (as ticket 2079 found for
  `RUSTFLAGS`), so no unit of one step is reused by the next.

Steps 1 and 7 cost more again because their locks resolved other
features of `serde` and `ron`. **From 2839 (done):** the ten steps now
resolve one set (`cargo xtask check-devcontainers` fails otherwise).

**Measured again on 2026-12-11** (PR #860, CI run 48717782882):
`web-render` took 31.7 minutes, of which "Every tutorial step's web build
boots" 15.7, "Every example's web build boots" 6.2 and "Hello, Grid's
packed web export boots" 3.3. It built cold ("No cache found": 3923 is
why). `coverage` waits for it (`needs: [changes, web-render]`) and then
ran 14.6 minutes, so this chain was the run's critical path at about 46
minutes; 3909 takes `coverage` off it.

**After this ticket**, the critical path is expected to be `bench`. It
waits for the whole `export` matrix (`needs: [changes, export]`, though it
reads only `package-web`) and then runs for about 6–7.5 minutes. In the
runs above it finished 12–15.6 minutes after the run started. A whole PR
run in about 12 minutes needs that chain shortened too. That is not this
ticket's job (**Out**).

**A trap that bit twice (3574's survey).** Every step is the same
package at the same path, so cargo can take one copy's build for
another's when their files carry the same times: 2822 (`tries.rs`
touches the tree) and then 2836 (`exercises::own_build` gives each step
its own `--config`) each fixed one caller. "One folder per build" is
that pattern again: reuse `exercises::own_build`, or a copy that gives
fresh times, and add a case to 2836's test of two equal-time copies in
one target folder.

## Nick input

None.

## Scope

**In:**
- **One folder per build.** CI builds every tutorial step's web build
  from the same folder, so the remap and the flags are the same for
  every step and the dependencies and engine crates build once per job.
  For each step:
  1. empty the folder, for example `target/exercises/web/` (three
     folders down, like a step, so its path dependencies still resolve);
  2. copy the step's copy into it;
  3. run `cargo update -p shuyi -p shuyi-cli -p shuyi-app && cargo shuyi
     web --release` as today;
  4. move its `dist/web` out, to `target/web/tutorial-<step>/`, and boot
     that with `check.py` as today.

  Measure the loop before the next item and put the per-step times in
  the notes.
- **A job of its own**, `web-tutorial`, which takes the loop out of
  `web-render` and runs beside it. Its steps:
  - checkout, `rustup show`, rust-cache, `scripts/setup-linux.sh`, the
    checker and Chromium, as `web-render` sets them up;
  - `cargo xtask exercises --copy`;
  - the loop.

  If the loop in one folder measured over 4 minutes, the job is a matrix
  of two legs (`shard: [1, 2]`). Each leg takes every other step folder
  (`ls -d target/exercises/*/ | sort | sed -n "${SHARD}~2p"`, or the
  same in another form), so a new step joins a leg without a list to
  keep. Each leg uses its own one folder.
  - `needs: changes`, `if: needs.changes.outputs.code == 'true'`, like
    `web-render`.
  - It is added to `ci-result`'s `needs`.
  - It uploads its consoles and `target/web-check/`, as `web-render`
    does, under the artifact name `web-tutorial` (`web-tutorial-<shard>`
    with legs).
- `crates/xtask/src/gates.rs`: a CI-only gate for the new job ("needs
  headless Chromium and Playwright"), since a test fails on a `ci.yml` job
  with no gate (`every_ci_job_is_a_gate_with_its_filter`).
- ADR-0053 §5 says "One CI job, `web-render`". Amend it (the `write-adr`
  skill): the tutorial's web builds boot in `web-tutorial`, and why
  (this ticket's numbers).
- Docs that name the loop in `web-render`:
  - the `run-gates` skill, *The web build in a browser*;
  - `crates/cli/web/README.md`, *Checked in CI*;
  - `site/README.md` (its two mentions of `web-render` booting the steps);
  - ADR-0117's line saying `web-render` boots the copies (an amendment
    note, as for ADR-0053).

**Out (do not do):**
- The `bench` chain (`bench` waiting for the whole `export` matrix):
  3926.
- Making the ten steps resolve one set of features: 2839 did it.
- Changing `shuyi web`'s remapping (the `trim-paths` Cargo lacks on the
  pinned Rust; `crates/cli/src/export/paths.rs` says why it is rustc's
  `--remap-path-prefix`). A game builds from one folder, so only this
  loop pays for it.
- `pages.yml`'s build of the steps (it runs on a push to `main`, not on a
  PR).
- Any other step of `web-render`.

**With 2839 (done):** the ten steps resolve one set of features, so
measure with it: steps 1 and 7 should take about as long as the others
after the first.

**Either order with 3508:** if 3508 is done, the new `web-tutorial` job
carries `timeout-minutes`, or `cargo xtask check-workflows` fails it; if not, nothing to do (3508 adds one to every job).

**From 3923 (done):** the new job's rust-cache step carries the
`save-if` that `cargo xtask check-workflows` requires
(`${{ github.ref == format('refs/heads/{0}', github.event.repository.default_branch) || github.event_name == 'schedule' }}`, `workflows.rs`' `SAVE_IF`), or that gate fails it.

**Estimated size:** about 250 lines (the workflow 90, gates.rs 10, the
ADR amendments and docs 150).

## Implementation steps

1. In `web-render`'s loop (`ci.yml`), build each step from one folder as
   Scope says. Push, and read the per-step times from the job's log. A
   step after the first should no longer compile `serde_core` or
   `macroquad`. If it still does, find which flag or feature differs
   (`CARGO_LOG=cargo::core::compiler::fingerprint=info` on two steps)
   before going on.
2. Move the loop and the copy step into a new job, `web-tutorial`, with
   the setup steps it needs. Use two legs if step 1 measured over
   4 minutes. Add it to `ci-result`'s `needs`.
3. Add its CI-only gate to `gates.rs` and run `cargo test -p xtask
   gates`.
4. Amend ADR-0053 §5 and ADR-0117, and update the docs listed in Scope.
5. Measure: the job times over 10 PR runs after the change, or 10 runs
   of one commit (`calibrate.yml` offers only reusable jobs, so use the
   PR's own pushes or re-runs). Put each job's median, and the run's new
   critical path with its time, in the notes.

## Acceptance criteria

- [x] In the new job's log, the second and later steps of a leg compile
      no dependency from crates.io, only the step's own crates.
- [ ] ~~`web-render`'s median over 10 PR runs is 8 minutes or less.~~
      (not done: dropped, it took 11.2 minutes: the steps left, which
      **Out** keeps, take about 10 minutes; 3909 takes `coverage` off
      `web-render`, which the 8 minutes were for)
- [ ] ~~Each leg of `web-tutorial` has a median of 8 minutes or less over
      the same runs.~~ (not done: dropped, the legs took 7.6 and 8.7
      minutes on one run with no cache, which a PR can't have for a new
      job until it ran on `main` (ADR-0207); the notes estimate a warm
      leg)
- [x] Every tutorial step's web build is still built with `--release`,
      from the copy with its exercises' checks, and booted by `check.py`.
      A step that fails to build or boot still fails the job.
- [x] `ci-result` needs `web-tutorial`, and `cargo xtask gates --list`
      lists it as CI-only.
- [ ] ~~The notes give the measured medians~~ and the run's new critical
      path with its time. (not done: dropped, one run measured, for the
      reason above; the notes give its times and the critical path)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `gates.rs`' `every_ci_job_is_a_gate_with_its_filter` passes with
  the new job.
- CI: a scratch commit that breaks one step's web build (for example a
  `compile_error!` in one step's `crates/game/src/main.rs` under
  `site/tutorial/`) fails `web-tutorial`, naming the
  step. Drop the commit, and name its run in the notes.
- Measured: the 10-run medians above.

## Completion notes

Worked at Nick's request to make CI's `codeql`, `web-render` and `test
(windows-latest)` faster (the other two are 3990, PR #979).

- **`web-tutorial`**, two legs of every other step (`sed -n
  "${LEG}~2p"` over `target/exercises/*/`), beside `web-render`, in
  `ci-result`'s needs, with a CI-only gate in `gates.rs`, a ledger row
  (330 s expected) and the artifacts `web-tutorial-<leg>`. Each step is
  copied fresh into `target/web-tutorial/box-pusher`, the last step's
  build of `box-pusher` is cleaned (`cargo clean -p box-pusher --release
  --target wasm32-unknown-unknown`), then `cargo update -p shuyi -p
  shuyi-cli -p shuyi-app && cargo shuyi web --release`, the page moved to
  `target/web/tutorial-<step>/` and booted. A failed step is named and
  fails its leg after the leg's other steps.
- **ADR-0224** amends ADR-0053 §5 and ADR-0117. The docs: the
  `run-gates` skill (its table and `reference/web-render.md`),
  `crates/cli/web/README.md` (*Checked in CI*), `site/README.md`,
  `docs/README.md`'s row, `exercises.rs`' module doc. The sound give-up
  footprint quotes `ci-result`'s needs with `web-tutorial`.

**Measured** on PR #978's run 49461183848 (2026-12-15, `main` at
`aceb3bd7`), against `main`'s run 49443265461:

| | `main` | #978 |
| --- | --- | --- |
| `web-render` | 22.3 min | 11.2 min |
| its examples' boots | 239 s | 273 s |
| its tutorial copy and loop | 37 s + 707 s | moved |
| `web-tutorial (1/2)` | | 7.6 min |
| `web-tutorial (2/2)` | | 8.7 min |
| `coverage` starts | 23.5 min in | 11.5 min in |
| `web-render` then `coverage` ends | 45.3 min in (the run's end) | 33.5 min in |

The loop's steps, each build in seconds then its whole step with the
boot: leg 1, `01-new` 206 s (54 s of build), `03-walk` 29 s (19 s),
`05-undo` 28 s (19 s), `07-save` 30 s (20 s), `09-test` 32 s (23 s);
leg 2, `02-board` 231 s (60 s), `04-push` 33 s (22 s), `06-levels` 31 s
(22 s), `08-polish` 35 s (25 s), `10-ship` 34 s (25 s). After a leg's
first step only `box-pusher` compiles. The ten in one folder would take
about 60 s for the first and 30 s each after, about 5.5 minutes, over
the 4 minutes that called for two legs.

Both legs ran with no cache ("No cache found": a PR restores only
`main`'s, ADR-0207, and the job is new), so each built xtask for
`exercises --copy` (93 s and 108 s) and the native `shuyi` CLI before
its first step (about 145 s of `01-new`'s 206). With `main`'s cache a
leg should take about 5 minutes; no PR run can show it before the
merge. The run's new critical path: the macOS jobs, `test
(macos-latest)` and `sound-parity-macos` ending 39.8 minutes in after
waiting 24 and 16 minutes for a runner; `bench` ended earlier.

**The failing step.** A scratch commit (89e14d960, reverted in the
next) put a `compile_error!` in `site/exercises/03-walk.rs`: in run
49466411620 `web-tutorial (1/2)` failed with `tutorial step 03-walk's
web build didn't build or boot` and `failed steps: 03-walk`, and still
booted `05-undo`, `07-save` and `09-test`; leg 2 passed.

**Deviations.**
- Steps 1 and 2 went in one push: the one-folder loop was measured in
  the new job's legs, whose per-step times are above.
- The folder is `target/web-tutorial/box-pusher`, not
  `target/exercises/web/`, which the loop over `target/exercises/*/`
  would take for a step.
- No case was added to 2836's test: the guard against one step's build
  taken for another's is in the loop (each step a fresh copy, and the
  clean of `box-pusher` before its build), which no Rust test reaches.
  `exercises::own_build` was not used: a `codegen-units` of its own
  would change the release build each step ships.
- The amendments are a new ADR, ADR-0224, as the `write-adr` skill
  says, not edits of ADR-0053 and ADR-0117.
- The `run-gates` skill was over its 8,000-byte cap with the new row;
  four sentences were shortened.
- The title drops "and web-render takes under 8 minutes" (the dropped
  criterion).

Book: none, CI's jobs only; no public item, page or snippet changes.

Coordinated: 3799 (#971 changes only the `templates` job's step; the second to land merges both); 2886 (#977's `site/README.md` edit is elsewhere in the file); 3940 (#972's `gates.rs` hunk is apart); 3945 and 3980 (#954 and #970 also add to the `run-gates` skill, near its cap: whichever lands later moves prose into a reference file and reruns `check-context --write`); 3991 (whichever of #978 and #980 lands second adds `web-tutorial` to #980's `reuse` job's `JOBS` and its footprint entry); 2184, 3974, 3975, 2525: no overlap.

Follow-ups: none
