---
id: "3831"
title: "Baked bytes are checked as they are read: an invalid value, one nested too deep and a pack path like ../x are errors, never a panic or an abort"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3831 — Baked bytes are checked as they are read

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`docs/formats.md` (*Untrusted files*) lists packs and a mod's files as
untrusted, and promises no panic for them. Three things break that.

**1. A baked value skips its kind's checks.** `Packed::decode`
(`crates/assets/src/pack.rs:1418-1443`) runs
`postcard::take_from_bytes::<K>` and returns the value. None of the
checks the text reader runs on that kind run again.

**The counterexample:** a postcard-encoded `FontAtlasDef` with
`columns: 0`. `Pack::open` and `Packed::decode` accept it, and the first
`cell_rect` (`crates/assets/src/font.rs:247`, `index % self.columns`)
panics with a division by zero. Its doc says "a validated atlas
guarantees it"; a baked value skips that validation. The finder
reproduced the panic through `Pack::open` and `Packed::decode`.

**No pack is needed.** `BasicData::formats` (`crates/ui/src/basic.rs:174-176`)
registers `Packed` for the English, the palette and the font atlas, and
`Formats::decode_unwatched` (`crates/assets/src/format.rs:1097`) tries the
formats that sniff the bytes first. So, by the code (not run), a loose
file at `font/atlas.ron` that starts with `SHUYIBKD` is read as baked, in
any game that lays a player's folder (`read_folder`) or a dropped file
(`DroppedFile::layer`) over its own files.

**2. Nothing counts nesting.** Three types that baked kinds hold recurse
through a derived `Deserialize`: `Expr` (`Not`, `And`, `Or`, `Compare`,
`Add`, `Sub`; `crates/core/src/story/expr.rs:84`) and `Step` (`If`,
`IfTest`, `Choice`; `crates/assets/src/dialogue.rs:349`) in a
`DialogueFile`, and `Spelled::Inverted` (`crates/assets/src/onebit.rs:290`)
in a `PatternMapDef`. A level of `Inverted` or `Not` is one byte in
postcard, a baked file may have 64 MiB (`MAX_BAKED_BYTES`), and LZ4 packs
such a run up to 255 times smaller. So a small pack can recurse until the
stack overflows, which aborts the process: no error and no crash report.
Found by reading, not run: step 1 shows it. The text is safe there
(`Expr::parse` stops at 16 levels, RON at its own limit), and lockstep's
binary form stops at 128 (`crates/net/src/lockstep/wire/form.rs:43`). The
fuzz plan can't find it: a planned file has at most 255 bytes
(`fuzz::planned`).

**3. The paths** (3843, merged here). `check_path`
(`crates/assets/src/bundle.rs:336`) refuses an empty path, a backslash,
an absolute path, a `..` part and an empty or `.` part, but only
`Layer::owned` and `Layer::replace` call it. A pack's `check_listing`
(`crates/assets/src/pack.rs:673`) checks the index's order and sizes, not
its paths. So by the code (not run), a pack that lists `../x` or `a//b`
opens, and its layer serves a path `Layer::owned` would refuse.

Pack checksums are FNV, not a MAC: anyone can make a pack whose sums are
right.

**The stable tests don't reach this.** In `crates/assets/src/pack/tests.rs`,
`a_pack_changed_under_a_right_checksum_never_panics` flips a byte and
mends the header's checksum only; each file keeps its own, so a pack that
still opens holds exactly the bytes baked, and no decoder sees a changed
one. `no_bytes_panic_the_pack_or_a_baked_file` would have to spell a
kind's name at random. Only the fuzz job's `pack` target changes a baked
payload, for 60 seconds on a PR that touches the assets crates.

Amended 2026-12-22 (audit): adds the loose-file way in, the nesting limit, an `Image` check and a stable test over changed payloads.

## Nick input

None.

## Scope

**In:**
- A per-kind check run by `Packed::decode`: a new default method on
  `AssetKind`, `fn check_baked(&self) -> Result<(), String>` returning
  `Ok(())` (additive: a default method), overridden with the reader's
  own checks. A failure becomes a `ContentError` saying to bake again.
  Its doc tells a game's own kind to override it.
- **Every kind of `fuzz.rs`'s `baked!` list, one by one:** an override,
  or a comment in the list saying its text reader checks nothing. By
  reading, these need one:
  - `FontAtlasDef`, `KeymapDef`, `PaletteDef`, `AudioManifest`,
    `ProportionalFont` and `AnimationSet`, each calling the function its
    text reader already calls;
  - `ImageInfo` (`ImageInfo::checked`), and `Image` (the same, and `rgba`
    of width × height × 4 bytes, the rule its doc states);
  - `Atlas`: `side` at most `MAX_SIDE`; each page's own picture `side` on
    both sides with all its bytes (`blit` slices into it at an `insert`);
    each skyline sorted and inside the page; each sprite's page one it
    has, and its rectangle inside it.
- **A nesting limit in `Packed::decode`:** a serde `Deserializer` that
  wraps postcard's, in a file of its own under `crates/assets/src/pack/`,
  and counts each enum, sequence, tuple, map and struct it enters. Past
  the limit, the bake-again error. It passes borrowed strings and bytes
  through as they are. The limit is a constant: 256 to start. A legal
  dialogue file needs about 170 (estimated: 64 blocks at two levels each,
  one `@choice` at four, a 16-level test at two each).
- `check_path` becomes `pub(crate)`, and `check_listing` calls it on every
  entry. A bad one is a new `PackError::BadPath { path, problem }`
  (`PackError` is `#[non_exhaustive]`, so it is additive).
- `fuzz::pack` uses each decoded asset, and asserts every path of an
  opened pack passes `check_path`.
- **Either order with 2267:** if 2267 is done, `Packed::decode` reads
  lent bytes: call `check_baked` on the value it returns; if not, call
  it after `take_from_bytes` here (2267 keeps the call when it changes
  the read).

**Out (do not do):**
- A MAC or signature on packs.
- `check_path`'s own rules, and 3761's different rule for MCP outputs.
- Refusing baked bytes outside a pack: a game may lay baked files on
  purpose, and `DecodeCx` doesn't say which layer the bytes came from.
- The nesting limit of a `.dlg` file's text (3828 does it).

**Estimated size:** about 1,100 lines (code 500, tests 500, docs 100).

**Split:** past 1,000 lines, split off the nesting limit (steps 1 and 5)
into a new ticket.

## Implementation steps

1. Write the failing tests first: the `columns: 0` atlas, and a
   `PatternMapDef` section of 100,000 `0x0B` bytes (`Inverted`) decoded in
   a child process or on a thread of a test run alone, since it aborts.
   If the second doesn't overflow, say so and drop the nesting limit.
2. In the `AssetKind` trait (`crates/assets/src/format.rs`), add `fn
   check_baked(&self) -> Result<(), String> { Ok(()) }` with a doc that
   says it repeats the text reader's checks.
3. In `Packed::decode`, call it on `Ok((asset, []))`; map `Err(why)` to
   a `ContentError`: "its baked {kind} is invalid ({why}): bake it again
   with `shuyi bake`".
4. Override it for each kind of the Scope, reusing the reader's own
   check function (factor one out where the check is inline).
5. Write the counting deserializer and decode through it. It forwards
   every serde method: a kind that then decodes otherwise fails
   `every_fixture_kind_reads_the_same_from_the_pack_as_from_its_source`.
   Prove the limit on a 1 MB thread in a debug build.
6. In `crates/assets/src/fuzz.rs`'s `pack`, use each decoded asset:
   `glyph_rect` or `cell_rect` of every glyph, `Atlas::insert` of a 1×1
   image, pixel reads at an image's corners. Let `planned` make a file of
   one repeated byte with a two-byte length, so it reaches past the limit.
7. Add the `FontAtlasDef` pack and the two deep files as kept inputs under
   `crates/assets/tests/fuzz-regressions/pack/`.
8. Call `check_path` in `check_listing`, with `PackError::BadPath` and its
   `Display`.

## Acceptance criteria

- [ ] Six packs, one per bad path (`""`, `a\b`, `/a`, `C:/a`, `../a`,
      `a//b`), each fail to open with `PackError::BadPath` naming the
      path (unit test).
- [ ] The `columns: 0` pack opens and its `FontAtlasDef` load fails with
      the bake-again error, no panic (fixed test and kept fuzz input).
- [ ] The same bytes as a loose `font/atlas.ron`, laid with
      `Layer::owned` over a `BasicData`'s files, are a content error that
      names the file.
- [ ] 100,000 nested `Inverted`, and a dialogue test of 100,000 nested
      `Not`, are each the bake-again error on a 1 MB thread in a debug
      build. A dialogue file of 64 nested `@if` blocks with a 16-level
      test inside bakes and reads back equal.
- [ ] One unit test per overriding kind: a postcard-crafted invalid
      value is refused by `Packed::decode`.
- [ ] `fuzz::pack` uses every decoded value, and the kept inputs replay
      in `cargo test` (the guard, `AGENTS.md` rule 14).
- [ ] The completion notes have a `Behaviour:` line for each (a baked
      asset that breaks its kind's rule or nests too deep is refused, and
      so is a pack with a bad path) and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: one crafted invalid value per kind; the six bad-path packs; the
  deep and the deepest legal files.
- Property, stable: for each kind of `every_kind()`, its baked section
  with one byte set to 0, 1 or 0xff (every position of a small one) goes
  through `Packed::<K>::decode` (`baked_file`, no pack needed), and a value
  that decodes is used as step 6 uses it. No panic. The test counts the
  changed payloads that decoded, and fails when none did.
- Fuzz: the kept inputs; `fuzz::pack` using decoded values.

## Completion notes

*(Filled in by the session that completes the ticket.)*
