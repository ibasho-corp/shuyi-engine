---
id: "4221"
title: A new game's rebuild after a change to `main.rs` no longer compiles the engine's loop
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4221 — A new game's rebuild after a change to `main.rs` no longer compiles the engine's loop

## Context

CI's `compile-times` job (ADR-0049, ADR-0120) holds a new `grid` game's
rebuild after a one-line change in its `src/main.rs`, as a ratio of a
fixed reference build, to `tools/compile-budget.ron`: linux 1.40,
windows 1.48. The calibration of 2026-11-15 (runs 43775373036 and
43776381949, on `9ac070d6` and `0f8c48fa`) measured 1.066–1.174 on Linux
and 1.136–1.235 on Windows. On 2026-12-17 `main` measured 1.388 on
Windows (run 49978269009) and PR #1028's merge commit 1.495, over the
budget (run 49978473657), with no change a game compiles. The file says
"a slower rebuild is found and fixed, not budgeted".

**It is the code, not the runner.** On the same CPU the ratio rose on
both systems: Windows, EPYC 7763, 1.20 (rebuild 2.66 s over 2.21 s) to
1.39 (3.48 s over 2.49 s); Linux, EPYC 9V74, 1.13 (1.04 s over 0.92 s)
to 1.33 (1.33 s over 1.00 s). The `compile-times-windows-latest`
artifacts of 47 of `main`'s runs since the calibration show it climbing
in steps as the engine grew: about 1.20 at 143 dependencies, 1.25 at
149–150, 1.30 at 159, 1.33 at 172–189, 1.39 at 229–230 (the in-house
sound, ADR-0203).

**What a `main.rs` rebuild does.** `src/main.rs` calls
`run_game(game::game())`. `run_game` is generic over the game's actions
and data (`BasicGame<A, T>`), and so is everything under it: `run_app`,
`App<G>`, the frame loop. Nothing in the game's library names
`run_game` with the game's types, so the binary crate compiles the
whole loop each time `main.rs` changes, at `opt-level` 0. The more the
engine's loop holds, the longer that takes. Measured on Nick's machine
(GNU toolchain, lld) with `-Z time-passes` on a game from `main`: the
binary's codegen about 1.0 s, copying its codegen units into the
incremental cache 0.8 s, the link 1.6 s. The link grew too: the
`windows` crate's rlib went from 4 MB to 53 MB with CPAL's features
(`Win32_System_SystemServices`, `Win32_UI_Shell_PropertiesSystem`, …),
which the in-house sound needs and which CPAL's manifest sets.

## Nick input

None.

## Scope

**In:**
- The template's game library names `run_game` with its own types
  (`pub fn run()`), so a debug build's binary reuses the library's
  copy of the loop (rustc shares generics between crates in builds that
  aren't optimized) and its rebuild compiles only `main`.
- `main.rs` stays as the book teaches it: `run_game(game::game())`.
- A new calibration with the job's own mode, and the budget set from it
  (ADR-0120 §3), lower than today's, so the gain is held.

**Out (do not do):**
- Making the engine's loop non-generic (a type-erased `App`): a far
  larger change for the same rebuild.
- CPAL's `windows` features: they are CPAL's (`AGENTS.md` rule 12), and
  the in-house sound is the default sound (ADR-0203).
- The noise rule and the weekly-runs watch: 3968.
- The book's project (`site/tutorial/`): hand-written, its rebuild not
  gated.

## Implementation steps

1. `templates/shuyi-default/base/crates/game/src/lib.rs`: `pub fn run()`
   calling `run_game(game())`, with a doc comment saying why.
2. Push, and run `gh workflow run calibrate.yml --ref
   t4221-game-rebuild-drift -f job=compile-times -f count=20`.
3. `tools/compile-budget.ron`: each OS's `rebuild_over_reference` is the
   highest ratio measured plus 20 %, with the run and the commit in its
   comment.

## Acceptance criteria

- [ ] **Guard:** CI's `compile-times` job, at the new budget, passes on
      this PR and fails a game whose binary compiles the loop again.
- [ ] The calibration's ratios on both systems are back at or under the
      calibration of 2026-11-15's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the template job builds and tests a new game with the new
  function; the `compile-times` job measures it.

## Completion notes

