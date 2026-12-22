---
id: "3845"
title: "A packed start reads no media bytes: bake the audio manifest and read picture sizes from their heads"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3845 — A packed start reads no media bytes: bake the audio manifest and read picture sizes from their heads

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

A packed game's start reads every picture and sound whole:

- `crates/assets/src/image.rs:332-337`: `load_with` calls
  `bundle.bytes(path)` for every claimed picture, to learn its size.
- `crates/ui/src/basic.rs:180-184`: `bake()` bakes English, the palette
  and the font atlas only; `:209-212` loads `AUDIO_RON` through the
  checking manifest.
- `crates/assets/src/audio.rs:1168-1171` reads every sound for
  `format_problem` and `sound_length_ms`.

Measured: the embedded image table, 2.81 ms to about 0.4 ms (7x per
2,416 pictures), which is small. The packed-path gain ("tens of ms") is
not measured. On the web a read is no fetch: the page streams the pack
once (`crates/app/src/pack_file.rs`). The case it matters for is the
Playdate reading its pack file by file from a slow disk (3315).

**Either order with 2267:** if 2267 is done, `Bundle::head` reads through
its single-copy `SourceFiles`; if not, `head` is added to `SourceFiles`
here and 2267 keeps it.

**Either order with 3855** (files read by their formats): if 3855 is
done, a picture's size comes from the registry through one call of
`DecodeCx`: give that call `Bundle::head`, for every kind that names a
picture. If not, 3855 uses `head`.

## Nick input

None.

## Scope

**In:**
- `BasicData::bake` adds the `AudioManifest` (already
  `Serialize`/`Deserialize`), registered as `Packed::<AudioManifest>`.
- `Bundle::head(path, n)` reads only a stored entry's first `n` bytes;
  `ImageTable::load_with` reads sizes from 24-byte heads (PNG's IHDR).
- Remove the per-file `String`/`Vec` allocations in `Formats::claims` and
  `decode`.

**Out (do not do):**
- A one-bit game over a pack read file by file: 3220.
- Opening a pack read whole lazily: done by 3842.

**From 3842 (done):** desktop's pack is now a `Files::Pack` layer
(`crates/assets/src/pack/lazy.rs`, `LazyPack`): its first read of a file
checks the whole file's checksum and unpacks it into a once-set slot.
`head` on it reads that slot (the whole file, checked) unless it can take a
stored file's first `n` bytes from the pack's bytes unchecked; say which
in this ticket's ADR, as ADR-0234 keeps a file's bytes unread until checked.

## Implementation steps

0. Time a packed start of a real game's pack before any change, native
   and web, and read how much of it is these whole reads. If the reads
   cost under 20 ms on both and 3315 isn't done, stop: close the ticket
   with the numbers in its completion notes. If 3315 is done, go on for
   the Playdate.
1. `crates/assets/src/bundle`: `fn head(&self, path, n) -> Option<Cow<[u8]>>`,
   default reading the whole file and slicing; the pack and the source
   layers read only `n` bytes.
2. `image.rs` `load_with`: `head(path, 24)` and parse the size; fall back
   to the whole file for a format whose size isn't in its head.
3. `ui/src/basic.rs` `bake()`: bake the audio manifest with its lengths;
   `load` reads the baked manifest when present.
4. `Formats::claims`/`decode`: borrow the extension instead of allocating.

## Acceptance criteria

- [ ] Step 0's numbers are in the completion notes, with the choice they
      led to.
- [ ] **Guard:** a `shuyi-ui` test over a counting `Source`:
      `BasicData::load` on a baked pack reads no byte of any `.ogg`,
      `.wav` or `.png` beyond its 24-byte head.
- [ ] **Guard:** a bake round-trip test: the baked manifest equals the one
      decoded from the sources, lengths included.
- [ ] The embedded image table's load, before and after, and a packed
      hello-grid start's bytes read, are in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: PNG size from a head; a format without a size in its head falls
  back.
- The counting-source and round-trip tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
