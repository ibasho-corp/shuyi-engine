---
id: "2901"
title: "Research: better game images with machine learning (learned compression, upscaling), measured against JPEG XL: it failed, so no separate repository"
type: research
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: xhigh
status: done
blocked_by: ["2201"]
nick_input: decision
completed: 2026-12-02
---

# 2901 — Research: better images with machine learning; it failed, so no separate repository

## Context

Nick, 2026-10-14: "If you can find a way to make png/jpegs better using AI
black magic then we can ship a separate repo for that, and support their
loading too" (`docs/decisions.md`). ADR-0007 §6 sets the frame:

- whatever wins lives in its own repository;
- it ships as a `Format` plugin plus a `shuyi bake` step;
- it must stay deterministic and permissively licensed.

"Better" can mean three different things. The research must say which
each idea delivers:

- **Smaller.** The same picture in fewer bytes: a smaller download and
  web build.
- **Faster.** Less time to decode, or less GPU memory.
- **Better looking.** For example, crisp at a large screen size.

Starting points to check on the day, from memory and not verified:

- **Learned image codecs.** One family overfits a tiny neural decoder to
  each image, and its decoders are small enough to run in a game.
  Standards work on learned image coding also exists.
- **JPEG XL.** It is often far smaller than PNG for the same pixels,
  lossless included. A pure-Rust decoder exists. Decoding it is
  2203's, in the engine behind a feature, so here it is the baseline,
  and the separate repository holds only what 2203 doesn't ship
  (encoding JPEG XL at bake, say). **From 2203 (done):** measure its
  JPEG XL `Format`, `image::JpegXl` behind the feature `jpeg-xl`
  (`jxl-oxide` 0.12.6). `docs/formats.md`, *Formats behind a feature*,
  has what it adds to a web build (1,629 KiB) and why a lossy picture
  could round a pixel apart between machines.
- **GPU texture compression and "supercompressed" textures.** These
  reduce memory, not only file size.
- **Upscaling.** Neural upscalers for painted art. For pixel art, the
  known rule-based scalers: several popular ones are GPL or LGPL and
  denied, though some algorithms can be written fresh.

**Hard rule.** The research uses only our own and CC0 images. **Never
bought art.** At least one bought pack's terms forbid use with
generative-AI tools (the game's `THIRD_PARTY_ASSETS.md`, Shironejiya),
and bought files never leave the private repository (game ADR-0040).

## Nick input

**Decision**, at the end: whether to start the separate repository, and
its name (the `ask-nick` skill, in plain words with the numbers).

## Scope

**In:**
1. **A test set.** About 30 images in four groups:
   - pixel-art sprites and tiles;
   - painted backdrops;
   - portraits;
   - UI.

   All are ours or CC0, credited in `docs/research/images/README.md`.
2. **Candidates.** For each one, check its license from its source, and
   check that it can decode in our web build and on Windows with the GNU
   toolchain. Then measure:
   - size against PNG (and against JPEG for photos);
   - decode time, native and web;
   - quality (PSNR/SSIM, plus "identical" for lossless);
   - determinism across machines;
   - code and model size.
3. **Upscaling.** Pictures before and after (our art only), with decode
   cost and license.
4. **A report.** `docs/research/better-images.md` holds the tables, a
   recommendation, the risks, and, if the answer is go, a plan for the
   separate repository: the `Format` plugin, the bake step, and its
   tickets.
5. **Ask Nick.** Go or no-go, and the repository's name.

**Out (do not do):**
- building the plugin;
- creating the repository before Nick says go;
- any bought art.

## Implementation steps

1. Build the test set and its credits.
2. Write measurement scripts in `xtask` (not shipped). Run them.
3. Write the report. Ask Nick. Record his answer in `docs/decisions.md`.
4. If go, write the tickets.

## Acceptance criteria

- [x] The report has a source for each license and the measured tables.
- [x] No bought art was used. List the images used.
- [x] Nick's answer is recorded. If go, the tickets exist.

## Tests required

None (research). Measurement scripts are kept in `xtask` with a smoke
test.

## Completion notes

**The answer: no.** Machine learning made nothing better on a test set
of 30 pictures (5 of the engine's own, 25 CC0, no bought art), measured
on Nick's laptop on 2026-12-02 at engine revision `c04c0464`:

- the learned codec (Cool-chic 5.0.1, decoded by zencoolchic) was, at
  equal SSIMULACRA 2, between half and about 1.2 times JPEG XL's bytes on
  five paintings and portraits, and takes about 3.4 s and 0.5 GB to
  decode a 1920 × 1080 picture in wasm32;
- the neural upscalers (Real-ESRGAN, Real-CUGAN) scored below a plain
  Lanczos filter on all 15 paintings and portraits, and break pixel art's
  palette;
- GPU block formats save GPU memory, not download, and miniquad can't
  upload them;
- the ordinary win: lossless WebP is 82 % of the optimized PNG with the
  same pixels, and a lossy painting or portrait 12 to 18 %.

Nick, asked whether to start the separate repository and its name:
"sounds like the experiment was a failure so I say we record it as such
and put the stuff in the research repo and only record the result here
and what versions we tried" (`docs/decisions.md`, 2026-12-02).

What was done:

- **The result and the versions tried** are
  `docs/research/2901-better-images.md`; the decision is in
  `docs/decisions.md`. `docs/formats.md` says what the measurement found
  of lossy JPEG XL across machines (every lossy picture differed by one
  level natively and in wasm32).
- **Everything else is in the research repository**,
  [`shuyi-engine-research`](https://github.com/ibasho-corp/shuyi-engine-research)'s
  `2901/` (ibasho-corp/shuyi-engine-research#2): the full report
  (`report.md`, the tables, each candidate, the licences with a source
  each, the risks), the test set and its credits (`test-set.md`, every
  picture listed with its source, author, licence and SHA-256), the
  measuring tool (`tool/`), the raw results, the learned codec's and the
  upscalers' scripts, the before-and-after figures (the engine's own art
  only) and the agents' sourced notes.
- **Downloads**, approved by Nick in the session: the 25 CC0 files
  (about 57 MB), the crates of the encode helper, MSYS2's `libavif` and
  `ktx-software`, PyTorch with CUDA and the Cool-chic and upscaler
  weights, all outside the repository.
- **Agents:** five researched (learned codecs, JPEG XL and the other
  formats, GPU textures, upscaling, the test set); two of them then ran
  Cool-chic and the upscalers on the GPU; two reviewed the reports.

Deviations:

- **The scripts are not kept in `xtask`.** They were written there first
  (`cargo xtask images set | measure | score`, with a decode probe built
  natively and for wasm32-wasip1), then moved to the research
  repository's `2901/tool/` on Nick's answer, as a package of its own that
  pins the engine by git revision. Its smoke tests (6) are there, so this
  repository gains no measuring code and no test for it.
- **The report's name** is `docs/research/2901-better-images.md`, the
  folder's `NNNN-` convention, not `better-images.md`; it holds the result
  and the versions only, as Nick asked, and links the full report.
- **The test set's credits** are the research repository's
  `2901/test-set.md`, not `docs/research/images/README.md`. No picture is
  committed in either repository: the CC0 files are fetched and checked
  by SHA-256, because the engine is cloned by every game that pins it.
- **"Decode in our web build" was measured in wasm32-wasip1 under
  wasmtime 50**, the web build's decoders without a browser; and on
  Windows with the GNU toolchain, natively.
- **The learned codec ran on 5 pictures** at 2,000 or 5,000 fitting steps
  (its default is 10,000), to fit the session; the report says it
  understates Cool-chic's bytes, not its decode time or memory, which
  decide the answer.

Follow-ups: 3808, 3809, 3810

- 3808 (a picture in a format the game registers is drawn): found while
  checking what a picture plugin would need; a game's own picture format
  hits it today.
- 3809 (a lossy JPEG XL decode's fixed native cost of about 50 ms).
- 3810 (the bake shrinks pictures with the same pixels): Claude's
  recommendation, recorded in the decision for Nick to veto.

Nick input: decision, recorded in `docs/decisions.md` (2026-12-02).
Skills: none, `docs/formats.md` gained one measured fact about lossy JPEG XL across machines; no format, rule or field a game uses changed.
Book: none, the same: nothing a game does changes, and the book doesn't teach lossy JPEG XL's pixels across machines.
No break: no public item, format or golden value changed.
