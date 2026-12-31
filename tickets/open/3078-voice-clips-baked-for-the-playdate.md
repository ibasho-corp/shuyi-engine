---
id: "3078"
title: "Voice clips baked for the Playdate: the export bakes a game's voice folder and its manifest, and a game's voices play there"
type: feature
milestone: "Engine: Playdate"
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2272"]
nick_input: none
completed:
---

# 3078 — Voice clips baked for the Playdate

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.2): the Playdate ships later than the releases lined up so far. It was questioned with the Playdate requests of the games (D-2026-12-30.5).

## Context

- **From 3029 (done):** the shared player (`shuyi_platform::audio::player`,
  ADR-0063) plays voice clips on the Playdate as file players, from `voice/`
  in the `.pdx` (`VOICE_DIR` in `crates/playdate/src/audio.rs`). 3029 bakes
  sounds and music only, as its ticket said.
- **The backend never tells the game it has voices.** `Ctx::play_voice`
  sends a request only for a line of the voice manifest, which reaches the
  game as `Setup::voice_manifest`. `App::setup` leaves it `None`, and only
  `shuyi-app` fills it (`Start::before_load` in `crates/app/src/lib.rs`).
  `Driver::new` in `crates/playdate/src/driver.rs` doesn't. So a game on the
  Playdate asks for no voice at all, and baked clips alone would still be
  silent. `docs/targets/playdate.md` and ADR-0063's *Consequences* say a
  voice there is silence with a warning. That holds only for a game that
  sets a manifest itself.
- **No friction review:** a missing feature. No game ships voices on the
  Playdate yet, so a game asking for it is the moment to start this.
- **Outside tactics:** a visual novel exported to the Playdate.
- **The rate.** The Playdate bake's `decode` refuses any rate but 44.1 kHz,
  and the voice tool's clips aren't at that rate as far as the audit knows.
  2272 makes the bake resample them (and reads the voice model's rate).

Amended 2026-12-22 (audit): the bake and the backend carry the voice
manifest too, the one language a build ships is baked straight to `voice/`,
and 2272's resampling comes first.

## Nick input

None.

## Scope

**In:**
- `GameAudio` (`crates/cli/src/game.rs`) gains the voices it ships, an
  optional field added additively (ADR-0039): the folder, the language and
  the manifest's file name, as `shuyi_app::VoiceFiles` has them. `None`: no
  voices, as today.
- The bake (`crates/cli/src/export/playdate/audio.rs`) writes each clip of
  `<folder>/<lang>/` to ADPCM at `voice/<clip>.wav`, and the manifest as it
  is to one fixed path. Both paths are constants beside `BAKED_SOUND_DIR` in
  `shuyi_assets::audio` (`BAKED_VOICE_DIR`, `BAKED_VOICE_MANIFEST`), which
  the backend reads too, in place of its private `VOICE_DIR`.
- `Driver::new` reads the manifest with `Sdk::read_bundled` and hands it to
  the game through `Start::before_load`. With no such file the game has no
  voices and nothing is logged, as on the desktop.
- **From 4637 (done):** `Setup::ctx` leaves that manifest out for a game that
  names its voices' language (`GameData::voice_lang`), which would be silent
  here. So `Driver` hands such a game the one baked manifest once it has
  loaded, with `App::set_voice_manifest`, when `Ctx::voice_lang` is the baked
  language or a region of it, and `None` when it is another.
- `docs/targets/playdate.md` and ADR-0063's line say what is true now.

**Out (do not do):**
- Several languages in one `.pdx`: a build ships one, as on the desktop.
- Resampling: 2272 does it, and the clips are baked through its `decode`.
- A voice's group (2725, parked).

## Implementation steps

1. Read `crates/app/src/lib.rs`'s `run` and `crates/app/src/audio/voice.rs`
   for where the desktop looks, and the bake (`audio::jobs`, `audio::bake`,
   and `ready_audio` in `crates/cli/src/contract/bake.rs`).
2. Add the voices to `GameAudio`, their clips to `audio::jobs`, and the
   manifest to what the bake writes. Check that `pdc` copies the manifest
   into the `.pdx` as it is, as it does the game's pack.
3. Read the manifest in `Driver::new`.
4. The tests, then the two docs.

## Acceptance criteria

- [ ] A game whose screen calls `ctx.play_voice(line)`, run through `Driver`
      on the fake SDK with a baked manifest and clip, opens that clip's file
      player, and `ctx.voice_playing()` names the line.
- [ ] The same game with no manifest in the `.pdx` plays no voice and logs
      nothing about voices.
- [ ] A clip the manifest lists and the `.pdx` lacks is one warning and
      silence.
- [ ] The bake puts `<folder>/en/scene/line.ogg` at `voice/scene/line.wav`,
      where the backend opens it, and the manifest where `Driver::new` reads
      it.
- [ ] `docs/targets/playdate.md`'s *What doesn't work yet* loses its line.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (host): `Driver` against the fake SDK, from a game's own
  `play_voice`, not a request made by hand.
- A bake test of a clip and the manifest. The bake test's clip is a 24 kHz
  mono OGG (or the rate 2272 read for the voice model).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
