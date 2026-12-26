# ADR-0183: Pilots for tick games, one a seat, planning on clones

- **Status:** Accepted
- **Date:** 2026-11-30
- **Related tickets:** 2164 (this), 2163 (reach in a tick game), 3009
  (bots think in slices)
- **Extends:** ADR-0148 (its "a tick game has no bots or `playtest` yet"),
  ADR-0027 (bots think in work units; pilots for tick games plan on clones
  that share the luck)
- **Governs:** `crates/core/src/bots/tick.rs`, `crates/core/src/tick.rs`,
  `crates/core/src/bots/playtest/ticks.rs`

## Context

The bots (`shuyi_core::bots`) play a `TurnRules + Sides` game: each picks
a legal command for its side. A `TickSim` game (ADR-0148) has no
commands: each step takes one `SeatInput` a seat, and any input is
legal. Vitric's playtest swarm and Arcane's tools play real-time games
by snapshot, roll forward, score and restore. The playtest's checks
read only `Measures`, so `judge` serves either kind of game.

## Decision

1. **A pilot gives a seat's input each step:** `Pilot<S: TickSim>::input(&mut
   self, sim: &S) -> SeatInput` (`crates/core/src/bots/tick.rs`). An
   entrant has one a seat, by seat number. A pilot gives what a
   player's driver gives: a press once, a held action until it is let
   go, then its release (`SeatInput::releasing`).
2. **A move is one seat's input over some steps:** `tick::Move { input:
   SeatInput, steps }`, outside the `bots` feature, so 2163's search
   uses the same type. Its first step gets the input whole, the later
   ones its held actions.
3. **`LookaheadPilot` plans on clones that share the game's luck.**
   Every `every` steps it gives each move to a `Clone` of the state, the
   other seats giving nothing, rolls it `horizon` steps on, scores it
   with the game's `Fn(&S) -> i64`, and plays the best. A tie is drawn
   with its seed. A decision costs moves × horizon units (ADR-0027), and
   runs whole until 3009 slices it.
4. **The runner is the turn runner's twin.** `TickEntrant<St, S>`
   (`start`, `pilots(seed)`, a `TickMeasure` that sees each step's
   events, `outcome`, `record(seed)` an empty `TickRecord`), and
   `play_tick_try`, `play_tick_tries` and `run_ticks` give the same
   `Tried` to the same `judge`. A try's turn limit and its turns are
   steps. The tool's plan is `PlaytestPlan::ticks`, its record the
   `TickRecord` in RON that `replay` reads.

## Consequences

- A tick game gets `playtest`, its history and its checks with no new
  op or field: the input's `turns` counts steps.
- A lookahead pilot sees the luck to come (where the next food falls),
  which a player doesn't. It measures how well the game can be played,
  not how a person plays it. A game whose state hides things deals them
  again itself before cloning.
- A clone's other seats give nothing, so a pilot doesn't plan against
  another seat's pilot.
- A game's score must allow for a pilot that decides again: snake's
  makes a meal worth more than a death, so it eats food by a wall.

## Alternatives considered

- **`Determinize` for tick games, as the rollout bot uses.** A tick
  game's luck is one `SimRng` in its state, and nothing in it is hidden
  from one seat; redrawing it would only blur a short look ahead.
- **A pilot that gives the whole `TickInput`.** One pilot per seat lets
  an entrant mix a game's pilot with the engine's, seat by seat.
- **`Move` in `search::ticks` (2163's plan).** It sits under no
  feature in `tick`, so the bots, behind `bots`, and the search share it.
