---
id: "3475"
title: "A game's play guide as data: play.ron names its loop, its controls, how it is won and lost, and scenarios the engine plays and judges with `shuyi verify`, in CI and over MCP"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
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
- The templates' `play.ron` (the base part's starter, the grid stage's
  three), the base `AGENTS.md`'s first line under *The tools* and the
  base `ci.yml`'s `cargo shuyi verify`, and `skills/shuyi-new-game`:
  split to 3774 at the **Split:** point below.
- Hello, Grid and snake get a `play.ron` that CI's examples job
  verifies.
- `skills/shuyi-test` (a step after 4) and `docs/contract.md`.
- 3476 (`shuyi solve`) and 3483 (frame lint) aren't done: they build on
  `shuyi_cli::expect` when they land (their tickets say so).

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

- [x] Snake's `play.ron` with the two scenarios above passes `verify`.
      Changed to expect `/scene/data/length` 4, it fails, naming the
      scenario, the pointer, the value 3 and the frame.
- [x] `verify --guide` on Hello, Grid lists its controls from its keymap.
      A key rebound in `keymap.ron` changes the guide with no other edit.
- [x] A `play.ron` with an unknown field fails `check` with its line.
- [ ] ~~A new grid game's `verify` passes, and its CI runs it.~~ (not done: moved to 3774)
- [x] MCP's `verify` tool answers as the CLI does.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `PlayFile` parsing; each `Expect` against answers.
- Integration: `verify` on the toy game and on snake; the template's
  gates.

## Completion notes

What was done:

- `shuyi_cli::expect` (`crates/cli/src/expect.rs`): `Expect` and `holds`
  moved from xtask, which imports them; `Expect` gained `pointer`,
  `words` (for the guide) and `Display` (as `play.ron` writes it), and is
  `#[non_exhaustive]`.
- `shuyi verify` (`crates/cli/src/contract/verify.rs`), `Op::Verify` in
  the CLI, the MCP server (group `test`, read-only) and the schemas:
  each scenario of `play.ron` in a fresh `GameTools::session`, its steps
  through `Session::play`, its expectations on `run`'s answer; a failure
  names the expectation, the value found and the frame's characters. A
  verdict also says `won` or `lost` when the file's `win` or `lose` held
  at its end. `--guide` answers the guide as text. `check` reads
  `play.ron` too. `docs/contract.md`'s *`verify`*.
- The guide's controls: `Controls::listed` (shuyi-ui, a defaulted trait
  method) and `GameControls::listed`, each screen's actions with the
  keymap's first layout's keys, the fixed keys, and the pad's buttons.
- Hello, Grid and snake have a `play.ron`; CI's examples step runs
  `cargo shuyi verify` on every example with one.
- The book's *Testing* (*The game's scenarios*) and *Tools for agents*,
  and `skills/shuyi-test` step 5 (1.7).

Deviations:

- **The ticket was 14 days old; fixed before the code.** `until` is
  3469's (its `until` condition), not 3472's, which has none; neither is
  done, so `verify` refuses a scenario with `until` ("needs 3469's until
  step") and 3469 now says how it takes it over. A broken `play.ron` is
  `SH2001`, the content's parse code, not `SH1001` (no project). A step
  is written as the script's RON already writes it, `act("Confirm")`,
  not `Act("Confirm")`. Snake's second scenario waits five seconds in
  place of the `until` it can't have yet.
- **`until` reads any RON value** (`ron::Value`) until 3469 gives it its
  shape, so a file written for 3469 reads today and fails with why.
- **Split at the ticket's point:** the templates' `play.ron`, the base
  `AGENTS.md` and `ci.yml` lines and `skills/shuyi-new-game` are 3774.
  The examples' `play.ron` and their CI step stay here: they were
  written and tested before the split point, and a `play.ron` no CI runs
  guards nothing.
- **The MCP tool list's budget** (`TOOLS_LIST_BUDGET`, which only goes
  down) had no room for a new tool: five script steps (`keys`, `pad`,
  `crank`, `debug`, `drop`), whose schema is in six tools, got short
  `schemars(description)`s; their rustdoc is unchanged. `verify`'s own
  description is short too.
- `--guide` lists a screen's fixed keys (`Escape` on Cancel) even beside
  no key of its own: Esc does cancel there. A layout's key that a fixed
  key of another action takes is left out.
- **From the review (CodeRabbit on #908):** each verdict keeps its run's
  `limits` (the game quit, the log dropped lines); `found` keeps a
  present `null`; a `play.ron` that is a folder or can't be read is an
  error (`SH2001`), not a missing guide; an error names the line of its
  own scenario; a `drop` path is the project's; a game that panics in a
  scenario fails it with the panic (`replay::caught`), not the answer;
  the frame's characters end at the colours' header by the rows' count;
  `verify` is on MCP's task path; a game that panics as it starts fails
  its scenario too; a `drop` that leaves the game's folder (a root, a
  drive, a `..`) is refused when the file reads, and one (or a
  `play.ron`) that leads out through a link is refused by where it
  really is; a game that quits fails a scenario that doesn't read
  `/quit`. A task on a forwarded server that a new `start` replaces is
  MCP's, for every long tool: 3782. The same panics and `drop` paths in
  `run`, `scene`, `clip` and the session's `step` are 3781.

Follow-ups: 3774, 3781, 3782

No break: `Controls::listed` is a defaulted trait method, `Op` is
`#[non_exhaustive]`, and the rest is new. The contract stays 62
(`cargo xtask contract`: no break of a client); its schemas have a new
fingerprint in `versions.json`.

Behaviour: shuyi-cli: `check` on a project reads `play.ron` at its root and fails on one that doesn't read, with its line. (Searched the game for `play.ron`: its one is a replay record a test writes in a temporary folder for `replay`, which `check` never reads.)
Behaviour: shuyi-cli, shuyi-platform: the contract's input schemas say the `keys`, `pad`, `crank`, `debug` and `drop` steps in shorter words.

Book: `testing.md` (*The game's scenarios*) and `tools-for-agents.md` (the operations and the `test` group).
Skills: `shuyi-test` 1.7 (step 5, `play.ron` and `verify`); `shuyi-new-game` waits for the template's `play.ron` (3774).
Guides: none, `verify` adds no direction, module or move under `docs/guides/`.

Game: nothing to adopt, a game gains `verify` with the pin and needs no change.

Size: 2,241 counted lines, the operation itself (`expect`, `verify`, its wiring into the CLI, MCP, `check` and the schemas, the controls' listing, and their tests: about 1,650) can't land in parts, as a `verify` with no op or no tests guards nothing, and the review's fixes (about 460 with their tests) belong with the code they fix; what could wait went to 3774 (the templates) and 3781 (the other operations' playing), and the examples' `play.ron` and CI step (about 80) were finished and tested and stay.

Coordinated: 2107 (both edit `contract/flags.rs`'s `RENAMED` and `docs/contract.md`'s flag lists, on different lines; 2107 changes no schema; the second to land merges main and keeps both)
Coordinated: 2171 (both edit `skills/shuyi-test/SKILL.md`, different sections; #901 keeps the skill at 1.6, so this PR's 1.7 stands)
Coordinated: told 2117, 3369, 3417, 2415, 2401, 2334, 2622 and 2141 (`tickets peers`); no overlap reported.
