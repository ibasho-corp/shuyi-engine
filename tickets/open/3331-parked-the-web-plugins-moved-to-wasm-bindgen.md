---
id: "3331"
title: "Parked: The web plugins moved to wasm-bindgen: controllers through web-sys, sound output's worklet imported by shuyi-sound-out, the pack's chunks, the page's files, the player's files and the lifecycle"
type: feature
milestone: "Engine: in-house platform"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["3330"]
nick_input: none
completed:
---

# 3331 — The web plugins moved to wasm-bindgen

> **Parked** (Nick, 2026-11-22, `docs/decisions.md`): written by research 3034, whose research alone he unparked. The build waits for the MVP with the rest of the in-house platform layer (2026-10-19), and for 3079 through 3330.

> **For 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.8): the new renderer is in this release.

## Context

3330 runs a game on the web with the winit backend, its saves and its
console. The engine's other web plugins are miniquad plugins today:

- JS files that `register_plugin` with macroquad's loader;
- `extern "C"` imports on the Rust side;
- strings and bytes passed as `sapp_jsutils.js` objects.

[ADR-0136](../../docs/adr/0136-replacing-macroquad-winit-wgpu-and-wasm-bindgen.md)
§13 moves each to `web-sys` calls or a small
`#[wasm_bindgen(module = "…")]` import, whichever is less code. After
this, a winit web build does everything a macroquad one does.

The list of plugins is `crates/app/WORKAROUNDS.md`'s *Plugins* table,
each with its Rust side. `cargo xtask check-pins` rule 6 keeps it
complete. On 2026-12-22 it held, beside what this ticket named from the
start, `net.js`, `languages.js` and `mouse.js`.

Amended 2026-12-22 (audit): the online play, language and mouse button plugins are named and tested, WORKAROUNDS.md's table is the list, and ADR-0252 replaces ADR-0068.

## Nick input

None.

## Scope

**In:**
- **Controllers** (`gamepad.js`, `pads/web.rs`): `Navigator::get_gamepads`
  through `web-sys` (the `Navigator` and `Gamepad` features). The same
  pads, buttons and standard mapping reach `shuyi_ui::input::pad`.
- **Sound output** (`sound.js`, `shuyi-sound-out`'s `sys.rs`):
  - **Either order with 3389:** if 3389 is done, carry over the shape it
    chose for sound through a slow frame; if not, nothing to do.
  - The AudioWorklet stays JS, as it must. `shuyi-sound-out` gains a
    feature, `wasm-bindgen`, under which `sys.rs` declares the same
    `shuyi_sound_*` functions with `#[wasm_bindgen(module =
    "/web/sound.js")]`.
  - `shuyi_sound_fill` is exported with `#[wasm_bindgen]`.
  - `shuyi-app`'s `winit` feature turns that feature on.
  - The feature's name stays for good (ADR-0252 §2).
  - shuyi-cli's test that compares the JS's function list with the Rust
    one covers both.
  - Run `cargo xtask sound-parity` on the winit web build: its web cells
    pass as on the macroquad build.
- **The pack's chunks** (`pack-file.js`, `pack_file.rs`), **the page's
  files** (`page-files.js`, `page.rs`) and **the player's files**
  (`player-files.js`, `player_files/web.rs`): each becomes a small import
  of the same JS, its strings and bytes passed by wasm-bindgen, with no
  `sapp_jsutils.js`.
- **Online play** (`net.js`, `web_socket.rs`): `web_sys::WebSocket`.
- **The first language** (`languages.js`, `languages/web.rs`):
  `Navigator::languages`.
- **The mouse's back and forward buttons** (`mouse.js`,
  `pointer/web.rs`): no plugin, if winit's `MouseButton::Back` and
  `Forward` reach the game on the web and the page keeps the browser from
  going back. Else a small import of the same JS.
- **From 3043 (done):** its `lifecycle.js`
  becomes `visibilitychange` and `pagehide` listeners made with
  `web-sys` (`Document`, `Window`, `PageTransitionEvent`). They run a
  frame from Rust inside the event, the game's save in it, as its
  `wasm_exports.frame()` does today, and its tests pass under `winit`.
  Its listeners are added before the storage's, and a game that stopped on
  an error runs no frame.
- **Either order with 2601:** if 2601's web backend is done, its
  `http.js` and `crates/app/src/http/web.rs` move the same way, and the
  completion notes say whether it becomes a crate of its own; if not,
  nothing to do (2601 writes it for each backend that exists then).
- **Either order with 2909:** if 2909 is done and planned the video
  through a miniquad JS plugin of ours, move that plugin too; if not,
  nothing to do (2909 plans the video on this web build).
- Every other plugin in the *Plugins* table by then moves too, but
  `gpu-context.js` (**Out**, below), and the table gains a column: what each row is under `winit` (its `web-sys`
  calls, its import, or "not needed", with why). The shell under `winit`
  ships none of `mq_js_bundle.js` and `sapp_jsutils.js`.

**Out (do not do):**
- Removing the macroquad plugins: the macroquad web build keeps them
  until 3333.
- The IME on the web (3329).
- `gpu-context.js` (3229 writes it): it replays macroquad's own GL objects
  and state, so it stays with the macroquad build and is not ported. Only
  `forget_textures` carries over.

**Estimated size:** about 1,600 lines (code 900, tests 480, docs 220;
estimated).

**Split:** past 1,000 lines, split off the page's files and the player's
files into a new ticket.

## Implementation steps

1. Read ADR-0136 §13, `crates/cli/web/README.md`, `WORKAROUNDS.md`'s
   *Plugins* table, each plugin and its Rust side, ADR-0066 and ADR-0252
   (sound's gates), and wasm-bindgen's guide on importing JS.
2. Controllers, the mouse's buttons and the first language.
3. Sound output's feature, the export and the import; the sound-parity
   web cells.
4. Online play.
5. The pack, the page's files and the player's files.
6. The clauses with 2601 and 2909.
7. The docs: the *Plugins* table's new column,
   `crates/cli/web/README.md`'s files under `winit`, and `NOTICES.txt`'s
   list (`SHELL_NOTICES`) without the vendored files.

## Acceptance criteria

- [ ] A winit web build of the game plays with a controller, with sound
      and music, reads its pack while it plays, takes a dropped page file
      and offers a file, in Chrome and Firefox (manual, in the notes).
- [ ] `cargo xtask sound-parity`'s web cells pass on the winit web build.
- [ ] Under `winit`, in `tools/web-check`: a message sent over a
      WebSocket comes back, the game's first language is the browser's,
      and the mouse's back and forward buttons reach the game without the
      page going back.
- [ ] Every row of `WORKAROUNDS.md`'s *Plugins* table says what it is
      under `winit`.
- [ ] The `web-render` job stays green on both backends.
- [ ] The winit shell ships no vendored loader file, and `NOTICES.txt`
      lists none.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the gamepad mapping from a `Gamepad`'s buttons; the
  function-list test over both `sys.rs` forms.
- Browser (`tools/web-check`): sound starts after a gesture, a pad is
  read, the pack's chunks arrive, and the three checks of the criteria
  above, under `winit`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
