---
id: "3871"
title: "The manifest check accepts a WAV exactly when the player can play it: 24-bit and float files with an extensible header load, and a 64-bit one is refused by name"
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

# 3871 — The manifest check accepts a WAV exactly when the player can play it

## Context

From the audit of 2026-12-22 (finding src-005.0, and a fault from
src-045.4). Read from the code, not run.

The manifest check exists so that no file ships that the player can't
play: "A file the game can't read plays nothing, with a warning in its log
alone, so this runs before any file ships" (`format_problem`,
`crates/assets/src/audio.rs` lines 824–835). For a WAV it is wrong both
ways. `wav_format` (line 916) reads the encoding tag, the channels and the
rate, and takes tags 1 and 3. It never reads the bits a sample.

- **It refuses files the player plays.** Tag `0xFFFE`
  (`WAVE_FORMAT_EXTENSIBLE`) is "not a PCM WAV file". `hound` 3.5.1 reads
  it (`read.rs` lines 449–455 and 537–590), and so does `WavSource`
  (`crates/sound/src/wav.rs` line 65). Many programs write that header for
  any WAV over 16 bits (general knowledge: the worker checks it with one
  they have), so a user's first 24-bit export may meet it.
- **It passes files the player refuses.** A 64-bit float file (tag 3) and
  a 12-bit one (tag 1) pass. `WavSource::new` then fails, and the cue is
  silent with one warning in the log.

`WavSource` has a small fault of the same kind. `open` checks that the
bytes its header promises are there, with `bits_per_sample / 8` (line
101). `hound` allows samples of 24 bits in containers of 4 bytes
(`read.rs` lines 412–417), so such a file with up to a quarter of its end
missing passes `new` and fails while it is read. The comment above the
check says that can't happen.

2272 (open) widens the accepted rates only.

## Nick input

None.

## Scope

**In:**

- **`wav_format` reads what `hound` and `WavSource` ask for**, in
  `shuyi-assets`' own few lines (it can't use `hound`:
  `tools/layers.ron`). It answers the channels and the rate, or why the
  file won't play. The rules, each checked against `hound` 3.5.1:
  - 1 or 2 channels, and bytes a second equal to block align times the
    rate;
  - integers of 8 bits in 1 byte, 16 in 2, 24 in 3 or 4, and 32 in 4;
    floats of 32 bits in 4. The bytes are the block align over the
    channels. `hound` opens other pairs, and then refuses each sample
    (`hound`'s `lib.rs`, `impl Sample for i32`);
  - tag 1: a `fmt ` chunk of 16, 18 or 40 bytes; 8, 16 or 24 bits, and 32
    only in a chunk of 16;
  - tag 3: a chunk of 16, or of 18 with an extra size of 0; 32 bits;
  - tag `0xFFFE`: a chunk of at least 40, an extra size of 22, and the
    sub-format's GUID for PCM or IEEE float. The depth is the "valid bits"
    field when that isn't 0. Integer 8, 16, 24 or 32, float 32.
- **The message names the kind:** "64-bit float samples; must be 8, 16, 24
  or 32-bit integers or 32-bit floats". A file of another tag keeps "not a
  PCM WAV file".
- **Every caller takes it:** `wav_problem`, and `Wav`'s `Format`
  (`crates/assets/src/audio/formats.rs` line 146).
- **`WavSource::open`** compares the bytes that are there with the data
  chunk's own size (the four bytes before its first sample), whatever the
  container, and refuses a depth in a container `hound` can't read a
  sample of, where today the first read fails.
- **Docs:** `docs/formats.md`'s *WAV and OGG Vorbis* bullet says which
  WAVs load.
- **For the game:** the check gets stricter for headers that say 0 bits or
  a wrong byte rate, which tests that build a header by hand often write.
  Search the game for `format_problem` and for hand-built WAV headers, and
  its ADRs for a rule on WAV files, and write what was found here before
  the code.

**Out (do not do):**

- Other sample rates (2272 does it).
- The Playdate bake's reader (3393 did it: it is `shuyi-sound`'s).
- WAV music tracks: a track is `.ogg`, `.flac` or `.mp3`.
- Reading a sound's header once instead of twice in `Check::sound`: it
  saves about 3 ms for a 10-minute MP3 and nothing for a WAV.

## Implementation steps

1. The table test of the criteria, in `crates/app/src/audio/in_house/tests.rs`,
   whose crate reaches both sides. It fails on today's code.
2. `wav_format` and its callers.
3. The helpers that write 0 bits a sample: `wav` at `audio.rs` line 1491
   and at `crates/assets/src/format/builtin_tests.rs` line 97. They write
   real 16-bit fields.
4. `WavSource::open`'s check, with a test of a cut 24-in-32 file.
5. The docs.

## Acceptance criteria

- [ ] A table of generated files, each a mono or stereo 44.1 kHz WAV with
      a few frames of data, over tag (1, 2, 3, `0xFFFE` with each of the
      two GUIDs and one other), bits (8, 12, 16, 24, 32, 64), chunk size
      (16, 18, 40) and container (equal to the bits, and one byte wider):
      `format_problem("a.wav", f).is_none()` equals
      `WavSource::new(f).is_ok()` for each, and each file that opens is
      read to its end with no error.
- [ ] A 24-bit and a 32-bit float file with an extensible header pass the
      check and play on the in-house backend's test side.
- [ ] A 64-bit float file is refused with a message that says so.
- [ ] A 24-in-32 file missing its last 10 % is refused by `WavSource::new`.
- [ ] Guard (AGENTS.md rule 14): the table, which fails when either side
      learns or loses a kind alone.
- [ ] `Behaviour:` lines for shuyi-assets (WAVs with an extensible header
      pass the check; a depth the player can't read is refused) and
      shuyi-sound.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each rule of `wav_format`, by its message; the cut file.
- Integration: the table.
- Property: random bytes after a WAV's first 12 never panic `wav_format`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
