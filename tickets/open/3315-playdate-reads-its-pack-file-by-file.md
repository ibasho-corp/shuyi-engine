---
id: "3315"
title: "The Playdate reads its pack file by file through the SDK's seek and read, so a pack larger than its heap fits"
type: feature
milestone: "Engine: Playdate"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2262", "2263", "3220"]
nick_input: none
completed:
---

# 3315 — The Playdate reads its pack file by file

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

[ADR-0128](../../docs/adr/0128-asset-memory-bytes-handed-out-a-pack-read-file-by-file-folders-as-groups.md)
§2 and §6, from ticket 2906's numbers
([`docs/research/2906-asset-memory.md`](../../docs/research/2906-asset-memory.md),
*The Playdate*):

- `shuyi_playdate::pack()` (`crates/playdate/src/device/mod.rs`) calls
  `read_pack` (`crates/playdate/src/backend.rs`), which reads the whole
  pack with `Sdk::read_bundled` and leaks it (3010). A game opens it with
  `Pack::open` and lays it in its bundle.
- 2906 counts a pack read whole and kept at 1.6 times its bytes (the pack
  and its compressed files unpacked beside it, in the synthetic
  proportions), so one over about 6 MB doesn't fit the 10 MB heap; the
  `playdate` profile allows a 40 MB package. Embedding it is no way out:
  the launcher loads the program into the same RAM.
- Today's read can hold more than that (read from the code). `read_all`
  (`crates/playdate/src/device/mod.rs`) appends 4,096-byte chunks to a
  `Vec` that starts empty, so its capacity is 4,096 x 2^k, and `read_pack`
  leaks the spare capacity for the run. A pack just over 4 MiB keeps
  8 MiB, and may need 12 MiB during the last growth if the SDK's realloc
  copies, against a 10 MB budget nobody has measured on a device (3011).
  Today's packs lose at most a few hundred KB (632 KB of assets in 2906);
  packs of about 4 to 6 MB are the ones a sized buffer helps.
- Read file by file, the 40 MB synthetic pack peaks at 0.6 MB of heap and
  keeps 0.4 MB (its table and the decoded values).
- *Inside Playdate with C*, section 7.4, *File handles*: `open` with
  `kFileRead` opens a file in the `.pdx`; `seek(file, pos, whence)` and
  `read(file, buf, len)` read a byte range; at most 64 files are open at
  once. Section 1.2 warns that disk access is slow on the hardware.
- 2263 gives `pack::Index::read`, `pack::Source` and a layer that reads
  one file per `Bundle::bytes`, handed out as `Cow::Owned` (2262).
- **From 2263 (done):** `Index::read(prefix, stamp)` checks the stamp
  itself, and gives `IndexError::Short { needs }` (a `u64`) for a prefix
  too short. `pack::Source` is `Send + Sync + RefUnwindSafe`, so a bundle
  over it stays `RefUnwindSafe`. A failed read or a refused file is
  listed once by `Layer::problems()`, for the backend to log. A pack's
  files may not reach past 4 GiB from its start.
- **Waits for 3220.** The one-bit frame draws a picture only where the
  bundle lends it (`impl Images for Bundle`,
  `crates/ui/src/frame/onebit.rs`), and a layer read file by file lends
  nothing: Hello, Grid, which hands its bundle in as its pictures, would
  draw every sprite grey and read its file each frame. 3220 gives
  `OneBitPictures` (pictures kept as values), moves Hello, Grid's
  pictures onto it, and splits `Hello::one_bit_ctx` so it takes any
  layer (`Hello::one_bit_ctx_over`).

## Nick input

None.

## Scope

**In:**

- **The SDK's calls:** `Sdk` (`crates/playdate/src/sdk.rs`) gains
  `open_bundled(path) -> Result<Self::File, String>`, `seek(file, at)`
  and `read(file, into: &mut [u8]) -> Result<usize, String>`, with
  `Self::File: Copy + fmt::Debug`. The device's are the C shim's
  (ADR-0062: a function each in its C file, checked against the SDK's
  header on the day), and the fake's (`crates/playdate/src/fake.rs`) read
  its bundled files' bytes.
- **`pack()` reads into a buffer of the file's size:** with the new
  `seek`, go to the end, tell and rewind (so the calls take where to seek
  from and give the place); `try_reserve_exact`, whose failure is an `Err`
  naming the size; read until 0 bytes come, and `shrink_to_fit` before the
  leak. If the size can't be read, keep today's loop and shrink before the
  leak. The loop is a plain function over a `read` closure that the host
  tests run.
- **The source:** a `pack::Source` over one file kept open for the run,
  reading `at..at + len` with a seek and reads until `into` is full. It is
  `Send + Sync` as `pack::Source` asks (the Playdate runs one thread;
  say how in its doc comment).
- **`shuyi_playdate::pack_layer(name, stamp) -> Result<Layer, String>`**:
  reads the pack's header and index (`Index::read`, twice at most: the
  header, then the length it says), checks the stamp, and makes the layer
  over the source. `pack()` stays for a game that wants its pack whole,
  its doc comment saying when (a pack under about 6 MB) and pointing at
  `pack_layer`.
- **Either order with 3845:** if 3845 is done, a start reads no media
  bytes, so the source reads less from the disk: count it in this
  ticket's numbers; if not, nothing to do (3845 then has the Playdate as
  its reason).
- **The run report** (3090's `RunReport`): the slow reads it already
  lists count the pack's reads too, so a part that reads many small files
  shows.
- **`examples/hello-grid`'s Playdate build** uses `pack_layer`, through
  `Hello::one_bit_ctx_over` (3220), its pictures in its `OneBitPictures`.
- **Docs:** `crates/playdate/README.md` (or its module comment) and the
  book's Playdate chapter: a pack is read file by file; what stays (the
  index, about 52 bytes a file) and what a game keeps (its values).
- **For the game:** additive. Its Playdate front end (game#1170) may move
  from `pack()` to `pack_layer` when its pack passes about 6 MB.

**Out (do not do):**

- measuring on a device (3011). **Either order with 3011:** if 3011 is
  done, add a line to `docs/targets/playdate.md` saying its numbers were
  of a pack read whole, and that a pack read file by file awaits the next
  device run; if not, nothing to do (3011 reports how the pack was
  read);
- the load waiting or showing its count (3316): the Playdate's reads are
  synchronous and never `NotYet`;
- the parked DS's source (3024, 2264).

**Estimated size:** about 700 lines (code 300, tests 300, docs 100).

## Implementation steps

1. Add the SDK's `open_bundled`, `seek` and `read`, to the C shim, the
   device and the fake.
2. Write the source and `pack_layer`.
3. Move Hello, Grid's Playdate build onto it; write the docs.
4. Run the gates.

## Acceptance criteria

- [ ] The buffer `pack()` leaks has a capacity equal to its length, with
      short reads, a wrong size and an empty file (host tests).
- [ ] On the fake SDK, a pack read through `pack_layer` loads Hello,
      Grid equal to the pack read whole (`Pack::open`).
- [ ] On the fake SDK with the heap counter, the `playdate` synthetic
      pack (`examples/hello-grid/examples/asset_memory.rs
      --write-synthetic playdate`) loads Hello, Grid with a peak under
      1 MB of heap, against 68 MB read whole (a test, its number in the
      completion notes).
- [ ] On the fake SDK, Hello, Grid's one-bit frame of the stage with its
      tiles, over `pack_layer`, equals the frame from the pack read whole
      (`pack()` and `Pack::open`), pixel for pixel: no sprite is grey.
- [ ] A read that fails in the SDK leaves the file missing and is logged
      once, never a panic.
- [ ] CI's jobs that build the Playdate's device crate (the C shim)
      pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the source's seek and read on the fake, with short reads; the
  stamp refused; a read past the end; `pack()`'s sized buffer.
- Integration: Hello, Grid on the fake SDK through `pack_layer`, and the
  peak heap of the synthetic pack.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
