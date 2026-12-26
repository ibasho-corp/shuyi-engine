---
id: "3350"
title: "The in-house sound keeps playing on Linux when PULSE_LATENCY_MSEC is set, or a stalled stream is treated as lost"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3032"]
nick_input: none
completed: 2026-12-02
---

# 3350 — A CPAL stream that stalls under `PULSE_LATENCY_MSEC`

## Context

3032 found, in CI run 45163539957, that with `PULSE_LATENCY_MSEC=20` in the
environment, CPAL 0.18.2's ALSA stream on ALSA's PulseAudio plugin (`default` routed
to a PulseAudio server) calls the in-house output's callback once, then never again.
Nothing is heard and no error comes: the stream opened, CPAL reports nothing, and the
output's thread sees a stream it thinks plays. Without the variable it runs: 169
callbacks in the same scenario, 39.8 ms ahead of playing, float or 16-bit alike.
quad-snd, which writes to ALSA with blocking calls, plays either way.

The sound gates set the variable for quad-snd's sake (`tools/sound-parity/capture.py`
runs the in-house probe without it, `IN_HOUSE_WITHOUT`), and a player's system
normally doesn't. But players set it by hand: it is common advice against crackling
under Wine and Proton. On a Linux system whose ALSA `default` is PulseAudio's plugin
(PulseAudio itself, not PipeWire's ALSA route), such a player would hear nothing from a
game with the in-house sound.

[ADR-0142](../../docs/adr/0142-in-house-sound-on-linux-and-macos-quad-snds-alsa-bindings-are-alsa-syss.md)
records 3032's side.

## Nick input

None.

## Scope

**In:**
- Measure which values stall it (20 did; try 30, 60 and 100, the values the advice
  gives), and whether PipeWire's ALSA route does the same, in CI on the null sink.
- The output's thread treats a playing stream that has made no callback for a second
  as lost (`Stats::callbacks` already counts them), so it is rebuilt, and if each
  rebuild stalls too, the output goes on as having no device (`Quiet`) and says why
  once, rather than holding a stream that plays nothing.
- If a stream configuration avoids the stall (the buffer asked for, or the plugin's
  own choice), use it on Linux.
- A CI cell that plays the in-house probe with the variable set and holds it to being
  heard, or to saying once that it can't be.

**Out (do not do):**
- A fork of CPAL, or an upstream report (`AGENTS.md`, rule 12).

**Estimated size:** about 400 lines (code 150, tests and CI 200, docs 50).

## Implementation steps

1. Reproduce in CI with the values above, PulseAudio's plugin and PipeWire's.
2. The stalled-stream rule in `crates/sound-out/src/system.rs`, tested on a fake clock.
3. The CI cell.

## Acceptance criteria

- [x] With `PULSE_LATENCY_MSEC` set, the in-house probe is heard on the null sink, or
      runs silent and says why once, never silent with nothing said.
- [x] A stream with no callback for a second is rebuilt, tested.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the stall rule over a counter that stops.
- Integration: the probe under the variable, in CI.

## Completion notes

**What stalls, measured.** Two scratch CI runs (46812712063 and 46815009475, on a
branch since deleted) opened CPAL streams on ALSA's `default` at 44,100 Hz, with blocks
of 441, 882, 1,764 and 4,410 frames and the plugin's own choice, under no
`PULSE_LATENCY_MSEC` and under 1 to 100, on three routes, recording the null sink:

| Route | Stalled (one callback or none, nothing heard) |
| ----- | --------------------------------------------- |
| PulseAudio 16.1, ALSA's `pulse` plugin | 882 at 20; 1,764 at 20; 4,410 at 20, 30, 60 and 100; the plugin's own choice at 20 |
| PipeWire 1.0's `pipewire-pulse`, ALSA's `pulse` plugin | 1,764 at 20 and 30; 4,410 at 20, 30 and 60 |
| PipeWire 1.0, ALSA's `pipewire` plugin | nothing: it ignores the variable |

So a stream stalls when its blocks are about as long as the latency the variable gives,
or longer. The output asked 882 frames (20 ms) on Linux, which is why 20 stalled.
Without the variable, nothing stalled.

**The fix.** Under the variable the output now asks for blocks of at most half its
latency (`buffer_size`, `system/rules.rs`): 441 frames at 20 ms. Half the latency
played on both PulseAudio routes at each of 1, 2, 5, 10, 15, 20, 25, 30, 60 and
100 ms. At 1 ms (22 frames) PulseAudio underran but still called back.

**The safety net.** The stall rule 3032 built rebuilt a stream after half a second
with no callback, forever. Now `Stall::look` also counts the streams in a row that
stall before they have played, meaning no callback a second after being built. The
third such stream gives the device up (`Verdict::GiveUp`): no more streams are built,
the mix goes on unheard on the `Quiet` clock, and `Output::take_problem` gives
`OutputError::Stalled` once. The in-house backend asks at the close of each of the
player's frames, says it once (`the game runs silent: …`) and keeps it for the probe's
`silent_because`. A stream that played ends the streak, and its own stall later doesn't
start one, so a hiccup is rebuilt as before and the device still gets three more streams.
This works on every system, not only Linux.

**The CI cell.** `capture.py` plays the in-house probe's `onset` under
`PULSE_LATENCY_MSEC` at 20, 30, 60 and 100 on the null sink (`pulse-latency.jsonl`).
The gate's mandatory `linux-in-house` `pulse-latency` cell
(`budget.ron`'s `pulse_latency_ms`) passes a value that is heard for 800 ms, or one where
the output said why not. It fails a value that is silent with nothing said, a value not
played, a failed play, or no file.

**Deviations**

- **The stall wait stays half a second**, not the ticket's second: 3032 had already
  built the rule at 500 ms (`STALLED`), calibrated in CI, so the ticket's "rebuilt" part
  existed. What was missing was giving up, and that is what this adds. The ticket's
  rule "in `system.rs`" lives in `system/rules.rs`, where 3032 put the stall rule.
- **The fake clock** is `Instant`s offset from one start, as the rule's tests already
  were. The rule takes `now`, so nothing reads the system clock.
- **The scenarios and timings still play without the variable** (`IN_HOUSE_WITHOUT`):
  the performance budget was calibrated so, and a player's system doesn't set it. Only
  the new cell plays under it.
- **No ADR.** This adds a measured rule to ADR-0142's output, with no new pattern,
  format or dependency. The rule and its numbers are in `rules.rs`'s rustdoc and the
  sound-parity README.
- **The estimate was 400 lines**; `pr-size` counts about 820, mostly the rule's tests
  and the gate's.
- **`Output::take_problem` joins the mutants' exclusions** for what only a system's
  stream answers (`.cargo/mutants.toml`, quoted in `footprint.ron`): CI's runners open
  no stream, so a test sees only the null output's `None`.
- **From CodeRabbit's review:** a stream that played and then stalled started the
  streak, so two failed replacements gave the device up, not three; and the report
  waited for the game's next play, stop or load. Both fixed, the first with a test
  that asks for three. Also from it: the output never gives up at a look that sees
  another default device, even once, and a stream opened on another device than the
  last one's starts a count of its own, whatever the rebuild was for. A device given
  up is the one: when the system's default becomes another, the output builds a
  stream there. Its point that a stream which played less than its first second
  counts toward giving up is the rule as designed: only a second of playing is
  playing. Its point that
  a stream counts as having played from the look that saw its callback, not from
  the callback, is left: it matters only when the watch's thread is held up about
  800 ms, and then the output rebuilds as it did before.

Guard: `under_pulse_latency_a_block_is_at_most_half_of_it` fails if the block grows
back past half the latency; `streams_that_never_play_give_the_device_up` and
`a_device_given_up_is_told_once` fail if a stream that plays nothing is held or goes
unsaid, whatever the cause and on every system; and the mandatory `pulse-latency`
cell fails the in-house probe silent with nothing said under each of 20, 30, 60 and
100 ms in CI.

Behaviour: shuyi-sound-out: on Linux under `PULSE_LATENCY_MSEC`, the system output asks
for blocks of at most half its latency (441 frames at 20 ms and 44,100 Hz, against 882),
so its callbacks come twice as often.

Behaviour: shuyi-sound-out, shuyi-app: an output whose device's streams stop calling
back three times in a row before they had played (about two seconds) gives the device up
for the rest of the session. The mix goes on unheard, `Output::take_problem` returns
`OutputError::Stalled` once, and the in-house backend logs `the game runs silent: the
sound device stopped asking for sound: 3 streams in a row stopped calling back before
they had played` once, at warn level, under the `audio` target. Before, it rebuilt a
stream every half second and played nothing.

No break: `OutputError` is `#[non_exhaustive]`, and `Output::take_problem` is new. A
search of the game (`gh search code --repo ibasho-corp/visions-of-shuyi` for
`PULSE_LATENCY_MSEC`, `OutputError`, `runs silent` and `take_problem`) found nothing.

Book: none, `shuyi-sound-out` is the backends' crate, which no chapter names. A game
plays sound through the player, and the change is in what the output does under it.

Follow-ups: none
