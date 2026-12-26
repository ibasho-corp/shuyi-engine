---
id: "4221"
title: A new game's rebuild after a change to `main.rs` no longer compiles the engine's loop
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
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

- [x] **Guard:** CI's `compile-times` job, at the new budget, passes on
      this PR and fails a game whose binary compiles the loop again.
- [x] The calibration's ratios on both systems are back at or under the
      calibration of 2026-11-15's.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the template job builds and tests a new game with the new
  function; the `compile-times` job measures it.

## Completion notes

The cause was the code, not the runner image: on the same CPU the ratio
rose on both systems (Windows EPYC 7763 1.20 to 1.39, Linux EPYC 9V74
1.13 to 1.33), stepping up with the engine's growth in 47 of `main`'s
`compile-times-windows-latest` artifacts. The template's binary
instantiated the engine's whole generic loop (`run_game` down through
`App<G>`) on every rebuild; locally, `-Z time-passes` on the binary gave
about 1.0 s of codegen, 0.8 s copying its codegen units to the
incremental cache and 1.6 s of link, on Nick's GNU toolchain with lld.

The template's `lib.rs` now has `pub fn run()`, which names `run_game`
with the game's types; `main.rs` is unchanged. Locally a `main.rs`
rebuild went from 2.15 s to 1.33 s, and a `lib.rs` one from about 5.1 s
to 4.4 s. Calibration run 49984921496 (20 runs of each on 7e683badb,
CI's MSVC on Windows) measured 0.172 to 0.239 on Linux and 0.338 to
0.447 on Windows, so `rebuild_over_reference` is now 0.29 and 0.54, the
highest plus 20 %; check run 49987398977 (20 more on d6e0cb471) passed
every run, at 0.174 to 0.246 and 0.356 to 0.447. A game whose binary
compiles the loop again measures
about 1.33 and 1.39 against them, and fails.

The link's own growth stays: the `windows` crate's rlib went from 4 MB to
53 MB with the features CPAL's manifest sets, which the in-house sound
needs (ADR-0203, `AGENTS.md` rule 12). It is inside the new budget.

Ticket 3968's step 1 (find the drift) is this ticket's; its text now
says so, and its calibration step starts from the new numbers.

Deviation: `run()` took the `blank` template to 223 code lines, over
`tools/line-budget.ron`'s cap of 220 (ADR-0036). `build.rs`'s four-line
`match` on `SHUYI_CONTENT` became one line that does the same
(`content.is_none().then(|| private_files(&root)).flatten()`), which
brings it back to 220.

Book: none, the book's project (`site/tutorial/`) is written by hand and keeps `main.rs` as the book teaches it; the template's new function is in `lib.rs`, which the book quotes by anchors that don't cover it.
Skills: `shuyi-new-game` names `run()` in the template's `lib.rs` and says to keep it.
Behaviour: shuyi-cli: `shuyi new` writes a `crates/game/src/lib.rs` with `pub fn run()`; an existing game can add the same function to rebuild faster, and nothing breaks without it.
Guard: CI's `compile-times` job, whose budget (0.29 on Linux, 0.54 on Windows) a game whose binary compiles the engine's loop again exceeds by more than twice
Follow-ups: none
