---
id: "3488"
title: "The agent's loop on a new game: a design.ron the agent writes first, cargo shuyi check --design that says which items are met, and a bounded repair loop in the skills"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3488 — A design file, a finish line, and a bounded repair loop

## Context

Nick's measure (`docs/decisions.md`, 2026-11-25) has three numbers: the minutes to a working
game in the intended design, the follow-up prompts, and lines. 3433 counts follow-ups: a blind
player plays the game and asks for what's missing. An agent that checks the design itself,
before it ends its turn, needs fewer.

The field:
- **Wanaka's Plan Mode** refines a design doc (mechanics, the loop, an asset list) before any
  building.
- **Unity's Assistant** has a Plan mode.
- **VibeGame's** per-game `play.md` (how to run, core loop, controls, win and lose, test
  scenarios) is read first by its player agent.
- **Defold's** agent manual tells agents to run bounded repair loops, with acceptance
  criteria, timeouts and a maximum number of tries.
- **Phaser's Game Agent** runs acceptance tests before it publishes.

Shuyi today:
- The template's `AGENTS.md` and `skills/shuyi-new-game/SKILL.md` say how to build and test.
- Its *When it fails* section says what each code means. Nothing says when to stop retrying
  and change approach.
- Nothing asks the agent to write down what a one-line request left open.
- Nothing ties the request to checks.
- `shuyi new` doesn't tell the agent to read the skills, which it wrote into a subfolder the
  session didn't load at its start.

In 3432's blind start a question the agent asks is lost: the turn is non-interactive. 3459
counts a question as a miss.

## Nick input

None.

## Scope

**In:**
- **`design.ron`** at the game's root, an optional project file read with
  `deny_unknown_fields`, with a schema from `shuyi schema` like the others. Fields:
  - `request`: the words asked, as given;
  - `assumptions`: one line each, what the agent decided that the request left open;
  - `actions`: the game's action names, which are checked against the game's `ActionSet`
    (`check-keys`' reader);
  - `items`: each `Item(id, what, check)`. `what` is one player-facing line. `check` is one of:
    - `Test("<test name>")`: a test of that name exists in the workspace and passes;
    - `Script(script: "<steps>", frames: N, expect: [...])`: played as
      `run --script … --frames N` plays it, with each expectation one of `Text(contains:
      "...")` on the text frame, `Event("<name>")` among what happened, and
      `Scene(path: "/json/pointer", equals: <value>)` where the game's tools give a scene;
    - `Look("<what to look at>")`: met only by a person or a model looking at
      `cargo shuyi frame-png`; reported as `unchecked`, never `met`.
- **`cargo shuyi check --design`** (and the MCP `check` tool's `design: true`) answers each
  item `met`, `failing` (with what it saw) or `unchecked` (with why), and `ok` only when none
  fails.
  - Without `design.ron` it answers `ok` with a limit saying so.
  - A `Test` item runs `cargo test --workspace -- --exact <name>` once for all its names.
  - A `Script` item uses `run`'s machinery (`crates/cli/src/contract/run.rs`).
  - It is not a part of plain `check` and not of the template's gates, so a game with no
    design file has none to pass.
- **The template's `AGENTS.md`** gets a section *A request of one line*, of five short rules:
  1. don't ask questions: decide, and write each decision in `design.ron`'s `assumptions`;
  2. write `design.ron` before code, one item per thing the request says;
  3. build in small steps, running the checks after each;
  4. **the repair loop:** after three failed tries at the same error, stop. Search
     `cargo shuyi docs` with the error's words, read `cargo shuyi explain <code>`, then change
     approach (the short path, a smaller design). Never loosen a gate or delete a test to pass;
  5. **the finish line:** end the turn only when `cargo shuyi check --design` has no failing
     item and the gates of *The gates* pass. Then say which items are `unchecked`.
- **`skills/shuyi-new-game/SKILL.md`** gets the same loop as steps, its worked example
  (`example.ron`) gets a `design.ron` with one `Script` and one `Test` item, and the *When it
  fails* section gets the three-tries rule.
- **`shuyi new`'s answer** (`crates/cli/src/contract/new.rs`, and the human text it prints)
  ends with three next steps naming the paths in the new game:
  1. read `AGENTS.md`;
  2. read `.claude/skills/shuyi-new-game/SKILL.md`;
  3. write `design.ron`.
  The JSON answer gets them as `next`.
- Additive: a new optional file and a new flag. No API break. `Behaviour:` line: `new`'s
  answer gains `next`.

- **From 2843 (done):** the README's block *For a coding agent* and the last paragraph of `site/llms-header.md` are one text, which `cargo xtask check-readme` holds the same. 2843 left out its closing sentence, as this ticket wasn't done: add "A request of one line is built as asked, with no questions; write what you assumed in `design.ron`." at the end of both, in the same words, on the line right after the list's last item (`check-readme` reads the block to the first blank line after the list).

- **Either order with 3492** (Several agents on one game; written 2026-11-28): 3492 builds beside this ticket and its scope says what it takes from here. If 3492 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3492 does its part when it lands).

**Out (do not do):**
- A model judging `Look` items: they stay `unchecked`. 3432's judge is the blind check.
- A planning tool or MCP prompt that asks a person (3437's elicitation is `new`'s questions).
- Making `design.ron` required, or part of `cargo shuyi check` without `--design`.
- The template's game code: the template ships no `design.ron` (the line cap stays).

**Estimated size:** about 1,400 lines (code 550, tests 500, docs and data 350).

**Split:** past 900 lines, split off the `Script` checks (and their three expectations) into a
new ticket, keeping `Test` and `Look` items and the AGENTS.md loop here.

## Implementation steps

1. Add the format: `crates/cli/src/design.rs` (types, reader and schema), and its entry in
   `shuyi schema`'s list.
2. Add `check --design` in `crates/cli/src/contract/check.rs`: the `Test` items through one
   `cargo test` run, and the `Script` items through `run.rs`'s player with the expectations
   evaluated on its answer.
3. Add the MCP `check` tool's `design` field (`crates/cli/src/mcp.rs` gets it from the input
   schema).
4. Add `new`'s `next` and its human lines.
5. Write the template's `AGENTS.md` section, the skill's steps and its worked example, then
   `cargo shuyi check-skills skills` and `cargo xtask skill-examples`.
6. Write `docs/formats.md` (the file), `docs/contract.md` (the flag), and the book's chapter 10.
   Then `run-gates`.

## Acceptance criteria

- [ ] On a new `grid` game with a `design.ron` holding one `Script` item that holds and one
      that doesn't, `cargo shuyi check --design` answers `met` and `failing` (with what it
      saw), and `ok: false`.
- [ ] A `Look` item is `unchecked` with its words, and never `met`.
- [ ] An `actions` name the game lacks is an error naming the game's actions.
- [ ] Without `design.ron`, `check --design` is `ok` with a limit.
- [ ] `shuyi new`'s answer has `next` with the three paths, in the JSON and the human text.
- [ ] The template's `AGENTS.md` has *A request of one line* with the three-tries rule and the
      finish line, and the skill's worked example passes in `skill-examples`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the reader and each refusal (`deny_unknown_fields`, an empty `items`); each
  expectation on made-up `run` answers.
- Integration: `check --design` on a new game in a temp folder, met and failing; the
  `cargo test` call with two names.
- Snapshot: the human text of `check --design`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
