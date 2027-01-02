# ADR-0328: A looped sound may stream: opened by its start, let go by its stop, and a file that can't be opened is in the record

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 4635 (this); 4634, 4177, 3806, 3253
- **Extends:** ADR-0055 (a sound started with a handle may play a stream of its own); ADR-0072 (`FrameRecord::failed_sounds`)
- **Amends:** ADR-0128 §2 (a looped cue that says so is never decoded whole); ADR-0271 §4 (one that streams and comes late rises from silence); ADR-0303 §9 (a cue that streams and can't be opened is told to the game, and recorded)
- **Governs:** `crates/assets/src/audio.rs`,
  `crates/platform/src/audio/player.rs`,
  `crates/platform/src/session.rs`, `crates/ui/src/audio/added.rs`,
  `crates/playdate/src/audio.rs`,
  `crates/cli/src/export/playdate/audio.rs`

## Context

Every sound effect is decoded once and kept (ADR-0128 §2). For a click that
is right. A long background loop (rain, a river, a crowd) pays for it all
session: in the game that asks, six loops of 40 s are 3.18 MB of a 4.37 MB
web pack and about 21 MB of decoded sound, and at most two sound at once.

Music pays neither. A track's file ships beside the game, is opened when it
is played and is fed to the mixer in pieces. The in-house mixer has six
streams (`STREAMS`), and a crossfade with a voice over it takes three.

## Decision

1. **`streams: true` on a sound cue** (`SoundCue::streams`, `false` when left
   out) plays it as a track's file is played. Everything else a looped cue has
   stays: its handle, group, volume, ducking, pause and fades, and a game asks
   for it in the same way. The check refuses it at the cue's line unless the
   cue is `looped: true` and has exactly one file, an `.ogg`, `.flac` or
   `.mp3` in the music folder itself: the web build copies no folder below it.
   Of that folder it ships all three (`audio::TRACK_EXTENSIONS`, one list for the
   check and the build). It took the `.ogg` files alone, so a FLAC or MP3 track
   was silent on the web.
2. **The file is a track's file.** It is in the music folder, beside the game
   and never in the pack, so the bake, the exports, the web build, the
   disclosure check and the budgets see it with no rule of their own. The
   sound bank never loads it, and `max_voices` and `max_copies`, which count
   no handled sound, don't need its length.
3. **Each start opens the file for its own handle**, and the stop drops it, or
   the opening still under way. Nothing is fetched ahead.
4. **A file there at once plays at its volume.** One that came after the frame
   of its start rises from silence over `LATE_RISE_S` (200 ms, tunable), to
   the volume that holds by then. Only time it is heard counts: not while it
   is paused or the game is suspended, nor before the output has taken it.
5. **A file that can't be opened** is one warning, and is not tried again. The
   device says so (`Audio::take_failed_sounds`, a provided method), `App` tells
   the queue before the game's frame (`AudioQueue::sound_failed`), and the
   cue's handles end: `sound_is_live` is `false`, and a later start asks for
   nothing. Without that last part a `SoundBed`, which starts its cue when its
   handle is dead, would start it in every frame. It holds until the
   manifest is set again.
6. **That failure is in the session record**
   (`FrameRecord::failed_sounds`), and a playback tells the game at the same
   frame. `sound_is_live` now depends on a file, which ADR-0303 §9 ruled out,
   so the record must hold it or a replay could differ. The field is optional
   and the format's version stays.
7. **No free stream** is a warning and silence for the sound that asked. A
   track is never cut off for one. The most a game plays by the engine's own
   means is five: two tracks, two beds, a voice. A test holds that there is
   room.
8. **The Playdate plays it from memory**, as before: its export bakes the file
   among the sounds, and its player ignores the field.

## Consequences

- A long loop costs no download and no memory until it is heard, and each
  start opens the file again: on the web the browser's cache decides whether
  that is a fetch.
- On a slow connection a loop begins late. It never cuts in.
- One failed fetch on the web silences the cue for the rest of the run.
- A cue can't be both: the same file as a kept sound needs a second cue, and
  a copy of the file in the sound folder.
- The pack format is version 36, as a cue's binary form holds the field: a
  game bakes its packs again.
- A record made by a build with this field and a failed sound in it is not
  read by an older engine.

## Alternatives considered

- **Stream by length,** every loop over some seconds: a cue's file would move
  from the pack to the music folder as it is edited, with no line of the
  manifest saying so.
- **Play beds as music:** tracks have no handle, no group of a game's own and
  no pause with the sounds, and a second track crossfades the first out.
- **Keep the stream open after a stop:** a quicker second start, but a loop
  nobody hears would hold one of six streams.
- **Keep the failure from the game:** nothing to record, but `sound_is_live`
  would be true of a sound that never plays.
- **Try a failed file again at each start:** it would mend a dropped
  connection, and have a bed ask for a missing file in every frame.
