# ADR-0234: A pack read whole opens by its index, and checks each file on its first read

- **Status:** Accepted
- **Date:** 2026-12-16
- **Related tickets:** 3842 (this); 2267 (the copies of a pack read file by file); 3220 (one-bit pictures over a pack read file by file); 2264 (parked)
- **Amends:** ADR-0128 §2 (desktop's pack read whole opens by its index, each file checked on its first read; `Pack::open` keeps the check of every file, for tools)
- **Governs:** `crates/assets/src/pack/lazy.rs`, `crates/assets/src/pack.rs`, `crates/assets/src/bundle.rs`, `crates/app/src/pack_file.rs`, `crates/assets/src/fuzz.rs`

## Context

A native game ships its pack beside the program, and opens it before its
first frame (`pack_beside_program`, `crates/app/src/pack_file.rs`). It
read the whole file and called `Pack::open`, which checks every file's
checksum and unpacks every compressed file. ADR-0128 §2 kept that on
purpose: a pack read whole is refused at once, whole, when any byte is
wrong, and its Consequences said so ("`Pack::open` keeps checking every
file of a pack read whole").

That costs a game the time and the memory of files it may never read:

- the finder's scratch bench of ticket 3842, on a 73 MB pack of 7,248
  files: 51.5 ms to open, against 0.73 ms to read and check the index
  alone, about 70 times as long;
- every compressed file is unpacked into memory of its own at open, and
  kept for the run, read or not.

ADR-0128 already holds a pack whose files are checked one by one: the
header's checksum covers the header and the index alone, each file has
a checksum of its own (pack version 18), and the layer read file by file
(`Index::into_layer`) refuses a changed file when it is read, while
every other file reads and `Layer::problems` lists it. The web and the
Playdate already find a broken file then, not at start.

## Decision

1. **`Pack::open_lazy(bytes, stamp) -> Result<LazyPack<'a>, PackError>`**
   (`crates/assets/src/pack/lazy.rs`) reads and checks the header, the
   version, the stamp and the index, and that no file reaches past the
   pack's end and the last one ends it (`layout`): everything
   `Pack::open` refuses but a file's own bytes. It hashes only the
   header and the index.
2. **One once-set slot a file.** `LazyPack` holds the pack's bytes, its
   index and a `OnceBox<Result<Cow<'a, [u8]>, PackError>>` per file
   (`once_cell::race::OnceBox`, which the crate already uses and which
   builds without `std`). A file's first read checks its checksum and
   unpacks it into its slot: a stored file is borrowed from the pack's
   bytes, a compressed one is unpacked into memory of its own and kept.
   Every later read lends the slot's bytes. Two threads reading one file
   at once may both check it; one result is kept.
3. **A refused file reads as missing, every time,** and is listed once by
   `Layer::problems`, from its slot: the problems are the files read so
   far whose slot holds an error, in path order. A file not read yet is
   no problem, whatever its bytes.
4. **Its layer** (`LazyPack::into_layer`, a new `Files::Pack` variant of
   `crates/assets/src/bundle.rs`) answers `has` and the listings from
   the index, and lends every file it reads (`Cow::Borrowed`), as a pack
   opened whole does, so the one-bit frame finds its pictures lent.
5. **The native `open_beside` opens with `open_lazy`.** The web keeps
   its stream (ADR-0128 §2), and the Playdate its source.
6. **`Pack::open` stays, eager,** for the tools that must refuse a broken
   pack whole: `shuyi export` and `shuyi bake`'s check (`Bake::check`)
   still check every file, and tests and the fuzz driver use it beside
   `open_lazy`.
7. **Two opens, one answer.** The fuzz driver (`fuzz::pack`) opens every
   input both ways and reads every file of the lazy pack twice: each file
   reads the same both times and the same as `Pack::open` gives, and the
   pack opens whole when, and only when, it opens by its index and every
   file reads.

## Consequences

- A native game's start no longer waits for its files' checksums or
  unpacking: on a generated pack of the measured shape (73 MB, 7,248
  files), the median of 20 opens went from tens of milliseconds to under
  one (ticket 3842's completion notes have the numbers).
- A compressed file the game never reads is never unpacked, and takes no
  memory beyond the pack's own bytes.
- A pack changed after its bake is no longer refused at start on
  desktop: the changed file reads as missing when the game first asks
  for it, and the load reports it missing as it would any file, as on
  the web. The release export proves the pack it writes (`shuyi
  export`), so this is a disk's damage or a hand's, not the bake's.
- A file's first read costs its checksum and its unpacking, once: a
  load that reads every file pays what `Pack::open` paid, spread over
  the load.
- `Layer::problems` now has two kinds of layer that answer it. No
  backend logs it yet, on the web or on desktop (ticket 3846).
- The public API grows: `LazyPack`, `Pack::open_lazy` and
  `Files::Pack`. `Files` is `#[non_exhaustive]`, so the variant breaks
  no game.

## Alternatives considered

- **Keep the eager check (ADR-0128 as it was).** A broken pack is
  refused at once, whole. Lost: it costs every start the whole pack's
  checksums and unpacking, and keeps every compressed file unpacked, for
  a damage the per-file checksums already catch, and that the web and
  the Playdate already find on a file's read.
- **Use the layer read file by file (`Index::into_layer` over an
  `InMemory` source) on desktop.** No new type. Lost: it copies a file
  on every read and keeps nothing, so a file read twice is checked and
  unpacked twice, and the one-bit frame, which reads a picture where the
  bundle lends it, finds none (3220). Lending from a source that holds
  the whole pack is 2267's change to that path.
- **Make `Pack` itself lazy.** One type. Lost: `Pack::files` hands out
  every file's bytes as a slice of `PackFile`, which a lazy pack can't
  give without checking them all, and the tools rely on that.
- **Check the pack in a thread after the first frame.** The start is as
  fast, and a broken pack is still found whole. Lost: `shuyi-assets` has
  no thread on the Playdate or the web, the check's memory is the same,
  and a pack found broken mid-game has nothing better to do than refuse
  the files the lazy check refuses.
