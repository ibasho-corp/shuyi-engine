---
id: "4176"
title: "A voice clip a screen keeps is loaded once: one that fails isn't loaded again each frame, and one that is stopped or said again stays loaded"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4176 — A voice clip a screen keeps is loaded once

## Context

From the audit of 2026-12-22 (findings src-040.0 and src-040.2). Both
faults are read from the code of
`crates/platform/src/audio/player/voice.rs` (`Voices`), not seen in a run.

**1. A clip that fails to load is loaded again on every frame.**
`Voices::poll` takes a clip whose load failed out of `clips` (lines
194–197) and then calls `keep_wanted` (line 221), which loads every file
of `kept`, and of the next `AHEAD` (3) of `coming`, that isn't in `clips`.
So a missing file named by `Ctx::keep_voices` or `preload_voices` is
loaded again in the same call, fails again, and goes on for as long as
the screen names it.

- Each load on the desktop is a new thread that opens the file
  (`InHouse::load_music`, `Pending::spawn`, `crates/app/src/audio/in_house.rs`
  lines 1297–1302). On the web it is a coroutine with a fetch.
- Each failure is one `voice clip …` warning in the log, and nothing
  drops a repeat. A crash report keeps the log's last 200 lines, so they
  fill with this one.
- The bound, by arithmetic: 60 loads a second for one missing clip at 60
  frames a second, 180 for a full window of three. A slower load gives
  fewer: on the web it is one a round trip.

An ordinary game gets there: `Ctx::playable` (`crates/ui/src/ctx.rs`)
filters by the voice manifest, never by the files present. The web build
copies only a game's Ogg clips today, so a manifest entry for a FLAC or
MP3 clip is such a file. Music has no such fault: a track that failed
stays as `TrackState::Failed` (`player.rs` line 562). The one test,
`a_clip_that_fails_to_load_is_a_warning_and_silence` (line 614), asks for
a clip that is in neither list.

**2. A kept clip is dropped when it is stopped.** `Voices::stop` (lines
119–126) takes the clip that is playing out of `clips` with
`self.clips.remove`, whether or not it is still wanted, and the
`keep_wanted` after it loads the file again. So with `keep_voices([A, B])`,
saying B while A sounds, or saying A again while it sounds, reads A from
the disk or the network once more. If that takes longer than `LATE_SECS`
(0.3 s), a line said meanwhile is never heard. The module's own doc
promises otherwise (lines 14–16): "every clip of it stays loaded until the
screen names another set, so whichever is asked for plays at once".

3213 (done) added the kept set because a web demo lost its guide's lines
to slow loads. Its fix covered the coming window moving on, not a stop:
its test interrupts only clip 4, which isn't kept.

## Nick input

None.

## Scope

**In:**

- **`Clip::Failed`**, beside `Loading` and `Ready`. `poll` sets it, pushes
  the one warning and clears `asked` if it names that file. `keep_wanted`
  then finds the file in `clips` and doesn't load it, and frees the entry
  when nothing wants it, as it frees any other.
- **When a failed clip is tried again:** when it is said
  (`SoundRequest::Voice` for that file: one new load each time), when a
  `KeepVoices` or `PreloadVoices` comes whose list differs from the one
  held, and after its entry was freed. The same list sent again changes
  nothing. Write the rule in the module's doc.
- **`Voices::stop`** stops the sound and leaves its entry
  (`self.clips.get`). `request` and `stop_all`, its callers, both call
  `keep_wanted` after it, which frees what nothing wants.
- **A line named twice in `coming`.** `request` looks for a said line's
  place from the list's start, so the second saying of a repeated line
  moves the window back. Look from `passed` on first, then from the start.

**Out (do not do):**

- The FLAC and MP3 clips the web build leaves out (3352 does it).
- `LATE_SECS`, `AHEAD`, and running `keep_wanted` less often: no gain was
  measured.
- A voice line asked for as the window loses its focus (3358 does it).

## Implementation steps

1. The tests first, with the `Fake` backend of `player.rs`' tests; each
   fails on today's code.
2. `Clip::Failed`, `poll`, and the two places that match on `Clip`
   (`set_volume`, `stop`).
3. `request`: a `Voice` for a failed file, and a list that differs, take
   the failed entries out before `keep_wanted`.
4. `stop`, and the place in `coming`.
5. The module's doc, and `keep_voices`' doc in `crates/ui/src/ctx.rs` if
   it says anything of a failed clip.

## Acceptance criteria

- [ ] A broken clip in `keep`, and one in `preload`, played for 100 frames
      with nothing asked, are each loaded once and warned of once.
- [ ] Saying the broken kept clip loads it once more and warns once more;
      sending the same list again loads nothing; a different list that
      still names it loads it once.
- [ ] With clips 0 and 1 kept: say 0, say 1, say 0, say 0, `StopVoice`.
      The backend sees two `load` calls in all, and each line's `play` in
      the frame that asked for it.
- [ ] A clip that isn't kept or coming is still freed when it is stopped
      (`one_voice_at_a_time_and_stop_stops_it` passes unchanged), and a
      failed one leaves `held` empty.
- [ ] A coming list `[0, 1, 0, 2]` said in order never loads a clip twice
      because its window moved back.
- [ ] Guard (AGENTS.md rule 14): the tests above, over both lists a clip
      can be wanted by, so a new way to lose a wanted clip fails them.
- [ ] A `Behaviour:` line for shuyi-platform: a voice clip that fails is
      warned of once, and tried again only when it is said or the lists
      change.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`voice.rs`): the cases of the criteria.
- Property: over random `Voice`, `StopVoice`, `KeepVoices` and
  `PreloadVoices` requests with some files broken, no file is loaded while
  it is in `clips`, and every wanted file is in `clips` after each frame.

## Completion notes

*(Filled in by the session that completes the ticket.)*
