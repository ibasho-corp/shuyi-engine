---
id: "3488"
title: "The agent's loop on a new game: play.ron holds the request, the assumptions and what to look at, and the skills give a bounded repair loop that ends at cargo shuyi verify"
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

# 3488 — The request in play.ron, a finish line, and a bounded repair loop

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1). It stands beside 4907, whose *Play first* says when a scenario is owed; this ticket writes no second version of that. Name each scenario in the developer's words, and hand back the list that `verify` prints, with what failed. What changes the feel goes first, in a version of its own. Either order with 3492: if its skill is there first, add the list to its reviewer step.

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
- Every new game ships `play.ron` (3475 and 4002, done): `about`, `win`, `lose`, named
  scenarios with steps and expectations, and the `ship:` bar. `cargo shuyi verify` plays the
  scenarios and names the first expectation that failed, the value found and the frame. The
  template's `AGENTS.md`, *The gates*, says a change is done when its scenarios pass and the
  game is finished when `verify --complete` passes.
- So the checks have a home. What the file can't hold is the request as given, what the agent
  assumed, and what only an eye can judge.
- An expectation can't say "this event happened": each item of `/events` carries its frame
  (`contract/session.rs`, `Event`), and `Holds` compares a whole item (`crates/cli/src/expect.rs`).
- The template's `AGENTS.md` and `skills/shuyi-new-game/SKILL.md` say how to build and test,
  and its *When it fails* section what each code means. Nothing says when to stop retrying
  and change approach.
- `shuyi new` doesn't tell the agent to read the skills, which it wrote into a subfolder the
  session didn't load at its start.

In 3432's blind start a question the agent asks is lost: the turn is non-interactive. 3459
counts a question as a miss.

Amended 2026-12-22 (audit): `play.ron` and `verify` replace the planned `design.ron` and
`check --design`, which 3475 and 4002 had made a second copy of the same thing.

## Nick input

None.

## Scope

**In:**
- **Three optional fields of `PlayFile`** (`crates/cli/src/contract/verify.rs`; it is
  `#[non_exhaustive]`, each field `#[serde(default)]`, so additive):
  - `request`: the words asked, as given;
  - `assumptions`: one line each, what the agent decided that the request left open;
  - `looks`: one line each, what only a person or a model looking at
    `cargo shuyi frame-png` can judge.
  A game whose `play.ron` has them doesn't read on an engine older than this ticket
  (`deny_unknown_fields`): `docs/contract.md` says so.
- **`verify`** adds one line to its `limits` for each of `looks` ("not checked, look at it:
  …"), and never counts one as passed. `verify --guide` prints the request, the assumptions
  and the looks.
- **An expectation for an event**: a new kind of `Expect` (`#[non_exhaustive]`),
  `HoldsLike("/events", "{\"kind\": \"voice\", \"line\": \"hello\"}")`: the array there holds
  an object with at least these fields, whatever others it has (its frame). `Display`,
  `words` and `holds` get it.
- **The template's `AGENTS.md`** gets a section *A request of one line*, of five short rules:
  1. don't ask questions: decide, and write each decision in `play.ron`'s `assumptions`;
  2. write `request` and one scenario per thing the request says before code, and a line of
     `looks` for what no scenario can check;
  3. build in small steps, running the checks after each;
  4. **the repair loop:** after three failed tries at the same error, stop. Search
     `cargo shuyi docs` with the error's words, read `cargo shuyi explain <code>`, then change
     approach (the short path, a smaller design). Never loosen a gate or delete a test to pass;
  5. **the finish line:** end the turn only when `cargo shuyi verify` has no failing scenario
     and the fast checks of *The gates* pass; for a whole game, when `verify --complete`
     passes. Then name the `looks` nobody has checked.

  What *The gates* says already isn't said twice. The file is read whole in every session:
  `tools/context-budget.ron` caps a new game's agent files at 8,300 bytes, with 8,054 in use
  when it was last written, so trim first, and raise the cap with its reason if it is still
  over.
- **`skills/shuyi-new-game/SKILL.md`** gets the same loop as steps, its worked example
  (`example.ron`) gets a `play.ron` with a request, a scenario that holds and one look, and
  the *When it fails* section gets the three-tries rule.
- **`shuyi new`'s answer** (`crates/cli/src/contract/new.rs`, `NewOutput` and `text`)
  ends with next steps naming the paths and commands of the new game:
  1. read `AGENTS.md`;
  2. read `.claude/skills/shuyi-new-game/SKILL.md`;
  3. write the request and its scenarios in `play.ron`;
  4. run `cargo fetch` once: it needs the network, and writes to
     `~/.cargo` and `~/.rustup`, outside this folder;
  5. `cargo test --workspace`, marked "start it now, in the background if
     you can: the first build takes a minute or two" (CI's `tools-reuse`
     step, `cargo xtask tools-reuse`, holds that the tools reuse this
     build);
  6. `cargo shuyi verify --guide`;
  7. `cargo shuyi docs <words>`.

  The JSON answer gets them as `next`. The text output replaces its
  one-line-per-file list (`text`, `for file in &output.files`) with a count
  per folder; `--json` keeps every path. `next` is printed last, after the
  Shuyi Crew recommendation, so `what_new_made_reads_for_people`
  (`contract/new/tests.rs`), which pins the recommendation as the end,
  changes. Today the only word on building is a `limits` entry of `make`
  ("run `cargo test`"): a new game has no `Cargo.lock` and its engine is a
  git dependency, so an agent in a sandbox without network meets cargo's own
  error. The template's `AGENTS.md` gets no `cargo fetch` line: its byte cap
  is nearly reached.
- Additive: no API break. `Behaviour:` line: `new`'s answer gains `next`.
- **From 2843 (done):** the README's block *For a coding agent* and the last paragraph of
  `site/llms-header.md` are one text, which `cargo xtask check-readme` holds the same. 2843
  left out its closing sentence, as this ticket wasn't done: add "A request of one line is
  built as asked, with no questions; write what you assumed in `play.ron`." at the end of
  both, in the same words, on the line right after the list's last item (`check-readme` reads
  the block to the first blank line after the list).

- **Either order with 4004** (the unattended skill): if 4004 is done, move the brief, the
  assumptions and the looks from its `DESIGN.md` step into `play.ron`, and leave `DESIGN.md`
  the prose; if not, nothing to do (4004 writes that step).

**Out (do not do):**
- A second scenario file, or a `check --design`: `play.ron` and `verify` are the one place.
- A list of `cargo test` names in `play.ron`: *The gates* runs the tests already.
- A model judging `looks`: they stay unchecked. 3432's judge is the blind check.
- A hook that enforces the finish line at the end of a turn (Claude Code's `Stop` hook): a
  ticket of its own, on this one and the template's agent settings.
- A planning tool or MCP prompt that asks a person (3437's elicitation is `new`'s questions).
- Making the three fields required. The template's `play.ron` names them in a comment only.

**Estimated size:** about 570 lines (code 170, tests 200, docs and skills 200).

## Implementation steps

1. Add the three fields to `PlayFile` and `PlayFile::none`, their lines in `verify_with`'s
   limits and in `guide`.
2. Add `Expect::HoldsLike` in `crates/cli/src/expect.rs`.
3. Add `new`'s `next` and its human lines, and the file list's counts per
   folder.
4. Write the template's `AGENTS.md` section, the comment in
   `templates/shuyi-default/base/play.ron`, the skill's steps and its worked example, then
   `cargo shuyi check-skills skills`, `cargo xtask skill-examples` and `cargo xtask
   check-context`. Update `plans.golden`.
5. Write `docs/contract.md`'s *verify* and the book's chapter 10, the README's sentence, then
   `run-gates`.

## Acceptance criteria

- [ ] On a new `grid` game whose `play.ron` has a request, an assumption, one scenario that
      holds, one that doesn't and one look, `cargo shuyi verify` fails naming the scenario and
      what it saw, and its `limits` list the look as not checked.
- [ ] With the failing scenario fixed, `verify` passes and still lists the look.
- [ ] `verify --guide` prints the request, the assumptions and the looks. A `play.ron` without
      the fields reads and answers as before.
- [ ] `HoldsLike` finds an event by its kind and name whatever its frame, fails when none
      matches, and refuses a second argument that isn't a JSON object.
- [ ] `shuyi new`'s answer has `next` with the seven steps of the Scope,
      `cargo fetch` before the first build among them, in the JSON and at the
      end of the human text, and each command in it is a real one.
- [ ] The human text counts the files per folder; `--json` lists every path.
- [ ] The template's `AGENTS.md` has *A request of one line* with the three-tries rule and the
      finish line, `check-context` passes, and the skill's worked example passes in
      `skill-examples`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the fields read and left out; `HoldsLike` on made-up answers; the guide's text.
- Integration: `verify` on a game in a temp folder with a failing scenario and a look.
- Snapshot: the human text of `verify` with a look, and of `new`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
