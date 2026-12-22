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

## Nick input

None.

## Scope

**In:**
- `compile-times` passes `--timings` to its clean and tools builds and
  uploads the HTML report as an artifact.
- It writes the 10 slowest units and the critical-path chain (unit,
  start, duration) to the step summary.
- `tools/compile-budget.ron` gains `clean_over_reference` and
  `critical_path_over_reference`, calibrated as ADR-0120 calibrated the
  rebuild ratio (the reference build's time on the same runner).

**Out (do not do):**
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

## Acceptance criteria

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
- Unit: the budget check.

## Completion notes

*(Filled in by the session that completes the ticket.)*
