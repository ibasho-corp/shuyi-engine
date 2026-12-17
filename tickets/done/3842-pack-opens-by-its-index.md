---
id: "3842"
title: "A pack read whole opens by its index and checks each file on its first read"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 3842 — A pack read whole opens by its index and checks each file on its first read

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

A native game with a pack beside it opens the pack before its first frame,
and opening it unpacks and checks every file:

- `crates/app/src/pack_file.rs:221-233`: `open_beside` reads the whole
  file, leaks it, and calls `Pack::open`.
- `crates/assets/src/pack.rs:1261`: `Pack::open` runs every entry through
  `checked()` (`pack.rs:792`) and `unpack()` (`:817`).

The finder's scratch bench, on a 73 MB pack of 7,248 files: 51.5 ms to
open today, 0.73 ms to read the index alone (about 70x). Files the game
never reads are unpacked anyway, and stay resident.

ADR-0128 (`docs/adr/0128-asset-memory-bytes-handed-out-a-pack-read-file-by-file-folders-as-groups.md`,
lines 139-140 and 316-318) keeps the eager check on purpose: a broken
pack is refused at once, whole. Changing that is a technical choice, so
it takes a new ADR that amends ADR-0128, not a question for Nick. 2267
covers the copies on the file-by-file path only.

**Either order with 2267:** if 2267 is done, `open_lazy` reuses its
single-copy `Source` for the stored entries; if not, `open_lazy` borrows
stored files straight from the leaked slice, and 2267 leaves this path
alone.

**Either order with 3220:** if 3220 is done, its one-bit drawing over a
pack read file by file is untouched here; if not, nothing to do (this
ticket changes only the pack read whole).

## Nick input

None.

## Scope

**In:**
- `Pack::open_lazy(bytes: &'a [u8], stamp) -> Result<LazyPack<'a>, PackError>`:
  reads and checks the header and the index only, and keeps one
  once-set slot per entry (settled by agent: a type of its own, as a
  lazy pack can't hand out `Pack::files`' slice; ADR-0234).
- `Files::get` on a lazy pack checks and unpacks an entry on its first
  read; a stored (not packed) entry is borrowed straight from the slice.
  A failed check is a `Problem` once, and the file reads as missing.
- The native `open_beside` uses `open_lazy`. `Pack::open` stays, eager,
  for tools and tests; `export` and `bake` verify still check the whole
  pack.
- A new ADR (`write-adr`) amending ADR-0128's eager check.

**Out (do not do):**
- A pack's paths read from its index when asked, on the DS: 2264 (parked).
- The file-by-file path's copies: 2267.
- The web's pack path, unless it calls `open_beside`.

## Implementation steps

1. In `crates/assets/src/pack.rs`, split `Pack::open` into `Index::read`
   (header + index, checked) and the per-entry check
   (`checked()` + `unpack()`), with no change to `open`'s behaviour.
2. Add `Pack::open_lazy` holding the slice, the index and a
   `Vec<OnceBox<Result<Cow<'static, [u8]>, PackError>>>` (or the no_std
   equivalent the crate already uses for once-set slots).
3. `Files::get` and `Files::problems` read through the slot: the first
   read checks and unpacks; a failure records a `Problem` once.
4. `crates/app/src/pack_file.rs::open_beside` calls `open_lazy`.
5. The ADR, and the `docs/formats.md` paragraph on packs, say when a
   broken file is found.

## Acceptance criteria

- [x] A pack with one file's stored bytes flipped opens `Ok` with
      `open_lazy`, its other files read, and the flipped one is refused
      and listed in `problems()`, once however often it is read.
- [x] **Guard:** a counting test (a wrapper slice or a hashing counter)
      shows `open_lazy` hashes only the header and index bytes.
- [x] The existing `Pack::open` fuzz targets (`fuzz/fuzz_targets/pack.rs`)
      still cover the eager path, and a new fuzz-style test feeds
      `open_lazy` then reads every entry, never panicking.
- [x] The time to open the 73 MB, 7,248-file pack (or a generated pack of
      that shape, written by the bench) before and after is in the
      completion notes, from a `criterion`-free timing loop of 20 opens,
      median.
- [x] The new ADR is written and ADR-0128 points at it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/assets/src/pack/tests.rs`): lazy and eager open agree on
  every file of a valid pack; the flipped-byte case; the counting case.
- Property: for random packs, every file read through `open_lazy` equals
  the same file through `open`.
- Fuzz-style: `open_lazy` over the pack fuzz corpus.

## Completion notes

What was done:

- `Pack::open_lazy` (`crates/assets/src/pack/lazy.rs`) checks the
  header, the version, the stamp, the index and the files' layout, and
  hashes nothing but the header and the index. `LazyPack` keeps one
  `OnceBox<Result<Cow<'a, [u8]>, PackError>>` a file: the first read
  checks and unpacks into it, each read after it lends it. Its layer is a new
  `Files::Pack` variant, which lends every file it reads, and
  `Layer::problems` lists each refused file once, from its slot.
- `shuyi-app`'s native `open_beside` opens with `open_lazy`.
  `Pack::open` stays eager; the CLI's export and bake check still call
  it.
- The fuzz driver (`fuzz::pack`, so the `pack` fuzz target and the kept
  inputs of `tests/fuzz-regressions/pack/`) opens every input both ways:
  each file read twice by the index reads the same both times and the
  same as `Pack::open` gives, and the pack opens whole when, and only
  when, it opens by its index and every file reads.
- Tests (`crates/assets/src/pack/lazy/tests.rs`): lazy and eager agree
  on every file of the every-kind pack; a stored and a compressed file
  flipped open `Ok`, read as missing three times, are listed once, and
  the other files read; the layer lends one unpacked copy; the counting
  guard; a property test over random packs; two never-panic property
  tests (changed under a right checksum, random bytes) through
  `fuzz::opened_lazily`. `crates/app/src/pack_file.rs` tests a flipped
  pack beside the program.
- ADR-0234 amends ADR-0128 §2. `docs/formats.md`'s *The pack* says when
  a broken file is found (*Read whole, opened by its index*), and its
  example opens by the index.

The time to open, from `the_time_to_open_a_big_pack` (an ignored test,
`cargo test -p shuyi-assets --release --lib -- --ignored --nocapture
the_time_to_open_a_big_pack`), a generated pack of 70,804,682 bytes and
7,248 files (half text LZ4 shrinks, half noise kept as is), median of 20
opens, on Nick's machine (24 cores, Windows 11): **opened whole 50.95
ms, opened by its index 0.43 ms** (about 118 times faster). The finder's
bench had 51.5 ms and 0.73 ms on the real 73 MB pack.

Deviations:

- Steps 1–2: `Index::read` (header and index) and the per-file check
  (`checked`, `unpack`) were already apart in `pack.rs` (2263), so no
  split was needed; `open_lazy` reuses `index`, `layout` and `unpack`.
- `open_lazy` returns a `LazyPack<'a>`, not a `Pack`, and takes any
  `&'a [u8]`, not only `&'static`: `Pack::files` hands out a slice of
  every file, which a lazy pack can't give unchecked, and the fuzz driver
  opens its inputs without leaking them. Its layer needs `'static`.
- The problems are listed in path order, not the order the files failed:
  they are read from the slots, so a file is listed once with no list of
  its own and no race between two first reads.
- ADR-0128 "points at" ADR-0234 through the latter's `Amends:` line:
  the adr-index bot writes ADR-0128's changed-by block after the merge,
  and `check-docs` fails a PR that edits an accepted ADR (ADR-0205).
- The unit tests are in `crates/assets/src/pack/lazy/tests.rs`, beside
  the module, not in `pack/tests.rs`.

Behaviour: shuyi-app: a pack beside the program (desktop) that was
changed after its export is no longer refused at start: it opens, the
changed file reads as missing when the game first asks for it (the
load reports it missing), and every other file reads. A pack of another
version or stamp, cut short, or with a broken index is still refused at
start.

No break: `LazyPack`, `Pack::open_lazy` and `Files::Pack` are additions;
`Files` is `#[non_exhaustive]`. Searched the game
(`gh search code --repo ibasho-corp/visions-of-shuyi 'pack_beside_program'`,
`'Pack::open'`, `'Files::'`): it calls `pack_beside_program` and
`OpenedPack::into_layer`, which keep their signatures, and its tools'
tests call `Pack::open`, which is unchanged.

Game: nothing to adopt, the game's `pack_beside_program` call compiles
unchanged and gets the faster start at its next pin move.

Book: `site/content/learn/book/targets-and-export.md` says the desktop
program opens its pack by its index, and what a damaged file then does.

Skills: none, no schema, template, format or problem code changed: the
pack's bytes and `pack::VERSION` are the same, and `shuyi-ship` says
nothing of when a pack is checked.

Guides: none, no direction, module or move added (a type inside
`shuyi_assets::pack`).

Coordinated: 2890 (both edit `site/content/learn/book/targets-and-export.md`;
this ticket owns its one sentence on the desktop pack opened by its index,
and 2890 keeps its meaning and counts it in its book word cap, whichever
lands first).

Follow-ups: 3846
