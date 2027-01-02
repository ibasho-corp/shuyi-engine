---
id: "3791"
title: The skill pack says what the engine has today, leads each description with when to use it, and a new game reads the book, not the engine's developer rules
type: bug
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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
- The guards: `check-skills` fails a description over 350 characters
  or one that doesn't start with "Use when" in the engine's own pack
  only (`skills/`, through the mode the engine's gate runs it in). A
  game's own skills, which `check-skills` also checks
  (`crates/cli/src/skills/tests.rs`), get a warning for either, never a
  failure, so no game's gate breaks at an engine update; a test holds
  both. Also a test that the
  file `new` writes names no repository-internal file of the engine
  (`AGENTS.md`, `tickets/`).

**Out (do not do):**
- Writing 2855's online guidance.
- The game's template `AGENTS.md` (3792).

## Implementation steps

1. Search `tickets/done` and `git log` for earlier fixes of stale "not
   yet" text in the pack; name them in the notes (the class: a skill
   that claims a missing capability the code has).
2. Edit `new.rs` and its tests.
3. Edit the two skills and `shuyi-test`; rewrite the descriptions.
4. Tighten `check-skills`; run it and `cargo xtask docs-rules`.

## Acceptance criteria

- [x] A new game's `AGENTS.md` doesn't send its agent to the engine's
      `AGENTS.md`, and a test holds it.
- [x] `shuyi-stage-field` points at `examples/snake` and stops only for
      the parked parts.
- [x] Every description leads with "Use when" within 350 characters,
      and `check-skills` fails one that doesn't.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `check-skills` on a long description and on one that opens
  with an inventory.
- Unit: `engine_docs`' three branches name no internal file.

## Completion notes

What was done:

- `shuyi new`'s `{{engine.docs}}` (`engine_docs`, `crates/cli/src/contract/new.rs`)
  no longer names the engine's `AGENTS.md` in any of its three
  branches: a game's agent reads the book and the guides (at a commit or
  in a checkout) or `llms.txt` and `llms-full.txt` (on `main`). The
  template's plans golden moves with it.
- `shuyi-stage-field` says real time on a grid is ready (ADR-0148), with
  the Snake example as its worked example (its rules, screen, tools and
  tests by file) and Trails as a second; *Steps* is no longer "meanwhile",
  and its stop ("tell the person") covers only the parked parts: free
  movement off the grid, tile collision, the camera. Its `waits_for`
  (1119, 1120, 1122) stays: they are those parked parts.
- `shuyi-net` keeps teaching lockstep and adds one paragraph naming
  `Room`, `RoomClient`, the `Director`, `crates/server` and the Trails
  example, until 2855 writes the guidance (handed over there).
- `shuyi-test` says how a tick game's rules and stage are tested (a
  `TickRecord` replayed to the same hashes, the stage at 30 and 60 frames
  a second), pointing at Snake's tests.
- All 19 descriptions open with `Use when …`, then one clause of scope,
  then `Not for …`, each at most 350 characters; what
  each dropped was already in its body. `skills/README.md` says the form.
- `check-skills`: a description that doesn't open with `Use when` or runs
  past 350 characters (`DESCRIPTION_OPENS`, `SHORT_DESCRIPTION`) is a
  problem in the engine's own pack (`Against::engine_pack`: the engine's
  test `the_skill_pack_passes_check_skills`, and the command run on
  `skills` from the engine's root) and a warning anywhere else.
  `Problem::warning` marks it; the command prints `warning:` and counts
  them apart, and exits 0 on warnings alone.

Earlier fixes of the class (a skill that claims a missing capability the
code has): 2877 (#856) fixed `shuyi-stage-field`'s "fixed point isn't
built" and added the `Skills:` line for a public API change. It didn't
hold here: Snake (2739) and Trails (2790) landed as examples over an API
that already existed, so no `Skills:` line was asked, and nothing tied an
example to the pack.

Deviations:

- The guard for that class is new: `every_example_of_the_engine_is_named_by_a_skill`
  (`crates/cli/tests/it/skills.rs`) fails when an `examples/<name>` with a
  `Cargo.toml` is named by no skill of the pack. To pass it,
  `shuyi-stage-grid` names Hello, Grid, and `shuyi-net` and
  `shuyi-stage-field` name Trails, which the ticket didn't list.
- Three descriptions first held `: `, which the frontmatter's YAML reads
  as a mapping; they were reworded.
- The engine-pack mode of the command is chosen by where it runs (the
  folder `skills` from a root holding `crates/cli/src/skills.rs`), not by
  a new flag, so no game's command line changes.

Gates: locally `cargo xtask gates --fast`, clippy and the tests of `shuyi-cli`, as the `run-gates` skill says (ADR-0166); the full list is CI's on this PR. One local test, `builds::the_workspaces_games_build_their_tools_from_its_test_build`, ran out of memory building the whole workspace on a machine shared by several sessions; CI runs it.

Guard: `a_description_opens_with_when_and_is_short_in_the_engines_pack_and_warns_in_a_games` and `check_skills_fails_a_descriptions_form_in_the_engines_pack_and_warns_in_a_games` (the form, both modes); `the_skill_pack_passes_check_skills` runs the pack in the engine's mode; `engine_docs_name_no_file_internal_to_the_engine` and `no_file_a_new_game_gets_sends_its_agent_into_the_engines_own_rules` (every file `new` writes, for each kind of engine); `every_example_of_the_engine_is_named_by_a_skill` (a capability shipped as an example that the pack doesn't name)

Follow-ups: none

Breaking: none. `skills::Problem` gains `warning` and `skills::Against`
gains `engine_pack`, both `#[non_exhaustive]`; `SHORT_DESCRIPTION` and
`DESCRIPTION_OPENS` are new.

Behaviour: shuyi-cli: `check-skills` warns (never fails) on a skill
description that doesn't open with `Use when` or is over 350 characters,
printing `<file>:1: warning: …` and `check-skills: N warning(s) in <dir>`
on stderr.

The game gates its `.claude/skills` with it (`gh search code
--repo ibasho-corp/visions-of-shuyi 'check-skills'`: game ticket 1194),
so its own skills may print warnings; its gate still passes.

Behaviour: shuyi-cli: `shuyi new` writes no "its rules" line in a new
game's `AGENTS.md`; the list under "For the engine this game builds
with, read:" starts with the book (or `llms.txt` on `main`).

Templates: none, `compose.rs` changed only its doc comment of `{{engine.docs}}` (no longer "rules"); the placeholder and the format are as they were.

Book: none, the additions are `check-skills`' own types, which no book
chapter teaches; the form of a description is in `skills/README.md`.

Coordinated: 3792 (both edit the `shuyi-gates`, `shuyi-worktrees`, `shuyi-input`, `shuyi-new-game` and `shuyi-cinematic` skills; 3791 owns every description's form and changes only line 3, and 3792 rewrites the gates and worktrees descriptions' meaning within that form along with their bodies; whoever lands second merges the hunks and re-blesses `plans.golden`)
Coordinated: 3794 (both edit `shuyi-test` and `shuyi-debug-replay`; 3791 changes their description line and one paragraph of `shuyi-test`'s step 1, lands first, and 3794 keeps the description form; whoever lands second merges the hunks)
Coordinated: no overlap with 3822, 3795, 3823, 3946, 3796, 3781

Nick input: none
