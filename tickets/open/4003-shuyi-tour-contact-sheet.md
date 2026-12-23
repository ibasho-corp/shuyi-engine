---
id: "4003"
title: "`shuyi tour`: every screen and each verify scenario's last frame on one contact sheet, with the frame lint's findings and lints for a blank frame and a sprite off the frame"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2556", "4073", "3483"]
nick_input: none
completed:
---

# 4003 — shuyi tour

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Polish is judged by looking. `frame_png` and sheets (2514) exist, and
`check` draws every screen a game lists (4073), but nothing puts every
screen in one picture an agent can read, and nothing flags a blank,
single-colour, cut-off or low-contrast frame. The skill for
unattended runs (4004) and the vision judge of the eval (4257) both read
the sheet.

It builds on 4073's draw of `BasicGame::every_screen` rather than adding
a walker (3479's walk is random and promises no screen), and on 3483's
`frame::lint` for what it already finds (faint or hidden text, and an
interface picture or a line of text cut by the frame's edge; it leaves
the map's own edge tiles and units alone) rather than a second formula.
Text that a translation makes too long is found by 2353's walk in a
made-up language, which a tour in the game's own language can't replace.

Amended 2026-12-22 (audit): the screens come from 4073's draw, not from
3479's random walk.

## Nick input

`None.`

## Scope

**In:**
- `shuyi tour [--out <dir>]` and an MCP `tour` tool returning the sheet
  as an image: each declared screen (4073's draw) and the last frame of
  each `play.ron` scenario, in one PNG with a JSON index.
- Each frame's `frame::lint` findings (3483), with their codes, beside
  its tile in the index.
- Two lints of its own, with problem codes: a blank or single-colour
  frame, and a sprite wholly off the frame. Put them in `frame::lint` if
  they fit there, so `run` and `verify` find them too.
- **Either order with 4060:** if 4060 is done, the tour asks for its
  three look warnings too (`look`) and puts them beside each frame's
  tile; if not, nothing to do (4060 adds them to the tour when it lands).

**Out (do not do):**
- A vision model inside the engine. Video capture.
- Cut text (2353), and a contrast rule of its own (3483's holds).

**Estimated size:** about 900 lines (code 400, tests 300, docs 200).

## Implementation steps

1. Add `crates/cli/src/contract/tour.rs` over 2556's scripted frame-png and 4073's draw.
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
