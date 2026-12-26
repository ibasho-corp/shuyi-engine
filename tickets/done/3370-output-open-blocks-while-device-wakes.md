---
id: "3370"
title: The in-house sound's output opens without holding the game's thread while its device wakes
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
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

- [x] The completion notes hold the before and after table of the hold.
- [x] After a quiet minute, the first sound's load holds the game's thread
  no more than a frame, or the notes say why it can't.
- [x] A stream that never opens is still said once, by test.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the output's open answering before its stream, and a refusal said
  later (`crates/sound-out`).
- Integration: the in-house backend's music clock with an output that opened
  without its stream (`crates/app/src/audio/in_house/tests.rs`, beside
  `the_musics_clock_waits_for_an_output_that_calls_back_late`).

## Completion notes

**What was measured.** The owner's Windows machine, as 3369's: CPAL names its
output `Speakers (Realtek(R) Audio) [Speaker] via S/PDIF`, F32 stereo, mix
format 48 kHz, WASAPI's default endpoint. The probe (release, `sound-probe` and
`in-house-sound`, without `SHUYI_SOUND_PROBE_RATE`) played a scenario of its
own as 3369's did: `Load("music_a")` in its setup, the player loading one sound
cue, 300 ms of settle, `Music("music_a", 0.1)` at 0 and a `Tick` every 100 ms to
6 s. A cold run came after 65 s with nothing playing, a warm one straight after
it, three of each. *Rate* is the game's thread's time in
`Output::preferred_rate`, *open* in `Output::open_or_null` (the `firsts` line's
new `rate_hold_ms` and `open_hold_ms`); *first callback* is from the open.

| | | Rate | Open | Together | First callback | Stream |
|---|---|---:|---:|---:|---:|---|
| before | cold | 564, 1,062, 2,493 ms | 561, 662, 822 ms | 1.6 to 3.3 s | 1,287 to 1,588 ms | 48,000 Hz |
| before | warm | 166, 240, 434 ms | 111, 115, 222 ms | 0.28 to 0.66 s | 113 to 230 ms | 48,000 Hz |
| after | cold | 0.0 ms | 0.1 ms | 0.1 ms | 1,524 to 1,649 ms | 44,100 Hz |
| after | warm | 0.0 ms | 0.1 to 0.2 ms | 0.2 ms | 225 to 270 ms | 44,100 Hz |

Both held the game's thread far past a frame, cold and warm: the rate longer
than the open. CPAL's `default_output_config()` on WASAPI activates an audio
client on the device for its mix format, the same access a stream's build makes,
so it waits on the wake as long. After the change neither holds it. The first
callback comes as late as before (the device's wake, 3369's floor; warm it now
includes the device's rate asked on the output's thread): the game draws
meanwhile, and the player's clocks wait for it (3369's `reached`).

**What changed.**
- `crates/sound-out`: `SystemOutput::open` starts the output's thread and answers
  at once; the thread builds the first stream (`first_stream`, in
  `system/rules.rs`). A first stream that doesn't open leaves the thread in its
  no-stream way (`Quiet` mixes and discards, `Retry` tries again), as a stream
  lost later does, and why is kept (`TellOnce`) and given once by
  `Output::take_problem` (`NoDevice` or `Device`, no new case); a device given up
  now goes through the same `TellOnce`. `Output::open_or_null` keeps its
  signature and gives `None` there.
- `crates/app`: the in-house backend asks the device's rate only where
  `ASKS_THE_RATE` (not on Windows); on Windows it mixes at `DEFAULT_RATE`,
  44,100 Hz, and the stream asks for it. The probe's `firsts` line ends in
  `rate_hold_ms` and `open_hold_ms`.

**Decided here: the rate.** Asked on the output's thread first, the rate's
answer would come as late as `preferred_rate`'s did, the same activation, so the
open couldn't wait for it within a frame; and a rate learnt once the mixer runs can't be the
mixer's, which runs from its first sound and never changes rate under it. So on
Windows the mix is `DEFAULT_RATE`'s from its start. The boundary doesn't convert
it: CPAL opens WASAPI's output streams with `AUTOCONVERTPCM` and
`SRC_DEFAULT_QUALITY`, the stream asks for 44,100 Hz (`try_with_sample_rate`),
and the audio engine converts with its own resampler (the probe's device line:
`44100 Hz`). The corpus is at 44,100 Hz, so a game's sounds now go through one
conversion, the system's, where they went through the mixer's linear one; a
48 kHz sound goes through two. Linux and macOS still ask the device: neither was
measured (the ticket's **Out**), and on macOS CPAL would set the device's own
rate, for every program, to a stream's other rate. The sound gates mix at the
rate `capture.py` sets, as before.

**Deviations.** The open answers at once on Linux and macOS too: it is one code
path, and answering early holds nothing. The guard `the_open_answers_before_its_first_stream`
fails after the builder's 10 s when the open waits for it, rather than hanging
the test (checked by making the open wait: the test then waited on itself). The
integration test opens its output through a test-only seam
(`InHouse::open_with`): a null output whose callback reaches the mix only once
the test wakes it, as a stream built late does. `the_musics_clock_waits_for_an_output_that_calls_back_late`
covered the clocks; the new test covers the engine opening its own output at
the first play. The platform-facts entry of the wake names this ticket's
guards, and a new entry says what WASAPI does with a stream at another rate.

**From the review.** Every stream is built paused, the first and each one
built again, and what the owner asked while it built (a hold, a close) is done
before it plays (`what_was_asked_while_the_first_stream_built_comes_first`): the
open now answers before the first, so a suspend could come first, and a stream
built again after a first that didn't open could have played through a suspend
asked during its build. A stream that won't start at once is dropped as one
that didn't open, the device given up and the stall count left as they were; one
that won't start at the end of a hold it was built in stays, as any stream let
go does, for the stall watch to build again and count toward giving its device
up. While none of the output's streams has played, why is told once as a
refused first stream. On
Windows such a stream's endpoint is tried at the next attempt, a tenth of a
second later, not within the same one. The quiet output carries what is left
of a block to its next turn (`a_quiet_output_carries_what_is_left_of_a_block`):
at 44,100 Hz in blocks of 256 frames its 20 ms turns mixed 3 blocks each, about
13% slow, which a first stream that doesn't open now reaches too. Closing the
output while its first stream builds waits for that build, as the open did
before.

Follow-ups: none
Guard: `the_open_answers_before_its_first_stream` fails if the system's output waits for its first stream before answering, and `a_first_stream_that_does_not_open_is_said_once_later` and `a_first_stream_that_does_not_open_is_kept_to_be_said_once` if a refused first stream isn't said, or is said twice; `the_musics_clock_waits_for_an_output_that_opened_before_its_stream` fails if the in-house backend's clocks or mix run before an output that opened without its stream calls back; the class is every caller of the system's output (`Output::open` and `open_or_null` both go through `SystemOutput::open`), and the rate the backend asks on the game's thread, which `ASKS_THE_RATE` keeps off on Windows.
Game: nothing to adopt, no API the game calls changed (searched the game for `open_or_null`, `preferred_rate`, `take_problem` and "runs silent": only the done ticket 1241 and `docs/engine/pins.md` name them); its next pin move brings the open that doesn't wait.
Behaviour: shuyi-sound-out: on Windows, Linux and macOS `Output::open` and `Output::open_or_null` answer before the system's stream is built; a stream that won't open is no longer their error but `Output::take_problem`'s, once, at the next ask after the build fails, and the output goes on with no stream, its callback on its own clock and a stream tried again each tenth of a second, as after a device lost.
Behaviour: shuyi-app: on Windows the in-house sound mixes at 44,100 Hz and no longer asks the device its rate; WASAPI converts to the device's. "The game runs silent: …" for a device that won't open is said at the frame after the first sound, not at it.
Book: `games-and-screens.md` says the game's frames go on while the device wakes.
Skills: none, no schema, template, format or problem code changed.
Coordinated: told 3772, 3774, 2419, 2643, 2171, 3773, 2141, 2107 and 3296 the files; no overlap answered.
Nick input: none.
