---
id: "2794"
title: "Time away: when a save loads, the seconds the game was closed reach the rules as one capped command, and a replay gets the same"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- [ ] A save loaded 3,600 seconds later gives `AwayFor` of 3,600, capped
  at the game's limit; one loaded on a clock set back gives 0.
- [ ] A session record of a load after a time away replays to the same
  hashes, with no clock on the platform that plays it.
- [ ] A game with no clock (the Harness, the tools) gets 0 seconds.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cap, a clock set back, the ends of the range; `App`'s time
  between readings, after a sleep and after a clock set back.
- Integration: a save written in one run and loaded in the next; the
  record's replay.

## Progress

For the worker that takes this over (E2211's chat was compacted). ADR
number 0275 and ticket id 2798 are reserved for this branch.

Done:

- The split: this ticket is *Time away*; 2798 (new, parked) is the large
  number and the example. 3386, 3614, 4129 and 4287 point at it.
- The code: `crates/core/src/away.rs`; `Ctx::wall_time` and `away_since`;
  `Platform::wall_time`, `App`'s count (`Wall` in `app.rs`),
  `FrameRecord.wall`, the headless platform and the Harness; the
  macroquad and Playdate backends. `shuyi-platform` re-exports `WallTime`,
  as the backends don't depend on `shuyi-core`.
- The tests: `crates/platform/src/session/tests/wall.rs`, `away.rs`'s
  own, the Playdate's `the_time_of_day_is_counted_from_1970`, and the
  snippets in `site/snippets/src/away.rs`.
- ADR-0275, `docs/platform-backends.md`, the book's *The time away*,
  `docs/guides/idle.md`, `docs/modules.*`, a paragraph in the shipped
  skill `shuyi-test`, `tools/exhaustive.ron`.
- Run on this commit's code: the tests of `shuyi-core`, `-ui`,
  `-platform`, `-app` and `-playdate`. One failed, `schemas.rs` (the two
  types had no JSON Schema); they have it now, and that test alone was run
  again and passes. Clippy of those five crates, the snippets' tests and
  clippy, and `cargo fmt` pass.

Next:

1. Look at two edits again: `docs/ROADMAP.md` (the row naming this ticket
   was changed by hand to name 2798: undo it if `check-docs` or the
   ticket lint says the bot writes it), and the length of
   `docs/platform-backends.md`'s lines.
2. A test that `shuyi-app`'s `wall_time` is after 2020, if one fits
   (`crates/app/src/backend.rs`); none is written.
3. Not run yet: `cargo xtask gates --fast`, `docs-rules`, `ticket-lint`,
   `check-links`, `check-docs`, `check-context` (the skills' byte caps),
   `api`, `pr-size`, `cargo doc` with `-D warnings`.
4. The search of the game for the rule touched, then §5 (archive, notes,
   criteria), the report, `land`, the PR, its Auto-fix, and one
   CodeRabbit request (it adds an ADR and changes `crates/`).

Say in the notes and the report:

- The Playdate line in `crates/playdate/shim/shim.c` is compiled by
  nothing here or in CI (no SDK). It follows the SDK's page, which
  doesn't say if the time is UTC or local.

Coordinated so far:

- 2580: no overlap (its PR #1195 adds to `shuyi-import-art`).
- 3251: adds `Ctx::frame_widths` and `text_styled_with_spans` to
  `crates/ui/src/ctx.rs`, away from this ticket's methods; whoever lands
  second merges `main`.
- 3205: overlaps only if `skills/shuyi-screen/SKILL.md` is touched: it
  isn't.
- 3207: tests only, no overlap. 2766 was told and hasn't answered.
- Not told, as the conductor asked: 2323, 3811, 3848, 2329, 2152, 2247,
  2314, 2437, 4630. This ticket adds a module, re-exports and prelude
  entries to `crates/core/src/lib.rs`, a method to
  `crates/platform/src/platform.rs` and a field to `session.rs`'s
  `FrameRecord`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
