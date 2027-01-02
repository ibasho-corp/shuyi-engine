---
id: "4635"
title: "A looped sound cue may stream: opened at its first start, fed like a track, let go when stopped"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

## Progress

**Design** (to go in ADR-0328, whose number is reserved for this branch;
it amends ADR-0128 §2 and touches ADR-0271 and ADR-0303 §9):

- `SoundCue.streams`, its check at the cue's line, no voice cap counts it.
  A file in a subfolder of the music folder is refused: the web build
  copies only that folder's own files.
- Each start with a handle opens the file through `load_music`, for that
  handle alone. A stop drops it, or the opening under way. A start whose
  file is there at once is at its volume at once; one that came late rises
  over `LATE_RISE_S`, counting only time it is heard.
- A file that can't be opened: one warning, the cue is not tried again,
  `Audio::take_failed_sounds` says so, `App` tells
  `AudioQueue::sound_failed`, which ends its handles and answers later
  starts with an id that was never live (so a `SoundBed` doesn't start it
  each frame). It lasts until the manifest is set again, a failed fetch on
  the web too.
- What the game then reads depends on a file, so the session record keeps
  it (`FrameRecord::failed_sounds`, optional: the format's version stays)
  and a playback tells it again at the same frame.
- The Playdate clears `streams` and its export bakes the file as a sound.
- 4177 is open, so there is nothing to do for it here.

**Done:** the code and its tests, implementation steps 1 to 5. Passing:
the sound tests of assets, ui, platform, playdate and `in_house`, the
session and headless tests, the CLI's tests named `streams`, xtask's
`sound_parity` tests (they read the new scenario; they don't play it).

**Left**, in order:

1. Clippy with `-D warnings` on the touched crates (assets, ui, platform,
   app, playdate, cli), their whole tests, and CI's wasm32 clippy of
   `shuyi-app`. None has been run.
2. The sound gate has not been run with `streamed_loop_gapless`.
   A test of the disclosure check and of the baked pack with a streamed
   cue, if the one in `crates/cli/src/web.rs` isn't thought enough.
3. ADR-0328, `docs/formats.md`, `docs/platform-backends.md`, the book
   (`saves-and-settings.md`), the skills (`shuyi-new-game`, `shuyi-ship`,
   `shuyi-import-art` where they name sound files).
4. 4177's "Either order with 4635" and 4619's hand-over note.
5. The gates of the conductor's `standard.txt` (`tools/exhaustive.ron`:
   `SoundCue` and `FrameRecord` each have a new public field, so check
   `cargo xtask api --base origin/main` for a `Breaking:` line), the
   archive, the land and the pull request.

## Implementation steps

1. The field, its check and the manifest's docs.
2. The files: bake, export, web build and the disclosure check, each with
   a test beside the one for a track.
3. The player: a handled sound over a stream, with the group, ducking and
   volume path of a handled sound.
4. The late arrival and the cancelled start.
5. The sound gate gets a scenario: a streamed loop over its seam.

## Acceptance criteria

- [ ] A streamed cue and the same file as a plain looped cue give the same requests and, in the sound gate, no gap at the seam.
- [ ] Stopping it with a fade frees its stream; starting it again opens it again.
- [ ] With a file that arrives 1 s late, the first 200 ms rise from silence, and a stop at 0.5 s leaves it unheard.
- [ ] `streams: true` on a cue that isn't looped, or with two files, is refused at its line.
- [ ] An exported web build holds the file beside the page and not in the pack.
- [ ] 3253's bed tests, if they are there, pass with a streamed cue.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the check, the ramp, the cancelled start, the count of streams.
- Integration: the exports' file lists; the sound gate's scenario.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
