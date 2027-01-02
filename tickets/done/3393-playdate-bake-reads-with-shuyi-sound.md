---
id: "3393"
title: "The Playdate export reads sounds with shuyi-sound, so a short Ogg file ends where it says and an 8- or 24-bit WAV exports"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 3393 — The Playdate export reads sounds with `shuyi-sound`

## Context

From the audit of 2026-12-22 (findings adr-002.2, th-audio.4, src-045.2
and part of src-005.0 and adr-003.0: five auditors found it apart). Read
from the code, not run.

`shuyi export playdate` bakes each sound with readers of its own,
`decode_ogg` and `decode_wav` (`crates/cli/src/export/playdate/audio.rs`
lines 127 and 141), over `lewton` and `hound`. They are older than
`shuyi-sound`'s `VorbisSource` and `WavSource`, which the desktop plays
with, and they differ:

1. **A short Ogg file is baked too long.** `lewton` 0.9.4 cuts the last
   packet at the stream's end only when it already knows a position
   (`inside_ogg.rs` line 193), which it learns at the end of a page. A
   file whose sound is all on one page never gives it one.
   `VorbisSource::next_packet` cuts that case itself, and says why
   (`crates/sound/src/vorbis.rs` lines 290–293).
   `an_ogg_file_of_one_page_of_sound_ends_where_its_last_page_says`
   (`crates/sound/tests/adapters.rs` line 292) holds it. `decode_ogg` has
   no such cut, so the bake keeps up to a block of extra samples, writes
   them in the `fact` chunk, and a looped effect gets a gap each time
   round, though `adpcm_wav`'s doc promises none.
2. **A WAV the desktop plays doesn't export.** `decode_wav` takes 16-bit
   integers and 32-bit floats. `WavSource` also reads 8, 24 and 32-bit
   integers, and the manifest check never looks at the depth. So an 8-bit
   WAV, or a 24-bit one with the plain PCM tag, passes `shuyi check`,
   plays on the desktop, and stops the export: "24-bit Int samples; must
   be 16-bit PCM or 32-bit float".
3. `decode_ogg` lacks `shuyi-sound`'s guard, which turns a decoder's panic
   on a damaged file into an error.

`float_to_i16` (line 164) is `wav.rs`'s `from_float`, written twice.

## Nick input

None.

## Scope

**In:**

- **`shuyi-cli` depends on `shuyi-sound`** with its `wav` and `vorbis`
  features. `tools/layers.ron`: `shuyi-sound` joins the `engine` list of
  `shuyi-cli`. Its `readers: ["lewton", "hound"]` line stays, as
  `check-layers` follows dependencies of dependencies; its comment says
  the two are reached through `shuyi-sound`. `lewton` leaves the CLI's
  dependencies and `hound` moves to its dev-dependencies (the tests write
  WAVs with it).
- **One reader.** `decode_ogg`, `decode_wav` and `float_to_i16` go.
  `decode` opens a `WavSource` or a `VorbisSource` and reads it with
  `shuyi_sound::read_all` under `Limits::DEFAULT` (67,108,864 frames,
  about 25 minutes at 44.1 kHz). A `.flac`, `.mp3` or `.sfx.ron` file
  still goes through `audio::decode_to_wav` first, so its error texts
  stay. The 44.1 kHz check and `mono` stay.
- **`FORMAT` goes up by one**, so no cached file with the extra samples
  is used again. **Either order with 4801** (the cache is filled whole, in
  two passes): each of the two raises it by one.
- **Docs:** ADR-0063 §9 names the CLI's own two readers. A short ADR
  (`write-adr`) amends it: the export reads with the same adapters the
  desktop plays with. `docs/targets/playdate.md` (*Sound*) says "OGG
  Vorbis or WAV": say which WAVs.
- **Either order with 3334:** if 3334 is done, its loop tags are read from
  the `VorbisSource` opened here (`loop_region`), not from a second
  reader; if not, nothing to do (3334 reads them from this source).

**Out (do not do):**

- Sounds at other rates than 44.1 kHz (2272 does it).
- The manifest check accepting or refusing more kinds of WAV (3871 does
  it).
- One decoder set for `shuyi-assets` too: `lewton` and `hound` are on the
  `devices` list so that a game's rules can't reach them, and an edge from
  `shuyi-assets` to `shuyi-sound` would put them below every crate above
  it.

## Implementation steps

1. The two tests of the criteria, which fail on today's code. For the
   one-page file, take `tools/sound-parity/corpus/fmt_22k_m.ogg` (one page
   of sound, 22,050 frames), write 44,100 over the rate in its first page
   (byte 40, four bytes, little-endian) and write that page's checksum
   (byte 22) again: Ogg's CRC-32, polynomial `0x04c11db7`, not reflected,
   over the page with the field at 0. That needs no new binary file.
2. The dependency, `layers.ron`, and `cargo xtask check-layers`.
3. `decode`, and `FORMAT`.
4. The tests that pin the old behaviour:
   `a_file_it_cannot_play_is_an_error_naming_it` expects an 8-bit WAV to
   be refused.
5. The ADR and the doc.

## Acceptance criteria

- [x] The one-page Ogg file bakes to exactly 22,050 samples, in `decode`'s
      answer and in the baked file's `fact` chunk.
- [x] An 8-bit WAV and a 24-bit one with the plain PCM tag bake to the
      samples `WavSource` reads.
- [x] A 16-bit WAV and an Ogg file of several pages (`fmt_44k_s.ogg`) bake
      to the same bytes as before (a hash taken before the change).
- [x] `crates/cli/src` names neither `lewton` nor `hound` outside its
      tests.
- [x] Guard (AGENTS.md rule 14): a test bakes each kind of WAV and Ogg
      file the corpus has at 44.1 kHz, and compares the samples with
      `read_all` over the source the desktop uses, so a second reader that
      differs fails.
- [x] A `Behaviour:` line for shuyi-cli: a short Ogg sound bakes without
      extra samples, and 8, 24 and 32-bit integer WAVs export.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/cli/src/export/playdate/audio/tests.rs`): the criteria; a
  damaged Ogg file is an error, never a panic.

## Completion notes

`export::playdate::audio::decode` reads each sound with `shuyi-sound`'s
`WavSource` or `VorbisSource` and `read_all` under `Limits::DEFAULT`
(ADR-0273, amending ADR-0063 §9). `FORMAT` is 2. The CLI's own readers and
`float_to_i16` are gone; `lewton` and `hound` are dev-dependencies only.

On the old code the one-page Ogg file baked to 22,144 samples (22,050 now),
and an 8-bit WAV was refused. The CRC-32 of the 16-bit WAV's baked bytes was
taken on the old code and holds. `fmt_44k_s.ogg`'s bytes are compared with a
bake of `lewton`'s packets, the old reading, in place of a hash, since a
Vorbis decoder's floats may round apart on another system (`lewton` is a
dev-dependency for it).

`crates/cli/src/contract/lint.rs` still writes `lewton` and `hound`: it is
the list of crates a game's rules may not reach, not a use of them.

Deviations:

- The export now refuses what `shuyi-sound` refuses: a WAV of more than two
  channels (the old reader averaged them; the desktop doesn't play them) and
  a file of more than 2^26 frames.
- 3334, 4801 and 3871 are updated: 3334 now raises `FORMAT` to 3.

The docs: `docs/targets/playdate.md` (*Sound*) says which WAVs.

Guard: `every_wav_and_ogg_bakes_to_what_the_desktop_plays` compares each kind of WAV and each 44.1 kHz Ogg file of the corpus with `read_all` over the desktop's sources

Follow-ups: none

Behaviour: shuyi-cli: `shuyi export playdate` bakes a short Ogg sound without extra samples, and 8, 24 and 32-bit integer WAVs export
Behaviour: shuyi-cli: `export::playdate::audio::decode`'s errors for a sound that doesn't read are `shuyi-sound`'s texts, a WAV of more than two channels is refused, and the cache folder is `audio-v2`, so every sound is baked again once

Book: none, no chapter of the book says which sound files the Playdate export reads; `docs/targets/playdate.md` does

Skills: none, no schema, template, format or problem code changed

Guides: none, no direction, module or move is added

Game: nothing to adopt, the game calls `jobs`, `bake` and `cache_dir` (`crates/tools/src/playdate_audio.rs`, read on 2026-12-30), whose signatures are unchanged, and its tests write 16-bit WAVs
