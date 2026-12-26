---
id: "4563"
title: "`verify --rates 30,144` plays each scenario at other frame rates and names the ones whose verdict changes"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/platform/src/harness.rs", "crates/platform/src/script.rs", "crates/cli/src/contract/session.rs", "crates/cli/src/contract/verify.rs"]
---

# 4563 — verify plays a game at other frame rates

## Context

Found by the audit of 2026-12-22, by reading the code.

Every headless tool plays frames of exactly 1/60 s. `FRAME_DT`
(`crates/platform/src/script.rs:29`) is what the script player
(`Harness::play_planned_each`, `harness.rs:566`) and `Session::idle`
(`crates/cli/src/contract/session.rs:822`) use. A real window runs at 30,
120 or 144 frames a second, or unevenly.

A rule that moves a character by a fixed amount each frame, or that counts
frames as time, plays at 2.4 times the speed on a 144 Hz screen. The book
and the template warn about it, and the `shuyi-test` skill tells an agent
to compare 30 and 60 frames a second by hand in a test. No tool finds it. A
game made from the `blank` template has no rules crate, so no fence stops
it either. Such a game passes `check`, `lint`, `verify` and the ship bar.

## Nick input

None.

## Scope

**In:**
- **The Harness plays a script at a given rate.** `Harness` keeps a frame
  rate for scripts, 60 by default. `play_planned_each` and `Session::idle`
  use it. Nothing changes at 60: the same frames, the same hashes.
- **Input keeps its time, not its frame count.** A plan is still made in
  sixtieths of a second. At another rate, an event is given in the first frame
  that reaches its time, and never in the same frame as the press it lets
  go of: a release moves to the next frame. So ten presses take the same
  game time at 144 as at 60. At 30 a press lasts one long frame, which is
  the shortest there is.
- **`Session::set_frame_rate(u32) -> bool`**, provided, `false` by default
  ("not offered"). `Headless` offers it, from 10 to 1,000.
- **`verify --rates 30,144`** (`rates: Vec<u32>` in `VerifyInput`,
  additive). Each scenario that passed at 60 plays again at each rate in a
  fresh game. It fails when its verdict or its outcome (`won`, `lost`)
  changes, and the failure names the rate, the expectation and the values
  found at 60 and at that rate.
  - An expectation on `/frames`, or on a frame number in `/events`, isn't
    compared.
  - A scenario may write `rates: false` in `play.ron`, for one that tests
    an exact frame. The answer counts them in `limits`.
  - A session that doesn't offer rates gets a limit, not a failure.
- **Off by default**, in the CLI and in the template's CI. The cost is 174
  frames for each 60 on top of today's, 3.9 times the frames in all.
- `docs/contract.md`, the `shuyi-test` skill (this in place of the test by
  hand) and the book's page on rules as commands.

**Out (do not do):**
- Uneven frames, or a rate that changes while it plays.
- Session records: they keep the times they were recorded with.
- `clip`, `run` and `frame-png` at other rates.
- Holding a key across frames: 3472. Without it a scenario can't show a
  run or a long jump, so this finds less than it will later.

**Estimated size:** about 650 lines (code 250, tests 280, docs 120).

## Implementation steps

1. **The cheap proof first.** In a scratch test, play Snake's and the grid
   template's scenarios at 30 and 144 with the timing rule above. If a
   correct game changes its verdict for a reason the message can't
   explain, make the result a limit and not a failure, and say why in the
   notes. If most of them do, stop and close the ticket with the numbers.
2. A function in `script.rs` that turns `&[Planned]` and a rate into frames
   (`dt`, events). It is pure, so test it alone. At 60 it gives back what
   it was given.
3. `Harness::set_script_rate`, used by `play_planned_each`. The crank, a
   drop and a debug step stay one frame each.
4. `Session::set_frame_rate`, and `idle` counting sixtieths of a second.
5. `verify`: the second plays, the comparison, `rates: false`, the usage,
   the schemas and `versions.json`.

## Acceptance criteria

- [ ] A fixture that moves by one unit a frame passes at 60 and fails at
      144, naming the pointer and both values. The same game on `TickSim`
      passes at 30, 60 and 144.
- [ ] A fixture with ten `act` steps in a row and a timer ends at the same
      game time at each rate, within one frame.
- [ ] Without `--rates`, every golden value and session hash in the
      workspace is unchanged.
- [ ] Snake's and the grid template's scenarios give the same verdicts at
      30 and 144, or the notes say which don't and what was decided.
- [ ] `rates: false` skips a scenario and is counted in `limits`.
- [ ] A rate of 0, or over 1,000, is refused with `SH0001`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the plan at 30, 60 and 144 for one press, two presses in a row, a
  wait, and a wait shorter than a frame.
- Property: for any plan and any rate, every event is given once, in
  order, and the total time differs by at most one frame.
- Integration: the two fixtures through `verify`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
