# ADR-0275: The time away: the system's time read by the backend, counted by the frames, kept in the game's save, and one capped command for the rules

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 2794 (this), 2798 (a large number and an example),
  3386 (the time missed while the game runs), 3616 (hours spent in slices)
- **Extends:** ADR-0024 (a provided `Platform` method for the system's time, beside the frame's); ADR-0072 (a frame's optional `wall` field)
- **Governs:** `crates/core/src/away.rs`, `crates/platform/src/app.rs`,
  `crates/platform/src/platform.rs`, `crates/platform/src/session.rs`

## Context

An idle game gives the player what was made while it was closed. The
engine gave a game no time of day: `Platform`'s `Millis` counts from
anywhere, and only its differences matter (ADR-0024). So the one idle game
on the engine read the system's clock itself, behind the platform's back:
a session record of it doesn't play back, as nothing recorded that time.

The core reads no clock and its state changes only by commands (ADR-0002).
The system's time can jump: the player sets it, the network corrects it.

## Decision

1. **Two plain numbers in `shuyi-core`** (`away.rs`): `WallTime(u64)`,
   whole milliseconds since 1970, and `AwayFor(u64)`, whole seconds.
   `WallTime::away_since(written, limit_seconds)` is the one place that
   subtracts: whole seconds, at most the limit, 0 for a clock set back.
2. **The platform reads, `App` counts, the record holds the readings.**
   `Platform::wall_time` is provided (none by default). `App` asks at the
   start of each frame, counts on by the frame clock from the first
   answer, and starts anew only from an answer more than a second from its
   count: after a sleep, or a clock set by hand. Only those readings are
   written, in the frame's optional `wall`, so a record gains a field or
   two and a playback, which has no clock, counts the same: it starts anew
   from each reading the record holds, however near, as the Harness does
   from a time a test sets. A frame clock that steps back adds nothing, as
   for the game's own time, so the count never falls by it. A frame that
   goes on with a load that waited takes none, since the record counts it
   with the frame before.
3. **The time a save was written is the game's own field**, a
   `written: Option<WallTime>` beside its `version`, filled from
   `Ctx::wall_time()`. It moves with the save: into a bundle, an export,
   the copy a storage keeps of the one before.
4. **At the load the game asks `Ctx::away_since(written, limit)`** and
   hands the `AwayFor` to its rules in a command of its own, once. With no
   clock, or no time in the save, it is 0: the Harness and the tools have
   none until a test sets it, so their runs stay exact.
5. The macroquad backend answers the system's time (`Date.now()` on the
   web), and the Playdate's `getSecondsSinceEpoch`, whose page doesn't say
   whether it is local time: only its differences are used.

## Consequences

- A game drops its own reading of the clock at a load, and its session
  records play back.
- The time a game sees is up to a second from the system's. For hours away
  that is nothing; it is no clock to show a player to the second.
- A player who sets the clock forward gains the time, up to the limit. A
  save's clock is the player's own.
- A game that adds `written` to a save raises its version, as for any field.
- The time missed while the game runs is not this: 3386.

## Alternatives considered

- **`KeptSave` writes the time beside the save**, under a key of its own.
  Two writes that a power cut can part, a key bundles and `list` would
  show, and a time that doesn't move with an exported save.
- **The file's date.** The web has none, and copying a save changes it.
- **`App` sends the game a system event with the seconds.** `App` doesn't
  know when a game loads which save, nor its limit.
- **The time in every frame of a record.** An hour's record would hold
  216,000 of them.
- **The time read once, at the load.** A session left open for a day, or a
  laptop that slept, would save a time that is hours old.
