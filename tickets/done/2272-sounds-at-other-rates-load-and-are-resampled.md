---
id: "2272"
title: Sounds at 22.05, 24, 32 and 48 kHz pass the manifest check and play with no re-export
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3393"]
nick_input: none
completed: 2027-01-02
---

# 2272 — Sounds at 22.05, 24, 32 and 48 kHz load and play

## Context

The engine refuses every sound file that isn't at 44.1 kHz.
`shuyi_assets::audio::SAMPLE_RATE` is `44_100` (`crates/assets/src/audio.rs:812`),
and `playable_problem` (same file, line 880) answers
"48000 Hz; must be 44100 Hz" for anything else. The manifest check
(`format_problem`), the `Sound` formats of 2203
(`crates/assets/src/audio/formats.rs`, `sound`, line 78) and the Playdate
exporter (`crates/cli/src/export/playdate/audio.rs`, `decode`, line 107) all
apply that rule. The tests pin it: `audio.rs` lines 1928–1941 and
2435–2436, `audio/decode/tests.rs:174`,
`crates/assets/src/format/builtin_tests.rs:715`, and `codec_tests.rs:357`.

The rule came from the game (game ADR-0026, game ticket 0212), for a sound
library that resampled badly and is gone since 3079: every build now plays
through the engine's own mixer, which doesn't have that fault.

48 kHz is the default rate of most audio editors, sound libraries and asset
stores, and 22.05 kHz is common for small retro sound effects. So a user's
first imported sound often fails the check, and they must re-export it by
hand. Godot, Unity, Defold and Bevy accept any common rate. (A blind-spot
audit of 2026-11-23 found this, as a low-severity first-use problem.)

**The engine's own voices fail the rule too.** `shuyi voice make` writes
each clip at the rate its model returns (`soundfile.write(…, rate)` in
`crates/cli/src/contract/voice/speak.py`). For Qwen3-TTS that is 24,000 Hz
as far as the audit knows; nothing in the repository records it, so step 1
reads it. `shuyi import` then refuses such a clip, and so would a Playdate
bake of one. The voice manifest's reader opens no clip, and desktop play
resamples, so nobody hears of it today.

Most of the work is already done:

- The in-house mixer (3030, done) resamples any source rate to the device's
  rate, in integers, with a carried remainder so nothing drifts
  (`crates/sound/src/mix/resample.rs`, `Position` and `between`). The
  backend mixes at `Output::preferred_rate()`, often
  48 kHz (`crates/app/src/audio/in_house.rs`, line 946). It already plays a
  44.1 kHz file at another rate. Only the manifest check stops it.
- `shuyi_ui::audio::Samples` (`crates/ui/src/audio/samples.rs`) already
  takes any rate from 1 to `Samples::MAX_RATE`.

What is missing is the check itself, and an integer conversion for the
Playdate bake, whose player wants 44.1 kHz. The bake reaches
`shuyi-sound` since 3393, so it uses the mixer's own.

Builds on 3030 (the mixer's resampler), 2203 (the `Sound` formats), ADR-0063
(audio baked for the Playdate) and ADR-0066 (library codecs, an owned
mixer).

Amended 2026-12-22 (audit): 24 kHz joins the accepted rates for the
engine's own voice clips, the work on the removed sound library is gone,
and the bake resamples with `shuyi-sound`'s arithmetic, not a copy of it.

## Nick input

None.

## Scope

**In:**

- **The rule.** `shuyi_assets::audio` accepts the rates in a new
  `pub const SAMPLE_RATES: [u32; 5] = [22_050, 24_000, 32_000, 44_100,
  48_000]`. `playable_problem` answers "{rate} Hz; must be 22050, 24000,
  32000, 44100 or 48000 Hz" for any other rate, its list written from the
  constant. `SAMPLE_RATE` stays, with the same value.
  It now means the rate the Playdate plays at, and
  the rate `.sfx.ron` sound effects render at (2225, `sfx::render`). The game re-exports it, so it
  must not move.
- **The resampler.** Make a public `shuyi_sound::resample(samples: &[i16],
  channels: Channels, from: u32, to: u32) -> Vec<i16>` over `Position` and
  `between` of `crates/sound/src/mix/resample.rs`, so the bake and the mixer
  share one arithmetic. It works on interleaved samples and uses integers
  only. The step is `from / to` in 1/65536 of a frame, its remainder carried
  in whole units of `to`. Interpolation is linear, rounded to nearest.
  - The output has `frames × to / from` frames, rounded down, and at least
    one if the input has any.
  - It never reads past the last frame: the last frames hold it.
  - When `from == to`, the samples come back unchanged.
- **The in-house backend** needs no code change. Add a test that a 48 kHz
  and a 22.05 kHz file load and play to the right length.
- **The voice tool** checks what it made: after each clip, `voice make`
  (`crates/cli/src/contract/voice.rs`) runs `format_problem` on it, and a
  problem becomes a limit of the answer that names the clip. The clip is
  kept, since desktop play takes any rate. So a later model that writes
  another rate is noticed the day it is pinned.
- **The Playdate bake** (`crates/cli/src/export/playdate/audio.rs`,
  `decode`) resamples a file at another accepted rate to `SAMPLE_RATE`,
  before it averages the file to mono. It still refuses a rate outside
  `SAMPLE_RATES`, with the manifest check's message. The export's output
  names each file it resampled, with both rates, in the same place it
  reports its other per-file work.
  - **Either order with 3334:** if 3334 is done, a baked track's loop
    region from the file's own tags is scaled to the baked rate:
    `frame × SAMPLE_RATE / rate`, rounded down, for the start and the
    length. One test covers a 48 kHz `intro_loop`-shaped track. If not,
    nothing to do here (3334 scales the region when it bakes one).
  - Raise `audio::FORMAT` with it, as what the bake writes changes.
- **From 2234 (done):** the manifest's FLAC and MP3 messages (from
  `playable_problem`, through 2203's `Sound` formats) name `SAMPLE_RATES`
  as the others do.
- **Either order with 3239:** if 3239 is done, `resample` already uses its
  interpolation, as the two share it; if not, nothing to do.
- **Docs.**
  - `docs/formats.md` (lines 296, 367, 923 and 1013): the accepted rates,
    and that the player converts them.
  - `docs/targets/playdate.md` (line 200): the bake resamples to
    44,100 Hz.
  - `resample` and `SAMPLE_RATES` get rustdoc.
- **Public API.** `shuyi_assets::audio::SAMPLE_RATES` and
  `shuyi_sound::resample` are additions: a const and a function, not types.
  Nothing breaks.
- **For the game.** It pins `50472bbcd3084555a61728a5d07518f720bd6514`.
  It re-exports `SAMPLE_RATE` and `format_problem`
  (`crates/content/src/audio.rs`). It uses `SAMPLE_RATE` in its tools
  (`crates/tools/src/sfx.rs`, `playdate_audio.rs`, `voice_test.rs`). Both
  keep their meaning. Every one of its files is 44.1 kHz:
  `gh search code --repo ibasho-corp/visions-of-shuyi "44.1 kHz"` finds that
  rule in `assets/audio/README.md`, `docs/voice.md` and game ADR-0084.
  That rule is now the game's own convention, and the engine no longer
  enforces it. `gh search code --repo ibasho-corp/visions-of-shuyi "must be
  44100"` finds nothing, so no game test reads the old message. The
  game's next pin bump needs nothing. The completion notes carry a
  `Behaviour:` line: the manifest check accepts 22.05, 24, 32 and 48 kHz
  sounds, and its message for another rate changes.

**Out (do not do):**

- Any other rate: 8, 11.025, 16 or 96 kHz, and so on. A later ticket
  can add one to `SAMPLE_RATES` when a game asks.
- Baking a game's voice clips for the Playdate (3078 does it, through the
  `decode` this ticket changes).
- More than two channels.
- Any measure of how good the resampler is. That is 3239's job: it
  measures the mixer's resampler.
- Converting at bake time for the native or web packages. The pack keeps
  a file's own bytes (ADR-0007; 2234's Out).
- Pitch (2345, 2379): the mixer's playback rate is separate from this.
- The sound-parity corpus (`tools/sound-parity/corpus.ron`): it stays at
  44.1 kHz. The tests below cover the other rates.

**Estimated size:** about 450 lines (code 150, tests 230, docs 70).

## Implementation steps

1. Read the voice model's output rate at `MODEL_REVISION`
   (`crates/cli/src/contract/voice/qwen.rs`): from a real clip's header,
   or from the model's own published configuration at that revision. If
   it isn't 24,000 Hz, that rate takes 24 kHz's place in this ticket. Say
   in the notes where it was read.
2. `crates/sound/src/mix/resample.rs`: `resample`, exported as
   `shuyi_sound::resample`. In `shuyi-assets`, add `SAMPLE_RATES` beside
   `SAMPLE_RATE`, and change `playable_problem` and its doc comment.
3. Update the rate tests named in Context: 22.05 kHz and 48 kHz now pass,
   and 96 kHz and 8 kHz are refused with the new message.
4. `crates/app/src/audio/in_house/tests.rs`: a 48 kHz WAV and a 22.05 kHz
   OGG play to the length their header gives.
5. `crates/cli/src/export/playdate/audio.rs`: resample in `decode`, and
   report each converted file. Settle the 3334 clause.
6. `crates/cli/src/contract/voice.rs`: the check of each clip made.
7. Do 2234's note and settle the 3239 clause, then write the docs.

## Acceptance criteria

- [x] `format_problem("a.wav", <48 kHz stereo PCM WAV>)`,
      `format_problem("a.ogg", <22.05 kHz mono OGG>)` and the same at
      24 kHz are `None`. `format_problem` at 96 kHz answers "96000 Hz;
      must be 22050, 24000, 32000, 44100 or 48000 Hz".
- [x] `resample(&[0, 100, 200, 300], 1, 22_050, 44_100)` is 8 samples,
      starting `[0, 50, 100, 150, 200, 250, 300, 300]`: half steps, rounded
      to nearest, with the last frame held. `resample` of any input with
      `from == to` returns the input.
- [x] One second of samples resampled from 48,000 to 44,100 Hz has exactly
      44,100 frames, and from 22,050 to 44,100 Hz exactly 88,200 frames.
- [ ] A new game (`shuyi new`) plays a 48 kHz WAV and a 22.05 kHz OGG with
      no re-export, on the desktop and on the web (how it was tried is in
      the notes). (not done: no window or browser was run and nothing was heard;
      the in-house backend's test loads and plays both kinds of file)
- [x] The completion notes say the voice model's rate and where it was
      read. `voice make` with a test program that writes an 11,025 Hz clip
      answers with a limit naming the clip and the rate, and keeps it.
- [x] `shuyi export playdate` bakes a 48 kHz OGG to an ADPCM WAV whose
      header says 44,100 Hz, with `frames × 44_100 / 48_000` frames, and
      the export's output names the file with both rates.
- [x] The resampler uses no float (`shuyi-sound` denies
      `clippy::float_arithmetic` outside tests). A unit test pins a golden
      hash of its output for a fixed sweep (48 kHz to 44.1 kHz, stereo,
      1,000 frames).
- [x] 2234's note is done, and each *Either order* item (3239, 3334) is settled: done here, or
      noted in the other ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `resample` (in `shuyi-sound`) lengths, rounding, the held last
  frame, mono and stereo, `from == to`; `playable_problem` for every rate in
  `SAMPLE_RATES` and two outside; the Playdate `decode` at 22.05, 24
  (mono) and 48 kHz; the check of a clip `voice make` wrote.
- Property: for any `from` and `to` in `SAMPLE_RATES` and up to 10,000
  frames, the output has `frames × to / from` frames rounded down (at
  least one), and every output sample lies between the two input samples
  it interpolates.
- Smoke: one mono voice at full volume played through
  `shuyi_sound::mix::Mixer` at 44.1 kHz from a 22.05 kHz source matches
  `resample` sample for sample. If the mixer's balance or gain changes a
  sample, the test says where, and the completion notes say why.
- Integration: the in-house backend plays a 48 kHz and a 22.05 kHz file
  to their header's length; the manifest check over a bundle with a
  48 kHz sound passes.

## Completion notes

- **Done.** `SAMPLE_RATES` and the new message in `shuyi-assets`;
  `shuyi_sound::resample` on the mixer's `Position` and `between`; the
  Playdate bake resamples before it mixes to mono (`audio::FORMAT` 3); `voice
  make` says a clip the engine can't play, and keeps it. The in-house backend
  needed no change.
- **The voice model's rate** is 24,000 Hz: `output_sample_rate` in
  `speech_tokenizer/config.json` of `Qwen/Qwen3-TTS-12Hz-1.7B-Base` at
  `MODEL_REVISION` (`fd4b2543...`), read on Hugging Face. So 24 kHz stays.
- **Not tried (acceptance 4):** no new game was run in a window or a browser,
  and nothing was heard. What stands in: the in-house backend's test, which
  loads and plays a 48 kHz WAV and a 22.05 kHz OGG to their full length; the
  desktop and web builds both play through that backend.
- **The export's list** is in its `warnings`, one a file (`resampled
  <file>: 48000 Hz to 44100 Hz`), which needs no new field. The bake hands it
  over in `resampled.txt` in the folder it bakes into (`bake --audio`'s too),
  and it stays out of the `.pdx`.
- **One addition more than the Scope:** `shuyi_assets::audio::rate_problem`,
  so the bake refuses a rate in the manifest check's words.
- The smoke test found no sample the mixer's gain changes.
- **2234's note:** done, as every format's message comes from
  `rate_problem`. **3239:** open, nothing to do there. **3334:** open; its
  clause now says the bake resamples, so it scales the region.
- Book: no change. No chapter states a sample rate, so none became wrong, and
  `assets-and-formats.md` is one word under its cap.
- Behaviour: the manifest check accepts 22.05, 24, 32 and 48 kHz sounds, and
  its message for another rate changes.
- Coordinated: no peers told (the conductor's instruction).
