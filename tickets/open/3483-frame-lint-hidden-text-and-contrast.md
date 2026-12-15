---
id: "3483"
title: "Frame lint: text hidden under a picture, pictures cut by the frame's edge, and text too faint on its background, found on any frame and on every screen 2353's walk reaches"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3483 — Frame lint

## Context

VibeGame runs a vision model (`vibegame vlm`) to check collider
positions, sprite scale, anchors and UI placement. A vision model in
CI costs money, and Nick ruled on 2026-11-28 that the engine runs no
service and pays for no runs on its users' behalf (`docs/decisions.md`). Much of what it
catches is deterministic in Shuyi, because the frame is data
(`GlyphBuffer`: cells with `fg`/`bg`, `items()` with `clip`, `dest`
and `layer`; `pixel_bounds()`). No check reads it for layout faults
today:
- 2353 (open) finds cut text and text not from a key, by the
  pseudo-language;
- `check --target` checks fit and text height per target.

## Nick input

None.

## Scope

**In:**
- `shuyi_ui::frame::lint` (`crates/ui/src/frame/lint.rs`):
  `lint(buffer: &GlyphBuffer) -> Vec<FrameProblem>`:
  - `Hidden { x, y, text }`: a run of non-space glyphs under an
    `Layer::Over` sprite or overlay of opacity 255.
  - `Cut { item, by_edge }`: a sprite whose `dest` passes the frame's
    `pixel_bounds()` while its `clip` was cut by it. A panel's own clip
    is not reported.
  - `Faint { x, y, text, ratio }`: text whose `fg`/`bg` contrast ratio
    is below 3:1 (WCAG's large-text floor). It is computed in integers
    from a 256-entry table of linear values, the same on every target.
    A see-through cell's background is the first item or backdrop
    under it, else the frame's clear colour.
- `run` and MCP `step` answer `frame_problems` when asked (`lint: true`,
  `--lint`). `frame-png --lint` prints them.
- **Either order with 2353:** if 2353 is done, `walk_text` also runs
  `lint` at each stop, and `TextProblem` gains a `Frame(FrameProblem)`
  case; if not, 2353 adds it when it lands.
- **From 3475 (done):** a `play.ron` scenario's expectations are
  `shuyi_cli::expect::Expect` (`crates/cli/src/expect.rs`), judged by
  `verify` on the `run` answer: add `NoFrameProblems` there, so a
  scenario may `expect: [NoFrameProblems]`.
- `skills/shuyi-screen` and `skills/shuyi-test`, and the book.

**Out (do not do):**
- A vision model (Q2).
- Colour-blind simulation (parked accessibility, 2322 family).

## Implementation steps

1. Read `glyph_buffer.rs` (`Item`, `Layer`, `pixel_bounds`, `Cell`),
   `snapshot.rs` (how see-through cells are shown).
2. Write `lint.rs` with tests on hand-built buffers.
3. Add `--lint` to `run`, `step` and `frame-png`; schemas.

## Acceptance criteria

- [ ] A label under an opaque over-sprite is `Hidden`; at opacity 128
      it is not.
- [ ] Grey `#777777` on `#666666` is `Faint` (ratio about 1.2), and
      white on black is not.
- [ ] Hello, Grid's screens give no problems.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each problem kind; the contrast table against known pairs.
- Integration: `run --lint` on Hello, Grid.

## Completion notes
