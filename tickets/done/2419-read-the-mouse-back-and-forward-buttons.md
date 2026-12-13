---
id: "2419"
title: "Read the mouse's back and forward buttons on the web and on Windows, which macroquad drops"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2415"]
nick_input: none
completed: 2026-12-13
---

# 2419 — Read the mouse's back and forward buttons on the web and on Windows

## Context

2415 made `Key::MouseBack` and `Key::MouseForward` keys a keymap binds
([ADR-0213](../../docs/adr/0213-the-mouses-other-buttons-and-the-modifiers-are-keys.md)),
and `shuyi-app`'s pointer reader (`crates/app/src/pointer.rs`) turns the
bits 2 and 3 of a `Reading`'s `other_pressed`, `other_released` and
`other_down` into their `Down` and `Up`. Nothing sets those bits:
miniquad 0.4.11 knows only `Left`, `Middle` and `Right`
(`src/event.rs`). On the web its bundle hands buttons 3 and 4 to
`mouse_down` and `mouse_up` as `MouseButton::Unknown`, both the same;
on Windows it handles no `WM_XBUTTONDOWN`. So a game that binds them
gets nothing. `crates/cli/web/index.html` already cancels the
browser's history step on their release over the canvas (2415).

A dependency's gap is worked around here (AGENTS.md rule 12).

## Nick input

None.

## Scope

**In:**
- The web: an engine plugin of its own, `crates/cli/web/mouse.js`, as
  `gamepad.js` is (`shuyi_mouse_*` functions, a `VERSION` the Rust side
  checks, registered with `miniquad_add_plugin`, loaded between the
  bundle and the game in `index.html`, listed in `crates/cli/src/web.rs`'
  `SHELL` and `SHELL_NOTICES` as `Origin::Engine`), which listens to the
  canvas's `mousedown` and `mouseup` for buttons 3 (back) and 4
  (forward) and answers which went down, which went up and which are
  down since the last call; `pointer::read` sets bits 2 and 3 from it
  on wasm32.
- Windows: `pointer::read` sets the bits from `GetAsyncKeyState`'s
  `VK_XBUTTON1` (back) and `VK_XBUTTON2` (forward) (`winapi`'s
  `winuser`, already a dependency), only while the window has the
  focus (`crate::focus`), pressed and released from the last frame's
  state, which the reader keeps.

**Settled:**
- `mouse.js` listens to `mousedown` on the canvas and `mouseup` on the
  window, so a release off the canvas still comes. It answers with
  three `u32` masks (bit 0 back, bit 1 forward): pressed since the last
  call, released since the last call (both cleared by the call), and
  down now. A tap within one frame is a press and a release in one
  reading, which `other_events` handles. `VERSION = 1` on both sides.
- Its Rust side is a module beside `pads/web.rs`, in the same form, and
  `web.rs`' tests compare the functions and the version as they do for
  `gamepad.js`. `index.html` already cancels the side buttons over the
  canvas (2415): only the `<script>` tag is new, beside `gamepad.js`'.
- Windows: `pointer::read` takes whether the window has the focus (the
  backend holds `crate::focus`); unfocused, both side buttons read as
  up, so a held press gets its `Up`. A press is the button down now and
  not at the last read, or `GetAsyncKeyState`'s low bit set (a tap
  between reads). `winapi`'s `winuser` feature is on already.
- The book and `pointer.rs`' module docs say the web and Windows read
  them and Linux and macOS don't; ADR-0213's point 4 is a statement of
  fact, so no new ADR.

**Out (do not do):**
- Linux and macOS: miniquad's X11 backend drops buttons 8 and 9 and its
  macOS backend reads `otherMouseDown` as the middle button, with no
  call that tells them apart. No ticket: no game has asked for them.
- A mouse with more buttons than five.

**Estimated size:** about 300 lines (code 150, tests 100, docs 50).

## Implementation steps

1. Read ADR-0213, `crates/app/src/pointer.rs`, `crates/app/src/pads/web.rs`
   and `crates/cli/web/gamepad.js` (how a plugin is declared, versioned
   and tested), `crates/app/src/focus.rs`.
2. Write `mouse.js` and its Rust side, and the `web.rs` tests that
   compare their functions and versions, as `gamepad.js`'s do.
3. Write the Windows read, pure where it can be: a function from the
   last state and the two key states to the three masks, tested without
   a window.
4. Say in `pointer.rs`'s module docs, the book's *The other buttons, and
   a shift-click* (`site/content/learn/book/actions.md`) and ADR-0213's
   point 4 which platforms read the side buttons (a new ADR amends
   ADR-0213 if the rule changes; a sentence of fact does not).

## Acceptance criteria

- [x] In the web build, a keymap binding `Cancel` to `MouseBack` cancels
  on the back button, and the page stays (checked by hand in Chromium;
  the notes name the commit).
- [x] On Windows, the same in a desktop build.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the Windows masks from two frames' states; the plugin's
  functions and version against the app's (`web.rs`).
- A case in `tools/web-check/js-tests/index.html` for `mouse.js`: a
  back press and release reported once each.

## Completion notes

- **The web:** `crates/cli/web/mouse.js`, the `shuyi_mouse` plugin
  (`VERSION = 1`), listens to `mousedown` on the canvas and `mouseup` on
  the window for buttons 3 and 4, and answers three masks
  (`shuyi_mouse_pressed`, `_released`, `_down`). Its Rust side is
  `crates/app/src/pointer/web.rs`; `index.html` loads it beside
  `gamepad.js`, `SHELL` and `SHELL_NOTICES` list it as the engine's,
  `WORKAROUNDS.md` and `tools/export-check/web.txt` have its row, and
  `web.rs`' tests compare its functions, its version and its place in the
  page. Losing the page's focus lets a held button go, since its release
  may never come.
- **Windows:** `crates/app/src/pointer/windows.rs`' `SideButtons::next` is
  the pure rule (a press is down now and not at the last read, or the low
  bit; a tap between reads is a press and a release; unfocused, both are
  up, and a button held while unfocused stays up until let go, so a press
  begun in another window is never the game's), tested on every host; `read` asks `GetAsyncKeyState` for
  `VK_XBUTTON1` and `VK_XBUTTON2` every frame, focused or not, so a click
  in another window is no tap once the focus is back.
- Both put their masks in bits 2 and 3 of the `Reading`'s `other_*`
  through `SideMasks::put_in`, and `other_events` does the rest as for the
  right and middle buttons.
- **Checked by hand,** on `7cd85a679` with this branch's changes
  (`origin/main` had moved only by `2f4268a6b`, an index refresh), with
  `examples/hello-grid`'s keymap given `"Cancel": ["Backspace", "x",
  "MouseBack"]` for the check and put back after:
  - the web build (`cargo shuyi web`) in the app's Chromium pane: on the
    Options screen, a `mousedown` and `mouseup` of button 3 over the
    canvas (dispatched from the page's console, not a real mouse)
    cancelled, Options asked to keep its changes, the `mouseup` came back
    `defaultPrevented` and the page's URL stayed;
  - the desktop build on Windows 11: a real `XBUTTON1` down and up sent
    with `SendInput` over the window, on the Options screen, took the game
    back to the title.
- `tools/web-check/js-tests/index.html` has five `mouse:` cases, run by
  hand in the Chromium pane from a copy of the shell (playwright isn't
  installed here; CI's `js-tests` runs them).

Deviations:
- `pointer::read()` became `PointerReader::read(&mut self, focused)`: the
  reader keeps Windows' last state, as the ticket's Scope says, and a
  method keeps it there with no second piece of state in the backend.
- ADR-0213 is left as accepted: its point 4 still says the side buttons
  are read nowhere yet, naming this ticket; the book, the skill and
  `pointer.rs` say where they are read now. An accepted ADR is never
  rewritten (`.coderabbit.yaml`'s rule for `docs/adr/`), though the
  ticket's step 4 asked for a sentence there.
- The skill `shuyi-input` gained one sentence (the side buttons go down
  only on the web and Windows, so bind another key too), and
  `crates/cli/web/README.md` a section for `mouse.js`, as each plugin has.

Behaviour: shuyi-app: a keymap's `MouseBack` and `MouseForward` now go down and up on the web and on Windows (on Linux and macOS still never); nothing in the game binds them (`gh search code --repo ibasho-corp/visions-of-shuyi 'MouseBack'`, `'MouseForward'`: no hits)
Behaviour: shuyi-cli: `cargo shuyi web` writes `mouse.js` beside the page, and `NOTICES.txt` lists it as the engine's
No break.
Book: `site/content/learn/book/actions.md`, *The other buttons, and a shift-click*, says which platforms read the side buttons.
Skills: `skills/shuyi-input/SKILL.md` point 10 says the same.
Follow-ups: none
Coordinated: local_b8f13c45 (3772), local_22b698ea (2171), local_e62e142e (2141), local_ebd7d3d7 (2107) told the files; each held the message while busy, and none answered
