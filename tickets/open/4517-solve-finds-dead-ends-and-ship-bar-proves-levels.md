---
id: "4517"
title: "`shuyi solve --dead-ends` finds a level's soft lock, and `verify --complete` fails a level the solver proves can't be won"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3476"]
nick_input: none
completed:
---

# 4517 — `shuyi solve --dead-ends`, and the ship bar proves the levels

## Context

From the audit of 2026-12-22. The engine can prove two things of a
level, and no operation says either:

- **A soft lock.** `check_no_dead_ends`
  (`crates/core/src/search.rs:814-855`) proves that a level can still be
  won from every state it can reach, or gives the shortest line into a
  trap. `skills/shuyi-test/SKILL.md:303-312` and the book teach a game to
  call it. Outside the core and its tests the one caller is the book's
  snippet (`site/snippets/src/testing.rs:66`): no example, template or
  operation runs it. 3476's `shuyi solve` offers `solve` alone, and a
  level with a winning line can still trap the player beside it.
- **Each level winnable.** The ship bar's `levels` part
  (`crates/cli/src/contract/verify/ship.rs:597-625`) compares a count
  with `min`. A game of five levels whose fourth can't be won passes
  `verify --complete`. The book's box pusher proves its levels only in a
  cargo test; its `check` proves none, and its playtest plays level 1
  (`site/tutorial/10-ship/crates/game/src/tools.rs:154-187`).

3476 comes first: it makes the operation, `GameTools::solve` and
`SolveInput { stage, … }` this ticket adds to.

## Nick input

None.

## Scope

**In:**
- **`SolveInput` gains `dead_ends: bool`** (`shuyi solve --dead-ends`),
  answered from `check_no_dead_ends`, or its keyed form for a game with a
  `SearchKey`. `found` gains `live`, `dead_end` and `limit`:
  - `dead_end`: the line in as `commands` and as a `record` `replay`
    runs, with `dead` and `cut` as `Liveness::DeadEnd` has them; not ok;
  - `live`: ok;
  - `limit`: ok, with 3476's line "not proved either way".

  A `goal` on the state is refused with it (`SH0001`): the check takes an
  outcome.
- **The ship bar's `levels` part proves the levels it is told of.**
  `Levels` in `play.ron`'s `ship:` gains `stages: Vec<String>` (default
  empty), the ids `solve --stage` takes, in order:
  - each is solved for a win with the default limits, one after another;
  - `exhausted` fails `SH2209`, naming the level and the states tried;
  - fewer `stages` than `min` fails `SH2209`;
  - a level that ends in the limit passes, and the verdict names it as
    not proved;
  - with `stages` empty, or a game whose tools have no `solve`, the part
    holds as today and the verdict says that no level was proved.
- `ShipVerdict` gains an additive field for what wasn't proved, in its
  text and JSON; the JSON schema follows.
- `verify --guide` prints the levels that will be proved.
- The box pusher's `play.ron` and tools list its five levels, and its
  chapter shows `shuyi solve --dead-ends --stage 1`.
- `docs/contract.md`, `skills/shuyi-test`, `skills/shuyi-ship`, and
  `crates/cli/errors/SH2209.md`.

**Out (do not do):**
- Failing the bar on a dead end: a puzzle with an undo or a restart may
  have them. `solve --dead-ends` reports them.
- Levels in parallel: `GameTools` isn't `Sync`, and a dead-end check
  keeps up to 100,000 states and their edges.
- Tick games: 2163. Replaying a kept win: 3477.
- The template's grid stage: its luck moves every turn, so its dead-end
  check can only answer `limit`. Say so in the skill.

**Estimated size:** about 950 lines (code 350, tests 400, docs 200).

## Implementation steps

1. Read 3476's completion notes, `contract/solve.rs` and `ship.rs`.
2. Add `dead_ends` and its answers; the command line and MCP follow the
   input type.
3. Add `Levels::stages` and the proofs in `levels()`, with one progress
   line a level (`progress::report`, as `bar` does).
4. Write the fixture: three levels, the second with its goal walled off,
   the third with a corner a box can't leave.
5. The box pusher, its chapter, the docs, the skills and the schemas.
   Time `verify --complete` on it before and after.

## Acceptance criteria

- [ ] On the fixture, `verify --complete` fails `SH2209` naming level 2,
      and passes with level 2 mended.
- [ ] `solve --dead-ends --stage 3` answers `dead_end` with the shortest
      line, and `replay` runs its record.
- [ ] `solve --dead-ends` on a level with no trap answers `live`; with
      `--states 5` it answers `limit`, never `live`.
- [ ] A play guide with no `stages` gets the pass or fail it gets today,
      plus the note that no level was proved.
- [ ] `stages` naming a level the game doesn't have fails `SH2209` with
      the game's own message.
- [ ] The book's box pusher passes `verify --complete` with its five
      levels proved, and the notes have the time that adds.
- [ ] The completion notes have a `Behaviour:` line for the ship bar.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each answer of `--dead-ends`; `Levels` with and without `stages`;
  a game with no `solve`.
- Integration: the fixture through `verify --complete` and through MCP;
  the tutorial's steps.

## Completion notes

*(Filled in by the session that completes the ticket.)*
