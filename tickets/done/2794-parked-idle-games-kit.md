---
id: "2794"
title: "Time away: when a save loads, the seconds the game was closed reach the rules as one capped command, and a replay gets the same"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 2794 — Time away: the seconds a game was closed, as one command

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Idle, incremental and clicker games give the player what was made while
the game was closed. The Bevy coverage audit of 2026-11-28
(`docs/ROADMAP.md`, *Bevy's game coverage*) found no ticket for them.
This ticket held the whole idle kit; its split (below) left it the time
away, which a game waits for. The large number and the example are 2798.

The one idle game on the engine is Wurmvor Idle
(https://github.com/ibasho-corp/wurmvor-idle). Until the engine gives it
the time away, its `crates/game/src/clock.rs` (159 lines) reads the wall
clock itself, and its `engine-notes.md` lists it under "No wall time for
a game".

The core reads no clock (ADR-0002). So the wall time is read by the
backend, handed to the screens, and reaches the rules as a command.

## Nick input

None.

## Open questions

- Q1 [technical] Where is the time a save was written kept? | default: in the game's own save, beside its version | settled by agent: ADR-0275 §3
- Q2 [technical] How does a session record give a replay the same time? | default: an optional field on a frame, written when the system's clock and the frames' part | settled by agent: ADR-0275 §2
- Q3 [technical] What does a game get where there is no clock (tests, tools)? | default: 0 seconds away, so those runs stay exact | settled by agent: ADR-0275 §4
- Q4 [fact] Does `KeptSave` know when a save was written? | default: no | settled by doc: `crates/ui/src/storage/kept.rs`

## Scope

**In:**
- **`WallTime` and `AwayFor`** in `shuyi-core`: whole milliseconds since
  1970, which a game keeps in its save, and the whole seconds between two
  of them, capped by a limit from the game's data, which the game's
  command carries. A clock set back gives 0. Both follow ADR-0039.
- **The backend's part:** a provided method of `Platform` gives the
  system's time; `App` hands it to the game's context, from the load on,
  and a session record keeps it, so a replay gets the same. The desktop,
  the web and the Playdate answer it.
- **The game's part:** `Ctx::wall_time()` for the save it writes, and
  `Ctx::away_since(written, limit)` for the one it loads. A test sets the
  time with the Harness.
- One fact, not one long frame: a game spends the hours in slices over
  several frames (3613's `TimedTurns`), and the docs page says so. Wurmvor
  Idle's `session/mod.rs` is the case to fit: it spends a load's hours in
  slices of ten minutes, and it must be able to drop `clock.rs`'s reading
  at load.
- **Either order with 3386:** if 3386 is done, link its docs page "Time
  the game missed" from this ticket's docs page; if not, nothing to do
  (3386 links the two when it lands).

**Out (do not do):**
- `BigNum` and the example: 2798;
- the time missed while the game runs: 3386;
- cloud saves and checks against clock cheating (a save's clock is the
  player's own);
- notifications while the game is closed.

**Estimated size:** about 700 lines (code 250, tests 250, docs 200).

## Implementation steps

1. `crates/core/src/away.rs`: the two types with their tests.
2. `Platform::wall_time`, `App`'s part, the record's field and its
   playback, the headless backend and the Harness.
3. `Ctx::wall_time` and `Ctx::away_since`; `Setup` carries the time.
4. The macroquad and Playdate backends' answers.
5. ADR-0275, the book's chapter on saves, the idle guide, the backends'
   page and the skill pack.

## Acceptance criteria

- [x] A save loaded 3,600 seconds later gives `AwayFor` of 3,600, capped
  at the game's limit; one loaded on a clock set back gives 0.
- [x] A session record of a load after a time away replays to the same
  hashes, with no clock on the platform that plays it.
- [x] A game with no clock (the Harness, the tools) gets 0 seconds.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cap, a clock set back, the ends of the range; `App`'s time
  between readings, after a sleep and after a clock set back.
- Integration: a save written in one run and loaded in the next; the
  record's replay.

## Completion notes

Done as the scope says; the choices are in ADR-0275.

- `shuyi-core` has `WallTime` and `AwayFor` (`away.rs`), in its prelude
  too. `Platform::wall_time` is a provided method; `App` counts on from its
  answer by the frame clock and starts anew when the two part by more than
  a second, and only those readings are in a session record
  (`FrameRecord::wall`). A time a test sets, and one a record holds, is
  taken however near it is. A game has `Ctx::wall_time` and
  `Ctx::away_since`; a test, `Harness::set_wall_time`.
- **Unverified:** the Playdate's line in `crates/playdate/shim/shim.c`
  (`pd_epoch`) and its call in `src/device/mod.rs` are compiled by nothing
  here or in CI (no SDK). They follow the SDK's page, which doesn't say
  whether the time is UTC or local; only differences are used. The rest of
  the crate is tested on its fake.
- Not tried: Wurmvor Idle itself. `away_since` gives its load what
  `clock.rs` reads there, and it keeps its own slices.

Deviations:

- The ticket held the whole idle kit. `BigNum` and the example are 2798,
  parked (`D-2026-12-16.3`), and 3614, 4129, 4287 and 3386 now name the
  half they mean.
- The book's page was at its word cap, so sentences elsewhere on it were
  tightened to make room, and the cap stays. The advice on slices is in
  `docs/guides/idle.md` in full.

Follow-ups: 2798

The game: searched for `SystemTime`, `UNIX_EPOCH`, `Date.now`, `wall_time`,
`WallTime`, `FrameRecord` and `Setup {` in its code. Its clocks are its
tools' and its music's; it builds neither engine type, so nothing there
changes.

Breaking: shuyi-playdate: `Sdk`: a type implementing it adds `epoch_millis`, the time of day in milliseconds since 2000, or `None`; no game does

```migration
since: 0.1.1
what: The Playdate's Sdk gives the device's time of day.
old: shuyi_playdate::sdk::Sdk
new: shuyi_playdate::sdk::Sdk::epoch_millis
before: |
  impl Sdk for MySdk {
      fn millis(&self) -> u32 { 0 }
  }
after: |
  impl Sdk for MySdk {
      fn millis(&self) -> u32 { 0 }
      fn epoch_millis(&self) -> Option<u64> { None }
  }
```

Behaviour: shuyi-platform: a session record may hold a frame's `wall`, the system's time, which an engine from before it refuses to read
Behaviour: shuyi-app, shuyi-playdate: a debug build's session record holds the system's time at its start

Playdate: none, a game there does nothing of its own for the time away; `docs/platform-backends.md` says what the backend answers

Coordinated: 3254 (it also edits `site/content/learn/book/saves-and-settings.md`; whoever lands second merges `main`)
Coordinated: 3251 (it adds other methods to `crates/ui/src/ctx.rs`; whoever lands second merges `main`)
Coordinated: 3283 (it also edits `crates/ui/src/ctx.rs` and may edit the book; whoever lands second merges `main`)
Coordinated: 3387 (it also edits the book's saves page, `crates/ui/src/ctx.rs` and `docs/platform-backends.md`; it writes against this and lands after)
Coordinated: 2580 (no overlap)
Coordinated: 3205 (no overlap: `skills/shuyi-screen` isn't touched)
Coordinated: 3207 (no overlap: tests only)
Coordinated: 2766 (told, no answer)
