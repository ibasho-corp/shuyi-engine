---
id: "3369"
title: The in-house sound's first sound after a quiet spell starts late on Windows
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
---

# 3369 — The in-house sound's first sound after a quiet spell starts late on Windows

## Context

Found by game#1241 (the game's move to the in-house sound,
<https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/done/1241-play-the-games-sound-on-the-engines-in-house-backend.md>,
game PR ibasho-corp/visions-of-shuyi#1016). No friction review: a bug the
game's loop check turned up.

**The job:** a sound asked for when nothing has played for a while is
heard when it's asked for, not a second or two later. A farming game's
morning jingle, played as the game opens, has the same problem.

**What was measured.** The setup was Nick's Windows machine, a Realtek
output over S/PDIF, 48 kHz F32 stereo through WASAPI's default endpoint.
`crates/app/examples/sound_probe.rs` (release, `sound-probe`,
`in-house-sound`, engine `670e4f93`) played one streamed music cue
(`Load`, then `Music` at gain 0.25) from a scenario with a `Tick` every
2 s:

| Run | Callbacks by 2,000 ms | `rebuilds` / `stalls` | `rebuilt_because` | Afterwards |
|---|---:|---|---|---|
| After the machine had been quiet a while (twice) | 3 | 1 / 1 | "no callback for half a second" | 100 callbacks/s, steady, 0 dry callbacks, 0 stalled frames |
| Straight after another run | about 200 | 0 / 0 | — | the same |

The tick at 2,000 ms had `mix_peak` 0, so nothing was heard before then,
and from 4,000 ms on the music played normally. The output's stall
watch (`crates/sound-out/src/system.rs`, `Stall` in
`system/rules.rs`: half a second with no callback while it plays)
rebuilt the stream once, and the new stream played. Every run started a
new process, so "quiet" here means the system's output was idle, not
that the engine's stream was.

Whether the late start is the device waking (a link or codec power-save
that S/PDIF and many Realtek drivers have), the first stream after idle
being slow and the rebuild costing more on top, or both, is not known.
quad-snd's start after the same idle was not measured.

## Nick input

None.

## Scope

**In:**
- Measure on a Windows machine whose output idles: the time from opening
  the output to its first callback, and to the first callback that
  carried sound. Do it after an idle spell and straight after another
  run, with the stall watch as it is and with the first stream left to
  start without a rebuild. Measure quad-snd's time from play to first
  sound after the same idle, through the parity tools'
  recorder, so we know whether this is the system's floor or the
  backend's.
- If the rebuild makes it later (the first stream would have started
  sooner unrebuilt): give a stream that has made no callback yet its own
  allowance before the stall watch rebuilds it, held by a `rules.rs`
  test like `a_stream_that_stops_calling_back_stalls`.
- If it is the device's wake alone: whatever the backend can do in its
  place (open the output at start so the device is awake before the
  first sound, or something else the measurement points to). If nothing
  can be done, write down why.
- Whatever is chosen, the music's clock (`Player::music_playing`) agrees
  with what is heard after a late start: a track whose first second was
  never heard doesn't count that second as played.

**Out (do not do):**
- Linux and macOS (3350 and 3360 hold a Linux device that never calls
  back), unless the same measurement shows the same late start there.
- Changing what the stall watch does to a stream that has called back
  and then stopped (3365's case).

## Implementation steps

1. Add a probe step or an `output` field that says when the first
   callback came and when the first one with sound came, in ms from the
   output's open (natively, `crates/app/examples/sound_probe.rs` and
   `Output`'s counters in `crates/sound-out/src/system.rs`).
2. Measure as the Scope says. Write the table in the completion notes.
3. Make the change the numbers point to, with its tests.
4. Measure again on the same machine.

## Acceptance criteria

- [x] The completion notes hold the before and after table: first
  callback and first sound, after idle and warm, in-house and quad-snd.
- [x] After an idle spell, the in-house backend's first sound is no later
  than quad-snd's on the same machine, or the notes say why it can't be.
- [x] The music's clock doesn't run ahead of what was heard after a late
  start (a test).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the stall watch's rule for a stream that hasn't called back yet,
  if it changes (`crates/sound-out/src/system/rules.rs`).
- Integration: the music's clock after a late first callback.

## Completion notes

**What was measured.** The owner's Windows machine, the one the ticket names:
CPAL calls its output `Speakers (Realtek(R) Audio) [Speaker] via S/PDIF`, F32
stereo at 48 kHz through WASAPI's default endpoint. The probe (release,
`sound-probe` with and without `in-house-sound`) played a scenario of its own:
`Load("music_a")` in its setup, the player loading one sound cue so that the
output opens at the player's load as a game's does, 300 ms of settle, then
`Music("music_a", 0.1)` at 0 and a `Tick` every 100 ms to 6 s. A cold run came
after 60 s with nothing playing (40 s was already enough here), a warm one
straight after another run. Each was recorded through the parity tools'
recorder, `tools/sound-parity/wasapi.py`'s `Loopback`, without its silent
keep-alive stream (it would wake the device), timed by each packet's QPC
position: *play to endpoint* is from the scenario's step 0 to the first loud
frame the endpoint's engine had. Warm, that path itself is about 120 ms (the
in-house callback took the music 3 to 11 ms after the play), so the column
compares backends, not latencies. *First callback* and *first sound* are the
new counters (`Output::firsts`, the probe's `firsts` line), from the output's
open, which came about 0.93 s before step 0 cold and 0.36 s warm. quad-snd has
no counters. Medians of three runs each:

| Backend | | Play to endpoint | First callback | First sound | Rebuilt | Clock ahead of heard |
|---|---|---:|---:|---:|---|---:|
| in-house before | cold | 849 ms | 1,681 ms | 1,681 ms | 3 of 3 | 701 to 780 ms |
| in-house before | warm | 126 ms | 56 ms | 365 ms | 0 of 3 | 10 ms |
| in-house, first stream left to start | cold | 752 ms | 1,568 ms | 1,568 ms | 0 of 3 | 573 to 720 ms |
| in-house, first stream left to start | warm | 130 ms | 55 ms | 367 ms | 0 of 3 | |
| quad-snd | cold | 1,432 ms | | | | |
| quad-snd | warm | 195 ms | | | | |
| in-house after | cold | 775 ms | 1,621 ms | 1,621 ms | 0 of 3 | 6 to 8 ms |
| in-house after | warm | 130 ms | 52 ms | 363 ms | 0 of 3 | 9 to 11 ms |

(*Clock ahead of heard*: the most `music_playing`'s seconds, at each step to
4 s, exceeded the time since the first sound; the probe's steps come every
4 ms. The "first stream left to start" build waited 10 s for a first
callback; the change waits 2 s.)

**What it is.** The device's wake, the system's floor: quad-snd starts
about 0.6 s after the in-house backend. Opening the stream takes about 0.9 s cold (against
tens of ms warm) and its first WASAPI event comes about 0.6 s after, past the
stall watch's half second, so the watch built a stream again each time, which
cost about 100 ms more. PortCls powers an audio device down after its
driver's idle time and up at the next access, and neither Microsoft's page nor
`IAudioClient::Start`'s says how long the power-up takes (the new entry in
`tools/platform-facts.ron`). The backend already opens its output at the
player's load, as a game starts, and keeps it open while the game runs, so
only a game's first sound after a quiet spell meets a sleeping device; keeping
the device awake before the game runs isn't the engine's to do.

**What changed.**
- `crates/sound-out`: a stream that has made no callback since it started
  waits `FIRST_CALL` for its first before the stall watch builds another: 2 s
  on Windows, over three times the 0.6 s seen; half a second elsewhere, as a
  Linux stream that never calls back (3350, 3360) is still built again soon. A
  stream that called back and stopped (3365's case) stalls after half a second
  as before. A stream counts as having played at a callback a second after
  its start that isn't its first, so that one late callback inside the allowance
  doesn't keep a device whose streams never play from being given up, while
  streams that play a while and stop are the streams' own stalls, as before; and the
  callbacks are counted before a stream starts, so a callback that comes as it
  does is its first. `Output::firsts` gives when the first callback began and when
  the first that carried sound began, for the probe, of the system's output and of
  the null output alike, so that it is tested on a machine with no device; the
  probe counts them from when the backend asked for its output.
- `crates/sound`: `Remote::reached(voice)`, whether the audio thread has taken
  the play that started a voice, from the queue's own counters; a voice whose
  place was played again was taken, as its place came free only once the audio
  thread said it ended.
- `crates/platform`: a provided `Backend::reached(playing)` (`None` by
  default), and the player holds the clocks it keeps from a play at each frame
  while it says `Some(false)`: a track's start (`music_playing`), a voice clip's
  end (`voice_playing`) and a counted copy's end. The whole class, not the
  music alone: each of the three counted time nobody heard. While a play waits,
  what the clocks report holds between frames too (a game reads them before its
  frame), a voice clip waiting sounds, and of two tracks started while waiting the
  later is the one playing, by the order they started in. A play is asked about
  as it is made, and a clock that waited starts at the frame that sees the play
  taken, so it may run behind what is heard by a frame but never ahead: on the
  in-house backend a play always waits out its own frame, so even warm the music's
  clock now starts at the frame after its start, about 16 ms later, while what the
  play sends reaches the speakers a few tens of milliseconds after it. The table's
  clock column was measured before this; it ran up to 11 ms ahead then.
- `crates/app`: the in-house backend answers `reached` from the mixer's queue;
  the probe's `firsts` line.

**Deviations.** The scenario is the probe's own (above), not the game's; the
recorder is `wasapi.py`'s loopback without its keep-alive, as with it the
device never sleeps; quad-snd's first callback can't be counted, so its row
has only the endpoint's time. The clocks of a voice clip and of counted copies
are held too, beyond the music's that the ticket names (rule 14). The probe's
`firsts` line reads its moments on the scenario's clock, which starts after
the output opens: an earlier moment is written below 0.

**Size.** About 1,060 counted lines after the review's fixes. Where it would
split: the measure (`Firsts`, `Output::firsts`, the probe's `firsts` line) apart
from the fix (the stall watch's allowance, `Remote::reached` and the clocks).

Follow-ups: 3370, 3371
Guard: `the_musics_clock_waits_for_an_output_that_calls_back_late` (the in-house backend under the player, its callback first called two seconds after the play) and `the_clocks_of_a_play_wait_until_it_reaches_the_output` and `a_voice_ends_its_length_after_it_reached_the_output` (each clock the player keeps from a play) fail if a clock runs before the output took the play, and `the_later_of_two_tracks_waiting_for_the_output_is_the_one_playing` if a crossfade's order is lost to it; `one_late_callback_is_no_playing` fails if a late first callback keeps a dead device from being given up, and `streams_that_play_a_while_and_stop_are_never_given_up` if streams that play are; `a_stream_waits_longer_for_its_first_callback_on_windows` fails if a stream with no callback yet is rebuilt at half a second on Windows; the platform-facts entry names them.
Game: nothing to adopt, no API the game calls changed; its next pin move brings the clocks and the allowance.
Behaviour: shuyi-platform, shuyi-app: on the in-house backend `music_playing`, `voice_playing` and a counted copy's end count from the frame that saw the output take the play, not from the play: after a quiet spell a game's `MusicClock` reads 0 until the music is heard, and warm it starts a frame after the play.
Behaviour: shuyi-sound-out: on Windows a stream that hasn't called back yet is built again after 2 s without one, not half a second.
Skills: none, no schema, template, format or problem code changed.
Coordinated: 3770 (told the files; no overlap answered)
Coordinated: 2107 (both add lines to `.cargo/mutants.toml`; told where this PR's sit, outside the block the sound footprint quotes)
Coordinated: 3771 (#906 edits only `docs/ROADMAP.md`'s north star, not its ticket tables; either may land first)
Nick input: none.
