---
id: "3831"
title: "Validate what a pack holds: a baked FontAtlasDef with columns 0 decodes, then panics on use, and a path like ../x opens"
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

# 3831 — Validate what a pack holds

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`Packed::decode` (`crates/assets/src/pack.rs:1398-1422`) runs
`postcard::take_from_bytes::<K>` and returns the value. None of the
checks the text reader runs on that kind run again. A kind's invariants
therefore hold on the text path only.

**The counterexample:** a pack holding a postcard-encoded `FontAtlasDef`
with `columns: 0`. `Pack::open` and `Packed::decode` accept it, and the
first `cell_rect` (`crates/assets/src/font.rs:245-250`, `index %
self.columns`) panics with a division by zero. Its doc says columns is
non-zero because "a validated atlas guarantees it"; a baked value skips
that validation. The finder reproduced the panic through `Pack::open`
and `Packed::decode`.

**The paths too** (3843, merged here). `check_path`
(`crates/assets/src/bundle.rs:336`) refuses an empty path, a backslash,
an absolute path, a `..` part and an empty or `.` part, but only
`Layer::owned` and `Layer::replace` call it. A pack's `check_listing`
(`crates/assets/src/pack.rs`) checks the index's order and sizes, not its
paths. So by the code (not run), a pack that lists `../x` or `a//b` opens,
and its layer serves a path `Layer::owned` would refuse.

Pack checksums are FNV, not a MAC, so a modded pack reaches this. 2147
(mods) will load packs from outside the game, which makes this
reachable by players.

## Nick input

None.

## Scope

**In:**
- A per-kind check run by `Packed::decode`: a new default method on
  `AssetKind`, `fn check_baked(&self) -> Result<(), String>` returning
  `Ok(())` (additive: a default method), overridden with the reader's
  own checks. A failure becomes a `ContentError` saying to bake again.
- Overrides for `FontAtlasDef`, `Atlas` (pages and skylines within the
  side, rects within their page), `ImageInfo` (`MAX_SIDE`), `KeymapDef`,
  `PaletteDef`, `AudioManifest`, `ProportionalFont` and `AnimationSet`
  (about 8 kinds), each calling the function its text reader already
  calls.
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
- Kinds whose text reader checks nothing.

## Implementation steps

1. In the `AssetKind` trait (`crates/assets/src/`), add `fn
   check_baked(&self) -> Result<(), String> { Ok(()) }` with a doc that
   says it repeats the text reader's checks.
2. In `Packed::decode`, call it on `Ok((asset, []))`; map `Err(why)` to
   a `ContentError`: "its baked {kind} is invalid ({why}): bake it again
   with `shuyi bake`".
3. Override it for each kind listed in Scope, reusing the reader's own
   check function (factor one out where the check is inline).
4. In `crates/assets/src/fuzz.rs`'s `pack`, use each decoded asset:
   `glyph_rect` or `cell_rect` of every glyph, `Atlas::insert` of a 1×1
   image, pixel reads at an image's corners.
5. Add the `FontAtlasDef` pack as a kept input under
   `crates/assets/tests/fuzz-regressions/pack/`.
6. Call `check_path` in `check_listing`, with `PackError::BadPath` and its
   `Display`.

## Acceptance criteria

- [ ] Six packs, one per bad path (`""`, `a\b`, `/a`, `C:/a`, `../a`,
      `a//b`), each fail to open with `PackError::BadPath` naming the
      path (unit test).
- [ ] The `columns: 0` pack opens and its `FontAtlasDef` load fails with
      the bake-again error, no panic (fixed test and kept fuzz input).
- [ ] One unit test per overriding kind: a postcard-crafted invalid
      value is refused by `Packed::decode`.
- [ ] `fuzz::pack` uses every decoded value, and the kept inputs replay
      in `cargo test` (the guard, `AGENTS.md` rule 14).
- [ ] The completion notes have a `Behaviour:` line for each (a baked
      asset that breaks its kind's rule is refused, and so is a pack with
      a bad path) and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: one crafted invalid value per kind; the six bad-path packs.
- Fuzz: the kept `FontAtlasDef` pack; `fuzz::pack` using decoded values.

## Completion notes

*(Filled in by the session that completes the ticket.)*
