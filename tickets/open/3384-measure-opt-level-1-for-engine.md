---
id: "3384"
title: "Measure opt-level 1 for the engine crates in a game's dev profile, keeping the hot paths at 2"
type: research
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3384 — Measure opt-level 1 for the engine crates in a game's dev profile, keeping the hot paths at 2

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`templates/shuyi-default/base/Cargo.toml.tmpl:57-59` sets
`[profile.dev.package."*"] opt-level = 2`, which in a game applies to
every engine crate (they are git dependencies). The finder measured
opt-level 2 against 0 at 2.8-5.4x the compile time, on a machine running
about 149 other rustc processes; opt-level 1 was never measured. The
25-40% below is an estimate, so this is research, not a change.

`cargo build --timings` gives the numbers by hand, and `compile-times`
already times a clean build, so nothing has to land first. The two
heaviest crates are where to look: `shuyi-cli`, and on Windows the
`windows` crate, at the end of the build for about 45 s (4210's
Context).

**Either order with 4210:** if 4210 is done, read its timings here and lower its clean-build ratio to the new build; if not, 4210 calibrates its ratio on the build this ticket leaves.

**Either order with 3342:** if 3342 is done, its `shuyi run --perf`
measures the runtime side here; if not, use the frame times of the
template's debug build from `shuyi run` with the perf overlay, and 3342
may reuse the findings.

## Nick input

None.

## Scope

**In:**
- The clean build of the template at a lower opt-level, on CI's runners
  (and Nick's machine if quiet), in this order: `shuyi-cli` at 0 and 1,
  the `windows` crate at 0 and 1 on Windows, then the other engine
  crates at 1. If `shuyi-cli` alone gives most of the gain, ship that one
  line and leave the others at 2.
- The runtime side: the template's debug frame time and sound under-runs
  at each setting, and the run time of `cargo shuyi check`, `playtest
  --tries 20` and `frame-png`, so slower tools are seen.
- A ticket that makes some of `shuyi-cli`'s readers optional shortens the
  same build: measure on top of it if one is done.
- Set opt-level 1 in the template only where frames hold; the sound
  crates stay at 2.
- An ADR (`write-adr`) recording the trade-off.

**Out (do not do):**
- Release profiles.
- The engine workspace's own dev profile.

## Implementation steps

1. A script (in the scratchpad, not committed) or an xtask flag that
   builds the template clean with `[profile.dev.package.<crate>]`
   overrides.
2. Measure each crate in *Scope*'s order: clean build time, frame
   time (median and p99 over 600 frames), sound under-runs.
3. Choose; edit `Cargo.toml.tmpl`; the ADR.
4. Settle the 4210 clause.

## Acceptance criteria

- [ ] The ADR has a table: crate, opt-level, clean build seconds, frame
      median and p99, under-runs.
- [ ] The notes give the time to the first `cargo test` and the first
      `cargo shuyi run` of a new game from an empty target, on Linux and
      Windows in CI, before and after.
- [ ] **Guard:** the clean-build ratio in `tools/compile-budget.ron` is
      set to the new build (by 4210 if it isn't there yet), and a debug-build frame-time check on the
      template game (a CI step or a test with a ceiling) fails if a later
      change drops a hot crate's opt-level.
- [ ] The template change, if any, passes CI's `templates` job.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- CI's `templates` and `compile-times` jobs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
