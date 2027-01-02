# The web shell

The page a game's web (WASM) build runs in. `shuyi web` builds the game's
binary for `wasm32-unknown-unknown` and packages it with these files into
the folder `shuyi.ron` names (`web.dist`). They are built into `shuyi`
itself, so a game needs no copy of its own.

## Files

- `index.html`: the page. A full-window black `<canvas id="glcanvas">`,
  no margins or scrollbars, focused on load and on click. Inside a
  site's frame (itch.io) the page takes focus itself, so the keys work without a click: at load, on
  the first resize before it ever had focus (a frame shown late) and on a
  resize that fills the screen (the site's Fullscreen button), never on
  another resize; and whenever the window has focus, the canvas, which
  the bundle reads the keys on, takes it (ticket 3505). It loads the
  bundle, then the game's `.wasm`. `shuyi web` writes the game's title
  (`web.title`) for `%TITLE%`, its binary (`web.bin`) for `%WASM%`, the
  binary's size in bytes, after `wasm-opt`, for `%WASM_BYTES%`, for
  `%PACK%` the pack a packed build reads (`<package>.pack`, a release
  export's), or nothing for a build that embeds its files, and the build's
  name for `%BUILD%` (*The page names its build*). It starts the
  game, if `shuyiShell.start` says so (*Loading and errors*), through
  `shuyi_fetch_pack`, which streams that pack and starts the
  game once its index has arrived; a `<link rel="preload">` fetches the
  `.wasm` beside it from the start.
  Before the bundle it declares a global `var register_plugin;`: the
  bundle is strict-mode JS and its unused `quad_net` plugin assigns to that
  undeclared global, which otherwise throws an uncaught `ReferenceError`
  on every load. It also keeps resuming the page's audio on every key
  press, click or touch until it runs: browsers keep audio off until the
  player's gesture, and the bundle's own unlock gives up after the first
  key. And it makes the canvas's WebGL context itself, without
  antialiasing, alpha, depth or stencil, which the bundle's later
  `getContext("webgl")` then gets: the 2D renderer uses none of them
  (ticket 4166). On that context `copyTexImage2D` from the canvas copies
  RGB, so that the window can still be read back.
- `shell.js`: the engine's own. What the page shows while the game
  downloads and starts, and what it says when it can't (*Loading and
  errors*). It loads first.
- `mq_js_bundle.js`: macroquad's JS loader, vendored (see below). The web
  build runs on it, not on `wasm-bindgen` (game ADR-0034): a crate that
  needs `wasm-bindgen` doesn't work in the web build without a JS plugin
  of our own. It already
  calls `preventDefault` on the sokol-mapped arrow/space/tab keys inside its
  own `canvas.onkeydown` handler; `index.html` adds a small backstop
  `keydown` listener for browser shortcuts it doesn't cover (Page Up/Down,
  Home/End).
- `sapp_jsutils.js`: a miniquad JS plugin that hands strings and bytes
  between Rust and JS as JS objects, which `player-files.js`,
  `page-files.js` and `pack-file.js` use. Vendored, see below.
- `storage.js`: saves, a miniquad JS plugin over the browser's
  `localStorage`, and IndexedDB for saves that outgrow it, behind `shuyi-app`'s `WebStorage`. The engine's own code,
  not vendored. See below.
- `gamepad.js`: controllers, a miniquad JS plugin over the browser's
  Gamepad API. The engine's own code, not vendored. See below.
- `mouse.js`: the mouse's back and forward buttons, a miniquad JS plugin
  over the canvas's mouse events, which miniquad's bundle reads as one
  button. The engine's own code, not vendored. See below.
- `lifecycle.js`: the page hidden, left and shown again, a miniquad JS
  plugin over the browser's `visibilitychange`, `pagehide` and `pageshow`,
  which suspends the game so its save lands. The engine's own code, not
  vendored. See below.
- `languages.js`: the system's languages, a miniquad JS plugin over the
  browser's `navigator.languages`, which a game picks its first language
  from. The engine's own code, not vendored. See below.
- `sound.js`: sound output, a miniquad JS plugin over Web Audio, which
  every web build plays through. The engine's own code, not vendored. See
  below.
- `player-files.js`: the files the player keeps, a miniquad JS plugin
  that offers the browser a file (a download: a game's export, the debug
  menu's "Save session") and opens its file picker for a file the game
  asks for. The engine's own code, not vendored. See below.
- `page-files.js`: files from the page, a miniquad JS plugin over
  `sessionStorage` and `postMessage`: the text files a page hands the
  game, which it lays over its own, the game's problems with them sent
  back, and a check of them the page may ask for. The engine's own code,
  not vendored. See below.
- `pack-file.js`: the pack beside the page, a miniquad JS plugin that
  streams the pack a release export ships (`<package>.pack`), starts the
  game once its index has arrived, and hands the game the rest as it
  comes. The engine's own code, not vendored. See below.
- `net.js`: WebSockets, a miniquad JS plugin over the browser's
  `WebSocket`, which a debug build's live link and a game's online play
  dial out on. The engine's own code, not vendored. See below.

In `dist`, each vendored script starts with one line naming its work
and pointing at the notices, then the committed file:
`/*! <file>: <work> <version>, MIT. See NOTICES.txt. */`
(`shipped_shell_file` in `web.rs`, from the file's `SHELL_NOTICES` row).
A comment before `"use strict";` keeps the file strict, and `/*!` keeps
it through minifiers. The committed files here stay as vendored, and the
engine's own files get no header.

## Notices

Every build writes `NOTICES.txt` beside the page (`shuyi-cli`'s
`notices` module). It lists:

- the crates compiled in: the build's own, as Cargo resolves it
  (`cargo tree` with the build's package, target and feature flags,
  `--no-default-features` included, normal edges only), so neither a dev-
  or build-dependency nor a crate only a feature left off brings; and
  from `cargo metadata`, the license files at the top of each crate's
  folder. The engine's crates
  get the engine's `LICENSE-MIT` and `LICENSE-APACHE`. Another crate
  with no file gets the standard text of each license it declares that
  the tool can write (Apache-2.0, and MIT with its authors), and one
  left with none is listed anyway, with a warning;
- this folder's files, from `SHELL_NOTICES` in `web.rs`: each vendored
  script with its work, version, source and license text (the
  `*-LICENSE-MIT.txt` files here), and the engine's own files under the
  engine's licenses. A file added to `SHELL` without its row there, or a
  vendored one without its row in `THIRD_PARTY_ASSETS.md`, fails a test;
- the game's own license texts, each file whole, as `shuyi.ron`'s
  `notices` part names them (`notices: (texts: [...])`).

Then every text once, headed by the works it covers. The same inputs
give the same bytes. `index.html` links the file in its `<head>` with
`<link rel="license" href="NOTICES.txt">`, the way browsers and
crawlers look for a page's license.

## The link argument a game's binary needs

These plugins' `extern "C"` functions are written in JS and loaded into the
page at run time, not linked in. Without `--allow-undefined`, `rust-lld`
takes them for link errors instead of leaving them as wasm imports. A link
argument only reaches a binary from its own package's build script, so a
game's binary sets it in its `build.rs`:

```rust
fn main() {
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg=--allow-undefined");
    }
}
```

Not in `.cargo/config.toml`'s `rustflags`: a `RUSTFLAGS` variable (as CI
sets, for `-D warnings`) replaces those wholesale, which would silently
drop the flag.

A release build (`shuyi web --release`, and `shuyi export web
--release`) sets `CARGO_ENCODED_RUSTFLAGS` too: the flags already in it
or in `RUSTFLAGS`, then a `--remap-path-prefix` for the workspace,
each crate read by a path outside it, Cargo's and rustup's homes and the target folder, so the `.wasm` holds
no path of the build machine (ADR-0058). That variable also wins over a
game's `rustflags` in `.cargo/config.toml`, which these builds don't
get. The built `.wasm` is then searched for the home folder, Cargo's
home and the game's folders, and refused with `SH3009` if one is there.

## Vendored `mq_js_bundle.js`

Every workaround of the bundle and of the plugins' loader (the local
patch below, `index.html`'s `register_plugin`, its audio, focus and key
backstops, its canvas context, the wheel's sign in `pointer.rs`, `--allow-undefined`) and
every miniquad plugin here has its row in
[`crates/app/WORKAROUNDS.md`](../../app/WORKAROUNDS.md), with what removes
it; `cargo xtask check-pins` rule 6 keeps that register whole.

- Source: https://github.com/not-fl3/macroquad, `js/mq_js_bundle.js`.
- Version: the `macroquad` the workspace pins exactly:
  - Pinned: `macroquad = "=0.4.16"` (miniquad `=0.4.11` follows, exact in
    macroquad's own manifest).

  The bundle is one file, so it still carries the `macroquad_audio` plugin
  of quad-snd, macroquad's sound, which no build calls since ticket 3079.

  `cargo xtask check-pins` rule 5 fails a requirement that isn't exact or
  names another version than these lines and `notices.rs`'s row (ticket
  3346): a game's own `Cargo.lock` would otherwise take a newer macroquad
  while `shuyi web` writes this loader, whose `gl.js` part refuses another
  miniquad at load.
- **No git tag `v0.4.16` exists in the macroquad repo** (its tags jump from
  `v0.4.14` straight to `v0.4.1x`+ series releases that were published to
  crates.io from untagged commits). Vendored instead from the exact commit
  crates.io recorded for that release, `5e9b5ca912ac65962c05c0da842a4a70eaae34b9`,
  found in the published crate's `.cargo_vcs_info.json` and verified
  byte-for-byte identical to `js/mq_js_bundle.js` at that commit on GitHub.
- License: MIT (macroquad is dual MIT/Apache-2.0; the license text is
  committed at [`mq_js_bundle-LICENSE-MIT.txt`](mq_js_bundle-LICENSE-MIT.txt)).
- **Local patch** (ticket 3307): `window.ondrop` sizes a dropped file's
  name by its UTF-8 bytes (`new TextEncoder().encode(name)`, copied in
  with `set`) instead of `name.length`, its UTF-16 length, which cut a
  name beyond ASCII (`niño.txt`) short. Upstream has the bug in
  miniquad's `js/gl.js` too. Re-apply it when re-vendoring, unless
  upstream has fixed it; the test
  `a_dropped_files_name_is_sized_in_utf8_bytes` fails if it is lost.
- **Local patch** (ticket 4167,
  [ADR-0269](../../../docs/adr/0269-a-web-frame-not-due-runs-nothing.md)):
  `animation()` asks the wasm's `shuyi_frame_due` (`shuyi-app`'s
  `pacing/web.rs`) and calls `frame()` only when it answers 1, when a wasm
  lacks it, or when the canvas was cleared since the last frame:
  `canvas_cleared`, set beside each write of the canvas's size (`resize()`
  and `sapp_set_window_size`). It asks for the next animation frame either
  way. Re-apply it when re-vendoring, at every place the new file writes
  the canvas's size; the test
  `the_page_asks_whether_a_frame_is_due_before_it_runs_the_game` fails if
  it is lost.

When bumping the `macroquad` crate version, re-vendor this file from the
matching tag (or commit, if no tag exists) and update this note. The
bump comes as Dependabot's `backend` group, which moves macroquad,
miniquad, the `quad-*` crates, `sapp-jsutils` and `gilrs` together (the
`dependency-upkeep` skill, ADR-0037).

## Vendored `sapp_jsutils.js`

- Source https://github.com/not-fl3/sapp-jsutils, `js/sapp_jsutils.js`.
  Version: the `sapp-jsutils` crate `shuyi-app` pins exactly
  (Pinned: `sapp-jsutils = "=0.1.7"`, `check-pins` rule 5); the file ships inside the published crate itself
  (`js/sapp_jsutils.js`), so it was copied straight from there rather than
  from GitHub. License: dual MIT/Apache-2.0 per the crate's `Cargo.toml`;
  upstream ships no `LICENSE` file at all, so the standard MIT text was
  reconstructed with the crate's declared author as copyright holder,
  committed at [`sapp_jsutils-LICENSE-MIT.txt`](sapp_jsutils-LICENSE-MIT.txt).
- `index.html` loads it before the engine's plugins that use it, and before
  `mq_js_bundle.js`'s `load(...)` call.

When the `sapp-jsutils` crate moves, re-copy `sapp_jsutils.js` from the new
version of the crate and update this note. It comes in Dependabot's
`backend` group.

## The engine's own `storage.js`

- Written from MDN's Web Storage API pages (`Window.localStorage`, and
  `Storage`'s `getItem`, `setItem`, `removeItem`, `key` and `length`), its
  IndexedDB API and `StorageManager` pages, and
  its `TextEncoder` and `TextDecoder` pages (ticket 3033, ADR-0021 §2). It
  replaced the vendored `quad-storage.js`.
- It and `crates/app/src/storage/web.rs` list the same `shuyi_storage_*`
  functions and the same plugin version, and it answers the error codes
  `crates/app/src/storage/local_storage.rs` reads: `shuyi-cli`'s tests fail
  otherwise. Bump both versions when the functions change.
- **Strings cross as UTF-8 bytes** in the wasm memory. Rust passes a
  pointer and a length for each string it gives. For a string it asks for,
  it lends a buffer: the plugin writes the string there if it fits and
  answers its length either way, so a length larger than the buffer means
  "ask again with one this big".
- **`localStorage` that throws** (storage turned off, a sandboxed frame,
  the quota full) never throws through the frame: each function answers a
  code below 0 (`-2` blocked, `-3` full, `-4` anything else, `-5` too large
  for `localStorage`, `-6` saves this page can't read; `-1` is "no such
  key"), and the game gets a `StorageError::Backend` saying which, and
  plays on.
- **Writes to `localStorage` are synchronous:** `setItem` and `removeItem`
  run inside the call, so a save made in a `pagehide` or
  `visibilitychange` handler is kept.
- **Saves that outgrow it** (a value over `LIMIT`, 1 MB, or a full
  `localStorage`) move to IndexedDB, once
  ([ADR-0278](../../../docs/adr/0278-web-saves-move-to-indexeddb-when-they-outgrow-localstorage.md)
  has the layout, the order of the writes and what a failure does).
  `index.html` starts the game through `shuyi_storage_ready`, once the
  database is read, or after five seconds.
- **It asks the browser to keep the storage**
  (`navigator.storage.persist()`) at the first write, once for the site,
  unless `GameData::PERSIST_STORAGE` is `false`, and logs the answer. It
  reads `navigator.storage.estimate()` before the game starts.
- Keys are stored as they always were, the game's prefix and the key
  (`<name>/<key>`), so saves made through `quad-storage` still load.
- `index.html` loads it after `mq_js_bundle.js` (it calls the bundle's
  `miniquad_add_plugin`) and before `load(...)`.

## The engine's own `player-files.js`

- It and `crates/app/src/player_files/web.rs` list the same `shuyi_*`
  functions (`shuyi_offer_file`, `shuyi_ask_for_file`,
  `shuyi_file_answer`) and the same plugin version: `shuyi-cli`'s tests
  fail otherwise. Strings and bytes cross as `sapp_jsutils.js`'s objects,
  so `index.html` loads it after that file, and before `load(...)`.
- `shuyi_offer_file` makes a `Blob` of the text it is handed and clicks a
  temporary link: a download, which lands where the browser says.
- `shuyi_ask_for_file` clicks a hidden `<input type="file">` with the
  game's extensions in `accept`. A browser opens it only shortly after the
  player pressed something (transient user activation, about 5 seconds):
  where `navigator.userActivation` says there was none, it answers 0 and
  the game hears the ask refused. The input's `change` reads the file's
  bytes (`File.arrayBuffer()`), refusing one over the size it was handed
  unread, and its `cancel` (Chromium 113, Firefox 91, Safari 16.4) says
  the player closed it. The answer waits until the game polls
  `shuyi_file_answer`, once a frame while an ask is open; Rust checks the
  bytes are UTF-8.
- The web never quits, so a debug build's session saves only when the debug
  menu asks, through `shuyi_offer_file`.

## The engine's own `page-files.js`

- It and `crates/app/src/page.rs` list the same `shuyi_page_*` functions
  and the same plugin version: `shuyi-cli`'s tests fail otherwise. Strings
  cross as `sapp_jsutils.js`'s objects, so `index.html` loads it after
  that file, and before `load(...)`.
- **What a page writes:** each file in `sessionStorage` under
  `shuyi-page-file:<path>`, `<path>` the file's path in the game's
  project (`files/stage.map`), its text the file's. Only a page of the
  same origin can write it; it lasts as long as the tab and survives a
  reload, and a read is synchronous, so the game has the files before its
  first frame. To run the game on new files, write them and reload the
  game's page (or its frame). The files are text: a picture or a sound
  can't come this way.
- **What the game does with them:** `shuyi_app::page::page_layer("files",
  limits)` reads those under `files/` into a layer, at the path after it,
  shown as `files/stage.map` in problems, as `cargo shuyi check` shows the
  game's own. A file over `PageLimits::per_file` (256 KiB unless the game
  says), the files over `in_all` (1 MiB) together, or a bad path, and the
  game gets an error naming it. A page with storage turned off holds no
  files. Hello, Grid lays the layer over its own files when its data loads
  with it, and plays its own files otherwise; so does every game on the
  short path, in `shuyi_app::run_game` (ticket 2820), which reports for
  it.
- **What comes back:** `page::report(text)`, the game's problems with the
  files, one a line (`files/stage.map:11:6: 'X' is not in the legend`),
  or the empty text when they load. In a frame whose parent has the page's
  origin, the parent gets `{ kind: "shuyi-report", text }` by
  `postMessage`, at that origin only; with no such parent, the console
  gets `text` with `console.info`.
- **A check the page asks for** (ticket 2828, ADR-0117): a page writes a
  check's name under `shuyi-page-check`, and `page::page_check()` reads it
  (`None` for none, and on every other target). `page::report_check(&report)`
  sends the parent `{ kind: "shuyi-check", name, passed, text }` the same
  way, or the console has it. `shuyi_app::run_game_checked(game, checks)`
  does both for a game on the short path: after the report, when the page
  asks for a check and the files load, it runs that check of `checks` on
  the game's data, and plays on. The book's steps run their exercises'
  checks so.

## The engine's own `pack-file.js`

- It and `crates/app/src/pack_file.rs` list the same `shuyi_pack_file_*`
  functions and the same plugin version: `shuyi-cli`'s tests fail
  otherwise. Strings cross as `sapp_jsutils.js`'s objects, so
  `index.html` loads it after that file; bytes are written straight into
  the game's memory.
- **Before the game starts:** `index.html` preloads `%WASM%` in its head
  (`<link rel="preload" as="fetch" crossorigin>`, the fetch miniquad's
  `load` makes, so `load` takes it over), and ends with
  `shuyi_fetch_pack("%PACK%", function () { shuyi_storage_ready(function () { load("%WASM%?v=%BUILD%"); }); })`,
  once `shuyiShell.start` allows it. With no
  name the game starts at once; otherwise once the pack's header and index
  have arrived (the header's bytes 20 to 24 are the index's length), or
  the fetch has ended or failed, whatever came of it
  ([ADR-0128](../../../docs/adr/0128-asset-memory-bytes-handed-out-a-pack-read-file-by-file-folders-as-groups.md)
  §6).
- **The stream:** a plain GET read with `response.body.getReader()`, no
  `Range`, so any host serves it; with no body stream, the whole response
  at once. Each chunk waits in a queue until the game takes it, and then
  is dropped: the page keeps no copy of the pack.
- **What the game reads:** `shuyi_app::pack_beside_program(name, stamp)`
  reads the pack's index from the queue (`shuyi_pack_file_take`, which
  writes at a pointer and length the game gives), or, when the page has
  none, what the fetch said (`shuyi_pack_file_problem`: an HTTP status,
  a network error, or that the page named no pack), as its error. A
  packed game shows it in place of the game
  ([ADR-0110](../../../docs/adr/0110-desktop-and-web-exports-ship-a-baked-pack-beside-the-program.md)).
  Between frames `shuyi-app` takes the rest into the pack's source; once
  the body has ended (`shuyi_pack_file_ended`) short of the pack's length,
  or the fetch broke, the source is failed and its missing files say so.
- A page that fills in `index.html` by hand (CI's render card and sound
  probe) writes nothing for `%PACK%`.

## The engine's own `gamepad.js`

- Exposes the connected pads to `crates/app/src/pads/web.rs` as
  its `shuyi_pad_*` functions. The two files must list the same functions
  and the same plugin version (`VERSION` here, `PLUGIN_VERSION` there):
  `shuyi-cli`'s tests fail otherwise. Bump both versions when the functions
  change.
- Only pads the browser reports with `mapping === "standard"` are listed.
  All the rules (sticks as directions, the Switch-style Confirm / Cancel
  swap, several pads as one) are in Rust.
- Browsers don't report a pad until one of its buttons is pressed while the
  page has focus.
- In an iframe, browsers only allow the Gamepad API if the frame has
  `allow="gamepad"`. If a host's frame lacks it, `getGamepads()` throws and
  the plugin reports no pads; the keyboard still works.
- `index.html` loads it after `mq_js_bundle.js` (it calls the bundle's
  `miniquad_add_plugin`) and before `load(...)`.

## The engine's own `mouse.js`

- Exposes the mouse's back and forward buttons (the events' buttons 3 and
  4, which miniquad's bundle hands the game as one `Unknown` button) to
  `crates/app/src/pointer/web.rs` as its `shuyi_mouse_*` functions, each a
  mask with bit 0 back and bit 1 forward: pressed since the last call,
  released since the last call, and down now. The two files must list the
  same functions and the same plugin version: `shuyi-cli`'s tests fail
  otherwise.
- A press counts on the canvas (`mousedown` there); its release counts
  wherever it happens (`mouseup` on the window). `index.html` cancels the
  browser's history step on their release over the canvas.
- `index.html` loads it after `mq_js_bundle.js` and before `load(...)`.

## The engine's own `lifecycle.js`

- Queues a code for `crates/app/src/lifecycle/web.rs`, which takes them
  with `shuyi_lifecycle_poll()` (0 when none waits) and gives the game
  `SystemEvent::Suspend` (1: the tab is hidden, or the page is left) and
  `SystemEvent::Resume` (2: it is shown again, or is back from the
  back-forward cache). Leaving a page fires both `pagehide` and
  `visibilitychange`: only the first counts. The two files must list the
  same functions, codes and plugin version: `shuyi-cli`'s tests fail
  otherwise.
- **A suspend runs one frame inside the browser's event**
  (`wasm_exports.frame()`), due or not. A hidden tab gets no animation
  frame, and the browser may drop it without another event, so a suspend
  left for the next frame would come too late. The game's hook saves in
  that frame, before the event returns.
- **So a save must start inside the event.** `storage.js` writes
  `localStorage` inside the call. Once the saves are in IndexedDB, it puts
  what waits in a transaction of its own on the same event, after this
  frame, and the browser finishes that one unless it is killed.
- While the game loads, the frame may not reach the game: the code waits
  for the first that does. A game that stopped on an error
  (`data-shuyi="error"`) gets no frame, so it saves nothing broken. What
  the frame throws is logged with `console.error`.
- A tab closed by the system without `pagehide` or `visibilitychange` (a
  crash, the power) saves nothing.
- `index.html` loads it after `mq_js_bundle.js`, before `load(...)`, and
  before `storage.js`: a page's listeners run in the order they were
  added, so what `storage.js` does on the same events comes after the
  game's save.
- Its cases are in `tools/web-check/js-tests/index.html`, and
  `check.py lifecycle` checks it in a game (*Checked in CI*, below).

## The engine's own `net.js`

- Exposes the browser's `WebSocket` to `crates/app/src/web_socket.rs` as
  its `shuyi_net_*` functions: open a socket to a URL (its `binaryType` is
  `arraybuffer`), read its state (0 connecting, 1 open, 2 closed), send a
  text or a binary message, read what the browser holds unsent
  (`bufferedAmount`), read the next received message's length and kind (0
  text, 1 binary) and take it, read how it closed, close it, and read the
  page's `location.hash` and `location.search`. The two files must list
  the same functions and the same plugin version (`VERSION` here,
  `PLUGIN_VERSION` there, 2 since ticket 1142): `shuyi-cli`'s tests fail
  otherwise.
- Strings cross as UTF-8 at a pointer and a length, never as
  `sapp_jsutils.js`'s objects. The Rust functions that take a pointer
  are `unsafe fn`, each called by one safe function.
- Received messages, text and binary, wait in each socket's one queue
  until the game takes them, a frame at a time; past 64 MiB waiting, of
  both kinds together and 64 bytes more for each message (so empty ones
  can't pile up), the socket is closed: `shuyi_net_close_code` reads
  1009, and `shuyi_net_close_reason` says why. A `shuyi-cli` test holds every message to the one
  `enqueue` that checks the cap.
- How a socket closed: `shuyi_net_close_code` is -1 until the browser's
  close event, 0 when it closed before it ever opened (a refused or failed
  connect: the browser tells the page no more), else the event's code,
  with its reason from `shuyi_net_close_reason`. A socket Rust closed is
  forgotten at once.
- A game's online play uses it through `shuyi_app::net::WsClient` (ticket
  1142, `shuyi-app`'s `net` feature), which `shuyi::net::connect` adapts:
  sends made before the socket opens wait in Rust and go when a frame sees
  it open, the outbound cap counts those and `bufferedAmount`, and the
  connect timeout is read on the loop's clock each frame. The page's
  `?server=<url>` (`shuyi::net::page_server()`) is read from
  `location.search`. Try it by hand against `cargo run -p shuyi-app
  --example ws-echo --features net -- <port>`, a page opened with
  `?server=ws://127.0.0.1:<port>`.
- The live link's page uses it (ticket 2522, ADR-0190): a debug build
  with `shuyi-app`'s `link` feature reads the hash, and with
  `#link=<host:port>&token=<token>` there dials `shuyi attach --serve`.
  Without it, nothing dials, and a game without the feature imports
  none of these functions.
- `index.html` loads it after `mq_js_bundle.js` and before `load(...)`.

## The engine's own `languages.js`

- Exposes the browser's languages (`navigator.languages`, else
  `navigator.language`), most preferred first, to
  `crates/app/src/languages/web.rs` as its `shuyi_lang_count` and
  `shuyi_lang_char` functions: a tag is ASCII, so it crosses one character
  code at a time, 0 past its end. The two files must list the same
  functions and the same plugin version: `shuyi-cli`'s tests fail
  otherwise.
- The game picks its first language from them while the player hasn't
  picked one (`FirstLanguage::System`, ticket 2349).
- `index.html` loads it after `mq_js_bundle.js` and before `load(...)`.

## The engine's own `sound.js`

- It and `crates/sound-out/src/sys.rs` list the same `shuyi_sound_*` functions and
  the same plugin version: `shuyi-cli`'s tests fail otherwise.
- **What it needs:** a secure context (HTTPS, or `localhost`), as `AudioWorklet`
  does. No cross-origin isolation, no special headers and no atomics: nothing is
  shared but messages. A page's Content Security Policy has to allow `blob:` in
  `script-src`, where its worklet loads from. Anywhere it can't run, the game goes on
  silently and says so once in the console.
- **The queue:** the comment at its top is the contract, and `crates/sound-out/src/web.rs`
  says it from the Rust side. `tools/sound-parity/ring_test.js` tests it under node,
  in CI's `sound-parity` job: its ring's indices wrapping, that nothing mixed
  after the gesture is lost while the context starts, that a page busy for
  35 ms just after the device starts doesn't run the worklet dry, and that an
  output the system took away comes back.
- **The lead:** the worklet is kept 4 blocks of 256 frames ahead (23 ms at 44.1 kHz),
  more each time it runs dry. For the first second the context plays after it
  starts, or after a hold lets go, it is kept 8 ahead: the device takes 512 frames a
  callback in Chromium, and a page is busiest as it starts, so with 4 a page late by
  25 ms there cut the first sound (ticket 2050).
- The `AudioContext` starts on the first gesture, as a browser asks: `sound.js`
  hears the page's keys, clicks and touches itself. Until then the mix runs on a
  timer and is discarded,
  so what plays keeps its place on the player's clock. From the gesture the mix waits
  for the device to start, so a sound played on that click is heard whole.
- **An output the system took away** (ticket 4825): Safari's context goes
  `interrupted` when a tablet's screen turns off, or says `running` while its
  clock stands still and nothing is heard. `sound.js` resumes such a context, after
  a suspend if its clock stands: four times over about two seconds once the page is
  shown or the loss is seen, then once at each key, click or touch. The mix waits
  two seconds, then is discarded, so the sounds of that time aren't heard together
  later. While the game is suspended, nothing starts the context.

## Loading and errors

A panel over the canvas, in the loading card's default colours, shows the
game's title, a bar and "4.2 of 18.0 MB" (1 MB is 1 048 576 bytes) while
the `.wasm` downloads, then "Starting". It goes when the game runs, and the
loading card takes over. Its markup is in `index.html`, so it is drawn
before any script; `shell.js` has the words and the logic.

- **For scripts,** `<html data-shuyi="…">` is `loading`, `starting`,
  `running` or `error`; with `error`, `data-shuyi-error` holds the code.
  The first error wins, and later ones only reach the console.
- **Errors** replace the bar with text the player can select: what
  happened, what to do, and the detail. `download`, `start` and `crash`
  also get a "Reload" button. No text names a key.

| Code | When | What the player reads first |
| ---- | ---- | --------------------------- |
| `file` | opened from disk | This page runs only from a web server, not as a file. |
| `wasm` | no WebAssembly | This browser can't run WebAssembly. |
| `webgl` | no WebGL 1, or no `OES_vertex_array_object` or `WEBGL_depth_texture` | This browser can't draw with WebGL here. |
| `download` | a status that isn't `ok`, or the network failed | The game's file didn't download. |
| `start` | the program failed to compile, link or start | The game didn't start. |
| `crash` | a `WebAssembly.RuntimeError` (a Rust panic aborts with one) | The game stopped because of an error. |

The first three are checked before the loader runs, so the bundle's own
`alert` is never reached. The bundle gives no progress and only logs its
errors, and it stays upstream's, so `shell.js` works around it from
outside (the move to `wasm-bindgen`, ticket 3330, carries `shell.js`
over):

- `window.fetch` is wrapped: only the fetch of the `.wasm` gets a new
  response that counts the bytes as `compileStreaming` reads them.
- That response is typed `application/wasm`, which `compileStreaming`
  demands, so a host that sends another type still works.
- The count is against `%WASM_BYTES%`, not `Content-Length`, which is
  smaller when the host compresses. A copy of `index.html` that leaves the
  placeholder in counts nothing, and the line says "Loading".
- `WebAssembly.instantiate` and `instantiateStreaming` are wrapped, to
  tell when the game runs; `console.error` is wrapped, as the loader logs
  its failures there.

### The page names its build

Every file of a build has a fixed name, so a browser's cache could pair an
old script or `.wasm` with a new pack. The page puts `?v=` and the build's
name (12 hex digits of the digest of the `.wasm`, the pack and the shell's
files) on each script's address, the `.wasm`'s and the pack's. The files'
names on disk stay. How long hosts cache them wasn't measured.

## Putting a web build online

Checked on 2026-12-26.

- **Any static web server, and GitHub Pages:** serve the folder as it is.
  The type the host sends `.wasm` with doesn't matter.
- **itch.io:** upload the zip `shuyi export web` writes,
  `dist/export/web/<program>-<version>-web.zip`, with `index.html` at its
  root, and mark it to be played in the browser. Set the embed's size on
  the project's page. itch can add a fullscreen button, which fullscreens
  its own frame. Its page on [HTML5
  games](https://itch.io/docs/creators/html5) says file names are
  case-sensitive and at most 240 characters with their path, and limits a
  zip to 1 000 files, 500 MB unpacked and 200 MB a file.
- **A frame on another site:**

  ```html
  <iframe src="YOUR-GAMES-ADDRESS/index.html"
          allow="autoplay; fullscreen; gamepad"></iframe>
  ```

  `autoplay` lets sound start without a second click where the browser
  allows it, `fullscreen` lets the game's Fullscreen setting work, and
  `gamepad` lets it see controllers. Keys reach the game once the frame
  has the focus, usually after a click into it.
- Fullscreen comes from the game's Fullscreen setting and its shortcut,
  not from the page. Leaving it with the browser's own control leaves the
  setting as it was (ticket 3062).

## Building and running

```
shuyi web [--release] [--<feature>...]
```

Builds the game's binary for `wasm32-unknown-unknown` (each `--<feature>`
turns on a feature `web.features` lists) and packages it with the shell. With
`--release` it builds the binary stripped (`CARGO_PROFILE_RELEASE_STRIP=true`)
and runs `wasm-opt -Oz --strip-debug --strip-producers` on it, with an
`--enable-<feature>` for each Wasm feature the pinned Rust turns on (a
stripped binary has no `target_features` section to read them from; a test
keeps the list equal to `rustc --print cfg`'s), then refuses a
binary that still holds a `name` or `producers` section; without `wasm-opt` on
`PATH` it prints a warning naming it and how to install it, and skips that
step, as it does when `wasm-opt` fails, saying why. On Windows it gives a
`wasm-opt.exe` the `libstdc++-6.dll` it needs (`src/wasm_opt.rs`). A release
`shuyi export web` fails instead, before it compiles the game, unless `shuyi.ron`'s
`export` part says `wasm_opt: optional`. Writes `NOTICES.txt` beside the page.
Prints the output folder and the wasm binary's size. Serve that folder over HTTP (any static file server; the
WASM binary must not be opened as a `file://` URL).

The package is made whole in `<web.dist>.staging` beside the folder, then
replaces everything in `web.dist`: a file left there is deleted by the next
build, and a build that fails leaves the last one as it was. The folder
itself stays, so a server running in it keeps serving. A `web.dist` that
holds the project, the binary, the music or voice sources, a `.git` or a
`Cargo.toml` is refused, since replacing it would destroy them.

`shuyi export web` runs that build, then copies the folder into its package.
It refuses an export folder inside `web.dist`, and a file in the package that
the build doesn't make (`current_files` in `web.rs`), by its path. A file
copied in after `shuyi web`, as CI does with `capture.ron`, is for checking
that folder and never reaches an export.

## Checked in CI

CI's `web-render` job (ticket 2019, [ADR-0053](../../../docs/adr/0053-the-web-build-checked-in-headless-chromium-playwright-for-python-and-a-capture-mode-that-logs.md)) opens web builds in headless Chromium
with [`tools/web-check/check.py`](../../../tools/web-check/check.py)
(Playwright for Python). It serves the folder on `127.0.0.1` and records
every console message, page error and failed request (a status of 400 or
more, `/favicon.ico` aside). In order:

1. `check.py fixtures`: the eight pages in `tools/web-check/fixtures/`
   must fail, naming a console error, a missing `.wasm`, a canvas of
   one colour, a right click that opens the browser's menu, frames that go
   black after the first picture, a sound the browser never answers about, a
   frame of 200 ms and a sound output opened late.
2. `check.py js-tests crates/cli/web` (ticket 3598): the shell's JS tests,
   [`tools/web-check/js-tests/index.html`](../../../tools/web-check/js-tests/index.html),
   served at `/js-tests/` beside this folder's files. The page loads each
   plugin under test over stubs of what it calls (`miniquad_add_plugin`,
   `wasm_memory`, a fake `WebSocket`) and logs a line a case, `js-test: ok
   <name>` or `js-test: FAIL <name>: <why>`, then `js-test: done`. A
   `FAIL`, a console error, a page error, a failed request or no `done`
   fails it. `net.js`, `mouse.js` and `storage.js` have cases (`storage.js` over
   the browser's own storage); a plugin gets its own when a
   ticket changes it. Plain JS, with no npm and no framework. The job runs
   the checker's `unittest`s first: `test_js_coverage.py` (V8's ranges to
   lines, and lcov) and `test_check.py` (no request leaves the folders the
   page is served from).
3. `check.py boot` on every example `pages.yml` publishes (each one whose
   `shuyi.ron` has a `web` part), built with `cargo shuyi web --release`:
   the page must reach `data-shuyi="running"`, then five seconds of frames, then it fails on a console error, a page error,
   a failed request, a canvas of one colour, a WebGL context with
   antialiasing, alpha or depth (ticket 4166), or a right click or a back or
   forward button over the canvas that the browser acts on: `index.html`
   cancels them, as the game binds those buttons (ticket 2415,
   [ADR-0213](../../../docs/adr/0213-the-mouses-other-buttons-and-the-modifiers-are-keys.md)).
   It fails too while the browser hasn't answered about a sound it was asked
   to decode, 20 seconds after that: such a sound never plays.
   With `--no-black` it also reads the canvas after each frame that painted
   it, and fails on one of a single colour in the three seconds after the
   first picture, or in the first ten such frames if they take longer
   (ticket 4173,
   [ADR-0267](../../../docs/adr/0267-the-browser-asked-about-every-sound-at-once.md)).
4. The same page with `var register_plugin;` taken out must fail (the
   error game ticket 0225 fixed).
5. `check.py frame` on Hello, Grid's page (ticket 3505): a site on
   another origin adds it in a frame (shown at once, or late) and
   fullscreens the frame, and in each case a key pressed with no click
   must reach the canvas. A copy that takes no focus on the fullscreen's
   resize must fail. Headless Chromium gives its pages focus, so the frame
   shown late passes there even without the fix; that case was checked by
   hand in Chrome and Edge (the ticket's Completion notes).
6. `check.py capture` on Hello, Grid's capture build (`cargo shuyi web
   --release --capture`, its `capture/frames.ron` beside the page as
   `capture.ron`) and on the render card (`shuyi-app`'s `render_card`
   example built for `wasm32-unknown-unknown` with `capture`, beside this
   folder's `index.html` and scripts, at `--size 896x784`, 3.5 times the
   card, so it is drawn at a whole scale and at a fraction). A capture
   build runs its plan, reads the canvas in WebGL and compares it with the
   raster inside the page, and logs a line per capture to the console:
   `shuyi-capture: ` and its line of `capture.txt`, an error when it fails.
   It stops at the first failure, logs `shuyi-capture: done` and keeps
   that frame on the page. `check.py` waits for `done` (two minutes at
   most) and fails on a console error.
7. `check.py due` on Hello, Grid's page (ticket 4167), its saved frame cap
   30. It drives the page's animation loop and its clock by hand, as a
   60 Hz display does, and counts each frame's draw calls and clears: every
   other frame runs the game and paints, and the others paint nothing. A
   key and a mouse button pressed and let go between two of the game's
   frames do what they do frames apart, in their order; a resize is painted
   in the next frame, due or not; the title left alone rests (ticket 3345),
   so one frame in three runs and paints until a key; and a wasm without the export runs in
   every frame. A copy whose loop doesn't ask must fail. It picks the
   cap, and a button for Confirm, in the game's saved settings and keys
   (`DUE_SAVED`), so a change of their saved form changes it.
8. `check.py lifecycle` on Hello, Grid's debug build (ticket 3043), which
   logs the system's events. It hides the page and shows it, then leaves it
   and comes back, with the browser's own events made by hand: the game
   must hear `Suspend` before each event returns, and `Resume` once after.
   A copy whose plugin runs no frame must fail.
9. `check.py boot --max-frame 50` on Snake with 40 made sound files, six of
   them 40 s long (`tools/web-check/many_sounds.py`, ticket 4634): the game
   runs while they load. After the game's first frame, the first with more
   colours than the loading card's two, no frame may hold the page for over
   50 ms, no two may start over 250 ms apart, and the sound output may not
   open. A page that is only too slow is opened again in a new browser, three
   times in all, and fails if it is so each time (ticket 4751): a slow machine
   of GitHub's leaves gaps in which the game does nothing. The step's log has
   the first frame's own time, the longest frame and the longest gap.

The `web-tutorial` job (ticket 3502,
[ADR-0224](../../../docs/adr/0224-the-tutorials-web-builds-boot-in-a-job-of-their-own.md))
runs `check.py boot` on every step of the book's project, built as
`pages.yml` builds it: `cargo shuyi web --release` in its copy with its
exercises' checks (`cargo xtask exercises --copy`). It runs beside
`web-render`, in two legs of every other step, and each leg builds its
steps in one folder, as a release web build's flags name the folder it
is built in.

Each page's canvas (`page.png`) and console (`console.txt`) are uploaded
as the job's artifact, and the consoles are in its summary.

**JS coverage.** `js-tests`, and `boot` with `--coverage <file>`, measure
the plugins' lines as V8 runs them: precise block coverage over Chromium's
DevTools protocol (`Profiler.startPreciseCoverage` with `callCount` and
`detailed`, read back with `takePreciseCoverage`; Playwright for Python
has no `page.coverage`). [`js_coverage.py`](../../../tools/web-check/js_coverage.py)
turns V8's ranges, which count UTF-16 units, into a count a line, and
merges each run into one lcov file, its paths from the repository's root
(`crates/cli/web/net.js`). A script counts only when its name and its
bytes are those of a file of this folder. The job writes
`target/web-check/js-coverage.lcov` from `js-tests`, the sound plugin's tests
under node (`NODE_V8_COVERAGE`, then `js_coverage.py node`), the examples' boots
and the packed export's, and hands it to the `coverage` job, whose
SonarCloud scan reads it (`sonar.javascript.lcov.reportPaths`). The two
vendored files are left out of the measure (`sonar.coverage.exclusions`);
no file of ours is.

What the runner needed: no GPU, so Chromium draws WebGL with SwiftShader
(`--use-angle=swiftshader --enable-unsafe-swiftshader`, always, so a
machine with a GPU gets the same pixels). Frames advance in the headless
page on their own. The captures match the raster exactly, within the
plans' own tolerance: the web needs none of its own.

A new console error is fixed, or added to `ALLOWED_CONSOLE_ERRORS` in
`check.py` with the reason it is harmless. Warnings never fail a page.

To run it yourself (Python 3; it isn't one of the local gates):

```bash
python3 -m venv .venv
.venv/bin/pip install --require-hashes -r tools/web-check/requirements.txt
.venv/bin/python -m playwright install chromium
.venv/bin/python tools/web-check/check.py boot examples/hello-grid/dist/web
.venv/bin/python tools/web-check/check.py js-tests crates/cli/web
.venv/bin/python -m unittest discover -s tools/web-check -p "test_*.py"
```

(`.venv\Scripts\` on Windows.) `--out <dir>` says where `page.png` and
`console.txt` go (`target/web-check/<mode>` unless given), `--coverage
<file>` the lcov file `boot` and `js-tests` merge into
(`target/web-check/js-coverage.lcov` for `js-tests` unless given; delete
it to start over), `--seconds N`
how long `boot` runs, `--no-black` as above, `--size WxH` the page's size (`784x784`, Hello,
Grid's window, unless given). `tools/web-check/requirements.txt` is made
from `requirements.in` by hand with `pip-compile --generate-hashes
--strip-extras requirements.in` (pip-tools), every package pinned with its
hashes; Dependabot moves them weekly.
