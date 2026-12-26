---
id: "2275"
title: "FLAC and MP3 tracks streamed by the in-house sound backend: shuyi-sound adapters over claxon and nanomp3"
type: feature
milestone: "Engine: in-house platform"
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2234"]
nick_input: none
completed: 2026-11-30
---

# 2275 — FLAC and MP3 tracks streamed by the in-house sound backend

## Context

2203 added FLAC and MP3 to `shuyi-assets` as formats (features `flac`
and `mp3`, decoders `claxon` and `nanomp3`), and 2234 plays them on
the quad-snd path: a sound becomes a 16-bit WAV in memory
(`shuyi_assets::audio::decode_to_wav`, called by the default
`Backend::load_sound_file` for every backend), a native track too, and
the browser decodes a web track itself.

The `in-house-sound` backend (`crates/app/src/audio/in_house.rs`,
3031) gets FLAC and MP3 *sounds* that way, as WAV. Its *tracks* and
voice clips stream instead: a `Feeding` decodes ahead into a bounded
ring through `shuyi-sound`'s `Source` (2210). `Kind::of` knows only
`RIFF` and `OggS`, so a FLAC or MP3 track there is refused ("not a
readable OGG or WAV file"). 2234 split this part off to stay under the
PR size (its **Split**); 3031's handoff to 2234 asked that a streamed
track never become one whole WAV or `AudioBuffer`.

## Nick input

None.

## Scope

**In:**

- **Adapters in `shuyi-sound`,** each behind a feature of its own,
  as `wav` and `vorbis` are (`crates/sound/Cargo.toml`): `flac`
  (`claxon`, needs `std`) and `mp3` (`nanomp3`, `alloc`). The same
  versions and `default-features = false` as `shuyi-assets`, so the
  lock file gets no second copy; their lines in `tools/layers.ron`'s
  `outside` list of `shuyi-sound`.
  - `FlacSource<B: AsRef<[u8]>>` and `Mp3Source<B>`, `Source`s that
    decode as they are read, in bounded chunks (one FLAC block or MP3
    frame held at a time), FLAC's samples shifted to 16 bits and MP3's
    floats rounded and clamped, as `decode_to_wav` does. Each opens
    through `guard::guarded`, refuses what `Limits` refuses, and gives
    `total_frames` when the file says it (FLAC's `STREAMINFO`, MP3's
    LAME tag or a scan).
  - No `rewind_to` unless it is cheap: `looping` starts the decoder
    again, as for WAV.
- **In `in_house.rs`:** `Kind::{Flac, Mp3}`, sniffed as 2203's formats
  sniff (`fLaC`; an `ID3` tag or a frame sync), with `decode`,
  `Track::new` (its length from `shuyi_assets::audio::track_length_ms`)
  and `track_source` reading them. The app's `in-house-sound` feature
  turns on the two adapter features.
- **Tests:** each adapter against `decode_to_wav` on 2203's fixtures
  (FLAC equal, MP3 equal), broken and cut bytes, `Limits`; a property
  test that random bytes never panic; the in-house backend loads a
  FLAC and an MP3 track (as its WAV and OGG tests do).

**Out (do not do):**

- seeking inside a FLAC or MP3 file for a far loop region (an Ogg
  file's `new_at`): a region loops by decoding from the start again;
- the quad-snd path, which 2234 did;
- the rest of the replacement (3032, 3079), and the parity gates'
  baselines for these formats (2573's corpus stays WAV and OGG).

**Estimated size:** about 650 lines (code 300, tests 300, docs 50).

## Implementation steps

1. Read `crates/sound/src/{wav,vorbis,source,guard}.rs` and
   `crates/app/src/audio/in_house.rs` (`Kind`, `decode`, `Track`,
   `track_source`).
2. Write `FlacSource` and `Mp3Source` with their features and tests.
3. Join them in `in_house.rs`, and turn the features on from the app's
   `in-house-sound` feature.
4. `tools/layers.ron`, `cargo deny check`, the size table in
   `tools/sound-parity/footprint.ron` if it lists the adapters.
5. Docs: `docs/formats.md` (what plays a FLAC or MP3 track on the
   in-house backend), the crate docs of `shuyi-sound`.

## Acceptance criteria

- [x] A FLAC and an MP3 track play on the `in-house-sound` backend,
      streamed through the ring (no whole-track buffer).
- [x] Each adapter's samples equal `decode_to_wav`'s for 2203's
      fixtures.
- [x] Random bytes never panic an adapter.
- [x] `cargo deny check` and `cargo xtask check-layers` pass.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each adapter on the fixtures, broken and cut bytes, limits;
  `Kind::of` on each magic; `Track::new` on a FLAC and an MP3.
- Property: random bytes after each magic never panic.

## Completion notes

Done on 2026-11-30.

- `shuyi-sound` has two new adapters, each behind a feature of its own:
  `flac` (`FlacSource`, over `claxon`) and `mp3` (`Mp3Source`, over
  `nanomp3`). They use the same versions as `shuyi-assets`, so the lock file
  keeps one copy of each. Each opens through `guard::guarded` and refuses what
  `Limits` refuses: the rate, the channels, and a length past `max_frames`,
  both as it opens and as frames are decoded. Each decodes as it is read: one
  FLAC block, or one MP3 frame, at a time. FLAC samples are shifted to 16
  bits as `decode_to_wav` shifts them. MP3 samples are the library's own
  16-bit ones, gapless. `total_frames` is what `STREAMINFO` says, or what the
  LAME tag or a scan says. Neither has `rewind_to`: a loop starts the
  decoder again.
- `in_house.rs`: `Kind::{Flac, Mp3}` are sniffed from `fLaC`, or an `ID3`
  tag or a frame's sync. `decode`, `Track::new` and `track_source` read
  them, and a looped track goes round by decoding from its start. The app's
  `shuyi-sound` dependency, which only `in-house-sound` turns on, now has
  `flac` and `mp3`.
- A track's MP3 source opens with `Mp3Source::unscanned`, for the play and for
  each loop's restart: the walk over the frames' headers that finds an untagged
  file's length is done once, by `Track::new`. Measured in a release build on
  a 10-minute untagged file (4.8 MB): the walk took 3.2 ms an open, about as
  long as decoding 9 seconds of it (3.0 ms). The ring holds about 85 ms.
- Tests:
  - `crates/sound/tests/coded.rs`: each adapter against its library, read
    whole as `decode_to_wav` reads it, in chunks of many sizes; broken bytes;
    every cut of each fixture; the limits; `NoRoom`; nothing more after an
    error; a property test that random bytes after each magic, and damaged
    fixtures, never panic.
  - `in_house/tests.rs`: `Kind::of` on each magic. A FLAC track and two MP3
    tracks stream exactly `decode_to_wav`'s samples, with `track_length_ms`'s
    length. A FLAC and an MP3 track play through a feeding's ring into the
    mix, and a looped FLAC track comes round whole.
- Deviations:
  - The MP3 adapter reads through `nanomp3::Reader` over a `Cursor`, which
    needs `nanomp3`'s `std` feature. The ticket said `alloc`, but
    `SliceReader` only borrows its slice, and a track's source owns an
    `Arc<[u8]>`. The feature adds the I/O reader and an `Io` error variant,
    and still no second copy in the lock file. The reader holds a 256 KiB
    window of the file's bytes and the frames' index, beside one frame's
    samples.
  - A FLAC or MP3 track's length is not read with
    `shuyi_assets::audio::track_length_ms`. It comes from the adapter's
    `total_frames`, rounded to the nearest millisecond as that function rounds.
    The app's `shuyi-assets` has `flac` and `mp3` only when a game turns them
    on, and without them that function says nothing. A test holds the two
    equal.
  - The test against `decode_to_wav` itself is in the backend's tests, which
    have both crates. In `shuyi-sound`, a dev-dependency on `shuyi-assets`
    with `flac` would bring `std` into the CI run of `shuyi-core`, `shuyi-ui`,
    `shuyi-platform` and `shuyi-sound` without it.
  - `shuyi-sound`'s docs.rs list and the API check's list (`API_CRATES`) add
    `flac` and `mp3`. `tools/exhaustive.ron` lists both sources as private.
    `tools/sound-parity/footprint.ron` follows the lines it quotes, and gets
    an edit that takes out the new `docs/formats.md` sentence when the
    replacement is given up.
  - Three `assert!(a == b)` already in `in_house/tests.rs` became
    `assert_eq!`. The pinned Rust's `clippy::manual_assert_eq` failed the
    file's clippy run.
  - The mutants workflow (`.github/workflows/mutants.yml`) tests
    `shuyi-sound`'s adapters with their features in a job of their own, and
    leaves them out of the shards, which build without them. Its lists named
    only `wav.rs` and `vorbis.rs`, so the first run built `flac.rs` and
    `mp3.rs` without their code and missed every mutant. The lists and
    `--features` now name all four. `.cargo/mutants.toml` and the footprint
    follow. Guard: `the_mutants_workflow_tests_every_sound_adapter_with_its_feature`
    (`crates/xtask/src/sound_parity/tests.rs`) reads the adapters from
    `shuyi-sound`'s `lib.rs` and fails a list or a `--features` that misses
    one.
  - Three mutants are excluded in `.cargo/mutants.toml`, each with its reason.
    One is `FlacSource::next_block` decoding nothing, which never ends a read,
    as Vorbis's `next_packet` is already excluded. The other two divide or
    multiply by the channel count in `mp3.rs`, which is the same on 2203's
    mono MP3 files, and no encoder here makes a stereo one. New tests hold
    the other boundaries: a file decoded to exactly the limit, an MP3 read
    with no room, and an exact first read.
  - The ticket was 7 days old. Every name its steps give (`Kind`, `decode`,
    `Track`, `track_source`, `guard::guarded`, `Limits`, the footprint's
    lists) still held. It needed no fix.
- A loop region far into a FLAC or MP3 file still decodes the way in on
  each wrap, as the ticket's **Out** has it. CodeRabbit's review of #757
  raised it, and no open ticket took it: 3806 seeks there, and 3239 names
  it for its start frame.
- The PR came to about 1,160 counted lines after review and CI, past the
  1,000 a ticket is planned at. It would split cleanly between the adapters
  (`shuyi-sound`, their tests and the mutants lists) and the backend's join
  (`in_house.rs` and its tests). It stays one, under 1,500.
- A game's build: one that turns `in-house-sound` on (off by default) now builds
  `claxon` and `nanomp3` too, whether or not it has FLAC or MP3 files. This
  is the ticket's choice: the app's `in-house-sound` turns both adapters on.
- Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi`)
  for `not a readable OGG or WAV file` and for `in-house-sound`. The game
  doesn't test the text, and doesn't turn the feature on.

Behaviour: shuyi-app: with `in-house-sound`, a file of no known kind is refused with "not a readable OGG, WAV, FLAC or MP3 file" (it was "not a readable OGG or WAV file"), and a FLAC or MP3 track plays where it was refused
Book: none, a game sees nothing new to do: it turns on `shuyi-assets`' `flac` or `mp3` as the book's chapter says, and the in-house backend, which the book doesn't teach, now streams the tracks too
Sound parity: none, the gates are unchanged: `sound_parity/tests.rs` only gains the guard of the mutants workflow's adapter lists, which belongs with the rest of the replacement when it is given up
Skills: none, the shipped skills tell a game to turn on `flac` or `mp3` and play its files, which still holds; what changed is inside the in-house backend
Follow-ups: 3806
