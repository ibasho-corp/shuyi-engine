---
id: "3806"
title: "FLAC, MP3 and WAV tracks go round a loop region far into the file by a seek, not by reading the way in"
type: feature
milestone: "Engine: in-house platform"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2275"]
nick_input: none
completed:
---

# 3806 — FLAC, MP3 and WAV tracks go round a loop region far into the file by a seek, not by reading the way in

## Context

2275 streams FLAC and MP3 tracks on the `in-house-sound` backend
(`crates/app/src/audio/in_house.rs`, `track_source`) through
`shuyi-sound`'s `FlacSource` and `Mp3Source` (`crates/sound/src/flac.rs`,
`mp3.rs`). Its **Out** left seeking inside them for a far loop region: each
time round, `LoopedRegion` (`crates/sound/src/mix/stream.rs`) opens a new
source and decodes the way in, from the file's first frame to the region's,
and throws it away. An Ogg track doesn't: 2397 gave `VorbisSource::new_at`, and
`track_source` hands a region that starts past `SEEK_LEAD` frames to
`LoopedRegion::landing`, which seeks.

A WAV track has the same fault: its arm of `track_source` opens the file
again, and `LoopedRegion::back` reads and drops every frame before the
region through hound's sample iterator. For a region a minute in at 44.1
kHz that is 2.6 million frames each time round (its time isn't measured).
A WAV needs no search: hound's `WavReader::seek` goes to a frame directly.

The cost falls on the feeding worker, which fills every track's ring in turn
(3031). In 2275's measure, a release build decodes about 9 seconds of MP3 in
3 ms, and a ring holds 4,096 frames (about 85 ms at 48 kHz). A region that
starts a minute in costs about 20 ms each time round in a release build and
several times that in a debug one, and the other tracks wait. CodeRabbit's
review of #757 raised it twice as an architecture finding.

What the libraries give (read in the registry's sources, claxon 0.4.3 and
nanomp3 0.2.0):

- `nanomp3::Reader::seek(sample)` is sample-exact after the gapless cut. It
  decodes two frames before the sample to refill the decoder. On a reader
  opened without the scan (`Mp3Source::unscanned`), the first seek builds
  the frame index, which is the same walk over the headers as the scan:
  about 3.2 ms on a 10-minute untagged file in 2275's measure.
  `Reader::seek_to_byte` resumes at a byte offset without the index, but it
  loses the sample position, and it refills nothing: a Layer III frame can
  take part of its data from the frames before it (the bit reservoir), so
  the first frames after a byte seek decode wrong. Its end-of-stream cut is
  right only after a seek to the very start, which matters for a file
  with a LAME tag; such a file needs no walk anyway.
- `claxon` has no seek. A `FrameReader` can start at any byte of a `Cursor`
  (`FlacSource` already starts it past the metadata). A FLAC frame begins
  with a sync code (`0xFFF8` or `0xFFF9`), and its header has a CRC-8 and
  the frame a CRC-16, which claxon checks. `Block::time()` is right only
  for a file of variable-size blocks (sync `0xFFF9`, whose headers hold
  the first sample's number). In a file of fixed-size blocks (`0xFFF8`) the
  header holds the frame's number, and claxon multiplies it by this block's
  own size (`frame.rs`, line 772): blocks of 4,096, 4,096 and 1,000 samples
  give the last one 2,000, not 8,192. There the first sample is the frame's
  number (`time() / duration()`, exact, as claxon made `time()` by that
  product) times the file's nominal block size, `STREAMINFO`'s largest.
  So a seek can bisect the bytes: start at a byte, find the next sync,
  decode the block there, work out its first sample by its sync's kind,
  and narrow until the block holds the frame asked for. Passing both CRCs
  doesn't prove a frame starts there: a `VERBATIM` subframe's samples can
  hold the bytes of another whole frame, CRCs and all. A candidate counts
  only if it has the file's channels, as `FlacSource::new` asks of every
  block, and the block that decodes right after it starts at the
  candidate's first sample plus its length, or the candidate ends the
  file. Not its rate or its bits: a frame may say its own, `new` decodes
  it whatever they are, and claxon's `Block` gives neither. `FlacReader` keeps
  no `SEEKTABLE`, so this doesn't read one.

**Either order with 3239:** if 3239 is done, `WavSource::new_at` exists and
`track_source` already takes a start frame: open FLAC and MP3 tracks at it
with the `new_at` of this ticket too, as its Ogg and WAV arms do. If not,
this ticket adds `WavSource::new_at`, and there is nothing to do for a start
frame: 3239 uses these `new_at` when it adds one.

Amended 2026-12-22 (audit): WAV tracks joined the scope.

## Nick input

None.

## Scope

**In:**

- `FlacSource::new_at(bytes, limits, frame)` in `crates/sound/src/flac.rs`.
  It opens as `new` does, then puts the next read exactly at `frame`: it
  bisects the file's bytes for the block holding `frame`, and drops the
  frames before it in that block. Past the sound's end, the next read gives
  nothing. A false sync in the audio fails a CRC and is passed over, and a
  whole frame inside another's samples fails the check of the block after
  it (*Context*). It
  runs through `guard::guarded`.
- `Mp3Source::new_at(bytes, limits, frame)` in `crates/sound/src/mp3.rs`,
  over `Reader::seek`. Measure it first on a 10-minute untagged file, as
  2275's notes did (open plus seek, against decoding the way in). If the
  index walk on each wrap costs more than a tenth of decoding a minute of
  the file, keep from the first wrap the byte offset and the sample number
  of a frame at least `PREDECODE_FRAMES` (2) plus one frames before the
  region's first, as `Reader::seek` decodes from: `seek_to_byte` there,
  then decode and drop up to the region, so the bit reservoir is full
  again by its first frame. Write which, and the numbers, in the
  completion notes.
- `WavSource::new_at(bytes, limits, frame)` in `crates/sound/src/wav.rs`,
  over hound's `seek` (`frame` clamped to the file's frames first, as `seek`
  takes a `u32` and checks nothing), with the frames still to come (`left`)
  set to match, unless 3239 added it (*Context*).
- In `track_source`, the FLAC, MP3 and WAV arms hand a region that starts
  past `SEEK_LEAD` to `LoopedRegion::landing` with `new_at`, as the Ogg arm
  does. A region nearer the start still starts the decoder again.
- Docs: `docs/formats.md`'s *Music* bullet (2275's sentence says a loop
  starts the decoder again), and the module docs of `flac.rs`, `mp3.rs`,
  `wav.rs` and `in_house.rs`.
- The types already exist, so `tools/exhaustive.ron` doesn't change. The
  constructors take bytes, limits and one frame, so no two neighbouring
  numbers (ADR-0151).

**Out (do not do):**

- A start position for a track (`play_music_from`): 3239's.
- Reading a FLAC file's `SEEKTABLE`: claxon doesn't keep it, and the
  bisection needs none.
- `rewind_to` on these sources: a loop still opens a new one.
- The lock `Feedings::step` holds on its list while it decodes
  (`in_house.rs`), which `Feedings::add` waits for on the game's thread.
  With these seeks the long decode under it is gone, and a short top-up
  of the rings is left.
- The quad-snd path, which plays a FLAC or MP3 track as a WAV in memory
  (2234).
- A PR or an issue on `claxon` or `nanomp3` (`AGENTS.md`, rule 12).

**Estimated size:** about 960 lines (code 400, tests 480, docs 80).

## Implementation steps

1. Read `crates/sound/src/{flac,mp3,vorbis,wav}.rs` (`VorbisSource::new_at`,
   `seek_exact`), `crates/sound/src/mix/stream.rs` (`LoopedRegion::landing`)
   and `track_source` in `crates/app/src/audio/in_house.rs`.
2. Test files long enough for a far region (past `SEEK_LEAD`, 8,192 frames):
   - **MP3:** 2203's frames repeated, as 2275's measure did:
     `tone-untagged.mp3` (no LAME tag) holds whole frames, so copies of it
     put end to end are a valid MP3.
   - **FLAC:** a file written in the test, a few seconds of a known
     sequence in `VERBATIM` subframes (FLAC's simplest) with both CRCs.
     That is a few dozen lines and no binary fixture.
3. `WavSource::new_at` and the WAV arm of `track_source`, with their tests.
4. `Mp3Source::new_at`, measured as the Scope says, and its tests.
5. `FlacSource::new_at`: the bisection over the bytes between the end of
   the metadata (`frames_start`) and the file's end, then the drop inside
   the block. Its tests.
6. The FLAC and MP3 arms of `track_source`, and the backend's tests.
7. Docs, then `cargo xtask pr-size`, `run-gates`.

## Acceptance criteria

- [ ] `FlacSource::new_at`, `Mp3Source::new_at` and `WavSource::new_at` at
      any frame read exactly what `new` reads from that frame on, past the
      end included.
- [ ] A FLAC, an MP3 and a WAV track with a cue region far into the file go round
      it exactly (`looped_samples` equals the intro once, then the region,
      as `a_region_far_into_a_long_file_is_gone_round_by_a_seek_exactly`
      checks for Ogg), and no wrap reads the way in again.
- [ ] Random bytes and damaged files never panic `new_at`.
- [ ] The completion notes give one wrap's time on a 10-minute FLAC, MP3 and
      WAV file with a region a minute in, before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `new_at` on each format at the first frame, inside a block or
  frame, on a block's edge, at the last frame and past the end; FLAC files
  of fixed-size blocks with a short last block and of variable-size blocks,
  a seek into that last block of each; a file with a false sync in its
  audio, and one whose `VERBATIM` subframe holds a whole valid frame, CRCs
  and all (FLAC); an MP3 whose frames use the bit reservoir, sought by the
  byte route if it is taken; the limits; an error after a failed seek.
- Property: for a random frame, `new_at` then a read in random chunks equals
  `new`'s samples from that frame; random bytes after each magic never
  panic `new_at`.
- Integration (`in_house/tests.rs`): a far region of a long FLAC, MP3
  and WAV track goes round exactly; a near one still starts again from the top.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
