---
id: "3369"
title: The in-house sound's first sound after a quiet spell starts late on Windows
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- [ ] The completion notes hold the before and after table: first
  callback and first sound, after idle and warm, in-house and quad-snd.
- [ ] After an idle spell, the in-house backend's first sound is no later
  than quad-snd's on the same machine, or the notes say why it can't be.
- [ ] The music's clock doesn't run ahead of what was heard after a late
  start (a test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the stall watch's rule for a stream that hasn't called back yet,
  if it changes (`crates/sound-out/src/system/rules.rs`).
- Integration: the music's clock after a late first callback.

## Progress

- Step 1: done. `Output::firsts`, `InHouse::output_firsts`/`output_opened`, the probe's `firsts` line. Next: measure.
- Step 2: measuring (round 1 of 3 in: cold in-house 820 ms play to engine, 671 unrebuilt, quad-snd 1,432). Next: steps 3 and 4.
- Step 3: written, not built yet: `FIRST_CALL` (2 s on Windows), `Remote::reached`, `Backend::reached`, the player's clocks held while unheard; tests in rules.rs, queue.rs, mix tests, player.rs, voice.rs, in_house tests. Next: build and run them.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
