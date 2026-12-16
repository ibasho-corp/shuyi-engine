---
id: "3842"
title: "A pack read whole opens by its index and checks each file on its first read"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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
- `Pack::open_lazy(bytes: &'static [u8], stamp) -> Result<Pack, PackError>`:
  reads and checks the header and the index only, and keeps one
  once-set slot per entry.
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

- [ ] A pack with one file's stored bytes flipped opens `Ok` with
      `open_lazy`, its other files read, and the flipped one is refused
      and listed in `problems()`, once however often it is read.
- [ ] **Guard:** a counting test (a wrapper slice or a hashing counter)
      shows `open_lazy` hashes only the header and index bytes.
- [ ] The existing `Pack::open` fuzz targets (`fuzz/fuzz_targets/pack.rs`)
      still cover the eager path, and a new fuzz-style test feeds
      `open_lazy` then reads every entry, never panicking.
- [ ] The time to open the 73 MB, 7,248-file pack (or a generated pack of
      that shape, written by the bench) before and after is in the
      completion notes, from a `criterion`-free timing loop of 20 opens,
      median.
- [ ] The new ADR is written and ADR-0128 points at it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/assets/src/pack/tests.rs`): lazy and eager open agree on
  every file of a valid pack; the flipped-byte case; the counting case.
- Property: for random packs, every file read through `open_lazy` equals
  the same file through `open`.
- Fuzz-style: `open_lazy` over the pack fuzz corpus.

## Completion notes

*(Filled in by the session that completes the ticket.)*
