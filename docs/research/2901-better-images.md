# Better images with machine learning: the experiment failed

Research for ticket 2901, measured **2026-12-02** at engine revision
`c04c0464`. Nick asked, on 2026-10-14, whether "AI black magic" could make
a game's PNG and JPEG pictures better, to ship as a separate repository
with a loader plugin ([decisions](../decisions.md#formats-as-plugins),
[ADR-0007](../adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)
§6). It couldn't, and Nick recorded the experiment as a failure
([decision of 2026-12-02](../decisions.md#2026-12-02-better-images-with-machine-learning-failed-no-separate-repository)).
This page keeps the result and the versions tried. The full report, the
measuring tool, the test set, the tables, the figures and the sourced
notes are in the research repository's
[`2901/`](https://github.com/ibasho-corp/shuyi-engine-research/tree/main/2901)
([its report](https://github.com/ibasho-corp/shuyi-engine-research/blob/main/2901/report.md)).

## The result

On 30 pictures (pixel art, painted backdrops, portraits and UI; 5 of the
engine's own and 25 CC0, no bought art), against PNG optimized by
oxipng:

- **Learned compression didn't win.** Cool-chic, the one learned codec a
  game could ship, was at equal looks (SSIMULACRA 2) between half and
  about 1.2 times JPEG XL's bytes on five paintings and portraits. Its
  Rust decoder takes about 3.4 s and 0.5 GB for a 1920 × 1080 picture in
  wasm32 (about 1 s natively), against 0.24 to 0.49 s for lossy JPEG XL
  and 0.02 s for PNG in wasm32, and baking costs 3.5 to 8 GPU-minutes a
  megapixel. It has no transparency
  and no lossless mode. Its decoder is small (138 KiB of wasm) and gave
  the same pixels natively and in wasm32.
- **Neural upscaling didn't win.** Real-ESRGAN and Real-CUGAN scored below
  a plain Lanczos filter on SSIMULACRA 2 on all 15 paintings and
  portraits: they repaint them in an anime style. On pixel art they add
  thousands of colours. The engine already scales pixel art by whole
  numbers, sampled nearest.
- **GPU block formats** hold a quarter of RGBA's GPU memory (BC7, Basis
  UASTC) but make a bigger download than a lossy file, are worst on
  pixel art, and miniquad can't upload them.
- **What worked is ordinary.** Lossless WebP (libwebp) kept every pixel
  in 82 % of the optimized PNG's bytes, and the optimized PNG is 82 % of
  what a plain encoder writes. Lossless JPEG XL beat the PNG on
  paintings, portraits and UI (72–85 %), lost on pixel art (117 %), and
  decodes 17 to 59 times slower than PNG. A lossy WebP, JPEG or JPEG XL
  painting or portrait is 12 to 18 % of its PNG at high quality.
- **Two things about the engine's JPEG XL decoder** (jxl-oxide 0.12.6):
  every lossy picture decoded to different pixels natively (x64) and in
  wasm32, 0.007 % of them by at most one level; and a lossy decode costs
  about 50 ms more a picture natively than in wasm32 (ticket 3809).

## What was tried, and the versions

| Candidate | Version, as run | Verdict |
| --- | --- | --- |
| PNG, optimized | oxipng 10.2.1, `max_compression` (the baseline) | the reference |
| PNG, plain | `png` 0.18.1, high compression | 16–115 % bigger than optimized |
| QOI | `qoi` 0.4.1 | fastest to decode, 1.4 times the PNG |
| WebP lossless | libwebp 1.6.0 `cwebp -lossless -z 9 -exact`; `image-webp` 0.2.4's encoder (decoded by 0.2.5) | libwebp the best lossless; the Rust encoder far behind |
| WebP lossy | libwebp 1.6.0 `cwebp -q 90 -m 6` | 13 to 16 % of the PNG |
| JPEG | libjpeg-turbo 3.2.0 `cjpeg -quality 90 -optimize` | a sixth of the PNG, opaque only |
| JPEG XL | libjxl 0.12.0 `cjxl` (`-d 0` at efforts 7 and 9, `-d 1`, `-d 2`, effort 7); jixel 0.5.14 (lossless, distance 1); zune-jpegxl 0.5.3 (fast lossless) | lossy: a little better than WebP and AVIF; lossless: only on paintings |
| AVIF (a reference) | libavif 1.4.2 with aom 3.15.1, `avifenc -q 80 -s 6` | close to JPEG XL |
| BC1, BC7 | block_compression 0.11.0 (BC7 `slow`) | less GPU memory, bigger files |
| Basis Universal (ETC1S, UASTC with Zstandard) | KTX-Software 4.4.2 `ktx create` | the same |
| Cool-chic (learned) | 5.0.1 (`8c01639f`), `hop` decoder, λ 1e-4 to 2.5e-3, 2,000 or 5,000 steps; decoded by zencoolchic at `6df2675e` | failed: see above |
| Other learned codecs | C3, COIN++, JPEG AI, CompressAI's, ELIC, MLIC++, TCM, HiFiC (read, not run) | no Windows GPU path, shared models of megabytes, licences that grant no patents, or no same-pixel decoding |
| Neural upscalers | Real-ESRGAN `x4plus_anime_6B` and `animevideov3`, Real-CUGAN `up2x-latest-no-denoise`, through spandrel 0.4.2 | failed: see above |
| Pixel-art scalers | nearest, EPX/Scale2x, Scale3x (written fresh), MMPX (its MIT code) | keep the palette; no model needed |
| The decoders timed | the engine's at `c04c0464` (jxl-oxide 0.12.6, zune-jpeg 0.5.15, `png` 0.18.1, `qoi` 0.4.1), but `image-webp` 0.2.5, natively and in wasm32-wasip1 under wasmtime (not a browser) | |
| The tools | Rust 1.100.0 (`x86_64-pc-windows-gnu`), wasmtime 50.0.0, Python 3.14.6, PyTorch 2.15.0+cu132 on an RTX 5090 Laptop GPU, `ssimulacra2` 0.5.1 | |

## What the engine took from it

- **3808:** a picture in a format a game registers is drawn
  (`shuyi-app` and `frame-png` decode with `Formats::standard()` only, so a
  plugin's picture format, the plan's first need, is never drawn).
- **3809:** a lossy JPEG XL decode's fixed native cost.
- **3810:** the bake shrinks a game's pictures with the same pixels
  (optimized PNG, lossless WebP), the ordinary win this research found.
- [`formats.md`](../formats.md), *Formats behind a feature*, says what
  the measurement found about lossy JPEG XL across machines.
