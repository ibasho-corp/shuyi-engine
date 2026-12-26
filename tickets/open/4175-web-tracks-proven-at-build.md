---
id: "4175"
title: "A web game's music starts without the browser decoding the whole track first: the release build proves each track and voice clip, and the page compares a checksum"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4175 — A web game's music starts without the browser decoding the whole track first: the release build proves each track and voice clip, and the page compares a checksum

## Context

Found by the audit of 2026-12-22, by reading the code. The sizes below are
arithmetic, and the time is not measured: step 1 measures it and may close
the ticket.

On the web, `InHouse::load_music` (`crates/app/src/audio/in_house.rs:1305`)
fetches a track or a voice clip, then awaits `web::vetted(&bytes)`. That
runs `decodeAudioData` over the whole file (`crates/cli/web/sound.js:335`)
and keeps only a yes or a no. Then our own decoder streams the same file
through a ring of 4,096 frames.

What it costs, on every `MusicCommand::Load` (a stopped track is freed, so a
track that comes back pays again):

- the browser's whole decode, before the first note can play;
- the decoded samples, 32-bit floats at 44,100 Hz: 180 s x 44,100 x 2 x 4
  bytes = 63.5 MB for 3 minutes of stereo, held until the browser frees
  them, and a second copy of the file.

ADR-0075 (*What the web hands the adapters*) gives the reason: a library's
panic stops a wasm program, so a corrupt file must be refused first. It also
admits the check's limit: a file the browser reads can still panic our
library, "which only a game's own file can be". Those files are known when
the page is built, and there a panic is an error (`shuyi_sound`'s
`guard::guarded`). What is left for the page is damage on the way, which a
length and a checksum find.

## Nick input

None.

## Scope

**In:**

- A release web build (`shuyi web --release`, `shuyi export web`) reads each
  track and voice clip it copies to its end, natively, through the
  `shuyi-sound` adapter the page will use. A file that fails is a build
  error naming it and why.
- The build writes a table beside the page, `proven-sounds.txt`: one line a
  file, sorted by path: its checksum (`shuyi_assets::fnv`, 16 hex digits),
  its length in bytes and its path in the package. A debug build writes the
  file empty and proves nothing, so the edit loop stays as fast as it is.
- The page reads the table once, at the first `load_music`. A fetched file
  whose length and checksum match its line goes straight to `Track::new`.
  Any other (no line, a cut download, a mod) goes to the browser as now.
- An ADR that amends ADR-0075's section.

**Out (do not do):**

- Sound effects (`load_sound`): 4173.
- Which formats the web build copies (3352 does it). This ticket proves
  whatever `copy_music` and `copy_voice` copy, so it needs no list of its
  own.
- Removing the browser's check. It stays the fallback.
- `sound.js` and the plugins' versions.
- Proving a way round a loop region: today's check doesn't either.

**Estimated size:** about 800 lines (code 350, tests 350, docs 100).

## Implementation steps

1. **Measure, then decide.** Build a page with a 3-minute stereo OGG track
   (made for the test, not shipped). In headless Chromium, record the time
   from `MusicCommand::Load` to the first frame where `music_playing`
   answers, and the renderer process's peak memory (`VmHWM` in
   `/proc/<pid>/status` on Linux), five runs each, with the check and with
   it stubbed out in a scratch copy. Write both in the completion notes. If
   the check costs under 200 ms **and** under 30 MB, stop: close the ticket
   with the numbers.
2. **`shuyi-cli`** gains `shuyi-sound` with `wav`, `vorbis`, `flac` and
   `mp3`, and its line in `tools/layers.ron` (the `shuyi-cli` entry's
   `engine` list). It adds no outside crate a tool doesn't build already
   but `claxon` and `nanomp3`, both permissive and in the lock file: check
   with `cargo deny`, and give the change in the CLI's cold build time in
   the notes.
3. **`crates/cli/src/web/proven.rs`:** `prove(path, bytes) -> Result<(),
   String>` picks the adapter by the file's first bytes, as `Kind::of` does
   in `in_house.rs`, and reads it in blocks of 4,096 frames with
   `Limits::DEFAULT.with_max_frames(u64::MAX)`, the app's `track_limits`.
   To keep one sniffer, move `Kind::of` into `shuyi-sound` as a public
   function and have both call it. `table(files) -> String` writes the
   lines.
4. **`fill`** (`crates/cli/src/web.rs:457`): after `copy_music` and
   `copy_voice`, prove what is now in `dist` if `options.release`, on scoped
   threads, one a file, up to the cores. Write the table in every build.
   `current_files` (`:536`) lists `proven-sounds.txt`.
5. **`in_house.rs`, `mod web`:** `proven(path, bytes) -> bool` over the table,
   fetched once with `macroquad::file::load_file` and kept. The parser and
   the comparison live outside `mod web`, so native tests run them. A table
   that doesn't read is an empty one.
6. **wasm32.** CI's `determinism` job runs `shuyi-sound`'s tests on
   `wasm32-wasip1` without the adapters: their tests need features that are
   off there (`crates/sound/Cargo.toml`, `required-features`). Add a run
   with the four features, of the fixtures that must decode, so a fault that
   only a 32-bit `usize` reaches is found. Leave out the damaged-file
   property tests: a panic there aborts the run instead of being caught.
7. **The browser check.** No example plays music, but the sound probe's page
   does (`crates/app/examples/sound_probe.rs`, built in
   `.github/workflows/sound-parity.yml`, *browser*). `cargo shuyi web`
   doesn't build it, so it has no table: give its recordings' page an empty
   `proven-sounds.txt`, which keeps them as they are. Then load the page
   once more with a table that has a line for `music_a.ogg` and none for
   `music_b.ogg`, start both, and count `decodeAudioData` with an init
   script.
8. The ADR, `in_house.rs`'s module doc, `crates/cli/web/README.md` and
   `skills/shuyi-ship/SKILL.md` where they list the page's files.

## Acceptance criteria

- [ ] Step 1's numbers before the change are in the completion notes, and
      after it the same page's: no `decodeAudioData` call for a proven
      track, and its samples' memory gone.
- [ ] A release build with a damaged track fails, naming the file. A debug
      build with it succeeds.
- [ ] The table is the same, byte for byte, for two builds of one folder.
- [ ] A track cut short, a track with one byte changed, and a track with no
      line each go to the browser's check, by a native test of the
      comparison.
- [ ] **Guard:** step 7's browser check: one `decodeAudioData` call, for the
      track with no line, and none for the proven one.
- [ ] The adapters' fixtures decode on `wasm32-wasip1` in CI.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `prove` on a good and a damaged file of each format; the table
  written and read back; the comparison's four cases; a table of random
  text never panics.
- Integration (`crates/cli/src/web.rs`'s tests): a release and a debug
  `fill` with a music and a voice folder.
- Browser: the guard above.

## Completion notes

*(Filled in by the session that completes the ticket: step 1's numbers and
the choice they led to, a `Behaviour:` line for shuyi-cli (a release web
build refuses a track that doesn't decode), `Follow-ups:`.)*
