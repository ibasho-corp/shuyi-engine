---
id: "3809"
title: "A lossy JPEG XL picture costs about 50 ms more to decode natively than in wasm32: find why, and take the cost out"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3809 — A lossy JPEG XL decode's fixed native cost

## Context

`shuyi-assets` decodes JPEG XL with jxl-oxide 0.12.6 behind its
`jpeg-xl` feature (ticket 2203, `crates/assets/src/image/codecs.rs`,
module `jpeg_xl`). Research 2901 timed the engine's decoders on
paintings and portraits encoded by `cjxl -d 1`
([result](../../docs/research/2901-better-images.md); the probe and
the per-picture times are in the research repository's
[`2901/`](https://github.com/ibasho-corp/shuyi-engine-research/tree/main/2901),
`results/lossy-jxl-fixed-*.tsv`). Fitting the fastest of 9 decodes
against size over 15 pictures, on Nick's machine (Windows 11, x64,
`x86_64-pc-windows-gnu`, release build):

| Build | Fixed cost a picture | Per megapixel |
| --- | ---: | ---: |
| native | about 65 ms | about 71 ms |
| wasm32-wasip1 under wasmtime 50 | about 16 ms | about 156 ms |

The engine's own 20 × 12 lossy fixture (`picture.jxl`) takes about
56 ms natively and 7 ms in wasm32. So every lossy JPEG XL picture costs
a desktop game about 50 ms more than wasm32 before its pixels, and a
small one decodes slower natively than in wasm32. A lossless (modular)
JPEG XL has no such cost (the research's `pictures.tsv` medians: about 0
natively, 9 ms in wasm32), nor do the other formats. A lossy decode's
peak heap is about 36 bytes a pixel natively.

**The first hypothesis**, from reading the versions `Cargo.lock` pins
(nothing was run). `DequantMatrixSet::parse` (jxl-vardct 0.11.1,
`src/dequant.rs`) builds all 17 dequantization matrices for a lossy frame,
whatever the picture's size, and keeps none for the next decode. For the
12 plain DCT sizes, which add up to 131,264 elements, `interpolate` calls
`f32::powf` once an element in each of 3 channels: 393,792 calls.
`HfGlobal::parse` (jxl-frame 0.13.3) runs it, which a lossless frame never
reaches. If `powf` were the whole time of the 20 × 12 fixture, a call would
take 142 ns natively and 18 ns in wasm32. A slow `powf` in the C runtime of
`x86_64-pc-windows-gnu` would explain that. The same function also takes a
square root an element and copies each matrix transposed, so `powf` may be
only part of it. The function is private to jxl-vardct: if this is the
cause, no fix inside `shuyi-assets` is apparent.

Nobody pays this today. `jpeg-xl` is off by default, and neither game on
the engine turns it on (their `Cargo.toml` files, 2026-12-21).

No earlier ticket fixed this: `tickets/done` has no other mention of
jxl-oxide's speed.

Amended 2026-12-22 (audit): a likely cause is named, and one small timing tests it before any profiling.

## Nick input

None.

## Scope

**In:**
- Test the first hypothesis (*Context*) with one timing. If it holds and
  no fix is possible here, the ticket ends with a line in
  `docs/formats.md` (step 2).
- Otherwise find the cause, on Windows and on Linux (CI's x64 and ARM64
  runners), native against wasm32: whether it is Windows-only, x64-only,
  or every native build.
- Take the cost out in this repository (`AGENTS.md` rule 12: no pull
  request or issue on jxl-oxide), inside `shuyi-assets`: a setting of
  jxl-oxide's builder, a different call, or code of our own around it. A
  `[patch.crates-io]` in the engine's root is no fix: it reaches only the
  engine's own workspace, and every game would have to copy it
  (ADR-0142). If no fix is possible here, say why in the completion
  notes and leave `docs/formats.md` saying what a game pays.
- The guard (`work-ticket` §3): what now fails if the cost comes back.
  A wall-clock bound in a test is flaky; prefer a count that names the
  cause (the decode's allocations or its threads, say). Where only a
  time can show it, a benchmark CI runs with a generous bound, listed in
  `tools/flaky.ron` if it ever flakes.
- The decoded pixels don't change: every golden row of
  `crates/assets/tests/golden/formats.ron` stays.

**Out (do not do):**
- The one-level differences between native and wasm32 lossy decodes
  (`docs/formats.md`, *Formats behind a feature*; ADR-0181 keeps lossy
  JPEG XL away from pictures whose pixels a rule reads).
- Making lossless JPEG XL faster.

**Estimated size:** about 60 lines (docs) if the hypothesis holds and
nothing can be fixed here; about 800 (code 300, tests 350, docs 150) if
not.

## Implementation steps

1. Reproduce: time `image::JpegXl` on `picture.jxl`, natively and in
   wasm32-wasip1, on Windows, and on Linux in CI or a container.
2. Time the hypothesis in a throwaway program, release build, on the same
   three: 393,792 calls of `f32::powf` with bases from 0.1 to 1 and
   exponents from 0 to 1 (through `std::hint::black_box`), then the same
   with a square root and a reciprocal an element and one transposed copy,
   as `DequantMatrixSet::parse` does. If they account for step 1's fixed cost, the cause is found. If then nothing in
   this repository can take it out, write in `docs/formats.md`, *Formats
   behind a feature*, what a lossy JPEG XL picture costs before its pixels
   on each platform measured, with the cause and the versions, and close
   the ticket. A Windows export is built for `x86_64-pc-windows-gnu`
   (`docs/targets/desktop.md`), so its players pay it.
3. If they don't, time a 1920 × 1080 `cjxl -d 1` file too, and fit fixed
   and per-megapixel costs as the table above does. Then find where the
   fixed time goes (a profiler, or timing jxl-oxide's stages: header, the
   frame's table of contents, the render's setup, the render). **Stop after half a day with no cause:** write the cost in
   `docs/formats.md`, *Formats behind a feature* (a lossy JPEG XL picture
   costs about 50 ms more to decode on a desktop, before its pixels; a
   lossless one, PNG and WebP don't; link research 2901), and close this
   ticket there.
4. Fix it here (Scope), then measure again the same way; write both
   tables in the completion notes.
5. Add the guard, and update `docs/formats.md` if what a game pays
   changes.

## Acceptance criteria

- [ ] The cause is named in the completion notes, with the measurement
  that shows it. Or step 3 stopped after half a day with no cause.
- [ ] Natively, a lossy decode's fixed cost is within 2 times wasm32's
  on the same machine. Or the notes say why it can't be taken out here (or
  that step 3 stopped), `docs/formats.md` says what a game pays, and the
  guard's criterion is dropped with that reason: nothing here changed.
- [ ] Every golden row of `crates/assets/tests/golden/formats.ron` is
  unchanged.
- [ ] The guard named on the notes' `Guard:` line fails when the cost
  comes back.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The guard (Scope), if there is a fix.
- The existing JPEG XL format tests and golden rows, unchanged.

## Completion notes
