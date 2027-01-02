# What `shuyi-app` works around in macroquad

Every workaround and local patch for macroquad, miniquad and
`sapp_jsutils`, in one place (ticket 3346). Until
[ADR-0136](../../docs/adr/0136-replacing-macroquad-winit-wgpu-and-wasm-bindgen.md)'s
build takes macroquad out (3325–3333), they stay; then each is deleted or
carried over, and this file says which and where.

The versions they were seen in are the pinned ones: macroquad `=0.4.16`
(the root `Cargo.toml`, miniquad `=0.4.11` following it) and
`sapp-jsutils` `=0.1.7` (`Cargo.toml` here). The vendored JS
in `crates/cli/web` is from the same versions, and `cargo xtask
check-pins` rule 5 fails when a requirement is loose or names another
version than the vendored file's row (`crates/cli/src/notices.rs`'s
`FILES`, and the *Version* lines of `crates/cli/web/README.md`). A
`backend` group PR moves the requirement, the vendored files and this
file together (the `dependency-upkeep` skill).

`check-pins` rule 6 keeps this file whole: each row's file must exist and
hold its marker, every `crates/cli/web/*.js` that calls
`miniquad_add_plugin` must have a plugin row, and every `.rs` under
`crates/` that names the `sapp_jsutils` crate must be the Rust side of a
plugin row that passes its objects. A marker is a string found in its
file once or more, written without a `|`.

## Workarounds

*Removed by* names first the upstream release that would fix it, and what
to check there; then the ticket of ADR-0136 §16 whose winit or
wasm-bindgen piece takes its place. The macroquad side of every row still
here goes with macroquad in 3333. quad-snd's rows went with it (3079).

| File | Marker | What it works around (seen in) | Added by | Removed by | Test |
|---|---|---|---|---|---|
| `crates/app/src/subclass.rs` | `const MINIQUAD_CLASS: &str = "MINIQUADAPP";` | miniquad 0.4.11's `WM_DROPFILES` reads each path with `std::fs::read(..).unwrap()`, so a dropped folder panics, and never calls `files_dropped_event`: the backend subclasses miniquad's window and reads the drop itself | 3307, [ADR-0104](../../docs/adr/0104-drops-on-windows-read-by-the-backend-itself-through-a-subclass-of-miniquads-window.md) | a miniquad whose `src/native/windows.rs` skips an unreadable path and calls `files_dropped_event` (then supersede ADR-0104 and drop `winapi`'s `shellapi`); 3326, winit's `DroppedFile` | `the_class_comparison_matches_miniquads_name_only` |
| `crates/app/src/window/win32.rs` | `crate::subclass::miniquad_window()` | miniquad 0.4.11's `update_dimensions` rounds the framebuffer's size down on a scaled display (1550 pixels read as 1548 at 175 %), so the window's record reads the client area itself, through the window the drops' subclass found | 3044 | a miniquad whose `update_dimensions` keeps the client area's size; 3328, the window facts on winit | none (Windows, with a window) |
| `crates/app/src/session_end/windows.rs` | `miniquad(WM_ENTERSIZEMOVE);` | miniquad 0.4.11 doesn't handle `WM_ENDSESSION`, so Windows ended a game before it could save: the subclass runs the game's last frames before the answer, from the timer miniquad draws from during a window's move | 4633, [ADR-0324](../../docs/adr/0324-the-systems-end-of-a-session-is-a-quit.md) | a miniquad that hands `WM_ENDSESSION` on as `quit_requested_event` and runs frames before it answers; check at each bump that `WM_ENTERSIZEMOVE` still starts a timer whose `WM_TIMER` runs a frame; 3327, winit's events | `a_session_that_ends_runs_the_games_last_frames_before_the_answer`; by hand `a_game_saves_before_it_answers_that_the_session_ends` (Windows, with a window) |
| `crates/app/src/backend.rs` | `refresh_fullscreen: cfg!(windows) && opened.fullscreen` | after a fullscreen start on Windows, miniquad 0.4.11's own fullscreen flag disagrees with the window, and the screen saver isn't kept off: the first frame tells it again | 3044 | a miniquad that sets its flag for a window opened fullscreen; 3328 | none (Windows, with a window) |
| `crates/app/src/window/win32.rs` | `const BEYOND: i32 = 2;` | miniquad 0.4.11 fills the screen with a popup of exactly its size, which a driver may take out of the desktop's composition, so an overlay shows an old frame: the window is made two columns wider, from its creation (a `WH_CBT` hook) and at each move (`WM_WINDOWPOSCHANGING`), and cut to the screen by a region | 4647 | nothing upstream (the driver's rule); 3326, the new renderer, whose window does without it, and 3333 deletes it with macroquad | `a_real_window_opens_and_stays_wider_than_the_screen_and_cut_to_it` |
| `crates/app/src/window/win32.rs` | `fn layer(` | Windows shows a composed window's buffers itself when it likes, and at each change an NVIDIA driver showed one or two frames older than the last: a layered window, fully opaque, is always composed | 4647 | nothing upstream (the driver's rule); 3326, the new renderer, whose window does without it, and 3333 deletes it with macroquad | `a_real_window_opens_and_stays_wider_than_the_screen_and_cut_to_it` |
| `crates/app/src/window/view.rs` | `.scissor(Some((` | macroquad 0.4.16 clips and clears by miniquad's size, which is rounded down on a scaled display (1600 rows read as 1599 at 175 %), so in full screen the backend sets the clip and paints the clear itself | 4647 | a miniquad whose `update_dimensions` keeps the client area's size; 3333 | `only_this_module_asks_macroquad_for_the_windows_size_and_camera` |
| `crates/app/src/gpu_time/gl.rs` | `impl Queries for Gl` | miniquad 0.4.11's `ElapsedQuery`, which macroquad's `telemetry` uses, never gives a time: `is_available` is always `false`, `get_result` always 0, and `is_supported` panics. The timer calls OpenGL's queries itself, through `miniquad::gl` | 4631 | a miniquad whose `ElapsedQuery` answers; 2382, the new renderer's own times | `an_older_context_without_the_extension_makes_no_query`; CI's `render` job, the example `gpu_time` |
| `crates/app/src/focus.rs` | `Windows says minimized twice` | miniquad 0.4 reports a focus change as a minimize and a restore, twice on a Windows minimize and on a macOS move with no restore after; `Focus` smooths them into `FocusLost` and `FocusGained` | 3042, [ADR-0076](../../docs/adr/0076-focus-from-miniquads-minimize-and-restore-held-input-let-go-on-focus-loss-and-pads-ignored-without-focus.md) | a miniquad with focus events of their own; 3327, winit's `Focused` | `two_minimizes_in_a_row_lose_focus_once` |
| `crates/app/src/pointer.rs` | `-deltaY` | the bundle hands the web's wheel over as `-deltaY` and never reads `deltaMode`, so the web's notch is 100 CSS pixels | 2413 | a bundle that reads `deltaMode`; 3327, winit's wheel in lines or pixels | `the_wheel_turns_in_whole_notches_of_each_platforms_unit` |
| `crates/cli/web/mq_js_bundle.js` | `new TextEncoder().encode(` | a local patch: the bundle's `window.ondrop` sized a dropped file's name by `name.length`, its UTF-16 length, which cut a name beyond ASCII short (miniquad's `js/gl.js` has it too) | 3307 | a macroquad whose `js/mq_js_bundle.js` sizes the name in UTF-8 bytes (re-apply the patch on re-vendoring until then); 3330, the web build on wasm-bindgen | `a_dropped_files_name_is_sized_in_utf8_bytes` |
| `crates/cli/web/mq_js_bundle.js` | `wasm_exports.shuyi_frame_due` | a local patch: the bundle's `animation()` runs a frame in each of the browser's, and macroquad clears the canvas before our code runs, so a frame the game isn't due for had to paint the last one again; the page now asks first (`pacing/web.rs`), and `canvas_cleared` makes the frame after a resize run | 4167 | nothing upstream (re-apply it on re-vendoring); 3330, whose loop is ours, asks the pacer itself | `the_page_asks_whether_a_frame_is_due_before_it_runs_the_game`; CI's `web-render`, `check.py due` |
| `crates/cli/web/index.html` | `var register_plugin;` | the bundle is strict-mode JS, and its unused `quad_net` plugin assigns the undeclared global `register_plugin`, which throws on every load | game#0225 | a bundle without `quad_net`'s global; 3330 | `index_html_declares_register_plugin_before_the_bundle`; CI's `web-render` step 3 |
| `crates/cli/web/index.html` | `document.addEventListener(type, resume, true);` | the bundle's audio unlock gives up after the first key, so the page resumes every audio context on each key, click or touch until it runs | 1117, from the game | a bundle whose unlock keeps trying; 3330 carries it over for `sound.js`'s context, which still waits for a gesture | `index_html_keeps_resuming_audio_until_it_runs` |
| `crates/cli/web/index.html` | `const shuyi_take_focus = () => {` | the bundle reads the keys on the canvas, so inside a site's frame the page and the canvas take focus themselves | 3505 | 3330 carries it over (winit's canvas reads its keys on itself too) | `index_html_takes_the_keys_inside_a_sites_frame`; CI's `web-render` step 4 |
| `crates/cli/web/index.html` | `"PageUp", "PageDown", "Home", "End"` | the bundle's `keydown` calls `preventDefault` only on the keys sokol maps, so the page stops the browser scrolling on Page Up, Page Down, Home and End | 1117, from the game | a bundle that prevents them; 3330 | none |
| `crates/cli/web/index.html` | `glcanvas.getContext("webgl", { antialias: false,` | miniquad 0.4.11's bundle asks for its context with no attributes, so WebGL gives antialiasing (4 samples in Chrome), alpha and depth that the 2D renderer never uses: the page makes the context first, and the bundle's call gets the same one | 4166 | a bundle that asks for them itself; 3330 carries the attributes over to winit's canvas | `index_html_makes_the_canvas_context_before_the_game_loads`; CI's `web-render` boot |
| `crates/cli/web/index.html` | `shuyi_gl.copyTexImage2D = ` | macroquad 0.4.16's `get_screen_data` copies the window into an RGBA texture, which WebGL refuses (`INVALID_OPERATION`, a black picture) from a canvas with no alpha: a copy from the canvas is made RGB | 4166 | a read-back of our own that reads the canvas's pixels; 3330 | `index_html_makes_the_canvas_context_before_the_game_loads`; CI's `web-render` render card |
| `crates/app/build.rs` | `--allow-undefined` | the miniquad plugins' functions are written in JS and loaded at run time, so `rust-lld` must leave them as imports | 2019 | 3331, the last plugin moved to wasm-bindgen | none: the web build fails to link without it |
| `templates/shuyi-default/base/crates/game/build.rs` | `--allow-undefined` | the same, for a game's binary: a link argument reaches a binary only from its own package's build script, so every game's `build.rs` has it | 2019 | 3331; a game made before keeps its copy, harmless | none: the web build fails to link without it |
| `deny.toml` | `RUSTSEC-2025-0035` | macroquad's soundness advisory (mutable statics), with no fixed version | ADR-0037 | a macroquad the advisory lists as patched (`cargo deny check advisories`); 3333 | `cargo deny check advisories` |
| `deny.toml` | `RUSTSEC-2026-0192` | `ttf-parser`, through fontdue through macroquad, is unmaintained | ADR-0037 | a macroquad off `ttf-parser` (`cargo deny check advisories`); 3333 | `cargo deny check advisories` |

## Plugins

Every miniquad JS plugin: a file of `crates/cli/web` that calls
`miniquad_add_plugin`. ADR-0136 §13 moves each to `web-sys` or a small
`#[wasm_bindgen(module = …)]` import (3330, 3331), and a plugin that
passes `sapp_jsutils` objects has more to move than one that passes bytes
at a pointer and a length. A new plugin gets its row here (rule 6 fails
until it does).

| Plugin | Rust side | Passes `sapp_jsutils` objects |
|---|---|---|
| `crates/cli/web/mq_js_bundle.js` | none: macroquad's and miniquad's own Rust (vendored); its `macroquad_audio` plugin, quad-snd's, has no Rust side since 3079 | no |
| `crates/cli/web/sapp_jsutils.js` | none: the `sapp-jsutils` crate, vendored | no |
| `crates/cli/web/storage.js` | `crates/app/src/storage/web.rs` | no |
| `crates/cli/web/gamepad.js` | `crates/app/src/pads/web.rs` | no |
| `crates/cli/web/mouse.js` | `crates/app/src/pointer/web.rs` | no |
| `crates/cli/web/lifecycle.js` | `crates/app/src/lifecycle/web.rs` | no |
| `crates/cli/web/languages.js` | `crates/app/src/languages/web.rs` | no |
| `crates/cli/web/sound.js` | `crates/sound-out/src/sys.rs` | no |
| `crates/cli/web/player-files.js` | `crates/app/src/player_files/web.rs` | yes |
| `crates/cli/web/page-files.js` | `crates/app/src/page.rs` | yes |
| `crates/cli/web/pack-file.js` | `crates/app/src/pack_file.rs` | yes |
| `crates/cli/web/net.js` | `crates/app/src/web_socket.rs` | no |

No new code passes `sapp_jsutils` objects: pass strings and bytes at a
pointer and a length, as `storage/web.rs` does. Rule 6 fails a `.rs`
file under `crates/` that names the crate and isn't one of the three
above.

## A blocking bug in macroquad or miniquad

`AGENTS.md` rule 12: a bug in a dependency is fixed or worked around
here, and never through a PR or an issue upstream. For macroquad and
miniquad that means one of two ways, with a row added above:

- **a workaround in `shuyi-app`**, as `subclass.rs` is: code of
  ours around the library's, behind the backend;
- **a local patch to the vendored JS** in `crates/cli/web`, as 3307's
  is, written in `crates/cli/web/README.md` and kept by a test.

Never a `[patch.crates-io]` here, and never a fork. Cargo reads `[patch]`
only at the root of the workspace being built, which for a game is the
game's own: a patch in this workspace fixes the engine's tests and
reaches no game.
