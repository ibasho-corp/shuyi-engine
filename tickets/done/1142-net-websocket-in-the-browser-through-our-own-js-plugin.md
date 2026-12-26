---
id: "1142"
title: "Networking: WebSocket in the web build through our own miniquad JS plugin"
type: feature
milestone: "Engine: networking"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2522", "2617"]
nick_input: none
completed: 2026-12-03
---

# 1142 — WebSocket in the browser through our own JS plugin

> **Unparked** by Nick's decision of 2026-11-25 (`docs/decisions.md`): the next example game, trails, is played online, on the web as well as on desktop, so its browser client needs this. It was parked on 2026-10-14 with the rest of networking.

## Context

ADR-0006 §6, as amended by ADR-0155 (2613): real time over WebSocket in
the browser is built now, not left to 1147. macroquad's web loader doesn't use
`wasm-bindgen` (game ADR-0034), so crates like `ewebsock` and matchbox
can't run in our web build. The pattern that works is the one the
controller already uses: `crates/cli/web/gamepad.js`, a small miniquad
plugin. The plugin API is described at https://macroquad.rs/articles/wasm/.

- **From 2522 (done):** `crates/cli/web/net.js`, the plugin
  `shuyi_net` (`VERSION` 1, in every web build's shell), and
  `crates/app/src/web_socket.rs` (wasm32, compiled with `shuyi-app`'s
  `link` feature only: widen its `#[cfg]` in `lib.rs` to `link` or
  `net`). Its `pub(crate)` `WebSocket` has `open(url) -> Option<Self>`,
  `state() -> State` (`Connecting`, `Open`, `Closed`), `send(&str) ->
  bool`, `recv() -> Option<String>` and `close()`, and closes on drop;
  `page_hash()` reads `location.hash`. The JS queues received text
  messages per socket up to `MAX_QUEUED` (64 MiB) and closes the socket
  past it; an error or a close is only `readyState`, with no reason kept.
  The `extern` functions that take a pointer are `unsafe fn`, each called
  by one safe function. `shuyi-cli`'s tests
  `net_js_provides_exactly_the_functions_the_app_imports` (it lists the
  functions by name: add the new ones there) and
  `net_js_version_matches_the_app` hold the two files together. This
  ticket adds binary messages, close and error events, and the page's
  query string to that plugin and that type, and writes no second plugin.
- **2617** writes the native client: `shuyi_app::net::WsClient` (behind
  `shuyi-app`'s `net` feature, with its own `WsEvent`s and no
  `shuyi-net` dependency, since a default crate may not depend on a
  module), adapted to `shuyi_net::Transport` by the front door's
  `shuyi::net::connect`. On wasm32 it leaves a stub that returns
  `ConnectError::Unsupported`. This ticket replaces that stub with the
  browser's WebSocket, behind the same API, so `shuyi::net::connect`
  works on the web and a game's code is the same on both.
- **From 2617 (done):** the stub is `crates/app/src/net/web.rs`, an
  empty `enum Client {}` behind `WsClient`. `WsClient` itself counts
  `stats` and refuses sends after `close` or `Closed`, on every target,
  so the web `Client` writes `connect`, `send` (refusing past
  `WsOptions::outbound_cap` with `WsError::Full`), `poll` and `close`.
  `WsOptions::with_test_root` means nothing in a browser, which trusts
  its own roots. `shuyi::net::connect` and its adapter need no change.
- **2790** (the trails online client) reads the server's address from
  the page's `?server=` parameter first. This ticket gives it the
  reader.
- The browser has no UDP, so the web client talks only to a WebSocket
  server: 2616's `shuyi-server` (trails' rooms), or later 1141's relay.

## Nick input

None.

## Scope

**In:**
- **Binary messages in 2522's `net.js` and `WebSocket`**, beside its
  text messages: the socket's `binaryType` is `arraybuffer`;
  `shuyi_net_send_bytes(id, ptr, len)`; each received message keeps
  whether it was text or binary (`shuyi_net_next_kind(id)`), and the
  queue's byte cap counts both. Close and error events: the close code
  and reason are kept for `shuyi_net_close_reason`, and an error before
  open reads as a refused connect. Raise `net.js`'s `VERSION` and the
  Rust side's `PLUGIN_VERSION` together.
- **The page's query string:** `shuyi_net_query_len()` and
  `shuyi_net_query(ptr, len)` hand Rust `location.search` as UTF-8, as
  2522 hands over the hash.
- **`server_param(query: &str) -> Option<String>`**, a pure function
  compiled on every target (so native tests cover it), in `shuyi-app`:
  the `server` parameter, percent-decoded, accepted only as a `ws://` or
  `wss://` URL of at most 256 bytes; anything else is ignored and logged
  once. The front door exposes it as `shuyi::net::page_server()`, which
  is `None` on native.
- **The wasm32 `WsClient`**, in `crates/app/src/net/` behind the `net`
  feature, over the safe `WebSocket`: the same `connect`, `send`,
  `poll`, `close` and `stats` as 2617's native one, the same `WsEvent`s,
  polled once a frame. `connect` returns at once and `Open` or `Closed`
  arrives by `poll`; a connect that hasn't opened by its timeout closes
  with a timeout. It replaces 2617's stub.
- The `unsafe` boundary stays in `web_socket.rs` (2522's file with
  `#[allow(unsafe_code)]`); nothing else here is unsafe.
- **Rule 13:** the wasm32 client sits behind the same `net` feature,
  off by default. Measure the web build of `examples/snake`'s `.wasm`
  without `net` and with `shuyi/net` plus a throwaway call to
  `shuyi::net::connect` (not committed), and write both sizes in the
  completion notes and the feature's doc comment beside 2617's native
  numbers. `net.js` itself ships in every web build (2522), so also say
  how many bytes this ticket adds to it.
- A license header in `net.js` and a line in `THIRD_PARTY_ASSETS.md` if
  what this ticket adds borrows from any upstream file. It doesn't need
  one if it is all ours.
- **A dev echo server** to try it by hand:
  `crates/app/examples/ws-echo.rs` (needs `net`), the sync tungstenite
  echo server of 2617's tests as a small program on `127.0.0.1:<port>`.
- **Either order with 1145:** if 1145 is done, `net.js` already hands
  Rust the page's query for its `?join=` reader: read `server` from that
  same text and add no second call. If not, write the query hand-off
  here, and 1145 reads its `join` parameter from it.
- No `wasm-bindgen`, `js-sys` or `web-sys`, at any depth (`cargo tree
  --target wasm32-unknown-unknown`).
- The completion notes get a `Book:` line (2854) and a `Skills:` line
  (2855).

**Out (do not do):**
- WebRTC and WebTransport (1147);
- the plugin's text messages, its place in the web shell, and the live
  link over it (2522);
- the `?join=` invite reader, `--join` on native, the launch join token
  in `Setup`, and the lobby joining it (1145);
- trails' online screen and its address fallbacks (`server.ron` next to
  the page, the dev default): 2790;
- the native client (2617).

**Estimated size:** about 700 lines (code 350, tests 220, docs 130).

## Implementation steps

1. Read 2522's `net.js`, `web_socket.rs` and their `shuyi-cli` tests,
   2617's `crates/app/src/net.rs` and the front door's `net` module, and
   check whether 1145 is done.
2. Add binary messages, close and error events, and the query hand-off
   to `net.js` and `web_socket.rs`; raise the plugin version.
3. Write `server_param` and `shuyi::net::page_server`, with tests.
4. Write the wasm32 `WsClient`, replacing 2617's stub.
5. Write `ws-echo`, make a web build that connects (snake with the
   throwaway call), and open two tabs in the browser pane against it.
6. Measure the sizes; write the docs (the section on `net.js` in
   `crates/cli/web/README.md`) and the `Book:` and `Skills:` lines.

## Acceptance criteria

- [x] In the browser pane, two tabs of a web build open
      `ws://127.0.0.1:<port>` from `?server=` against `ws-echo`; each
      sends 100 binary messages and gets them back in order. A
      screenshot of both tabs goes in the PR.
- [x] Stopping `ws-echo` gives each tab a `Closed` event (a
      `Disconnected` through `shuyi::net::connect`).
- [x] A connect to a closed port gives `Closed` within the timeout.
- [x] `server_param` accepts `?server=wss%3A%2F%2F1.2.3.4%2Fplay` and
      ignores `?server=http://x`, an empty value, and one over 256
      bytes.
- [x] Text and binary messages share the queue's byte cap.
- [x] The web build has no `wasm-bindgen` anywhere in its tree.
- [x] The sizes with and without `net` are in the completion notes.
- [x] The completion notes have a `Book:` line naming 2854 and a
      `Skills:` line naming 2855.
- [x] The WASM build and all gates in the `run-gates` skill pass.

## Tests required

- Manual: browser pane, two tabs against `ws-echo`.
- Unit: binary and text messages through the Rust side's queue; close
  reasons; the plugin version check.
- Unit: `server_param` with the parameter, without it, encoded,
  malformed and too long (ignored, logged).

## Completion notes

- **`net.js`** (plugin `VERSION` 2, and `PLUGIN_VERSION` 2 in
  `web_socket.rs`): `binaryType` is `arraybuffer`; new
  `shuyi_net_send_bytes`, `shuyi_net_next_kind` (0 text, 1 binary),
  `shuyi_net_buffered` (`bufferedAmount`), `shuyi_net_close_code` (-1
  not closed, 0 closed before it opened, else the close event's code),
  `shuyi_net_close_reason`, `shuyi_net_query_len` and `shuyi_net_query`.
  Every received message goes through one `enqueue`, the only place that
  checks `MAX_QUEUED`, so text and binary share the 64 MiB cap (each
  message costing 64 bytes beside its own); past it
  the socket closes with 1009 and a reason that says so. All our own
  code, from MDN's pages, so no license header or `THIRD_PARTY_ASSETS.md`
  line. The file grows from 6,504 to 11,802 bytes (+5,298), in every web
  build.
- **`web_socket.rs`**: the extern block and `WebSocket` stay wasm32's,
  each import behind the feature that calls it (`link` the text send and
  the hash, `net` the rest), so a build imports only what it uses; the
  readers of the plugin's numbers (`Message`, `Closed`) are plain code,
  tested natively. `recv()` (the link's) passes over a binary message.
  The module is compiled with `link` or `net`.
- **The wasm32 `WsClient`** (`crates/app/src/net/web.rs`) replaces
  2617's stub: a `Link` over a small `Socket` trait, polled once a frame
  on the loop's clock (`pacing::seconds`). Sends made before the open
  wait in Rust and go, in order, when a poll sees it open; the outbound
  cap counts those plus `bufferedAmount`. A close before the open is
  `WsClose::Refused` (the browser gives the page no reason), no open by
  the connect timeout `TimedOut`, codes 1000, 1001 and 1005 `Normal`,
  any other code `Error("the link closed with code N[: reason]")`.
  A socket seen closing before any poll saw it open holds what came
  until it has closed, so `Open` always comes before its messages.
  `close()` ends the link at the next poll; what came and wasn't polled
  is dropped (the plugin forgets a socket Rust closed). The tests drive
  `Link` with a fake socket on every target.
- **`server_param`** and **`page_server`** in `shuyi_app::net`, and
  **`shuyi::net::page_server()`** at the front door: the first `server`
  parameter, percent-decoded (`+` as a space, as a browser reads a
  query), taken only as a `ws://` or `wss://` URL with a host, a port
  (if any) from 0 to 65535, no fragment (the browser refuses one) and no
  space or control character, of at most `MAX_SERVER_PARAM` (256) bytes
  decoded; anything else is `None`, and the first passed over is logged
  as a warning (target `net`).
- **`ws-echo`**: `crates/app/examples/ws-echo.rs`, every connection
  echoed on a thread of its own, text as text and binary as binary.
- **Manual run** (on `5eed1c30`, the tip of `main`): snake's release web
  build with `shuyi/net` and a throwaway probe on its title (not
  committed), served on 127.0.0.1 and opened in two browser pane tabs
  with `?server=ws%3A%2F%2F127.0.0.1%3A7031` against `ws-echo 7031`.
  Each tab opened (frame 4 and frame 2), sent 100 binary messages of 204
  bytes and got the 100 back in order; stopping `ws-echo` gave each
  `Disconnected` with `Error("the link closed with code 1006")`. A page
  on the closed port read `Refused` at frame 2; one on
  `ws://10.255.255.1:7000`, which never answers, read `TimedOut` after
  the 5-second timeout. In the pane, the shipped `net.js` run against a
  fake `WebSocket`: a close before the open read 0. After the review
  charged each waiting message 64 bytes beside its own (as the native
  client does, so empty ones can't pile up), the same run on its final
  `net.js`: 40 MiB of text and 23 MiB of binary stayed open; 40 and 24
  closed the socket, with `shuyi_net_close_code` 1009 and its reason;
  1,048,576 empty messages fit, and the next closed it.
- **Rule 13, the sizes** (snake's release web build, `cargo shuyi web
  --release`, 2026-12-03; wasm-opt failed locally, so both before it):
  without `net` 3,608,098 bytes; with `shuyi/net` and a call to
  `shuyi::net::connect`, 3,626,313 (+18,215, about 18 KB). Beside
  2617's native +1,607,168 (Windows GNU) and +1,688,440 (Linux). Both
  are in the `net` features' comments (`shuyi-app`, `shuyi`). `net`
  stays off by default.
- **No `wasm-bindgen`**: `cargo tree -p snake --target
  wasm32-unknown-unknown --features shuyi/net -e normal` has no
  `wasm-bindgen`, `js-sys` or `web-sys` (nor `tungstenite` or `rustls`:
  they are native-only dependencies).
- **Deviations:** `shuyi_net_buffered` is a plugin function the ticket
  didn't name: the outbound cap needs what the browser holds unsent.
  The ticket's "close reason" is two calls, `shuyi_net_close_code` and
  `shuyi_net_close_reason`. 1145 wasn't done, so this ticket wrote the
  query hand-off (`web_socket::page_query()`); 1145's clause now says to
  read `join` from it. `ConnectError::Unsupported` stays (it is public
  and `#[non_exhaustive]`), now for no target.
- Handed over: 1145 (**From 1142**, the query reader), 2790 (**From
  1142**, what the web transport reports and how to try it), 2601's
  clause on `net.js`'s queue.
- Searched the game: `gh search code --repo ibasho-corp/visions-of-shuyi
  'net::connect'` and `'net.js'` find only its pin notes and ticket
  0053; the game turns on no `net`, so nothing in it changes.

Behaviour: shuyi-app, shuyi: on the web, `WsClient::connect` and `shuyi::net::connect` now dial the browser's WebSocket instead of returning `ConnectError::Unsupported`.
Behaviour: shuyi-cli: every web build's `net.js` is plugin version 2, larger by 5,298 bytes.
No break: the public API only gains `shuyi_app::net::{server_param, page_server, MAX_SERVER_PARAM}` and `shuyi::net::page_server`.
Book: none, the book's chapter on online play is 2854's, which covers `connect` and `page_server` on both targets.
Skills: none, the skill pack's teaching of online play and `shuyi::net` is 2855's.
Size: 1,629 counted lines, finished and tested before the count passed 1,500, with no **Split:** point in the ticket; about 600 of them are the unit tests the ticket lists (the client over a fake socket, the plugin's readers, `server_param`), and the four parts (the plugin, its Rust side, the client, the reader) only work together in a browser.
- **SonarCloud's quality gate fails this PR** at 27.7% coverage on new
  code: CI measures no JS coverage, so `net.js`'s 73 new lines count as
  uncovered, and this PR's new Rust is almost all in `crates/app`, which
  Sonar leaves out. The gate isn't weakened to pass it; 3598 measures the
  web shell's JS coverage in CI, with tests of `net.js`'s cases.
Follow-ups: 3598
