---
id: "3475"
title: "A game's play guide as data: play.ron names its loop, its controls, how it is won and lost, and scenarios the engine plays and judges with `shuyi verify`, in CI and over MCP"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3475 — play.ron and `shuyi verify`

## Context

Found by the 2026-11-28 comparison of agentic engines:
- VibeGame's projects each carry a `play.md` (how to run, the core loop,
  controls, win and lose, test scenarios) that its agents read before
  testing.
- bevy_mcp_harness has `game_assert`, and Vitric has per-tick assertions
  in its gate.
- Roblox warns that its playtest subagent "can report Pass when other
  evidence shows a failure".

Shuyi's operations answer facts, and the agent judges them. Its
expectation checker exists, `Expect` with `Is`, `Has`, `Exists` and
`Holds` (`crates/xtask/src/script.rs:160`). But only the engine's skill
examples and its eval grader (`Scene(steps, has)`,
`crates/xtask/src/eval/task.rs:92`) use it. A game can't keep scenarios
that the engine plays and judges, so "it works" rests on the agent's
word. The guide an agent needs first (what the game is, how to win, how
to test) is nowhere in a game made by `shuyi new`. The template's
`AGENTS.md` is about the engine's tools.

This makes the verdict the engine's, re-run by CI, never the agent's.

## Nick input

None.

## Scope

**In:**
- **`play.ron`** at the game's root (next to `shuyi.ron`), read by the
  CLI (no `Format`: it is a tool file, as a playtest plan's data is):

  ```ron
  (
      about: "Eat food, grow, don't hit a wall or yourself.",
      win: [], // pointers that hold once won; empty: no win
      lose: [Is("/over", "true")],
      scenarios: [
          (name: "starts at three cells", steps: [act("Confirm")],
           expect: [Is("/scene/data/length", "3"), Is("/top_screen", "stage")]),
          (name: "a wall ends it", steps: [act("Confirm"), wait(5.0)],
           expect: [Is("/scene/data/over", "true")]),
      ],
  )
  ```

  - `expect` pointers read the `run` answer's `result` (`/top_screen`,
    `/screens`, `/scene/data/...`, `/events`, `/frame`, `/log`).
  - `Holds` finds an event or a word on the frame.
  - A step is written as the contract's script writes it in RON
    (`act("Confirm")`, `keys("Enter Up")`, `wait(0.5)`;
    `shuyi_platform::script::Step`), so a step has one form.
  - `until` is 3469's (its `until` condition, which isn't done): a
    scenario with one is refused with "needs 3469's until step"; the
    field reads any RON value until 3469 gives it its shape.
  - Controls are never written here: the guide lists them from the
    game's tools (`controls`, the keymap), so it never drifts.
- **`shuyi verify [--scenario <name>]... [--guide]`**, an `Op`
  (`Op::Verify`, it runs the game: `cli::runs_the_game`, `with_game`,
  MCP's `one_off`, `mcp::description`):
  - each scenario in a fresh `GameTools::session`, its steps through
    `Session::play`, then each expectation through `shuyi_cli::expect`
    (moved there from xtask; 3469, which adds `until`, isn't done, so
    `until` is refused with "needs 3469's until step", and 3469 then
    reuses this module);
  - `VerifyOutput { scenarios: Vec<ScenarioVerdict> }`, each with
    `name`, `passed`, and for a failure the first expectation that
    failed, the value found, and the frame as text;
  - the answer is ok only when every scenario passes;
  - `--guide` answers the guide as text instead: `about`, the controls
    by screen (from `GameTools::controls`), win and lose, and the
    scenarios' names and steps in words. An agent reads it first, as
    VibeGame's agents read `play.md`.
- `play.ron`'s errors carry file and line, as `check`'s do (the
  content's code `parse_ron` gives, `SH2001`);
  a missing `play.ron` is a limit, not an error. `check` reads it too,
  so a broken one fails `check`.
- **Templates:**
  - the base part writes a starter `play.ron` (one scenario: the title
    opens);
  - the grid stage's part writes three (start, a step, the goal reached
    by the solver's line, `prove_stage`'s commands as `act` steps);
  - the base `AGENTS.md` gains a first line under *The tools*: "read
    `cargo shuyi verify --guide` first; add a scenario for each thing
    the game must do, and `verify` must pass";
  - the base `ci.yml` runs `cargo shuyi verify` after the tests. This is
    data and one line of YAML, so `cargo xtask template-lines` is
    unaffected; check it.
- Hello, Grid and snake get a `play.ron` that CI's examples job
  verifies.
- `skills/shuyi-test` (a step after 4), `skills/shuyi-new-game` and
  `docs/contract.md`.

- **Either order with 3476** (`shuyi solve`; written 2026-11-28 from the analysis of other engines): 3476 builds beside this ticket and its scope says what it takes from here. If 3476 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3476 does its part when it lands).
- **Either order with 3483** (Frame lint; written 2026-11-28 from the analysis of other engines): 3483 builds beside this ticket and its scope says what it takes from here. If 3483 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3483 does its part when it lands).

**Out (do not do):**
- Scenarios from a session record: a `session` field can come later
  (2519's records).
- Assertions inside the rules' steps (Vitric's per-tick assertions over
  a record): 3477's certificates.
- A Markdown `PLAY.md` file: the guide is generated, never kept.

**Estimated size:** about 1,400 lines (code 600, tests 500, docs and
data 300).

**Split:** past 1,000 lines, split off the templates' and examples'
`play.ron` files and the CI line (the last bullets) into a ticket of
their own.

## Implementation steps

1. Read `crates/xtask/src/script.rs` (`Expect`, `holds`),
   `crates/xtask/src/eval/task.rs`, `contract/run.rs`, `contract/check.rs`
   and the `controls` method of `BasicTools` (`crates/cli/src/basic.rs`).
2. Move `Expect` and `holds` to `crates/cli/src/expect.rs`; xtask
   imports them.
3. Write `crates/cli/src/contract/verify.rs`: `PlayFile` (serde, `deny_unknown_fields`),
   `VerifyInput`, `VerifyOutput`, `ScenarioVerdict`, `verify`, `text`,
   and the guide.
4. Add `Op::Verify` everywhere `Op`s are listed (as 2527's Scope lists
   them for `soak`); regenerate the schemas and `versions.json`.
5. Write the template, example and CI changes; run the template's gates
   by hand (`templates/` is outside the workspace's fmt).

## Acceptance criteria

- [ ] Snake's `play.ron` with the two scenarios above passes `verify`.
      Changed to expect `/scene/data/length` 4, it fails, naming the
      scenario, the pointer, the value 3 and the frame.
- [ ] `verify --guide` on Hello, Grid lists its controls from its keymap.
      A key rebound in `keymap.ron` changes the guide with no other edit.
- [ ] A `play.ron` with an unknown field fails `check` with its line.
- [ ] A new grid game's `verify` passes, and its CI runs it.
- [ ] MCP's `verify` tool answers as the CLI does.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `PlayFile` parsing; each `Expect` against answers.
- Integration: `verify` on the toy game and on snake; the template's
  gates.

## Progress

- Steps 1–4: `shuyi_cli::expect` (moved from xtask), `contract/verify.rs`,
  `Op::Verify` in the CLI, MCP and schemas (contract 62, a new
  fingerprint), `check` reads `play.ron`, `Controls::listed` in shuyi-ui;
  the MCP tool list's budget kept by shorter schema words for five script
  steps. Hello, Grid's and snake's `play.ron` pass. Next: step 5, the
  templates, CI and docs.

## Completion notes
