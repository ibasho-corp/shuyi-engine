---
id: "3384"
title: "Measure what a game's dev profile should optimize: the game's own crates, the crates only the build runs, and the engine's"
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

# 3384 — Measure what a game's dev profile should optimize: the game's own crates, the crates only the build runs, and the engine's

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It timed a new game's first `check` at about 5 minutes on two cores, after a 2-minute build. So take the clean build and the first `cargo shuyi check` with cargo held to two jobs too (`CARGO_BUILD_JOBS=2`), beside the runs in *Scope*.

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`templates/shuyi-default/base/Cargo.toml.tmpl:57-59` sets
`[profile.dev.package."*"] opt-level = 2`. In a game that covers every
dependency, the engine's crates among them, and leaves out the game's own
crates. Three things about that one line are unmeasured.

1. **The game's own crates run at opt-level 0, and much of the engine
   with them.** `App<G>`, `Harness<G>`, `solve` and the bots' `play` are
   generic, so rustc compiles them in the game's crate. `check`,
   `playtest`, `autobalance` and `replay` all run in the dev profile
   (`cargo shuyi` is `cargo run … --example tools`). The research of 2905
   (`docs/research/2905-code-reload.md`) replayed a 10-minute record in
   6.76–7.04 s, and in 1.93–2.17 s with all the game's crates at
   opt-level 1: about 3.4 times faster. That is a replay through the
   whole frame loop. The solver and the bots were not measured, nor was
   the rebuild's cost ("the load hid it").
2. **Crates only the build runs are optimized too.** By Cargo's
   documented precedence a `"*"` override beats `build-override`, so
   `syn`, the derive macros and every dependency's build script build at
   level 2, where Cargo's default is 0. A `[profile.dev.build-override]`
   table alone would change nothing. The engine's own `Cargo.toml:96-98`
   has the same line. In a cold build of `shuyi-cli` on 2026-12-22
   (Nick's machine at 100 % CPU, so shares only) the sum was 1,952
   unit-seconds: `windows-sys` took 129, 124 of them codegen; `syn` 32,
   22 of them codegen; seven derive crates 216. How much of the derives'
   time is optimization is unknown: `shuyi-embed-macros`, already at
   level 0 there, took 22 s, about as long as the others.
3. **The engine's crates at level 1.** The finder measured level 2
   against 0 at 2.8–5.4x the compile time, on a machine running about 149
   other rustc processes. ADR-0049 timed the dependencies at level 1 for
   the one-line rebuild, which it didn't help; it didn't record the clean
   build's seconds. The heaviest are `shuyi-cli`, and on Windows the
   `windows` crate, at the end of the build for about 45 s (4210's
   Context).

`cargo build --timings` gives the numbers by hand, and `compile-times`
already times a clean build, so nothing has to land first.

**Either order with 4210:** if 4210 is done, read its timings here and lower its clean-build ratio to the new build; if not, 4210 calibrates its ratio on the build this ticket leaves.

**Either order with 3415:** if 3415 is done, take the rebuild after an
edit to the game's library and to its rules crate from its
`compile-times` measures, and set its budgets again if the game's crates
change level; if not, time those two edits by hand (3415 calibrates its
budgets on the setting this ticket leaves).

**Either order with 3342:** if 3342 is done, its `shuyi run --perf`
measures the runtime side here; if not, use the frame times of the
template's debug build from `shuyi run` with the perf overlay, and 3342
may reuse the findings.

Amended 2026-12-22 (audit): the game's own crates and the crates only the build runs join the measurement, before the engine's.

## Nick input

None.

## Scope

**In**, in this order, each step measured alone on CI's runners (and
Nick's machine if quiet):
- **The game's own crates**, in a new `grid` game: as today; the rules
  crate alone at 1 and at 2; the rules and game crates at 1. For each:
  - the rebuild after a one-line edit in `main.rs`, `lib.rs` and
    `crates/rules/src/lib.rs`, the last two through `cargo build` and the
    tools build;
  - the replay of a 10-minute record, `cargo shuyi check` (the solver)
    and `playtest --tries 20`.

  Debug assertions and overflow checks stay on at every setting. Use
  level 1, not 2, unless 2 is shown to keep 4221's sharing of generic
  code. Adopt a setting only if one edit followed by `check` gets faster
  in total, not only long runs, and `main.rs`'s rebuild stays within
  `rebuild_over_reference` (0.29 on Linux, 0.54 on Windows). That budget
  may be at risk: 4221's gain rests on rustc sharing generics between
  crates, which it does only in unoptimized builds.
- **The crates only the build runs**, in a new game and in the engine's
  own workspace, on a cold build:
  - `windows-sys` and `windows` at 0. Programs link these, so the
    frame-time check below applies. Part of their time may be import
    libraries (`raw-dylib`), which the level doesn't change;
  - `syn`, `proc-macro2`, `quote` and the derive crates at 0. An
    unoptimized macro expands more slowly, so also time a one-line edit
    of `shuyi-cli` and of the game's rules crate, and take the change
    only if neither gets slower.

  Named overrides don't reach the third-party build scripts. The other
  layout does (opt-level 2 in `[profile.dev]`, the members named lower),
  but then a crate the game adds is built at 2 unless it is named: try it
  only if the build scripts turn out to matter.
- **The engine's crates** in a game: `shuyi-cli` at 0 and 1, then the
  others at 1. If `shuyi-cli` alone gives most of the gain, ship that one
  line and leave the others at 2. The sound crates stay at 2.
- **The runtime side** of the last two steps: the template's debug frame
  time and sound under-runs at each setting, and the run time of
  `cargo shuyi check`, `playtest --tries 20` and `frame-png`.
- A ticket that makes some of `shuyi-cli`'s readers optional shortens the
  same build: measure on top of it if one is done.
- The template's comment over `[profile.dev]` says which code is
  optimized: today it reads as if all of the game's speed were covered.
- An ADR (`write-adr`) recording the trade-off, with the settings that
  lost, so nobody measures them again.

**Out (do not do):**
- Release profiles.
- The level of the engine workspace's own crates. Only the named
  build-side entries change in the root `Cargo.toml`.
- An `App` that isn't generic over the game (4221's Out). If the numbers
  ask for it, write a research ticket.
- A second build of the tools with `--config` from inside the running
  program: the `cargo shuyi` alias doesn't pass `GameProgram`, Windows
  refuses to replace the running tools program, and it would undo 3943's
  reuse.

## Implementation steps

1. Confirm the precedence first: `cargo build -v` on a new game shows
   `opt-level=2` for `syn`. Check that a bare name in an override covers
   both locked versions (`syn`, `thiserror-impl` and `windows-sys` have
   two each), and whether Cargo warns about a name that a `blank` game,
   or Linux, doesn't have. A new game must print no warning.
2. A script (in the scratchpad, not committed) or an xtask flag that
   builds the template with a given set of `[profile.dev]` overrides.
3. Measure *Scope*'s steps in order: clean build time, the rebuilds, the
   tools' run times, frame time (median and p99 over 600 frames), sound
   under-runs.
4. Choose; edit `Cargo.toml.tmpl`, and the root `Cargo.toml` for the
   build-side crates; the ADR, which amends ADR-0049 §3. A changed
   template also changes the `Cargo.toml` copies under `site/tutorial/`,
   `plans.golden`, the template's comment and the book's
   `fast-compiles.md`.
5. Settle the clauses.

## Acceptance criteria

- [ ] The ADR has a table for each step: the crates, the opt-level, the
      clean build's seconds, the rebuilds' seconds, and the run times,
      frame times or under-runs *Scope* asks for there.
- [ ] The notes give the time to the first `cargo test` and the first
      `cargo shuyi run` of a new game from an empty target, on Linux and
      Windows in CI, before and after.
- [ ] A new `blank` and a new `grid` game build with no Cargo warning on
      Linux and Windows.
- [ ] **Guard:** the clean-build ratio in `tools/compile-budget.ron` is
      set to the new build (by 4210 if it isn't there yet); a debug-build
      frame-time check on the template game (a CI step or a test with a
      ceiling) fails if a later change drops a hot crate's opt-level; and
      a test fails when an override names a crate that isn't in
      `Cargo.lock`.
- [ ] If the game's crates change level, `compile-times` has a row for
      the rebuild after an edit of the rules crate or the library, with a
      budget of its own (3415's rows, if they are there).
- [ ] The template change, if any, passes CI's `templates` and
      `compile-times` jobs, `main.rs`'s rebuild budget not raised.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- CI's `templates` and `compile-times` jobs.
- Unit: the overrides' names against `Cargo.lock`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
