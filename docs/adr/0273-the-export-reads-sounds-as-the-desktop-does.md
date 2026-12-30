# ADR-0273: The Playdate export reads sounds with the adapters the desktop plays with

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3393 (this), 3334 (the baked loop tags), 2272 (other
  rates), 3871 (the WAV check)
- **Amends:** ADR-0063 §9 (the CLI reaches `lewton` and `hound` through `shuyi-sound`, not by readers of its own)
- **Governs:** `crates/cli/src/export/playdate/audio.rs`, `tools/layers.ron`

## Context

`shuyi export playdate` read each sound with two readers of its own, over
`lewton` and `hound`, while the desktop plays with `shuyi-sound`'s
`VorbisSource` and `WavSource` (ADR-0066). The two differed (the audit of
2026-12-22): a short Ogg file on one page of sound was baked up to a block
too long, so a looped effect had a gap; 8-bit, 24-bit and 32-bit integer
WAVs, which the desktop plays, stopped the export; and the export had no
guard against a decoder's panic.

## Decision

1. `shuyi-cli` depends on `shuyi-sound` with its `wav` and `vorbis`
   features, and `export::playdate::audio::decode` reads each file with a
   `WavSource` or a `VorbisSource` and `shuyi_sound::read_all`, under
   `Limits::DEFAULT`. It has no reader of its own: `lewton` leaves the
   CLI's dependencies: it and `hound` are dev-dependencies, for its tests only.
2. A `.flac`, `.mp3` or `.sfx.ron` file is still made a WAV by
   `shuyi_assets::audio::decode_to_wav` first.
3. `tools/layers.ron`'s `readers: ["lewton", "hound"]` of `shuyi-cli`
   stays (ADR-0063 §9): `check-layers` follows the dependencies of
   dependencies, so both are still reached.
4. A test bakes each kind of WAV and each Ogg file of the sound corpus at
   44,100 Hz and compares it with `read_all` over the desktop's source, so
   a second reader that differs fails.

## Consequences

- A fix to how the desktop reads a file reaches the export with no second
  change.
- The export takes what `shuyi-sound` takes: a WAV of more than two
  channels, which the old reader averaged and the desktop doesn't play, is
  now refused, and a file of more than 2^26 frames (about 25 minutes at
  44,100 Hz) too.
- The WAV errors' texts are `shuyi-sound`'s.

## Alternatives considered

- **The missing cut and depths added to the CLI's own readers:** two readers
  of one format would stay, and drift again.
- **One decoder set for `shuyi-assets` too:** `lewton` and `hound` are on
  the `devices` list so that a game's rules can't reach them, and an edge
  from `shuyi-assets` to `shuyi-sound` would put them below every crate above
  it.
