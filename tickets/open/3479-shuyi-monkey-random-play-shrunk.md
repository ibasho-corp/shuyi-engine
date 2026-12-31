---
id: "3479"
title: "`shuyi monkey`: random actions through every screen of any game, crashes, error lines and stuck screens found, each shrunk to a short script"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3479 — `shuyi monkey`

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It names the gap: no playtester that ships with the engine. This is one of the pieces (with 3479, 3481, 3482, 3485 and 4065).

## Context

Found by the 2026-11-28 comparison:
- Arcane's property tests feed `randomKeys`, `randomClicks` and
  `randomActions` into the whole game and shrink a failure to the
  smallest input.
- The Unity community's "Autopilot" plays a game unattended.
- Vitric clusters soft-locks and makes each replayable.

Shuyi's random play is in the rules only: `RandomBot` over
`legal_commands`, and 2527's soak (open) over `TurnRules`. Nothing
throws random input at the **screens**: menus, options, dialogue, the
name grid, pause, a game's own screens. That is where agent-written UI
code breaks, with an index past a list's end or a screen that never
closes. A game on the short path (`BasicGame`) has no rules at all, so
nothing random touches it.

Everything needed exists:
- `Session::actions()` lists what a script's `act` may press
  (`crates/cli/src/contract/session.rs`);
- `Session::play`, `screens`, `snapshot` and `log` (with `level`)
  answer the rest.

## Nick input

None.

## Scope

**In:**
- **The op `monkey`** (`crates/cli/src/contract/monkey.rs`, `Op::Monkey`,
  runs the game; MCP's `one_off`):
  - `MonkeyInput { start: Vec<GameArg>, tries: u32 (20), seed: u64 (0),
    seconds: f32 (60), save: Option<String> }`.
  - Each try is a fresh `GameTools::session`, then a seeded walk: each
    step one of `act <action>` (the game's actions), or `wait 0.05..1.0`
    seconds, by a `SimRng` from the try's seed. A step that quits the
    game starts it again, as a player would. With 3472 done, also
    `act-down`/`act-up` pairs.
  - Findings:
    - `panic`: the session panics. Each step runs under
      `std::panic::catch_unwind` in the tool program, and the message and
      location are kept, as `replay` keeps a rules panic.
    - `error`: a log line of level `error`.
    - `stuck`: the same top screen and the same snapshot after 20
      actions in a row, none of which is `Cancel` reaching a screen
      below. A screen the game names in `MonkeyInput.still` (a credits
      roll) is let off.
    - `quit-loop`: the game quits within one second of starting, three
      times in a row.
  - **Shrinking:** ddmin over the try's steps, at most 300 candidate
    runs. A candidate counts only if it gives the same finding kind on
    the same screen. 2527's `shrink` is over commands; share its chunk
    loop (**either order with 2527:** if 2527 is done, call its
    `shuyi_core::shrink::ddmin<T: Clone>(items: Vec<T>, runs: u32,
    fails: impl FnMut(&[T]) -> Option<Vec<T>>) -> (Vec<T>, bool)`, whose
    callback returns the list that really failed, or `None`; if not,
    write it with that signature in `crates/core/src/shrink.rs`, and 2527
    uses it).
  - `MonkeyOutput { tries, steps, findings: Vec<MonkeyFinding> }`: each
    with seed, kind, screen, detail, `played`, `shrunk`, and `script`
    (the shrunk steps as the JSON `run --script` reads, so `cargo shuyi
    run --script` reproduces it). With `save`, each script is written to
    `<save>/monkey-<seed>.json`.
  - Ok when there are no findings.
- The command line: `shuyi monkey [--tries N] [--seed N] [--seconds S]
  [--still <screen>]... [--save DIR] [options]`.
- **Every game gets it:** it needs only `session`, so `BasicTools`
  offers it and the blank template's game passes it. The base template's
  `ci.yml` runs `cargo shuyi monkey --tries 10 --seconds 30`. Check
  2033's test of the gates' lists, as 2527 does for `soak`.
- `skills/shuyi-test` (a section) and `docs/contract.md`.
- **Either order with 4070:** if 4070 is done, the `panic` finding is
  made from its catch and its problem code, and `monkey` joins its test
  over the operations that play a game; if not, nothing to do (4070
  makes them when it lands).

- **Either order with 3485** (The shuyi-playtest-agent skill; written 2026-11-28 from the analysis of other engines): 3485 builds beside this ticket and its scope says what it takes from here. If 3485 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3485 does its part when it lands).

**Out (do not do):**
- Keys outside the game's actions (rule 8: games react to actions).
- The rules' own soak (2527), and tick sims (2549, parked).
- Pointer and touch input (2409, 2416).
- Coverage-guided search.

**Estimated size:** about 1,300 lines (code 600, tests 500, docs 200).

**Split:** past 1,000 lines, split off the template's CI line and the
`BasicTools` wiring into a ticket of their own.

## Implementation steps

1. Read `contract/session.rs` (`Session`), `contract/run.rs` (`played`),
   `contract/replay.rs` (its panic capture), and 2527's Scope.
2. Write `ddmin` (per the clause), then `contract/monkey.rs`.
3. Add `Op::Monkey` everywhere the ops are listed; schemas; MCP.
4. Wire `BasicTools`, Hello, Grid and the template; add the CI line.

## Acceptance criteria

- [ ] The toy game with a planted bug (a menu row whose `Confirm`
      panics after `Down` three times) is found within 20 tries, and the
      shrunk script has at most 6 steps and reproduces the panic through
      `run --script`.
- [ ] A screen that ignores every action is reported `stuck`, naming it.
- [ ] Hello, Grid and a new blank game pass `monkey --tries 10`.
- [ ] Two runs with the same seed give the same findings.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `ddmin` on lists; the walk's seed rule.
- Integration: the planted-bug toy game; Hello, Grid; the template's
  gates.

## Completion notes
