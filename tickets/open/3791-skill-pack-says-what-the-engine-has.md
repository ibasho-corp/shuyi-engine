---
id: "3791"
title: The skill pack says what the engine has today, leads each description with when to use it, and a new game reads the book, not the engine's developer rules
type: bug
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3791 — The skill pack says what the engine has

## Context

The harness audit of 2026-12-13 (see 3945's Context) read what the
engine ships to a game's agent: the skill pack (`skills/`, 19 skills,
35,452 words) and what `shuyi new` writes. Four findings, each text
that tells a game's agent something untrue or irrelevant:

1. **A new game is sent to the engine developers' rules.**
   `crates/cli/src/contract/new.rs`'s `engine_docs` writes, in all three
   branches, "For the engine this game builds with, read: … its rules:
   `AGENTS.md`" (the engine repository's). That file is for working
   *on* the engine: one ticket at a time, `ask-nick`, ticket ids,
   Nick's machine, the command guard, `crew#` tickets. None of it
   applies to a game, and some of it contradicts how a game works. 2812
   made the link follow the engine's revision and never asked whether
   the target was right.
2. **`shuyi-stage-field` says the engine can't do what it ships.** Its
   description: "The engine doesn't build one yet … Use when a game
   needs real time (snake, …)", and its body tells the agent not to
   build such a game without telling the person. `examples/snake` is
   "Shuyi Engine's snake: a grid game in real time, on the short path"
   (ADR-0148). An agent asked for snake hedges or refuses work the
   engine supports. What is parked is free, sub-tile movement, tile
   collision and the camera.
3. **`shuyi-net` says there is no path for real-time online play.** It
   covers turn lockstep and says "What isn't built yet: a link between
   two players' machines…". `crates/net/src/room.rs` has `Room` and
   `RoomClient` for tick games, and `crates/server` exists. 2855 plans
   the full rewrite, waiting on 2787.
4. **Descriptions hide their trigger.** They run 477–876 characters
   and open with an inventory before "Use when". Harnesses cut long
   descriptions in their skill listing; this session's listing cut
   `shuyi-animate`, `shuyi-screen`, `shuyi-ship` and
   `shuyi-private-files` before their "Use when". `cargo shuyi
   check-skills` (`crates/cli/src/skills.rs`) checks the clause is
   there and the length is under `MAX_DESCRIPTION` (1,024), not where
   it is.

Also: `shuyi-test` says "A game made before its template ran `verify`
in CI has no such step", implying current templates run it; none does
until 3774.

## Nick input

None.

## Scope

**In:**
- `engine_docs` drops the "its rules" line in all three branches and
  points at the book and the guides; `crates/cli/src/contract/new/tests.rs`
  follows.
- `shuyi-stage-field`: real time on a grid is ready, with
  `examples/snake` (`TickSim`, `TickDriver`, `BasicTools::with_replay`)
  as its worked example; the "tell the person" stop is scoped to the
  parked parts; the description matches.
- `shuyi-net`: two lines saying `Room`/`RoomClient` for tick games and
  the server exist, with their paths, until 2855 writes the guidance.
- Every `skills/*/SKILL.md` description leads with "Use when …", then
  one clause of scope, then "Not for …", at most 350 characters; the
  inventory moves into the body.
- **Either order with 3774:** `shuyi-test`'s `verify` sentence implies
  templates run `verify` in CI. If 3774 is done, they do: leave it. If
  not, say no template's CI runs `verify` yet (3774 adds it and then
  says so).
- The guards: `check-skills` fails a description over 350 characters
  or one whose first sentence doesn't start with "Use"; a test that the
  file `new` writes names no repository-internal file of the engine
  (`AGENTS.md`, `tickets/`).

**Out (do not do):**
- Writing 2855's online guidance or 3774's verify step.
- The game's template `AGENTS.md` (3792).

## Implementation steps

1. Search `tickets/done` and `git log` for earlier fixes of stale "not
   yet" text in the pack; name them in the notes (the class: a skill
   that claims a missing capability the code has).
2. Edit `new.rs` and its tests.
3. Edit the two skills and `shuyi-test`; rewrite the descriptions.
4. Tighten `check-skills`; run it and `cargo xtask docs-rules`.

## Acceptance criteria

- [ ] A new game's `AGENTS.md` doesn't send its agent to the engine's
      `AGENTS.md`, and a test holds it.
- [ ] `shuyi-stage-field` points at `examples/snake` and stops only for
      the parked parts.
- [ ] Every description leads with "Use when" within 350 characters,
      and `check-skills` fails one that doesn't.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `check-skills` on a long description and on one that opens
  with an inventory.
- Unit: `engine_docs`' three branches name no internal file.

## Completion notes
