# ADR-0308: The time a running game missed: added up by `App` beside the capped steps, told once to the screen on top, and later to a covered one

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 3386 (this), 2794 (the time away at a load), 3068 (the
  web's frame clock), 3012 (a bare `Resume` on the Steam Deck)
- **Extends:** ADR-0003 §2 (the steps stay capped, and what the cap drops is told); ADR-0024 §4 (a provided `Platform` method for the time slept); ADR-0072 (a frame's optional `slept` field); ADR-0275 (the time missed while the game runs)
- **Governs:** `crates/platform/src/app/missed.rs`,
  `crates/platform/src/tick.rs`, `crates/app/src/asleep.rs`,
  `crates/core/src/away.rs`, `crates/ui/src/screen.rs`

## Context

`App` drops real time on purpose: over four steps in a frame, at a
`Resume`, and at the `FocusGained` that ends a pause. A sleep never becomes
a burst of steps. A game that credits real time (an idle game, crops, an
energy timer) can't get that time back, as rules read no clock (ADR-0002).

What a frame clock counts while the computer sleeps depends on the system:

- **Windows:** `Instant` is `QueryPerformanceCounter`, which [counts
  standby and
  hibernation](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps).
- **Linux:** `Instant` is `CLOCK_MONOTONIC`, which [doesn't count a
  suspend](https://man7.org/linux/man-pages/man3/clock_gettime.3.html).
- **macOS:** `Instant` is `CLOCK_UPTIME_RAW`
  ([std's table](https://doc.rust-lang.org/std/time/struct.Instant.html)),
  which stops in a sleep. Std promises neither.
- **The web:** the frame clock is `Date.now()`, the system's time, until 3068.

## Decision

1. **`shuyi_core::Away`**: whole milliseconds and an `AwayCause`
   (`Suspended`, `Unfocused`, `LateFrame`, in that order). It is beside
   `AwayFor`, as `shuyi-ui` hands it to screens and a game's command may hold
   it. `Away::limited_to(seconds)` gives the `AwayFor` a load gives too.
2. **`App` adds up every stretch no step ran for** (`app/missed.rs`): a
   suspend, or the time before a bare `Resume`; a pause without focus; the
   whole steps `TickClock::advance_counting` drops; the time slept. It
   counts in the tick clock's units, so steps, time missed and the part of a
   step owed are the time passed, exactly. Milliseconds are rounded down as
   the game is told, and the rest waits for the next time. Several causes at
   once are one sum under the first of them. Nothing counts before the game
   has loaded. No step is added.
3. **Late frames wait** for one that isn't late, so a stall is told once; or
   for 60 in a row, so a machine that is always late is told too.
4. **`Platform::time_slept`** (zero by default) says what the frame clock
   didn't count. On a desktop, `shuyi-app` answers what `SystemTime` gained
   on `Instant` since the last frame, if over 2 s. The web answers none, as
   its clock goes on.
5. **The date can be changed.** Set back, it counts nothing. Set forward by
   over 2 s (a correction that undoes a set back included), it looks like a
   sleep on a desktop and is a late frame on the web. Years are a large
   number and no more steps, and the arithmetic saturates. The limit is the
   game's, as at a load: the player's clock is their own.
6. **A session record holds `slept` alone**, on the frames that have it. The
   playback works out the same `Away` from it, the frames' times and the
   system's events, and reads no clock. A run on the headless backend sleeps
   only when a test says so (`Harness::away`).
7. **The top screen reads `FrameInput::away` once.** `ScreenStack` keeps it
   for each covered screen, added up, until that screen's first update on
   top again. The debug pause and slow motion put it off.

## Consequences

- A game that ignores it plays as before, and its records play back.
- Two screens that both credit the time count it twice: one screen credits.
- On Windows a sleep is a `LateFrame`: a game reads the length, not the cause.
- A page a `PageHost` doesn't show isn't told: the host's `every_frame` is.

## Alternatives considered

- **The `Away` itself in the record.** `App` would have to believe the
  record over its own count, and a late frame would be written twice.
- **The change of `Platform::wall_time`, taken in `App`.** On the web, whose
  frame clock is the same clock, and on a device that sends `Suspend`, `App`
  can't tell which time it has already.
- **`CLOCK_BOOTTIME` and `mach_continuous_time`**, which count a sleep and no
  set date. They need `unsafe` or a new dependency for each system.
- **A system event.** The hook would hear it, not the screen whose command
  carries it, and a covered screen would have to be found.
- **Extra steps.** Ten minutes are 36,000 of them in one frame.
