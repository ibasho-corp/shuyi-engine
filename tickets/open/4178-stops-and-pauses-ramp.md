---
id: "4178"
title: "A sound that is stopped, cut, paused or resumed ramps over 8 ms, so it doesn't click"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4178 — A sound that is stopped or paused ramps, so it doesn't click

## Context

From the audit of 2026-12-22 (findings th-audio.3 and src-045.3, found
apart). Read from the code. Nobody has recorded the click, so the first
step is a measurement.

`Mixer::stop` (`crates/sound/src/mix.rs` line 515) calls `Voice::finish`
(`mix/voice.rs` line 144), and `Mixer::pause` (line 527) sets `paused`.
`render` leaves such a voice out of the next block. So the wave falls from
whatever sample it was on to 0 in one frame, and `resume` jumps back the
same way. A step like that is heard as a click.

The backend knows this for volumes: "A volume change's ramp, in
milliseconds: a step in a mix's level clicks" (`VOLUME_RAMP_MS = 8`,
`crates/app/src/audio/in_house.rs` line 71), and every volume change goes
as a fade. A stop, a pause and a resume go as `Kept::Stop`, `Kept::Pause`
and `Kept::Resume` (lines 1415–1439), with no ramp.

These are common moments: a dialogue line skipped while its clip plays
(`Voices::stop`); each copy the cue rules cut, `StopOldest`'s footstep
among them (`StopCopy`); `stop_sound(id, 0)`; music stopped with no fade;
and every `PauseSounds` under a menu. A sound removed at run time is cut
harder: `Job::Unsound` runs `Mixer::remove_sound`, which finishes its
voices, and the callback runs its jobs before the stop sent ahead of them.

No earlier ticket fixed this class. 2296 plans a fade for a seek alone.

## Nick input

None.

## Scope

**In:**

- **A gate on each voice** (`mix/voice.rs`), apart from its volume and its
  fade: a gain from 0 to 65,536 that moves in a straight line over a given
  time, and what it does at 0 (finish the voice, or hold it). `gains()`
  multiplies by it. At 65,536 the output is today's bit for bit, so no
  golden row moves. Because the gate is apart from the volume, a volume
  set while a voice is held or on its way back needs no special case.
- **`Mixer::stop_over(voice, millis)`, `pause_over` and `resume_over`**,
  with their `Remote` commands (a command has 12 words and these need 5).
  `stop`, `pause` and `resume` stay, exact, as 0 milliseconds. A
  `stop_over` of a voice that is held or already silent ends it at once. A
  `stop_over` during a pause's ramp ends the voice at the ramp's end. A
  `resume_over` during a pause's ramp turns round from where the gate is.
- **The in-house backend sends them** with `VOLUME_RAMP_MS`, in `deliver`
  (line 705). `Kept`'s variants and their replacing rules don't change.
- **A sound removed at run time** leaves the bank when the voices on it
  have ended: `InHouse::remove_sound` stops them, and `Engine::sweep`
  gives the `Job::Unsound` once `is_playing` is false for each, as it does
  for a stream's `Take`. `add_sound` in its place reserves another, so
  nothing waits.
- **On a suspend** `hold_output(true)` stops the device right after the
  pauses are sent, so the end of a ramp may play after the resume, under
  the ramp back up. That is at most 8 ms of quiet sound and no step. Say
  it in a comment.
- **An ADR** (`write-adr`) amending ADR-0073: the gate and its commands.
- **Either order with 3373:** if 3373 is done, its outbox sends the ramped
  stop, pause and resume by its own replacing rules; if not, nothing to do
  (3373 keeps whatever `deliver` sends).
- **Either order with 4177:** if 4177 is done, nothing to do: its spare
  voices hold the ones still in their ramp; if not, a stopped voice is
  busy 8 ms longer, which only matters with all 32 busy (4177 adds room).

**Out (do not do):**

- A ramp at a sound's natural end or start: the file's own samples.
- The Playdate's players, whose SDK stops them.
- A fade around a seek (2296 does it).

## Implementation steps

1. **Measure first.** On the backend's test side, play a full-scale 440 Hz
   sine, stop it at its peak, and write the largest difference between two
   neighbouring output samples in the notes: about 32,767, against about
   2,050 for the tone alone at 44.1 kHz (2π × 440 / 44,100 × 32,767).
2. The gate in `Voice`, `Mixer`'s three methods, the `Command`s and their
   encoding.
3. `deliver`, and `remove_sound` with `sweep`.
4. The tests that expect silence, or a voice's next frame, right after a
   stop or a pause: `copies_stop_alone_and_volumes_reach_one`,
   `a_pause_holds_where_it_is_and_a_resume_goes_on_from_there`,
   `a_frames_plays_reach_the_mix_together_when_it_closes`,
   `playing_a_track_again_starts_it_over_alone`,
   `a_sound_removed_stops_and_gives_its_place_back`, those of the full
   queue, and `every_command_to_a_voice_goes_through_what_keeps_it`, which
   counts `remote.stop(` in the source.
5. The ADR and the `mix` module's doc.

## Acceptance criteria

- [ ] After a stop, a cut, a pause, a resume and a `remove_sound` of a
      full-scale tone at its peak, no two neighbouring output samples
      differ by more than the tone's own largest step plus the ramp's:
      32,767 over the ramp's frames, rounded up (352 frames at 44.1 kHz,
      so 94).
- [ ] The stopped voice has ended after exactly the ramp's frames, and its
      stream's slot comes back.
- [ ] A volume set while a voice is held is the level it comes back to.
- [ ] `mix_golden` and the mixer's parity cells are unchanged, and
      `mix_alloc.rs` still finds no allocation.
- [ ] Guard (AGENTS.md rule 14): the first criterion's test is a table
      over every `Backend` call that silences or brings back a sound, so a
      call added later without a ramp has a row to fail.
- [ ] The sound gate passes: its silences are checked 200 ms or more after
      a stop.
- [ ] A `Behaviour:` line for shuyi-app: a stop and a pause take effect
      over 8 ms.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`shuyi-sound`): the gate closing to an end, closing to a hold,
  opening, turning round halfway, with a fade running, and over 0 ms.
- Property: random stops, pauses, resumes and volumes keep the step under
  the bound; a voice whose gate never moves renders as before.
- Integration (`in_house/tests.rs`): the table; a removed sound's place in
  the bank comes back.

## Completion notes

*(Filled in by the session that completes the ticket.)*
