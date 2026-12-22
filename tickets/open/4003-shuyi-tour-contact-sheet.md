---
id: "4003"
title: "`shuyi tour`: every screen and each verify scenario's last frame on one contact sheet, with look lints for blank, off-frame, cut and low-contrast frames"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2556", "3479"]
nick_input: none
completed:
---

# 4003 — shuyi tour

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Polish is judged by looking. `frame_png` and sheets (2514) exist, and
`shuyi monkey` (3479) walks every screen, but nothing puts every
screen in one picture an agent can read, and nothing flags a blank,
single-colour, cut-off or low-contrast frame. The studio skill (4004)
and the overnight eval's judge (4005) both read the sheet.

It builds on 3479's walk rather than adding a third walker, and shares
2353's cut-text check where 2353 is done (either order).

## Nick input

`None.`

## Scope

**In:**
- `shuyi tour [--out <dir>]` and an MCP `tour` tool returning the sheet
  as an image: each declared screen (3479's walk) and the last frame of
  each `play.ron` scenario, in one PNG with a JSON index.
- Lints with problem codes: a blank or single-colour frame, a sprite
  wholly off the frame, cut text (2353's check, either order), and text
  contrast under 4.5 to 1: the ratio of the relative luminances of the
  text's colour and the colour behind it, (L1 + 0.05) / (L2 + 0.05),
  computed in integers from the palette's colours (4103's looks meet
  the same bound).

**Out (do not do):**
- A vision model inside the engine. Video capture.

**Estimated size:** about 900 lines (code 400, tests 300, docs 200).

## Implementation steps

1. Add `crates/cli/src/contract/tour.rs` over 2556's scripted frame-png and 3479's walk.
2. Add the lints and their problem codes.
3. Test on examples/hello-grid with a planted blank screen.

## Acceptance criteria

- [ ] The planted blank screen is reported with its code.
- [ ] The index names the screen, scenario and frame of each tile.
- [ ] The MCP tool's image stays within the MCP answer limits.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Contract tests; a golden sheet of hello-grid.

## Completion notes

*(Filled in by the session that completes the ticket.)*
