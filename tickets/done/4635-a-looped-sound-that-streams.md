---
id: "4635"
title: "A looped sound cue may stream: opened at its first start, fed like a track, let go when stopped"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 4635 — A looped sound cue may stream: opened at its first start, fed like a track, let go when stopped

## Context

A request from a game on the engine.

1. **The game ticket:** game#1616. It is not a blocker of this one.
2. **The job in one sentence:** long background loops (rain, a river, a
   crowd) cost no memory and no download until they are heard.
3. **The numbers** (no friction review): in the game that asks, six loops
   of 40 s are 3.18 MB of a 4.37 MB web pack, and about 21 of the 23 MB of
   decoded sound it holds for the whole session. At most two sound at once.
4. **The generic shape:** a looped `SoundCue` (`crates/assets/src/audio.rs`)
   is decoded whole at start, as every sound effect is (ADR-0128 §2).
   Music isn't: a track's file ships beside the game, is opened when it is
   played and is fed in pieces. A looped cue should be able to say it wants
   the same, and keep everything a looped cue has.
5. **An example from another genre:** a farming game's four seasons of
   birdsong, a racing game's crowd.

## Nick input

None.

## Scope

**In:**
- `SoundCue` gains `streams: bool`, `false` by default, written in the
  manifest. Only a looped cue may set it, with exactly one file: the check
  refuses the rest, at its line.
- **Its file lives where the music does,** in the folder shipped beside
  the game, not in the pack. The bake, the exports, the web build, the
  disclosure check and the package budgets treat it as a track's file.
- **It keeps what a looped cue has:** its handle, group, volume, ducking,
  pause, a stop with a fade, a volume changed while it plays, and a loop
  with no gap. 3253's `SoundBed`, which works through the handle, needs no
  change.
- **Opened at the first start, let go when stopped.** A start while it is
  still on its way is kept; a stop before it arrives cancels it.
- **A late arrival doesn't cut in:** when the file comes after its start
  was asked for, it begins with a ramp of 200 ms (*Tunable*) up to the
  volume that holds then.
- A missing file: one warning, then silence. `sound_is_live` is false for
  it.
- **Room for it:** the in-house backend mixes `STREAMS` (6) streams at
  most. The worst case, a crossfade of two tracks, a crossfade of two beds
  and a voice, is five. A test holds that sum. A start with no free stream
  is a warning and silence, never a track cut off.
- The Playdate bakes it as it does today, as a sound.
- `docs/formats.md`, `docs/platform-backends.md` and the audio skill and
  chapter. An amendment of ADR-0128 §2.
- **From 4634 (done):** the bank loads from `Player`'s queue, which
  `Player::unloaded` fills from the manifest (`Player::load` starts from it
  too): leave a streamed cue out of it there, and `load_ahead` never sees it.
- **Either order with 4177:** if 4177 is done, a streamed cue takes one of
  its voices for streams; if not, nothing to do (4177 counts streamed cues
  among those voices).
- Additive: a field with a default on a `#[non_exhaustive]` type. No
  dependency. The game's PR that moves the pin follows this one.

**Out (do not do):**
- One-shot sounds that stream.
- A loop region inside a file: 3806.
- Choosing by length by itself: the game says which cue streams.
- Fetching a stream ahead of its first start. A game that needs it at once
  leaves the cue as it is.

**Estimated size:** about 900 lines (code 380, tests 400, docs 120).

## Implementation steps

1. The field, its check and the manifest's docs.
2. The files: bake, export, web build and the disclosure check, each with
   a test beside the one for a track.
3. The player: a handled sound over a stream, with the group, ducking and
   volume path of a handled sound.
4. The late arrival and the cancelled start.
5. The sound gate gets a scenario: a streamed loop over its seam.

## Acceptance criteria

- [x] A streamed cue and the same file as a plain looped cue give the same requests and, in the sound gate, no gap at the seam. *(The gate's scenario is played in CI's browser.)*
- [x] Stopping it with a fade frees its stream; starting it again opens it again.
- [x] With a file that arrives 1 s late, the first 200 ms rise from silence, and a stop at 0.5 s leaves it unheard.
- [x] `streams: true` on a cue that isn't looped, or with two files, is refused at its line.
- [x] An exported web build holds the file beside the page and not in the pack.
- [x] 3253's bed tests, if they are there, pass with a streamed cue.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the check, the ramp, the cancelled start, the count of streams.
- Integration: the exports' file lists; the sound gate's scenario.

## Completion notes

`SoundCue::streams` (`with_streams`) plays a looped cue from its own file in
the music folder. Each start opens it through the backend's `load_music`
and its stop drops it. No backend gained anything to write: the in-house
mixer plays it on a stream, and the Playdate bakes and plays it as a sound.
ADR-0328.

Deviations and what to know:

- Size: 1,521 counted lines, 21 over the limit, nearly half of them tests. The
  last ones came with the review's fixes (the web build's music files and the
  sound gate's check of each sample), which are part of the same feature and
  can't land before it.
- A file in a folder below the music folder is refused, as the web build
  copies only that folder's own files.
- A file there at once plays at its volume at once. Only one that comes
  after the frame of its start rises.
- "`sound_is_live` is false" for a missing file makes the game's state
  depend on a file, which ADR-0303 §9 ruled out. So the session record
  holds the failure (`FrameRecord::failed_sounds`) and a playback tells it
  again. The queue also answers later starts of the cue with a dead id, or
  a `SoundBed` would start it every frame.
- One failed fetch on the web silences the cue for the rest of the run.
- The bake and the disclosure check needed no code: they go by folder. The
  web package has a test of its own; both checks see a streamed cue's file
  as they see any file of the music folder.
- The seam: the in-house backend's test holds every frame over the joins,
  and so does the sound gate's `streamed_loop_gapless` on a real browser's
  sound. Its first check, on the tones alone, passed a join one frame
  wrong, so `Expect::Periodic` holds each sample to the one a period
  before it. CI's recordings of 2027-01-02 repeat to 1 step of 32,768; with
  one silent frame put in, to 15,198.
- **A bug older than this ticket:** the web build shipped only the `.ogg`
  files of the music folder, while a manifest may name a `.flac` or `.mp3`
  there, as a track too: silent on the web. It ships all three now, from
  the check's own list (`audio::TRACK_EXTENSIONS`). The desktop exports
  copy the folder whole, and the Playdate's reads the manifest, so neither
  had it.
- `every_op_answers_alike_on_the_command_line_and_through_dispatch` failed
  once on this ticket's CI with nothing of it at fault: its two playtests
  began in two minutes, and it compared their dates. It leaves dates out now.
- The mixer's two stream tests read only what the ring holds, so a busy
  machine doesn't run it dry: 300 runs in a row passed.

Breaking: shuyi-assets: pack format `VERSION` 36 (a sound cue's binary form holds `streams`): a game bakes its packs again; a version 35 pack is refused.

```migration
since: 0.1.1
what: The pack format is version 36 (a sound cue holds whether it streams), so a pack baked before is refused.
old: pack format version 35
new: pack format version 36
before: |
  cargo shuyi bake   # a pack of version 35
after: |
  cargo shuyi bake   # bake again: a pack of version 36
```

Breaking: shuyi-assets: golden value `audio manifest: audio-manifest`: a game whose golden table holds a decoded audio manifest blesses it again (`cargo xtask golden --bless`).

```migration
since: 0.1.1
what: An audio manifest's golden value covers whether each sound streams, so a golden table holding one changes.
old: a golden table's audio manifest value of before
new: the same manifest's value with `streams`
before: |
  cargo xtask golden   # fails: "audio manifest" changed
after: |
  cargo xtask golden --bless
```

Behaviour: shuyi-cli: a web build ships the music folder's `.flac` and `.mp3` files beside its `.ogg` ones; one the game doesn't play now takes room, and an edition's disclosure check asks for it.
Guard: `a_sound_that_streams_ships_beside_the_page_and_not_among_the_games_files` ships one file of each extension a manifest may name.
Playdate: updated (`docs/targets/playdate.md`, *Sound*).
Book: updated (`site/content/learn/book/saves-and-settings.md`).
Skills: updated (`shuyi-new-game`, `shuyi-ship`).
Game: game#1616
Coordinated: no peers told (the conductor's instruction)
Follow-ups: none
