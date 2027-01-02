---
id: "4016"
title: "clip and compare encode their GIF in time proportional to what changed: no SipHash per pixel, changed-rectangle frames, and half the pictures held"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 4016 — clip and compare encode their GIF in time proportional to what changed: no SipHash per pixel, changed-rectangle frames, and half the pictures held

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`clip` and `compare`, on the command line and over MCP, write a GIF with
`encode_gif` (`crates/cli/src/codec.rs:238`), as `frame-png --gif` does. The
time goes to hashing and to pixels that didn't change:

- `codec.rs:164`: `scan_colours` inserts every pixel of every frame into a
  std `HashSet` (SipHash).
- `codec.rs:262`: a `HashMap<[u8; 3], u8>` is built per frame, and each
  pixel is looked up in it.
- Every frame is written whole, though a game's frames mostly repeat.

The finder measured a 60-frame 768x768 clip at 870 ms, and a trial encoder
with indexed pixels, changed-rectangle frames and fast deflate at 55 ms,
with files 36x smaller (so fewer `max_bytes` retries). A GIF has no deflate,
so measure again.

`compare` also cuts itself short. It counts four copies of each picture
(`clip.rs:605`): both runs, and the side-by-side picture, twice as wide. The
pictures held must stay under `MAX_HELD_BYTES`, 512 MiB. At 768x768 (a new
game at `--scale 2`) that is 512 MiB / (4 x 2,359,296 bytes) = 56 frames,
under its default of 120. But each pair could be dropped as its joined
picture is made: the loop at `clip.rs:617` only borrows them.

This ticket writes the only changed-rectangle encoder. 3446 is blocked by
it, and adds a crop, spans and a held last frame to `clip` on top.

`clip` writes only GIFs today (`write_gif`,
`crates/cli/src/contract/clip.rs:397`).

**Either order with 4522:** if 4522 is done, `clip` and `compare` write an
APNG for an `out` that ends in `.png` or `.apng`: move them onto the
changed-rectangle APNG writer; if not, write the APNG writer in `codec.rs`
with its tests, and 4522 calls it from `clip`. `decode_apng`
(`codec.rs:69`) refuses a frame that isn't the whole picture, so teach it
to compose partial frames, for these tests and 4522's.

Amended 2026-12-22 (audit): the APNG part covers only the clips 4522 adds,
never the game's preview; a GIF quantizer that doesn't exist is no longer
named, and `compare` holds half as much.

## Nick input

None.

## Scope

**In:**
- `scan_colours` and the per-frame index use a last-colour cache plus a
  table (small, open-addressed), no SipHash. The order of the colours stays,
  so every GIF keeps its bytes. This part can land alone.
- `clip` and `compare` write each frame after the first as its changed
  rectangle: a GIF sub-image with its offset, over the frame before. An
  unchanged frame makes the one before it last longer. A GIF delay holds at
  most 65,535 hundredths of a second: past that, a 1x1 frame carries on.
- The errors stay: a pixel that isn't opaque, and a whole frame of more than
  256 colours, name their frame. Nothing is quantized.
- `compare` works out `same_pictures` and the frame counts first, then
  consumes both runs as it joins them. Its copies go from 4 to 2, so 113
  frames fit at 768x768, and 72 instead of 36 at 1280x720 (arithmetic, not
  measured).
- A `Behaviour:` line in the notes: the same pictures at the same times, in
  other bytes, so `digest` and `bytes` change.

**Out (do not do):**
- `frame-png --gif`'s default bytes: they stay, and it gets no new flag.
- `frame-png --apng` and `--preview`, which keep `encode_apng`'s whole
  frames: `preview::check` compares the frame count and each delay, so a
  delta APNG would fail every game's committed preview.
- A crop, several spans or a held last frame for `clip` (3446 does it).
- Tool PNG files for single pictures: 4017.
- Holding a clip's frames as palette indexes while it plays, so `compare`
  reaches 120 frames at 1280x720. It needs a new method on `Session` that
  hands each picture on as it is painted, and a joined palette for
  `compare`: a ticket of its own (step 5).

## Implementation steps

1. `codec.rs`: `struct Palette` (the colours in the order first met, the
   last colour and its index, and the table) with `index(&mut self, rgb)`;
   `scan_colours` and the frame indexer use it.
2. `fn changed_rect(prev: &[u8], next: &[u8], w, h) -> Option<Rect>`.
3. The delta GIF writer beside `encode_gif`; `write_gif` in `clip.rs` calls
   it. The delta APNG writer and `decode_apng`'s composing go in `codec.rs`
   too (the 4522 clause). `frame-png --gif` keeps today's whole-frame
   writer.
4. `compared` in `clip.rs`: `into_iter()` on both runs, and 2 copies. The
   doc of `MAX_HELD_BYTES`, and `docs/contract.md`'s `clip` flags
   (`compare` "holds four of each frame's size").
5. Write the ticket for the frames held as indexes (`write-ticket`), with
   this ticket's measured times and sizes. Whole indexed frames take a
   quarter of the memory (1 byte a pixel, not 4). It must say what happens
   past 256 colours in all, and keep `Session::play_painting`, a public
   trait method.

## Acceptance criteria

- [x] **Guard:** a property test: for random frame sequences (sizes up to
      64x64, up to 8 frames, a few colours, random changed rectangles,
      repeats among them), decoding the delta GIF, and the delta APNG, and
      composing its frames shows at each time the picture that was encoded
      for it.
- [x] **Guard:** a mostly static 60-frame 256x256 clip encodes under a
      byte budget fixed in the test (set from the requirement: at most the
      first frame's size plus 2 KB per changed frame).
- [x] `frame-png --gif` without flags writes the same bytes as before (a
      golden of a small clip, taken before step 1).
- [x] `frames_held` is asked for 2 copies, and `compare` of 100 frames at
      768x768 isn't cut.
- [x] The 60-frame 768x768 clip's encode time and size, before and after,
      are in the completion notes (median of 5).
- [x] The ticket of step 5 is written, and named in `Follow-ups:`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the round trip above, with fixed cases for an all-equal
  sequence, one still long enough to pass the longest delay, a one-pixel
  change at each corner, and 257 colours across frames of at most 256 (a
  palette per frame).
- Unit: 257 colours in one frame is still the error that names the frame
  and suggests `--apng`.
- Golden: `frame-png --gif` bytes unchanged. The `clip_digest` snapshot
  (`crates/cli/src/contract/clip/tests.rs`) changes once.

## Completion notes

`clip` and `compare` write each frame after the first as its changed
rectangle (`codec::encode_delta_gif`), colours are looked up in a small
open-addressed table with a last-colour cache (no SipHash), and `compare`
holds two copies of each picture, not four. `codec::encode_delta_apng` is
written and tested for 4522, and `decode_apng` composes parts that replace
their pixels. `frame-png --gif` writes the same bytes (two digests pinned
before the change).

**Measured** (the encoder alone, on the same decoded pictures): Hello,
Grid's stage at 768x768 (`--scale 2`), 60 frames, 30 of which differ from
the one before; `shuyi-cli` at `opt-level = 2` as a game builds it; old and
new taken in turn, median of 5. Up to seven other builds ran on the PC, so
the times are good only as ratios.

| encoder | time | bytes |
| ------- | ---- | ----- |
| before (whole frames, SipHash) | 1,375 ms | 500,641 |
| step 1 alone (`encode_gif`, the table) | 396 ms | 500,641 |
| after (`encode_delta_gif`) | 36 ms | 26,120 |

**Deviations:**
- The delta writer also finds its colours in the changed rectangles only
  (the first frame's whole), so its time follows what changed. Past 256
  colours in all, it counts each changed frame whole, and the refusals read
  as `encode_gif`'s.
- The two delta writers are public, as `encode_gif` is: 4522 isn't done, so
  nothing else calls the APNG one yet.
- A part of an APNG blended over the frame before, or after a frame that is
  disposed of, is refused: the engine writes neither.
- 113 frames at 768x768 is arithmetic; the test checks the cap's numbers
  (`compare` of 100 frames isn't cut) rather than playing 200 frames.

Behaviour: shuyi-cli: `clip` and `compare` write the same pictures at the same times in other bytes, so their `digest` and `bytes` change; a picture that repeats has no frame of its own in the GIF
Behaviour: shuyi-cli: `compare` paints about twice as many frames of a size before it cuts the clip
Behaviour: shuyi-cli: `decode_apng` reads a frame that is a part of the picture, which it refused

The game's repository was searched for `encode_gif`, `decode_apng` and
`shuyi clip` (`gh search code`): it runs the command and reads no bytes of
its GIF. Nothing in the game must change.

Book: none, the book says `clip` writes a GIF and that the same command gives the same bytes; both still hold, and how the file packs its frames isn't taught
Skills: none, no schema, template, format or problem code changed; `shuyi-test`'s paragraph on clips still holds

Follow-ups: 4091

Coordinated: no peers told (the conductor's instruction)
