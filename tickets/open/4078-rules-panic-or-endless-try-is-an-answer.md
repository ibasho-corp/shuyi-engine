---
id: "4078"
title: "A rules panic or an endless try is an answer that names its seed in playtest and autobalance, and replay stops at a tick game's panicking step"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/replay.rs", "crates/cli/src/contract/playtest.rs", "crates/cli/src/contract/autobalance.rs", "crates/cli/src/pool.rs", "crates/core/src/bots.rs"]
---

# 4078 — A rules panic or an endless try is an answer

## Context

Found by the audit of 2026-12-21, by reading the code. The tools that
play a game's rules thousands of times are where its bugs show first. Two
kinds of bug take the whole tool down and leave nothing to repeat.

**A panic in the rules.**

- `replay` on a turn game catches it: `turns` wraps `state.apply` in
  `caught` (`crates/cli/src/contract/replay.rs:332`). On a tick game,
  `ticks` calls `sim.step(input)` bare (line 416). `docs/contract.md`
  (*replay*) promises that a panic in the rules stops the run at its step
  for both. `replay --crash` on a tick game's report dies as well.
- `playtest` and `autobalance` catch nothing. `pool.rs` resumes a
  worker's panic on the calling thread, so the tool program dies. The
  entrant and the seed are lost, and so are all the tries that went well.
- `RandomBot::choose` panics too when a game that isn't over lists no
  legal command (`crates/core/src/bots.rs:326`).

**A try that never ends.** `play_loop` (`bots.rs:276`) runs while there
is no outcome and `turn() <= limit`. A bot that keeps choosing a command
the game accepts but that doesn't end the turn (open a door, close it)
loops forever. `--time` stops only new tries from starting, so it doesn't
help.

`verify` catches both kinds of panic already, with the same `caught`.

Amended 2026-12-22 (audit): a tick game's record made by `TickDriver`
holds the panicking step only with 4336, and a broken try stays listed
beside 4507's cut.

## Nick input

None.

## Scope

**In:**
- **`replay::ticks`** stops at the panicking step with `panic` set, as
  `turns` does, and has no outcome. `replay --crash` then works on a tick
  game's record that holds the panicking step. The step's hash is of the
  simulation as the panic left it, and a second panic while hashing is
  caught too. A record made by `TickDriver` doesn't hold that step today:
  it pushes the input after `sim.step` returns
  (`crates/ui/src/tick.rs:315-318`).
- **A panic in a try** of `playtest` or `autobalance` makes the answer not
  ok. It names the entrant, the seed, the message, the place
  (`file:line:column`) and the command that plays that try alone
  (`playtest --entrant <name> --tries 1 --seed <n>`). For `autobalance`
  it names the knob settings too, since the stage had been changed.
- **`playtest` keeps the rest.** The other tries end and are reported.
  The checks aren't judged on a run with a broken try, and the run stays
  out of the history.
- **A limit on commands within one turn**, 10,000 unless the plan says
  another number. Past it the try ends and is reported the same way, with
  its last few commands. The limit is on one turn, not on the whole try,
  because an idle game's try is millions of turns long (4050).
- **No legal command** in a game that isn't over is reported the same way,
  as a stalemate, not as a panic.
- `docs/contract.md`, and the `shuyi-balance-bots` and
  `shuyi-debug-replay` skills.

- **Either order with 4070** (`run`, `scene`, `clip` and `compare` answer a
  panic): if 4070 is done, its test over every operation that plays a game
  runs this ticket's three as well; if not, nothing to do (4070 writes
  that test).
- **Either order with 2527:** if 2527 is done, move its soak onto this
  ticket's limit of commands within one turn, since its loop also stops
  only on the turn or the outcome; if not, nothing to do (2527 uses the
  limit this ticket adds).
- **Either order with 4507:** if 4507 is done, a try that broke is always
  among the tries an answer lists, whatever `keep_tries` says, and the
  criterion "still lists the other 19 tries" passes `keep_tries: 20`; if
  not, nothing to do (4507 does both).
- **Either order with 4336** (a tick game's record ends with the step that
  panicked): if 4336 is done, a record made by `TickDriver` holds the
  panicking step: add the case that plays such a record through `replay
  --crash` and stops at its last step; if not, build this ticket's records
  by hand, and 4336 makes the driver's hold that step.

**Out (do not do):**
- Stopping one `choose` or `apply` call that never returns.
- Shrinking a failing try (2527), and random play through the screens
  (3479).

**Estimated size:** about 700 lines (code 300, tests 320, docs 80).

## Implementation steps

1. Put the limit in `play_loop`. `Report` is public, has only public
   fields and isn't `#[non_exhaustive]`, so a game may build one: don't
   add a field to it. `Tries` and `PlaytestError` are
   `#[non_exhaustive]` and can grow. Choose the smallest addition, and
   write the `Breaking:` line if one is left.
2. Catch the panic around one try in `contract/playtest.rs`'s `played`,
   which `autobalance` calls too, so `pool.rs` needs no change.

## Acceptance criteria

- [ ] `replay` on a tick record whose simulation panics at step 40 answers not ok, with `panic` at step 40, and `replay --crash` compares its place with the report's.
- [ ] A playtest of 20 tries where seed 7 panics answers not ok, names seed 7 and the entrant, and still lists the other 19 tries.
- [ ] The command it names, run alone, hits the same panic.
- [ ] A bot that repeats a free command ends its try at the limit, in `playtest` and in `autobalance`.
- [ ] A game with no legal command and no outcome is reported as a stalemate with its seed.
- [ ] A game whose tries all end gives the same report as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the limit at its edge; a turn that takes many commands but ends.
- Integration: the cases above through the contract's fake game.
- **Guard:** one table test plays four bad games (a turn game that panics,
  a tick game that panics, a bot that repeats a free command, a
  stalemate) through `playtest`, `autobalance` and `replay` wherever each
  applies. Each must give an answer, never a panic or a hang.

## Completion notes
