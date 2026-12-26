---
id: "3498"
title: "shuyi new --template script: a game whose rules are a Rhai script that reloads while it runs, measured as its own arm of the blind benchmark against the Rust templates"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2144", "2145", "2146", "2270", "3414"]
nick_input: none
completed:
---

# 3498 — A template whose rules are a Rhai script

## Context

The analysis of other engines (2026-11-28) measured one basic place where
Shuyi is slower than the field. Arcane and ForgeAX reload a TypeScript
rules change in about 0.2 s. A Shuyi game rebuilds Rust on every change
to its rules: 40–120 s for the first build of a new game, then about 4 s
a rebuild (2905's median; 7.4–11.0 s for the tool program on a loaded
machine), and each rebuild restarts the MCP session (`start` again after
changing the game's code).

Shuyi already has a deterministic, sandboxed script language:
`shuyi-script` is Rhai, integer only, with operation and size limits
(2101; Nick's decision of 2026-11-08, ADR-0093). 2145 makes a `.rhai`
file an asset kind that reloads in a running game, and 2146 (unparked on
2026-11-28) makes a game's whole rules a script through
`ScriptedTurnRules` and `ScriptedTickSim`.

Two more pieces decide whether a rule edit really needs no build, and
both have tickets this one needs first:

- 3414 gives an MCP session the game's files from disk (its `DiskLayer`),
  and reloads a changed one at the next `step`.
- 2270's `disk-files` build embeds no file of the game. Today the
  template's `build.rs` watches `files/` and `src/lib.rs` embeds it, so
  after a script edit `cargo shuyi check`, `run`, `verify` and `cargo
  test` compile the game crate and link the tools again, which is the
  cost this template exists to remove. Only that half of 2270 (its steps
  1–6) is needed, not its bake cache.

Amended 2026-12-22 (audit): 2270 and 3414 block this ticket, so a script
edit builds nothing in a session or in a one-off command, and no second
disk layer is made here; 2144 blocks it too, for the imports and the
error codes.

The rule files under `files/rules/` import each other, and a script's
error is a problem code: both are 2144's (if it splits, the ticket that
takes the imports).

Nick, 2026-11-28 (`docs/decisions.md`, *the analysis of other engines*):
offer a script template and measure it — "Rhai template, measured". Rust
stays the default unless the benchmark shows the script path wins.

## Nick input

None. If the benchmark's rounds show the script arm winning on Nick's
first two numbers (time to a working game, follow-up prompts), the
completion notes of the round's ticket ask him whether it becomes the
default; this ticket doesn't change the default.

## Scope

**In:**
- **A template part `rules-script`**, picked by a new short name
  `script` in `templates/shuyi-default/template.ron` (`"script":
  {"perspective": ["top-down-grid"], "rules": ["script"]}`) and by a new
  question `rules` (`rust` default, `script`) shown only when a
  perspective with rules is picked (2026-11-25: prompts show only what
  can be answered).
  - The game's rules live in `files/rules/game.rhai` (and any
    `files/rules/*.rhai` it imports), run by 2146's `ScriptedTurnRules`
    for the grid stage. The Rust the game's author owns is the short
    path's few lines, capped by `cargo xtask template-lines --check`
    like the other parts (`tools/line-budget.ron`).
  - A change to a `.rhai` file reloads in a running debug build (2145)
    and in an MCP session at its next `step`, through 3414's `DiskLayer`
    like any file, with no rebuild. A one-off command (`cargo shuyi
    check`, `run`, `verify`) reads the new script and compiles nothing
    (2270's `disk-files`). A script error is a problem code with the
    file, line and column, in `check` and in `step`'s answer, and the
    game keeps the last good rules.
  - The part's `AGENTS.md` section says what goes in Rhai (the rules)
    and what stays Rust (a new module, a screen), and the template's
    `shuyi-stage-grid` skill gets a *Rules in a script* section.
- **Measured.** `shuyi new --template script` makes Hello, Grid's rules
  as a script; the eval task `box-pushing` (2524) gets a `script`
  variant graded by the same checks; 3432's arms list gains `shuyi-script`
  beside `shuyi`. **Either order with 3432:** if 3432 is done, add the
  arm to `evals/bench/bench.ron` and run one round of the existing
  briefs for both Shuyi arms; if not, nothing to do (3432 lists both
  Shuyi arms when it lands).
- **Reload time measured**: a test edits `game.rhai` in a running
  harness session and asserts the next frame runs the new rule; `bench`
  records the wall time from the edit to the new answer, in a session
  and for a one-off `cargo shuyi run`, beside a Rust rebuild's on CI's
  runner, in the completion notes.

**Out (do not do):**
- Making the script template the default (a later decision, above).
- Tick games' scripted rules template (`ScriptedTickSim` exists through
  2146; a `--template script` for the arcade part is a follow-up once
  the first round's numbers are in).
- Any language but Rhai.

**Estimated size:** about 1,200 lines (template files 300, code 350,
tests 350, docs 200), counted from the steps and doubled.

**Split:** past 1,000 lines, split off the eval variant and the
benchmark arm into a new ticket.

## Implementation steps

1. Add the `rules` question and the `rules-script` part to
   `templates/shuyi-default/template.ron`, with its files under
   `templates/shuyi-default/rules/script/`.
2. Write Hello, Grid's rules in `game.rhai` over 2146's adapter, and the
   short path's Rust that loads them (`run_game` with the script bundle).
   The foe's trip draws from a seed the script keeps in its state, with
   integer maths, as 2146's README shows: a `SimRng` in the state doesn't
   convert to a script value. So its luck differs from the Rust template's
   for the same seed. The part's `Runtime` sets `Limits` that fit the whole
   state.
3. Reload the rules: the stage's module keeps the script in 2145's
   `HotScript` and builds a new adapter from it in `Module::reloaded`.
   The MCP host gets no code of its own for scripts: 3414's reload hands
   the file over. Answer a script error as a problem code in `step`'s
   log. Then check the one-off path: the base template's `cargo shuyi`
   alias (`.cargo/config.toml`) and the game crate's dev-dependency on
   itself must both name `disk-files`, or the tools still embed the
   script (and `cargo xtask tools-reuse` fails when only one does). If
   2270 left either out, add it here, in the base template.
4. Add the `box-pushing` script variant to `evals/`, and the arm (above).
5. Write the docs: `docs/templates.md`, the part's `AGENTS.md` section,
   the skill section, and the book's *Rules* chapter's note.

## Acceptance criteria

- [ ] `shuyi new <dir> --template script` makes a game whose `cargo
      shuyi check` and `cargo test` pass, and whose rules are only in
      `files/rules/*.rhai`.
- [ ] In an MCP session, editing a rule in `game.rhai` changes the next
      `step`'s answer with no `start` and no build.
- [ ] After an edit to `game.rhai` alone, the build behind `cargo shuyi
      check` and `cargo shuyi run` compiles no unit (cargo's JSON
      messages are all `fresh`), and `run`'s answer shows the new rule.
- [ ] A syntax error in `game.rhai` answers a problem code with file,
      line and column, and the session keeps running the last good rules.
- [ ] The template's Rust stays under its line budget.
- [ ] The completion notes give the time from an edit to the new answer,
      in a session and one-off, and a Rust rebuild's time on the same
      runner.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the `rules` question appears only with a perspective that has
  rules.
- Integration: the template's CI job builds the script game, edits
  `game.rhai` and finds every unit fresh; a reload test in the harness;
  the eval variant graded.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
