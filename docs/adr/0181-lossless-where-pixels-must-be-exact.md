# ADR-0181: Lossless where pixels must be exact

- **Status:** Accepted
- **Date:** 2026-11-29
- **Related tickets:** 2297 (this rule), 2203 (the JPEG XL format), 2285
  (JPEG XL past 4 GiB)
- **Amends:**
  [ADR-0007](0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)
  §5 (a lossy float decoder proves it is deterministic with a fixture; a
  lossy decoder that picks its SIMD as it runs: lossless where pixels must
  be exact)
- **Governs:** `crates/assets/src/image/codecs.rs`,
  `crates/assets/src/image.rs`, `skills/shuyi-import-art/SKILL.md`

## Context

ADR-0007 §5 asks a lossy decoder that uses floats to prove that the same
bytes give the same pixels on every platform, with a fixture whose
decoded pixels are checked in. The JPEG XL format (2203) decodes with
`jxl-oxide`, whose `jxl-render` 0.12.4 has no SIMD feature to leave off:
it picks AVX2 with FMA, SSE4.1 or NEON as it runs
(`is_x86_feature_detected!` and `is_aarch64_feature_detected!` in its
`src/vardct/` and `src/filter/impls/`). The lossy fixture
(`picture.jxl`, `cjxl -d 1.0`) is pinned in `tests/golden/formats.ron`
and decodes alike on x64 Linux and Windows, ARM64 macOS and wasm32.

That proves the decoder on that fixture on those machines. A float path
that rounds differently on a CPU the fixture never ran on, or on other
pixels of another picture, can still put one channel one apart. Adding
lossy fixtures proves no more than one does. The JPEG, WebP and QOI
decoders work in integers, and a modular lossless JPEG XL of an sRGB
source is exact everywhere. A JPEG transcoded losslessly to JPEG XL is not: its frame is
VarDCT, and decodes through the same float kernels as a lossy one.

## Decision

1. A fixture of a lossy decoder that picks its SIMD as it runs proves
   the decoder on its fixture, not on every picture. ADR-0007 §5's
   fixture is still required; it is not read as a promise for every
   file.
2. **A picture whose pixels must be exact is lossless.** A picture
   whose pixels a game's rules read (a map or a mask drawn as a
   picture, a collision shape), or that a capture or a golden test
   compares across machines, is a modular lossless JPEG XL (`cjxl -d 0`
   from an sRGB PNG), a PNG or a QOI; never a JPEG transcoded to JPEG
   XL. The engine asks `jxl-oxide` for sRGB, so a JPEG XL whose colour
   is encoded otherwise (a PNG with a gamma of 1.0, say) is converted in
   floats as it renders, and is no more exact than a lossy one.
3. A lossy or transcoded JPEG XL is fine for what is only looked at: a
   backdrop, a portrait, a photo.
4. The rule is written where a game reads it: `docs/formats.md`'s *The
   same pixels everywhere* and the skill pack's `shuyi-import-art`.

## Consequences

- A game knows which pictures may be lossy, without a check in the
  engine. A lossy JPEG XL that a rule reads is the game's mistake, and
  only shows on another CPU.
- No more lossy fixtures are needed for JPEG XL.
- A future lossy decoder that picks SIMD as it runs comes under the same
  rule.

## Alternatives considered

- **More lossy JPEG XL fixtures**: each proves itself, not the next
  picture, for a decoder that picks its SIMD as it runs.
- **Forcing `jxl-oxide`'s scalar path**: it has no feature or switch for
  it, and a local patch of a `jxl-*` crate applies only to this
  workspace (ticket 2285), not to a game's build.
- **Refusing lossy JPEG XL**: it is the format's main use, and is fine
  for pictures only looked at.
