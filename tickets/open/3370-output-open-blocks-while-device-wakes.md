---
id: "3370"
title: The in-house sound's output opens without holding the game's thread while its device wakes
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3370 — The in-house sound's output opens without holding the game's thread while its device wakes

## Context

Found by 3369 (the first sound after a quiet spell starts late on Windows).
No friction review: a problem its measurement turned up.

**The job:** a game whose first sound loads while the machine's sound device
sleeps doesn't stop drawing while the device wakes.

`SystemOutput::open` (`crates/sound-out/src/system.rs`) spawns the output's
thread and waits on its answer (`answer.recv_timeout(OPEN * 2)`) until the
first stream is built and started, and `InHouse::engine`
(`crates/app/src/audio/in_house.rs`) calls `Output::open_or_null` on the
game's thread at the first sound loaded or played: in a game, at
`Player::load`, as the game starts. On the machine 3369 measured (a Realtek
laptop's output via S/PDIF, WASAPI's default endpoint, 48 kHz F32 stereo),
after a minute of quiet, the output opened about 0.93 s before the
scenario's first step and the stream's first callback came about 1.6 s
after the open; the stream itself took roughly 0.6 to 0.9 s to build and
start (the probe's `firsts` line, `opened_at_ms` against the stall watch's
first look; 3369's completion notes). Warm, the first callback came 55 ms
after the open. The game's thread waits through that build: a frame of up
to about a second at the start of a game, every time the machine has been
quiet. `Output::preferred_rate`, called first, asks the device too.

A farming game's title screen, drawn while its morning jingle loads, has
the same hitch.

## Nick input

None.

## Scope

**In:**
- Measure first (the probe, `crates/app/examples/sound_probe.rs`): how long
  `Output::open_or_null` and `Output::preferred_rate` hold the calling
  thread, after a quiet minute and warm, on a Windows machine whose output
  idles: the owner's, which 3369 measured on (cold is a run after 60 s of
  quiet, warm one straight after another; 3369's notes say how). Write the
  table in the completion notes. Two new fields at the end of the probe's
  `firsts` line, `rate_hold_ms` and `open_hold_ms`: no tool reads that line
  but a person (`capture.py` reads `output`, `step` and `state`).
- If they hold it past a frame (16 ms): the output opens without the
  caller waiting for the stream. Until the stream calls back nothing mixes, and
  the mixer's queue holds what is sent (below), so that a play reaches the mix
  no sooner than it is heard; and a
  stream that doesn't open is said as `open_or_null` says it today, once,
  at a later frame (as `take_problem` says a device given up).
- The player's clocks already wait for the output to take a play
  (3369's `Backend::reached`): the change keeps them right, by test.
- Decided here: the rate. A rate never changes under a running mixer. If
  `preferred_rate` holds past a frame too, the output's thread answers the
  device's rate (`default_output_config`) first and then builds the stream,
  the build being what waits on the wake; measure that the rate's answer
  comes within a frame, and if it doesn't, mix at `DEFAULT_RATE` and let
  `Boundary` convert, saying so in the notes.
- Decided here: while the first stream builds, nothing mixes, and the
  mixer's queue holds what is sent (`COMMANDS`, 1,024, against a frame's few):
  the player's clocks wait for it by `reached`. A first build that fails
  leaves the thread in its no-stream way (`Quiet`, `Retry`), as a stream lost
  later does today, with the first failure said once (as `gave_up` is), and
  `open_or_null` keeps its signature, giving `None` for that case: a
  `Behaviour:` line, not a break.

**Out (do not do):**
- The device's wake itself, and the stall watch's first-callback allowance
  (3369's).
- Linux and macOS, unless the same measurement shows a hold past a frame
  there.

**Estimated size:** about 600 lines (code 250, tests 250, docs 100).

## Implementation steps

1. Add the hold's time to the probe's `firsts` line (the time
   `InHouse::engine` spent in `Output::preferred_rate` and in
   `Output::open_or_null`).
2. Measure as the Scope says. If neither holds past a frame, write the table
   and why, and stop there (the rest is not done, the notes say why).
3. If past a frame: `SystemOutput::open` answers at once, the first stream
   built on its thread; an error from that build is kept and given once
   through `Output::take_problem` (a new `OutputError` case is not needed:
   `Device` and `NoDevice` say it); the rate comes from the device on the
   output's thread, or from `DEFAULT_RATE` until it is known, whichever the
   measurement allows (a rate that changes under a running mixer is not
   allowed: decide and say why in the notes).
4. Tests: the open's answer before its stream as a rule in
   `crates/sound-out/src/system/rules.rs`, apart from CPAL as `Stall` is, with
   a builder that never returns (the guard: a blocking open hangs the test
   past its timeout) and one that fails (said once); and the in-house
   backend's clocks after it.
5. Measure again.

## Acceptance criteria

- [ ] The completion notes hold the before and after table of the hold.
- [ ] After a quiet minute, the first sound's load holds the game's thread
  no more than a frame, or the notes say why it can't.
- [ ] A stream that never opens is still said once, by test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the output's open answering before its stream, and a refusal said
  later (`crates/sound-out`).
- Integration: the in-house backend's music clock with an output that opened
  without its stream (`crates/app/src/audio/in_house/tests.rs`, beside
  `the_musics_clock_waits_for_an_output_that_calls_back_late`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
