---
id: "4210"
title: "compile-times records cargo's --timings and budgets a clean build's critical path"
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

# 4210 — compile-times records cargo's --timings and budgets a clean build's critical path

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

No workflow and no xtask command passes `--timings` (a search of
`.github/workflows` and `crates/xtask/src/compile_times.rs` finds none),
and `tools/compile-budget.ron` holds only `rebuild_over_reference` and
`dependencies` (ADR-0120). So a clean build is not budgeted, and nobody
sees its longest pole.

`dependencies` counts a new game's crates for every platform
(`compile_times.rs:378`, `cargo metadata`'s resolve). It holds Android's
crates and optional modules that a desktop build never compiles, and
doesn't say whether the game or only its tools pays for a crate. Each rise
of it was a recorded choice (the comments in the budget file); what is
missing is the number each system really compiles. That number is exact and
doesn't vary with the runner, as a time does. `tools_reuse.rs`'s `units()`
already reads it from cargo's JSON messages.

The finder's numbers: a clean build takes 83 s on Linux and 185 s on
Windows in CI, 80-86% of it codegen and link; on Windows the `windows`
crate is the pole, about 45 s at the end of the path.

This makes no build faster by itself. It is the map and the guard the
compile-time tickets need.

**Either order with 3384:** if 3384 is done, calibrate the ratios on the build it left; if not, nothing to do (3384 lowers the ratio when it lands).

**Either order with 3415:** if 3415 is done, its compile-times report
gains the top-10 units and the critical path here; if not, 3415 adds its
diagnostics beside them.

**Either order with 3517:** if 3517 is done, its crate split shows in the
critical path's chain; if not, nothing to do.

**Either order with 3383:** if 3383 is done, `compile-times` has a clean
tools build: record its timings and count its units too, as `tools:`; if
not, this ticket has the game's build alone, and 3383 adds the `tools:`
counts with its build.

Amended 2026-12-22 (audit): the units each system compiles are budgeted
too, and the tools build, which `compile-times` doesn't have, is 3383's.

## Nick input

None.

## Scope

**In:**
- `compile-times` passes `--timings` to its clean build and uploads the
  HTML report as an artifact.
- It writes the 10 slowest units and the critical-path chain (unit,
  start, duration) to the step summary.
- `tools/compile-budget.ron` gains `clean_over_reference` and
  `critical_path_over_reference`, calibrated as ADR-0120 calibrated the
  rebuild ratio (the reference build's time on the same runner).
- **The units compiled.** The clean build also runs with `--message-format
  json`, and its compiled units are held to `units: {"linux": (game: N),
  "windows": (game: N)}` in the budget, by `dependencies`' rule: over
  fails, under warns. A failure prints the counted units by package, to
  compare with `main`'s last run.
  `windows` is CI's MSVC host, so a GNU build may differ. Build scripts'
  runs aren't counted (`units()` reads the compiler's artifacts only).
  `dependencies` stays.

**Out (do not do):**
- A clean tools build (3383 does it).
- Any change to opt-levels: 3384.
- Feature variants: 4211.

## Implementation steps

1. `compile_times.rs`: add `--timings=json` (or parse `cargo build
   --timings`'s `cargo-timing.html` data) for the clean build; compute
   the critical path from units' start and duration and their
   dependencies.
2. Write the summary lines; upload `target/cargo-timings/` in the CI job.
3. The two new ratios, with values measured over 5 CI runs on each OS,
   and their check.
4. `units()` on the clean build's JSON, the count in the summary and the
   `--json` answer, and its check.

## Acceptance criteria

- [ ] **Guard:** a fixture build with one unit over `units`' number fails,
      one under warns, and a unit cargo found fresh isn't counted.
- [ ] **Guard:** CI's `compile-times` job fails when a clean build's
      ratio or its critical path's ratio is above
      `tools/compile-budget.ron`'s (a unit test with a fixture timings
      file over the budget).
- [ ] The step summary of this PR's run lists the 10 slowest units and the
      critical path, on Linux and Windows.
- [ ] The completion notes give the measured ratios and the calibration
      runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the critical path over a fixture timings file (a diamond of
  units, a long tail).
- Unit: the budget check, the units' count among it.

## Completion notes

*(Filled in by the session that completes the ticket.)*
