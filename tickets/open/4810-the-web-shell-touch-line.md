---
id: "4810"
title: "The web page tells a device with touch and no keyboard that the game wants a keyboard or a controller"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4810 — The web page tells a touch device that the game wants a keyboard or a controller

## Context

Split off 3052 (the web shell) at its size valve: it shares nothing with
the loader. 3052 built the page's panel, `crates/cli/web/shell.js` and
`data-shuyi` on `<html>` (`crates/cli/web/README.md`, *Loading and
errors*).

## Nick input

None.

## Scope

**In:**
- When the page loads on a device whose `navigator.maxTouchPoints > 0`
  and `matchMedia("(pointer: coarse)")` matches, and no gamepad has
  connected, the shell shows a line above the canvas: "This game is
  played with a keyboard or a controller." While it shows, `<html>` has
  `data-shuyi-controls="shown"`, an attribute of its own: `data-shuyi`
  keeps its four states. The game still starts (a tablet with a keyboard
  plays). A connected pad or a key press hides the line. The line names
  no key.
- The words and the logic in `shell.js`, the markup and CSS in
  `index.html`, and the README's *Loading and errors*.
- **Either order with 2407:** if 2407 is done, its web-touch target
  never shows the line; if not, nothing to do (2407 suppresses it when it
  lands).

**Out (do not do):**
- on-screen controls, and anything else of phones' browsers (2407).

## Implementation steps

1. Read `crates/cli/web/shell.js`, `index.html` and the README.
2. Add the line, its checks and its hiding.
3. Add the case to `tools/web-check/check.py errors`.

## Acceptance criteria

- [ ] Headless Chromium with touch emulation (`hasTouch: true`, coarse
      pointer) shows the line, with `data-shuyi-controls="shown"` and
      `data-shuyi="running"` both set.
- [ ] A synthetic key press hides it and leaves `running`.
- [ ] A desktop page never shows it.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Browser: the two checks above, in `check.py errors`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
