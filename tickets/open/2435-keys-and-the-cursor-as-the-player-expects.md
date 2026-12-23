---
id: "2435"
title: "Alt+Enter and F11 only change the window, a controller hides the mouse arrow, and every key works on the web"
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

# 2435 — Keys and the cursor behave as the player expects

## Context

The audit of 2026-12-21 found three faults a player meets in the first
minutes. All three were read in the code. None was tried in a window.

**1. Alt+Enter also chooses.** The desktop window turns F11 and Alt+Enter
into full screen (`crates/app/src/backend.rs:682-684`,
`keys::fullscreen_shortcut`, `crates/app/src/keys.rs:122-130`). The same
key press still goes on to the game: `keys::merge` (`keys.rs:361`) passes
each `KeyDown` with its key and Shift alone, so Alt+Enter is also Enter.
On a title menu, going full screen starts a game.

**2. The mouse arrow never leaves a menu.** On a screen that recorded hit
areas, which is every engine menu, `backend.rs:261-270` sets
`keep_shown`, and `window.rs:363` then never hides the arrow. Someone
playing with a controller on a television has an arrow over each menu, and
it goes and comes back between a menu and the stage.

**3. Some keys are dead or wrong in a browser.** The web page sends the
browser's own key codes (`crates/cli/web/mq_js_bundle.js`,
`into_sapp_keycode`). miniquad 0.4.11 reads others
(`src/native/wasm/keycodes.rs`, lines 40, 44 and 86):

| Key | The page sends | miniquad reads |
| --- | --- | --- |
| `'` | 222 | nothing (it wants 39) |
| `/` | 189 | nothing (it wants 47) |
| `` ` `` | 96 | `'` |

So a game that binds one of these keys works on the desktop and not on
the web. The comment above `to_key` (`keys.rs:22-23`) says so, and
nothing tells the maker.

Amended 2026-12-22 (audit): says which script holds the web's key codes
beside the fix for lost releases.

## Nick input

None.

## Scope

**In:**
- **The window's keys stay with the window.** F11, and the Enter of an
  Alt+Enter (the main one and the keypad's), are taken out of the frame's
  events, the press, its repeats and its release, natively and on the web.
  Enter alone still confirms.
- **The arrow follows the last thing used.** On a screen with hit areas, a
  key or controller press hides the arrow, and moving or clicking the
  mouse shows it at once. What was used last carries over from screen to
  screen, and at the start of the game the arrow is shown. 2430's rule
  for a stage (hidden after a few idle seconds) stays.
- **The web's key codes.** A small script of our own beside
  `crates/cli/web/mouse.js`, registered the same way
  (`crates/cli/src/web.rs:49,74`), puts the three keys on the codes
  miniquad reads. The backquote gets a key of its own. The bundle calls
  `key_press` itself for codes 39 and 47, so check that Shift+`/` still
  types `?`, Shift+`'` types `"`, and each key types one character.
  `/` must not open Firefox's quick find.
- **Either order with 2426** (the key table by macro): if 2426 is done,
  the test below walks the keys of its table. If not, it walks `Key`'s
  own list, and 2426 keeps the test.
- **Either order with 3452** (one table of the web plugins' tests): if
  3452 is done, the new script is a row of its table. If not, write its
  tests as `mouse.js`'s are, and 3452 turns them into a row.
- **Either order with 1121** (a mouse button bound to an action): if 1121
  is done, its rule that keeps the arrow shown for a bound mouse button
  gives way to a key or controller press here too. If not, 1121 joins its
  rule to this one.
- **Either order with 4612** (the web's lost releases): if 4612 is done,
  put the key codes in the `keys.js` it added, beside its Cmd and Alt
  rules; if not, nothing to do (4612 puts its two rules in this ticket's
  script).
- `docs/platform-backends.md`, *The window and the cursor (desktop)* and
  the line on `ToggleFullscreen` (344), say both rules, so another backend
  does the same. The caveat above `to_key` goes.
- A `Behaviour:` line.

**Out (do not do):**
- Keyboards other than the US layout, and text input beyond these keys.
- A setting for full screen's key. A player's rebinding of it.
- Replacing miniquad, or the parked `winit` input (3327).
- Changing the vendored bundle. The script replaces its function.

**Estimated size:** about 430 lines (code 170, tests 200, docs 60).

## Implementation steps

1. Filter the two shortcuts in `keys::merge`, where both platforms' events
   pass, with a test of the events that come out.
2. Change `keep_shown` into the rule above in `IdleCursor`
   (`crates/app/src/window.rs:309-372`), and keep 2430's tests.
3. Add the web script, its registration in `web.rs`, `index.html`, the
   web folder's `README.md`, the export test and `WORKAROUNDS.md`.
4. Try each of the three in a real window and a real browser, or say in
   the completion notes what was not tried.

## Acceptance criteria

- [ ] Alt+Enter and F11, pressed, held and released over a menu, give the
      game no event through `merge`. Enter alone gives a press and a
      release.
- [ ] After the first controller press, through a menu, a stage and a menu
      again, the arrow is never shown. A mouse move shows it on that frame.
- [ ] 2430's test of ten idle seconds still passes.
- [ ] **Guard:** a test walks every keyboard key the engine names, and
      fails for one the web page's table can't produce, or that reads back
      as another key.
- [ ] A test of the page's script types `/`, `?`, `'`, `"` and `` ` ``
      once each.
- [ ] `docs/platform-backends.md` states both rules.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the filter's cases (each shortcut, left and right Alt, the
  keypad's Enter, Alt let go first), and the arrow's state over a list of
  inputs.
- Unit: the web table, read from the script, against `to_key`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
