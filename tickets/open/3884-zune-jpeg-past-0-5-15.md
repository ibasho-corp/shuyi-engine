---
id: "3884"
title: "zune-jpeg moves past 0.5.15, whose newer versions decode a JPEG to other pixels"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3884 — zune-jpeg past 0.5.15: a JPEG decodes to other pixels

## Context

- `shuyi-assets`' `jpeg` feature decodes with `zune-jpeg`, and
  `crates/assets/tests/golden/formats.ron` pins the fixture's pixels
  (ADR-0007 §5).
- Dependabot's PR 1137 moved it from 0.5.15 to 0.5.17, and the row
  `image pixels: jpeg` moved from `a694ca73928da4f2` to
  `4c43e46421c87b75` (CI's `determinism` job; the other rows held).
- It looks meant, not a bug: between the two versions the scalar inverse
  DCT takes constants of 13 bits instead of 12, the colour conversion
  16-bit ones, and upsampling in two directions rounds once at the end.
  `the_lossy_fixtures_decode_as_the_reference_decoders_do` still passed
  on 0.5.17 in that run.
- A changed value in an engine crate's golden table is a break (ADR-0254
  §6) and needs a ticket's `Breaking:` line (ADR-0038 §6), which a
  Dependabot PR can't have. So PR 1137 holds zune-jpeg at **0.5.15**, and
  `.github/dependabot.yml` ignores `> 0.5.15, < 0.6`.
- 0.5.18 and 0.5.19 came out on 2026-12-23 and are unread.

## Nick input

None.

## Scope

**In:**
- `zune-jpeg` at the newest 0.5 in the root's lock and `fuzz/`'s, and its
  `ignore` entry in `.github/dependabot.yml` removed.
- The golden row blessed, with its `Breaking:` line and migration block.
- `docs/formats.md`'s row for `jpeg`, and the test's bound against
  libjpeg-turbo tightened to what the new version gives.

**Out (do not do):**
- Its `x86` and `neon` features, or its new `arith` one.
- The other decoders.

## Implementation steps

1. Read the diff of `zune-jpeg` from 0.5.15 to the version taken: it
   published no changelog. Check its license and that it still builds
   without `std`.
2. `cargo xtask update-locks -p zune-jpeg --precise <version>
   --allow-others` (`zune-core` may move with it).
3. In `crates/assets/src/format/codec_tests.rs`, measure how far the
   fixture is from `jpeg-by-libjpeg.png` before and after. If the new
   version is farther, stop and say so here; if nearer, tighten the 4.
4. `cargo xtask golden --bless`; only `image pixels: jpeg` moves.
5. Run the fuzz target of the formats' registry on JPEG as
   `docs/formats.md`'s *Fuzzing* says: the decoder's error recovery was
   rewritten.

## Acceptance criteria

- [ ] Both locks hold one `zune-jpeg` newer than 0.5.15, and `.github/dependabot.yml` has no `ignore` for it.
- [ ] Only `image pixels: jpeg` moved in `formats.ron`, natively and on wasm32 (CI's `determinism` job).
- [ ] The completion notes give the distance from libjpeg-turbo before and after, and a `Breaking:` line naming the row with its `migration` block.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- `the_lossy_fixtures_decode_as_the_reference_decoders_do` with the
  tighter bound, and the golden table.

## Completion notes

*(Filled in by the session that completes the ticket.)*
