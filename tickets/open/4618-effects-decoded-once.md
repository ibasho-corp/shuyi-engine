---
id: "4618"
title: "A FLAC or MP3 sound effect is decoded once, and a decoded sound holds only its own samples"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["4173"]
nick_input: none
completed:
---

# 4618 — A FLAC or MP3 effect is decoded once, and a decoded sound holds only its own samples

## Context

From the audit of 2026-12-22 (findings src-045.5, and parts of src-045.2,
th-audio.4 and adr-003.0). Two small wastes on the one path that loads a
sound effect. Read from the code; the times are not measured.

**1. A FLAC or MP3 effect is decoded, written as a WAV and parsed again.**
`Backend::load_sound_file`'s default (`crates/platform/src/audio/player.rs`
line 127) runs `decode_to_wav` over it and hands the WAV to `load_sound`.
That was for quad-snd, which read no FLAC or MP3. The in-house backend
keeps the default, though its own `decode`
(`crates/app/src/audio/in_house.rs` line 121) reads both kinds from their
bytes, so those two arms are reached only by a file under a wrong name.
While it loads, such an effect is in memory as its file, as a WAV and as
samples.

**2. The bank keeps spare room for each longer sound.** `read_all`
(`crates/sound/src/source.rs` line 86) starts from an empty `Vec` and adds
up to 8,192 samples at a time, so the vector doubles as it grows, and the
bank keeps it as it is for the game's whole life. A 1.6 s stereo effect at
44.1 kHz has 141,120 samples and holds room for 262,144. Over lengths
spread evenly on a log scale, a doubling vector is on average 72 % full
(1 / (2 ln 2)), so 28 % of the room is spare: about 7 MB of 25 for 100 s
of stereo effects (17.6 MB of samples). That is arithmetic, not a
measurement. A sound of up to 8,192 samples (186 ms mono) is read in one
go and has no spare room. So the gain is a few megabytes for a game with
many long effects, mostly of use on the web, whose heap never shrinks.

## Nick input

None.

## Scope

**In:**

- **`InHouse::load_sound_file`** (4173 writes it) hands a FLAC or MP3
  file's bytes to `load_sound` as they are. On the web the browser is asked
  about them first, through 4173's `Vets`, as `.wav` and `.ogg` files are:
  4173 leaves these two kinds out because the engine decodes them to a WAV,
  which ends here. Change its test of the names and its ADR's sentence on
  them. Every other file,
  a `.sfx.ron` among them, goes the default way. A file under a `.flac`
  name that holds a WAV loads as now: `Kind::of` reads what is there.
- **`read_all`** reserves `total_frames` times the channels first, at most
  1,048,576 samples, so a header that lies can't ask for much, and calls
  `shrink_to_fit` before `Pcm::new`. An Ogg file says no length, so the
  shrink does it alone.
- The backend's doc comment and `docs/formats.md` (lines 881–891, which
  say the shared player decodes such a file to a WAV on every target): the
  desktop and the web decode it once.
- **Either order with 4602** (`shuyi-app` gets features `flac` and `mp3`):
  if 4602 is done, a build without the feature sends such an effect the
  default way, so 4602's rule holds that it still plays with
  `shuyi-assets`' feature alone; if not, nothing to do (4602 does it).

- **From 4634 (done):** `crates/app/src/audio/in_house/loader.rs`
  (`Decoding`) already hands a `.flac` or `.mp3` effect's bytes to the
  mixer's decoder, off the frame or in slices, with the room for its samples
  asked for once (at most 1,048,576). So `InHouse::load_sound_file`'s first
  half above is there, and `read_all` no longer fills the bank: what is left
  is the browser asked about these two kinds on the web, `shrink_to_fit` in
  `Decoding::run` (an Ogg file says no length ahead), and `read_all`'s own
  room for its other callers. Nothing goes back to a wait before the first
  frame.

**Out (do not do):**

- The trait's default: ADR-0063 promises other backends a WAV.
- `shuyi-assets`' decoders: the check and the Playdate bake use them.
- One sample type for `Samples` and `Pcm`, and one decoder set for
  `shuyi-assets` and `shuyi-sound`: `lewton` and `hound` would then be
  below `shuyi-assets`, `shuyi-ui` and all above them, against
  `tools/layers.ron`'s fence.
- `WavSource` reading a sample at a time through `hound` (3239 changes how
  it finds its place).

## Implementation steps

1. Measure on a real set of effects (the examples', and ten made ones of
   0.1 to 5 s): the bank's bytes held and used, and the time to load a
   5 s FLAC and MP3 effect in a release build. Write both in the notes.
2. `read_all`, with its test.
3. `InHouse::load_sound_file`, with its test.
4. Measure again, and the docs.

## Acceptance criteria

- [ ] For a WAV, an Ogg, a FLAC and an MP3 file of over 8,192 samples,
      `read_all(..).into_samples()` has a capacity equal to its length.
- [ ] A header that claims 60,000,000 frames over 100 real ones reserves
      at most 1,048,576 samples before it fails.
- [ ] A FLAC and an MP3 effect load on the in-house backend to the samples
      `decode_to_wav` gives, and `decode_to_wav` isn't called for them.
- [ ] A FLAC or MP3 file that doesn't decode is still one warning naming
      the cue and the file.
- [ ] The notes give the bank's bytes and the two load times before and
      after.
- [ ] A `Behaviour:` line for shuyi-app if a load error's text changes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`source.rs`, `tests/adapters.rs`, `tests/coded.rs`): the capacity
  for each adapter, and the lying header.
- Integration (`in_house/tests.rs`): both effects, a broken one, and a WAV
  under a `.flac` name.

## Completion notes

*(Filled in by the session that completes the ticket.)*
