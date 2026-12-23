---
id: "2706"
title: "Parked: Command sims: CommandSim, timed commands and records that replay, in shuyi-core"
type: feature
milestone: "Engine: real-time strategy"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["2137", "2139"]
nick_input: none
completed:
---

# 2706 — Command sims: timed commands and records that replay

> **Parked** (Nick, 2026-12-16, `docs/decisions.md`, D-2026-12-16.3): the genre packs wait until Shuyi Crew and Shuyi Studio are fully ready, and this is part of the real-time strategy pack. Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0003](../../docs/adr/0003-game-styles-stages-two-kinds-of-simulation-cameras-and-projections.md)
§2 has two shapes of simulation: turn rules driven by commands, and tick
simulations driven by inputs per step (`TickSim`, built by 2137). A
real-time strategy game is a third shape: it steps 60 times a second,
but its input is the orders players give, not the keys they press.
[ADR-0015](../../docs/adr/0015-real-time-strategy-at-scale-command-sims-columns-flow-fields-and-ai-in-layers.md)
§2 adds that shape to `shuyi_core::tick`.

It lives in the core, not in the RTS module, because lockstep (2720)
needs it and `shuyi-net` must not depend on a module (ADR-0015,
*Consequences*). It is generic: any game whose input is orders can use
it. 2707 is its first user.

It needs 2139's `Fx`, and 2137's `TickSim`, `TickRecord`, `replay`,
`TickDriver` and the Harness's `steps(n)`, all done.

Amended 2026-12-22 (audit): `replay_commands` takes the build's `Made` and
returns a `Result`, as `replay` does.

## Nick input

None.

## Scope

**In:**
- **In `shuyi_core::tick`**, beside 2137's `TickSim`:
  - `Timed<C> { step: u64, player: PlayerId, command: C }`. 2137's
    `TickInput` numbers its seats by index and has no `PlayerId`, so
    this ticket adds `PlayerId(u8)`.
  - `trait CommandSim` as ADR-0015 §2 writes it: `type Command: Clone +
    Eq + Serialize + DeserializeOwned`, `type Event`, `fn step(&mut
    self, due: &[Timed<Self::Command>]) -> Vec<Self::Event>`, `fn
    hash(&self) -> u64`.
  - `CommandRecord<C> { format_version: u32, made: Made, seed: u64,
    steps: u64, commands: Vec<Timed<C>> }`:
    - `made` is 2111's stamp: the engine version, the game's stamp and
      the content fingerprint;
    - `steps` is the run's length, so steps after the last command
      replay too;
    - `commands` are kept ordered by step, then player, then the order
      they were sent. `push` inserts after every entry with the same
      step and player, so the sent order survives;
    - `due(step) -> &[Timed<C>]` returns one step's commands, found by
      binary search;
    - serde (RON), with `format_version: 1` and `deny_unknown_fields`.
      A record is a run's log, not an asset kind, so it gets no
      `Format`.
  - `CommandQueue<C>`: the commands scheduled for later steps.
    - `schedule(timed) -> Result<(), TooLate>`: a command for a step
      that has already run is refused with `TooLate { step, now }`.
      Local play schedules for the next step; lockstep (2720) schedules
      further ahead.
    - `take_due(step) -> Vec<Timed<C>>`, in record order, also appended
      to the queue's own `CommandRecord`.
  - `replay_commands<S: CommandSim>(sim: &mut S, record:
    &CommandRecord<S::Command>, made: &Made) -> Result<Vec<u64>,
    Mismatch>`: steps `record.steps` times, feeding each step its `due`
    slice, and returns the hash after each step. A record whose `made`
    isn't this build's is refused before anything steps
    (`record.made.check(made)?`). It has the shape of 2137's `replay`
    (`crates/core/src/tick.rs`): the caller builds `sim` from
    `record.seed`.
  - A **text dump** of a record: a header line with the seed and the
    step count, then one line per command, `step player command`, the
    command in compact RON.
  - Nothing here reads a clock, a file or a float.
- **In `shuyi_ui::tick`**, beside 2137's `TickDriver`:
  - `CommandDriver<S: CommandSim>`: steps the sim `FrameInput::ticks()`
    times, as `TickDriver` does. The accumulator is `App`'s `TickClock`
    (ADR-0024 §4), so it gets the same cap and 2123's game speed with
    nothing more. Share the stepping code with `TickDriver`; don't copy
    it. **Either order with 2123:** if 2123 is done, add a Harness test
    that at `GameSpeed::HALF` `Beacons` runs half its steps; if not,
    nothing to do (2123 adds it).
  - `issue(player, command)` schedules a local command for `now + delay`
    steps. `delay` is a setting, `1` by default (the next step); 2720
    sets lockstep's.
  - `record()` returns the `CommandRecord` so far.
- **The Harness:**
  - `harness.command(player, command)` schedules for the next step;
  - `harness.commands(&[Timed<C>])` schedules a list;
  - `harness.steps(n)` steps a `CommandDriver` screen as it does a
    `TickDriver` one;
  - `harness.command_record()` returns the record.
- **A tiny example sim** in the engine's tests, `Beacons`: a few dots on
  a line. Commands are `MoveTo { dot, x }` and `Stop { dot }`. Each step
  a dot moves one `Fx` step toward its target. It emits `Arrived(dot)`.

**Out (do not do):**
- lockstep over command turns (2720);
- the RTS module, its commands and its units (2707);
- computer players issuing commands (2714, 2715);
- a `replay` operation for command records in the tool contract
  (2770, parked). The contract's `replay` (1129, done) re-runs turn
  records only, through `replay::turns`;
- a soak of command sims: `shuyi_core::soak` (2527) checks `TurnRules`
  games only. The same reload-per-step check over a `CommandSim` is
  2772's (parked, blocked by this one and 2527);
- a generic queue of delayed events: 2115 left `Delayed<E>` out of
  `shuyi_core::timer`. If a ticket adds one before this starts,
  `CommandQueue` builds on it rather than beside it.

## Implementation steps

1. Add `Timed`, `CommandSim`, `CommandRecord` and `TooLate` in a new
   `crates/core/src/tick/command.rs` (`tick.rs` is 456 lines already),
   re-exported from `tick`, with docs and a doc example.
2. Add `CommandQueue` and `replay_commands`.
3. Add the text dump and serde, with a format version.
4. Add `CommandDriver` in `crates/ui/src/tick.rs`, sharing the
   stepping code with `TickDriver`.
5. Add the Harness methods.
6. Write `Beacons` and its tests.

## Acceptance criteria

- [ ] Replaying a record twice gives identical hash lists (property
      test over random commands).
- [ ] The hashes of a live Harness run equal `replay_commands` over the
      record the run produced (property test).
- [ ] `replay_commands` refuses a record of another build, naming what
      differs, and the sim hasn't stepped (unit test).
- [ ] Commands pushed for one step in any order of players come out
      ordered by player, and two commands from one player keep the order
      they were sent (property test).
- [ ] Scheduling a command for a step that has run returns `TooLate`.
- [ ] A record round-trips through RON unchanged.
- [ ] A snapshot of `Beacons`' record dump after 120 Harness steps
      passes.
- [ ] If 2123 is done: at `GameSpeed::HALF`, `Beacons` runs half its
      steps (Harness).
- [ ] `shuyi-core` still builds with no floats in `tick` (2015's
      `#![cfg_attr(not(test), deny(clippy::float_arithmetic))]` in
      `crates/core/src/lib.rs` passes), and for
      `wasm32-unknown-unknown`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `CommandRecord::push` and `due`; `TooLate`; a record of another
  build; the text dump.
- Property: replay determinism; live run equals replay; command order
  within a step; serde round trip.
- Integration: the Harness drives `Beacons` through `CommandDriver`.
- Snapshot: the record dump.

## Completion notes
