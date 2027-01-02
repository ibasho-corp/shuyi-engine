---
id: "2384"
title: "Music on the short path: audio.ron's music cues played, checked and shipped, the music clock running, and a stage's own part checked against them"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2384 — Music on the short path

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [8:20], [41:08] and [41:37–41:55]. In the trial a made `.wav` was refused, then an `.ogg` passed every check and was a 404 on the web. It was the run's only reading of our source.

Steps to add:

a. `crates/assets/src/audio.rs`: `wav` joins `TRACK_EXTENSIONS` and its message. `verify --complete` warns of a `.wav` track over 1 MB.
b. `crates/app/src/lib.rs`, `basic_config`: `Files::music` reads `music/<file>` from the installed bundle, and both `load_music` of `audio/in_house.rs` take the bundle's bytes first.
c. `crates/cli/src/web.rs`, `package`: when `audio.ron` names a track that is neither embedded nor in the built page, fail, naming the cue and both paths.
d. The Sounds section of `skills/shuyi-new-game/SKILL.md`: three lines on music, and one that a generated or recorded file beats a preset, with the cue line to write. No `web.music` line is needed in a new game.

**Done when**, besides the criteria below: in a new blank game, one file and one line of `audio.ron` play on the desktop and on the web, with no request answered 404. **Guard:** CI's export job checks that the built page holds the track.

## Context

Found by the skill pack's authors (1134), writing the worked examples of
`shuyi-dialogue` and `shuyi-cinematic`. A game on the short path
(ADR-0036, `BasicData`) has no music:

- `BasicData::load` (`crates/ui/src/basic.rs`) gives the game
  `AudioManifest::default()`, and `run_game` (`crates/app/src/lib.rs`)
  plays with `no_sound` files. So a `.dlg` scene's `@music` line, a
  cinematic whose length is a music cue (`Length::Music(cue)`), and a
  screen that keeps time with the music (`Ctx::music_clock`) work only
  in a game that writes its own `GameData` with its manifest (Hello,
  Grid: `sound::manifest()`, `GameData::audio_manifest`).
- A stage's `own` function gets the game's `Bundle` alone. So even with
  a manifest in its files, it can't check a cinematic against its music
  cues (`cinematic::check` takes `&AudioManifest`) or a scene's `@music`
  lines (`SceneRules::music_problem`). The cinematic skill's example
  checks against an empty manifest.

2225 makes `BasicData::load` read `audio.ron` when the game's files have
it, and `run_game`'s sound files read the installed bundle, for its
sound effects. Its *Out* leaves music aside. This ticket builds on it
for music.

**It lets a game ship silent** (audit of 2026-12-21). `shuyi verify
--complete` asks for a music cue, but its `audio` part
(`crates/cli/src/contract/verify/ship.rs`) only checks that the list
isn't empty. So a short-path game passes the bar by naming a track that
never plays, or that isn't there: with no music folder, nothing looks for
the file. And SH2210's page tells the maker to add a `.wav`, which
`audio.ron` refuses: a track is `.ogg`, `.flac` or `.mp3`
(`TRACK_EXTENSIONS`, `crates/assets/src/audio.rs`).

Amended 2026-12-22 (audit): a tune is rendered by the backend's music
load, not by this ticket's music folder, and 4172's sound reload has its
either-order clause here.

## Nick input

None.

## Scope

**In:**
- **Music cues play on the short path.** With 2225's `audio.ron` read,
  its `music` cues (OGG, FLAC or MP3 files under the manifest's music folder,
  `files/music/`) play through `run_game` as a long-form game's do.
  **From 2225 (done):** `BasicData::load` reads `audio.ron`
  (`basic::AUDIO_RON`) with its sounds and music cues, and `run_game`'s
  `Files` (`basic_config`, `crates/app/src/lib.rs`) read the sounds
  from the installed bundle through `audio::playable`, but has no music
  folder (`music: None`): give it one, and the tests and the docs.
- **The music clock runs** in the Harness for a short-path game whose
  screen asks for a cue (`Harness::music_clock`, `Ctx::music_clock`). A
  test proves it with a cue of a short OGG in a test bundle.
- **A stage's own part can read the manifest**: `shuyi_ui::basic::audio_of(bundle:
  &Bundle) -> Result<AudioManifest, Vec<ContentError>>`, the same read
  `BasicData::load` does (2225's), so `own` checks a cinematic's
  `Music(cue)` and a scene's `@music` against the game's cues. One
  function, used by both, so they never differ.
- **The skills:**
  - `skills/shuyi-cinematic/SKILL.md`, *Music*: a short-path game names
    its music in `audio.ron`, a cinematic's length may be `Music(cue)`,
    `own` checks it with `audio_of`, and a screen keeps time with
    `ctx.music_clock`. Its worked example adds a short music file and a
    music-timed cinematic only if the file can be made in the example
    (a few seconds of OGG, FLAC or MP3 under a license rule 7 allows),
    and otherwise keeps `Seconds`;
  - `skills/shuyi-dialogue/SKILL.md`: `@music` lines play on the short
    path, and `own` checks them against `audio.ron`;
  - `skills/shuyi-animate/SKILL.md` names no music today. Check that it
    still says nothing wrong about it;
  - `check-skills` passes, and the examples pass in CI's `skills` job.
- **The book:** chapter 6 (`games-and-screens.md`, *The context*) teaches
  `ctx.audio.play_music("garden")`, which plays nothing on the short path
  until this lands. **Either order with 2898:** if 2898 is done, take out
  its sentence saying music needs a game with its own `GameData`; if not,
  nothing to do (2898 then adds no such sentence).
- **A track that isn't there is an error.** `shuyi check` fails on a
  music cue whose file isn't in the game's files, naming the cue and the
  path, as it does for a sound. The ship bar's `audio` part fails when a
  track `audio.ron` names is missing or can't be decoded.
- **The track ships.** The web and desktop exports of a short-path game
  carry each track where the player reads it, with no `web.music` line
  for the maker to know about.
- **The docs say where a track goes** and which formats music takes:
  SH2210's page and the book.
- **Either order with 3352:** if 3352 is done, the web export carries all
  three formats, and its test uses each; if not, its test uses an OGG
  track (3352 widens the copy).
- **Either order with 4081:** if 4081 is done, its `audio` part already
  asks for a cue that played: add the check of the track's file beside it;
  if not, add that check to the part as it is (4081 keeps it).
- **Either order with 3615:** if 3615 is done, Snake has its new look and
  sounds but no music: add its track to `audio.ron`; if not, nothing to do
  (3615 adds the track itself).
- **Either order with 2383:** if 2383 is done, its talk screen hands a
  scene's `@music` lines to the game's music as the scene reaches them
  (`DialoguePlayer::take_music`). If not, nothing to do (2383 does it
  once this is done, by its own clause).

- **Either order with 3802 (tunes):** if 3802 is done, the test bundle
  also gets a `.tune.ron` cue, and its clock runs. The music folder
  gives the file as it is: the backend's music load renders it. If not,
  nothing to do (3802 adds that cue).

- **Either order with 4172:** if 4172 is done, sounds reload under
  `run --watch`: a changed music track is loaded anew at its next start,
  and the docs say that an own part reading `audio_of` starts the game
  over when a sound changes, since its read is recorded with the own
  part's; if not, nothing to do (4172 does both).

**Out (do not do):**
- MIDI, sequences and tracks (2205, 2206, parked) and a beat clock
  (2365, parked);
- music in the minimal template's files: a new game stays silent until
  it adds music (2225 gives it its menu sounds);
- crossfades (2341) and ducking (2343), which work on any game's music
  once it plays.
- **Either order with 2786:** if 2786 is done, add short-path music
  (`audio.ron`'s music cues) to `skills/shuyi-audio/SKILL.md` and its
  worked example, and a `music` recipe to `examples/cookbook/` (with its
  README row); if not, nothing to do (2786 writes them from this
  ticket's work).

**Estimated size:** about 700 lines (code 300, tests 280, docs 120).

## Implementation steps

1. Read 2225's completion notes, `crates/ui/src/basic.rs`,
   `crates/app/src/lib.rs`'s `run_game` and its `Files`, and how Hello,
   Grid gives its manifest.
2. Add `audio_of`, have `BasicData::load` use it, and write the tests
   below.
3. Make music play on the short path: `run_game`'s `Files` with a
   music folder (2225 left it `None`).
4. Update the skills and their worked examples, and run them.
5. Run the gates.

## Acceptance criteria

- [ ] A short-path game with a music cue in `audio.ron` plays it, and
      its `music_clock` runs in the Harness (a test).
- [ ] A short-path stage's `own` checks a cinematic's `Music(cue)`
      against `audio.ron` with `audio_of` (a test with a cue the
      manifest lacks: its error names the cue).
- [ ] Chapter 6 says how a short-path game plays music, with no limit
      that is gone.
- [ ] `check` on a short-path game whose track is missing fails with the
      cue and the path, and so does the ship bar's `audio`. It also fails
      on a track that can't be decoded.
- [ ] A web export and a desktop export of a short-path game with a music
      cue hold the track (a test on each built package).
- [ ] SH2210's page names `.ogg`, `.flac` and `.mp3`, and the folder.
- [ ] The skills say how a short-path game uses music, and
      `check-skills` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/ui/src/basic/tests.rs`): `audio_of` on a bundle with and
  without `audio.ron`; `BasicData::load` and `audio_of` give the same
  manifest.
- Integration (`crates/platform`'s Harness tests): a short-path test game
  asks for a cue, and `music_clock` advances with `wait`.
- Integration: the skills' worked examples in CI's `skills` job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
