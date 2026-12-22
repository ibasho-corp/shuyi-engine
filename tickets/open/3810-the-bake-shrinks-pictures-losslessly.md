---
id: "3810"
title: "The bake shrinks a game's pictures with the same pixels: each PNG it keeps optimized by oxipng, and lossless WebP for a game that reads WebP"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3855"]
nick_input: none
completed:
---

# 3810 — The bake shrinks a game's pictures with the same pixels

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
  is written again by oxipng (its default deflater or zopfli) through
  that step.
- **Lossless WebP, a game's choice per target:** for a target whose game
  turns on `shuyi-assets`' `webp` feature (it decodes WebP at run time),
  the bake keeps its pictures as lossless WebP instead, at the same path,
  read by the registry's sniffing as today, proved equal by
  `Bake::check`. Pixels with alpha 0 keep their colour (`-exact`).
- **Where it runs:** in the bake, which runs in the game's tool program
  (`GameTools::bake` → `GameBake`, `crates/cli/src/game.rs`;
  `crates/cli/src/contract/bake.rs`). Nothing changes in a shipped game
  but its pack's bytes.
- **Dependencies, checked on the day** (ADR-0002 §8, ADR-0004 §7):
  `oxipng` (MIT; 2901 measured 10.2.1 with `default-features = false`,
  `parallel` and `zopfli`, which still builds libdeflate's C through
  `cc`); for WebP, libwebp through `libwebp-sys` (the wrapper MIT,
  libwebp BSD-3-Clause; C through `cc`, no cmake). Both are tools-only.
  If `cargo xtask compile-times` shows them costing a new game's build,
  they go behind a feature of `shuyi-cli` the game's tools turn on, and
  the completion notes say its default and the cost.
- **The numbers:** the bytes of the packs of `examples/hello-grid`,
  `snake` and `trails`, and of the game's public assets (as research
  2906 measured them: numbers only, no file of the game committed),
  before and after, in the completion notes and in `docs/formats.md`.

- **3855 comes first:** today an animation set, a proportional font or a
  RON atlas reads its picture as PNG alone. With WebP in the pack they
  would fail in the packed game and nowhere else. Test one of each over a
  WebP pack.

**Out (do not do):**
- Lossy pictures in a pack. No ticket: a lossy picture can't be proved
  equal to its source, and `Bake::check` has no tolerance yet (ADR-0007
  §4 asks for one written down); no game has asked for it.
- Lossless JPEG XL in a pack: 2901 found it smaller than lossless WebP
  only on paintings and portraits, 17 to 59 times slower to decode than
  PNG, and its decoder costs a web build 1,629 KiB.
- Changing what a game's source files are: the bake writes the pack, not
  the game's folder.

**Estimated size:** about 1,400 lines (code 550, tests 550, docs 300).

**Split:** past 900 lines, split off lossless WebP (its bullet of **In**,
and step 4) into a new ticket.

## Implementation steps

1. Read `crates/assets/src/pack/bake.rs` (`Bake::under_as`, `check`),
   `crates/cli/src/contract/bake.rs` and `GameBake` in
   `crates/cli/src/game.rs`, and how one-bit pictures use `under_as`.
2. Add the bake step that picks files by source format (Scope), with
   its tests in `shuyi-assets`: a JPEG beside a PNG is left as it was.
3. An oxipng encoder for it, where games don't compile it (`shuyi-cli`,
   following `tools/layers.ron`); the bake writes each PNG it would keep
   as raw bytes through it, and `Bake::check` proves each equal.
4. Lossless WebP for a target whose game reads WebP: how the game says
   so (its `GameBake` for that target, or the target's profile) is this
   ticket's to choose and document.
5. Measure (Scope), and write `docs/formats.md`'s *The pack* and the
   book's packing chapter.

## Acceptance criteria

- [ ] A baked pack's PNG files are no bigger than their sources, and
  `Bake::check` proves every picture equal to its source.
- [ ] A test bakes a PNG written by a plain encoder and finds it smaller
  in the pack, with the same pixels, and a JPEG beside it kept byte for
  byte.
- [ ] A game that reads WebP can bake a target's pictures as lossless
  WebP; the app draws them (`Formats::standard()` with `webp`), and a
  picture with transparent pixels keeps their colour.
- [ ] The completion notes have the before-and-after bytes of the three
  examples' packs and of the game's public assets.
- [ ] A new dependency's licence is checked on the day, and `cargo deny
  check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the optimized-PNG format's encode then decode gives the picture
  back; a property test over random small pictures, alpha included.
- Integration: a bake and `check --baked` of a project with a badly
  compressed PNG and a picture with transparent pixels.

## Completion notes
