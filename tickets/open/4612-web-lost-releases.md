---
id: "4612"
title: "On the web, a mouse button let go outside the page and a key let go while Cmd is down are let go in the game"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4612 — On the web, no release is lost

## Context

Found by the audit of 2026-12-22, by reading the code. Neither fault was
tried in a browser.

macroquad keeps a button in `mouse_down`, and a key in `keys_down`, for
as long as no release event comes; only a focus loss clears them
otherwise. On the web two kinds of release never come.

**1. A mouse button let go outside the page.** The vendored bundle
(`crates/cli/web/mq_js_bundle.js`) hears the left, right and middle
buttons with `canvas.onmousedown` and `canvas.onmouseup`, and the place
with `canvas.onmousemove`: the canvas alone, no pointer capture, no look
at `event.buttons`. A player presses inside the game, moves out of the
window or out of itch.io's frame, lets go and comes back. The browser
sends that `mouseup` to the document, not to the canvas, so the game never
hears it. `PointerFrame::buttons` (`crates/app/src/pointer.rs:473`) lets a
press go only when the button isn't down, so the press stays held. Today a
held press repeats over the hit area it began on, and an action bound to
`MouseRight` or `MouseMiddle` keeps going, up to the next click or focus
loss. The drags of 3233 and the scroll thumb of 4135 would follow a mouse
with no button down, and stop at the frame's edge.

2419 (done) knew this for the back and forward buttons: `mouse.js` hears
their release on the window, as it "counts wherever it happens". The three
main buttons never got it: the fix covered two buttons of five.

**2. A key let go while Cmd is down, on a Mac.** Browsers on macOS send no
`keyup` for a key let go while Cmd is held (known behaviour of long
standing, from general knowledge). Holding Right, the player presses Cmd
for a screenshot and lets go of both. Only Cmd's release comes, and the
character walks on until Right is pressed again.

**A smaller thing in the same place.** ADR-0213 made Alt a key a game may
bind, but neither the bundle nor `index.html` cancels a lone Alt. In a
browser on Windows, tapping it can move the focus to the browser's menu.

## Nick input

None.

## Scope

**In:**
- **`crates/cli/web/mouse.js`**, in `listen()`:
  - on the canvas's `pointerdown` of a mouse (`pointerType === "mouse"`),
    `canvas.setPointerCapture(e.pointerId)` in a `try`. The mouse's moves
    and its release then come to the canvas wherever the mouse is;
  - a backstop: the window's `mouseup` with button 0, 1 or 2, whose target
    isn't the canvas, calls `canvas.onmouseup(e)` if there is one. The
    target test keeps one release from reaching the bundle twice.
- **The key rule**, in an engine script of its own (`keys.js`, registered
  as `mouse.js` is): it keeps the `code` of each key whose `keydown`
  reached the canvas and whose `keyup` hasn't come. On the `keyup` of
  `MetaLeft`, `MetaRight`, `OSLeft` or `OSRight` it calls `canvas.onkeyup`
  once for each code kept, except Shift, Ctrl, Alt and Meta, whose
  releases do come. A key truly still held goes down again with its next
  repeat.
- **A lone Alt** on the canvas gets `preventDefault()`, on its press and
  its release.
- **Either order with 2435** (the web's key codes): if 2435 is done, put
  the key rule and the Alt rule in the script it added; if not, add
  `keys.js` with these two, and 2435 puts its key codes in it.
- The `shuyi-input` skill says of a web build: Ctrl is a poor key to bind,
  as the browser keeps Ctrl with W and opens its own dialogs for Ctrl with
  S, P, D or F.
- `crates/app/WORKAROUNDS.md` gets a row for each of the two workarounds,
  and `crates/cli/web/README.md` says what each script does.

**Out (do not do):**
- Cancelling Ctrl or Cmd with S, P, D, F and the like: a page would take
  Find and Print from players of games that bind no modifier.
- Changing the vendored bundle.
- Touches: a browser captures a finger's pointer itself.
- Drags themselves (3233) and the scroll bar (4135).

## Implementation steps

1. Reproduce fault 1 before the fix, with Playwright's real mouse in
   `tools/web-check/check.py`'s `frame` mode: press inside the iframe, move
   onto the host page, let go, and read the game's held state. Write the
   result in the notes. If the browser already sends the release to the
   canvas, say so, and keep only the capture.
2. `mouse.js`: the capture and the backstop. The plugin's functions don't
   change, so its version stays.
3. The key script, its row in `SHELL` and `SHELL_NOTICES`
   (`crates/cli/src/web.rs`), and its `<script>` in `index.html` after the
   bundle.
4. The tests below, the skill, `WORKAROUNDS.md` and the README.
5. The Mac's fault can't be produced by Playwright's own key events. Test
   the rule with dispatched events, and say in the notes whether a person
   tried it on a Mac.

## Acceptance criteria

- [ ] **Guard:** `check.py frame` presses the left button in the framed
      game, lets go on the host page, and the canvas's release count is 1.
      A copy of the page without the new listeners fails it.
- [ ] A move outside the frame while the button is held reaches the
      canvas (same check).
- [ ] js-tests: with a stub `canvas.onmouseup` that counts, for each of
      buttons 0, 1 and 2, a `mouseup` on `document.body` after a press on
      the canvas gives one call, and one on the canvas gives one call, not
      two.
- [ ] **Guard**, js-tests with a stub `canvas.onkeyup`: ArrowRight down,
      Meta down, Meta up gives one release of ArrowRight. With Shift held
      too, Shift isn't let go. A key let go before Meta gets no second
      release.
- [ ] js-tests: a lone Alt is `defaultPrevented`; Ctrl+V, Ctrl+S and
      Ctrl+R are not.
- [ ] `git diff` on `crates/cli/web/mq_js_bundle.js` is empty.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Browser: `tools/web-check/js-tests/index.html`'s new cases and the
  `frame` mode's press and release across the frame's edge. The existing
  case *other buttons, and a press off the canvas, are not read* stays.
- Unit (`crates/cli/src/web.rs`): the new script is in the shell, its
  notices and the page.

## Completion notes

*(Filled in by the session that completes the ticket.)*
