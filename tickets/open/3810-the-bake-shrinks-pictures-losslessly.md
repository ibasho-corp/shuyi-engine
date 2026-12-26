---
id: "3810"
title: "A written pack holds each PNG optimized by oxipng, with the same pixels"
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

# 3810 — A written pack holds each PNG optimized, with the same pixels

## Context

Research 2901 ([result](../../docs/research/2901-better-images.md))
looked for ways to make a game's pictures smaller. Machine learning
failed; ordinary formats didn't. On its 30 pictures (pixel art,
paintings, portraits and UI), with the same pixels:

- a PNG optimized by oxipng 10.2.1 was 82 % of what a plain encoder
  (the `png` crate at high compression) writes;
- lossless WebP from libwebp 1.6.0 (`-lossless -z 9 -exact`) was 82 % of
  the optimized PNG, the smallest on pixel art and UI and within a few
  points of lossless JPEG XL on paintings, and decodes in 1.4 to 2.1 times
  PNG's time natively (2.6 to 3.1 in wasm32), where lossless JPEG XL
  takes 17 to 59 times;
- the pure-Rust WebP encoder of `image-webp` 0.2.4 was 105 %, worse than
  the PNG.

`shuyi bake` keeps every picture in the pack as its own bytes, LZ4'd
when that is smaller (`docs/formats.md`, *The pack*), so a game ships
its PNG files as its tools saved them. The bake can already keep a file in
another format and prove it equal to its source: `Bake::under_as(dir,
format)` with a format that implements `Encode`, which `Bake::check`
reads back and compares (one-bit pictures use it). But `under_as`
chooses its files by kind (`paths_of` in `crates/assets/src/pack/bake.rs`): for
pictures that is every JPEG, WebP, QOI and JPEG XL too, and a game's own
picture formats, which a lossless rewrite would make bigger. And the
registry refuses a second format claiming `.png`. So this needs a bake
step that picks files by their source format. Nick took no
decision on this; it is Claude's recommendation from 2901's question,
recorded for him to veto
([decisions](../../docs/decisions.md#2026-12-02-better-images-with-machine-learning-failed-no-separate-repository)).

The cost is the bake's time, which nobody has measured with oxipng in
it. `Bake::bake` goes over every file on one thread and keeps nothing
between runs. `shuyi check --baked` (`check_baked`,
`crates/cli/src/contract/bake.rs`) bakes the whole pack too, only to
compare it with its sources and throw it away. Optimizing there would
cost every check and prove nothing about a pack that ships: an export
proves its own with `bake --check` (`ExportCx::bake_pack`).

Amended 2026-12-22 (audit): this ticket is the PNG half alone, only a pack that is written is optimized, and the bake's time is measured; lossless WebP goes to a ticket of its own.

## Nick input

None (a veto is enough, per the decision of 2026-12-02).

## Scope

**In:**
- **A bake step that picks files by their source format** (the PNG
  format's id, or the extension it claims), not by kind, and writes each
  through an encoder: an additive item of `shuyi-assets`' `Bake`
  (ADR-0039), its name this ticket's to choose. The rewritten file is
  read back by the registry's own format for it (a PNG stays a PNG, so
  no second `.png` format is registered) and proved equal by
  `Bake::check`. Every other picture is kept as today.
- **Optimized PNG, by default:** each PNG the bake keeps as its own bytes
  is written again by oxipng through that step. Its default deflater or
  zopfli: whichever the measured bytes and time favour, with why in the
  notes. A pixel of alpha 0 keeps its colour.
- **Where it runs:** where a pack is written, `contract::bake::bake` in
  the game's tool program, which every export calls
  (`crates/cli/src/contract/bake.rs`). That code adds the step to the
  `GameBake` it gets, so `GameTools::bake` doesn't change. `bake --check`
  has the step in its plan too, so that it compares pixels where the
  bytes differ. `check --baked` bakes without it. Nothing changes in a
  shipped game but its pack's bytes.
- **The dependency, checked on the day** (ADR-0002 §8, ADR-0004 §7):
  `oxipng` (MIT; 2901 measured 10.2.1 with `default-features = false`,
  `parallel` and `zopfli`, which still builds libdeflate's C through
  `cc`). It is tools-only. If `cargo xtask compile-times` shows it
  costing a new game's build, it goes behind a feature of `shuyi-cli` the
  game's tools turn on, and the completion notes say its default and the
  cost.
- **The numbers:** the bytes and the bake's time (`bake_us` of `shuyi
  bake`'s answer) of the packs of `examples/hello-grid`,
  `snake` and `trails`, and of the game's public assets (as research
  2906 measured them: numbers only, no file of the game committed),
  before and after, in the completion notes and in `docs/formats.md`.

**Out (do not do):**
- Lossless WebP in a pack, a game's choice per target (the smallest in
  *Context*'s list). It is a second ticket's work: it needs this ticket's
  step, a C dependency (libwebp through `libwebp-sys`), and animation
  sets, proportional fonts and RON atlases that read a WebP picture
  (3855 does it). If no ticket has it when this one closes, write it
  (`write-ticket`), blocked by 3855, and name it in `Follow-ups:`.
- Keeping optimized pictures from one bake to the next. Whether baked
  files are worth a cache is decided by a measurement (2270 does it). If
  this step takes most of a bake's time, say so in the notes.
- Lossy pictures in a pack. No ticket: a lossy picture can't be proved
  equal to its source, and `Bake::check` has no tolerance yet (ADR-0007
  §4 asks for one written down); no game has asked for it.
- Lossless JPEG XL in a pack: 2901 found it smaller than lossless WebP
  only on paintings and portraits, 17 to 59 times slower to decode than
  PNG, and its decoder costs a web build 1,629 KiB.
- Changing what a game's source files are: the bake writes the pack, not
  the game's folder.

**Estimated size:** about 850 lines (code 350, tests 350, docs 150).

## Implementation steps

1. Read `crates/assets/src/pack/bake.rs` (`Bake::under_as`, `check`),
   `crates/cli/src/contract/bake.rs` (`bake`, `check_file`,
   `check_baked`) and `GameBake` in `crates/cli/src/game.rs`, and how
   one-bit pictures use `under_as`: a picture already planned in a format
   of its own is left to it. Time a bake of each game of *The numbers*.
2. Add the bake step that picks files by source format (Scope), with
   its tests in `shuyi-assets`: a JPEG beside a PNG is left as it was.
3. An oxipng encoder for it, where games don't compile it (`shuyi-cli`,
   following `tools/layers.ron`); `bake` and `check_file` add the step,
   `check_baked` doesn't. Each PNG that would be kept as raw bytes is
   written through it, and `Bake::check` proves each equal. If oxipng's
   bytes aren't fewer, the source's own are kept.
4. Measure (Scope), and write `docs/formats.md`'s *The pack* and the
   book's packing chapter.

## Acceptance criteria

- [ ] A baked pack's PNG files are no bigger than their sources, and
  `Bake::check` proves every picture equal to its source.
- [ ] A test bakes a PNG written by a plain encoder and finds it smaller
  in the pack, with the same pixels, and a JPEG beside it kept byte for
  byte.
- [ ] A picture with transparent pixels keeps their colour.
- [ ] `check --baked` optimizes no picture (a test that counts).
- [ ] The completion notes have the bytes and the bake's time, before and
  after, of the three examples' packs and of the game's public assets.
- [ ] A new dependency's licence is checked on the day, and `cargo deny
  check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a PNG through the encoder, then decoded, gives the picture back;
  a property test over random small pictures, alpha included.
- Integration: `bake`, then `bake --check`, of a project with a badly
  compressed PNG and a picture with transparent pixels; `check --baked`
  of the same project passes.

## Completion notes
