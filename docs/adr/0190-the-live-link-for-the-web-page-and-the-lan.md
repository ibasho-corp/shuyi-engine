# ADR-0190: The live link for the web page and the LAN: the page dials out over a WebSocket to a bridge in shuyi, and a device listens on every interface behind its token

- **Status:** Accepted
- **Date:** 2026-12-02
- **Related tickets:** 2522 (this: the page's plugin, the bridge, the
  page's messages), 3734 (the LAN setting and the Steam Deck's steps,
  split from 2522), 2521 (the live link), 1142 (binary messages and the
  web `Transport` over the same plugin), 2528 (`shuyi web --serve`), 3012
  and 3013 (the Steam Deck), 2617 (the native WebSocket client)
- **Extends:** ADR-0047 §2 (its two later transports) and §5 (loopback
  and a token)
- **Governs:** `crates/cli/src/contract/attach/serve.rs`,
  `crates/app/src/web_socket.rs`, `crates/app/src/link.rs`,
  `crates/platform/src/link.rs`, `crates/cli/web/net.js`

## Context

- **ADR-0047 names two later transports** for the live link's JSON lines:
  a WebSocket the web page dials out on, and every network interface for
  a device on the LAN. Its listener binds `127.0.0.1` only, and its
  server (`shuyi_platform::link::Server`) touches no device, so any
  backend can carry its lines.
- **A page can't listen.** A browser page can only dial out, with a
  WebSocket. The web build has no `wasm-bindgen` (game ADR-0034): a
  browser API reaches Rust through a miniquad JS plugin of our own, as
  controllers (`crates/cli/web/gamepad.js`) and saves (`storage.js`) do,
  passing strings and bytes at a pointer and a length (ticket 3346).
- **The engines we compare with reach a game on another device**: Godot's
  remote debugger connects to a game deployed to another device, and a
  web export connects back to it over a WebSocket; Unity's Profiler
  attaches to a development build by its address.
- **A page served by a site can dial `127.0.0.1`.** Browsers send the
  page's `Origin` with a WebSocket's handshake and leave it to the server
  to check. A bridge that trusted loopback alone could be driven by any
  site the developer has open.
- **`tungstenite` is in `Cargo.lock`** already (0.30, MIT OR Apache-2.0,
  `shuyi-app`'s `net` feature, ADR-0155), with a sync server handshake
  behind its `handshake` feature and no TLS of its own.
- **A Steam Deck runs a Linux build** (3012), started from Steam: its
  launch options set the environment, and its log is hard to read there.

## Decision

1. **The page dials out to a bridge in `shuyi`.** `shuyi attach --serve
   [--port P] [--origin <url>]` listens on `127.0.0.1:P` (0, a free port,
   by default) and prints, first, the hash to open the page with:
   `#link=127.0.0.1:<port>&token=<token>`, the token 128 bits from the
   system as hex, as the native listener makes one. A web build with
   `shuyi-app`'s `link` feature and debug tools reads its page's
   `location.hash` when it starts, and only with `link=` and `token=`
   there does it dial `ws://<host:port>/`; without them, or with bad
   ones, it opens nothing. If the socket fails or closes, it logs why and
   doesn't dial again: reload the page.
2. **The lines are ADR-0047's, unchanged, one a message.** The page's
   first message is its own `Page::Hello { token, link, game }`; then it
   runs the link's `Server` over the bridge's messages, read before the
   frame and answered after it, as the native listener does. The page's
   own messages to the bridge are `shuyi_platform::link::Page`, tagged by
   `page` (`hello`, `close`, `detached`); every other message it sends is
   an answer line for the client. The bridge's own line to the page is
   `Request::Detached`: its client went, and the server waits for a new
   hello (`Handled::Detached`), which the page acknowledges with
   `Page::Detached`. The bridge queues the `Detached` in the same lock
   that frees the client's place, drops what the page sends until the
   acknowledgement (it was for the client that went: a late answer, a late
   `Page::Close`), and holds the next client's hello until then, since the
   page's messages carry no client of their own. When the page's server
   closes a client (`Handled::Close`), the page sends the line it was
   given, then `Page::Close`, and starts a new server; the bridge lets the
   client go and sends `Detached` there too, so what the client sent
   before can't close the next one. A native build never
   sees either, so `link::VERSION` doesn't change.
3. **The bridge holds the security.** It binds loopback only. A page's
   handshake must carry an `Origin` of `http://127.0.0.1` or
   `http://localhost` at any port, or exactly the one `--origin` names,
   or it gets 403; its first message must be a `Page::Hello` with the
   token and this `shuyi`'s link version, or it is closed. A client's
   hello is checked by the bridge itself (the token, the version, as the
   native listener's server checks it), before any line reaches the page.
   One page and one client at a time: a second of either hears `busy`; a
   client with no page attached is told to open the page and closed; the
   client of a page that goes is closed with an error saying so; a
   client that stops reading is let go after 10 seconds of a blocked
   write, and at most 16 connections may be saying who they are at once,
   each closed if it hasn't within 10 seconds. A client that sends the
   bridge's own `detached` line is let go, and a page that hasn't
   acknowledged its client's going within 10 seconds is let go at the
   bridge's next turn (a write to it already blocked first waits out its
   own 10-second timeout). A native listener closes a client that sends
   `detached` at any point, as it closes a first line that isn't a hello.
4. **The bridge is threads and blocking sockets**
   (`crates/cli/src/contract/attach/serve.rs`): a tool, not a frame. It
   is `tungstenite` 0.30 with no default features and `handshake` only,
   the version and features `shuyi-app` already brings. It answers no
   contract operation and prints lines until it is stopped, so
   `AttachInput`, the schemas and `contract::VERSION` don't change, and
   `shuyi attach <address> --token <token>` and MCP's `link` reach a web
   build exactly as a native one.
5. **The plugin is `crates/cli/web/net.js`, named `shuyi_net`**, the
   engine's own, in every web build's shell, loaded after the bundle and
   before the game. Its Rust side is `crates/app/src/web_socket.rs`
   (wasm32 only), whose `extern` functions that take a pointer are
   `unsafe fn`, each called by one safe function with a `SAFETY`
   comment, under a safe `WebSocket` (`open`, `state`, `send`, `recv`,
   `close`). It carries text messages, queues what it receives up to
   64 MiB a socket and closes the socket past that, and hands Rust the
   page's hash. A `shuyi-cli` test keeps the two files' functions and
   versions equal. 1142 adds binary messages to the same plugin and type
   for a game's online play; no second plugin.
6. **The LAN is opt-in plain TCP behind the token.** A native debug build
   listens on every IPv4 interface (`0.0.0.0:<port>`) only when
   `SHUYI_LINK_LAN=<port>` is set, never by default; with both
   `SHUYI_LINK` and `SHUYI_LINK_LAN` set it logs an error and listens on
   neither. It logs its port, its token and a warning that any machine on
   the network with the token can read the build's frames and send it
   input. `SHUYI_LINK_TOKEN` sets the token where the log is hard to read
   (a Deck's launch options). For a home or office network: no TLS, and a
   firewall on the machine running the build may ask or need a rule. 3734
   builds it.
7. **Out:** a page on a public host dialling the developer's machine (the
   link is for local debug builds), the bridge on the LAN (it binds
   loopback, so a page opened from another machine has no link), a link
   in a web build without debug tools or in `shuyi export web`, `wss://`
   and the internet, finding builds on the LAN by themselves.

## Consequences

- An agent, or a developer, reads a web build's screens, log and canvas
  and presses its keys with the same `attach` and MCP tools as a native
  build's; the page's picture is the canvas, read as the capture mode
  reads it in WebGL (ADR-0053).
- The link's protocol stays one, tested on the headless backend; the page
  is a third carrier of the same lines, and the bridge's tests run it
  with a `tungstenite` client playing the page over the toy game.
- Every web build ships `net.js`, about 7 KB of script, used only by a
  debug link build until 1142; the game's `.wasm` imports none of it
  without the `link` feature.
- The page trusts the bridge it was pointed at: the hash is the
  developer's to give. A page opened with someone else's hash dials them;
  it only answers their requests, as a debug build on their own machine
  would.
- On the LAN the token is the only guard, in a debug build the developer
  started for that: a machine that sniffs the network can read it, which
  is why it is opt-in and says so when it starts.

## Alternatives considered

- **The page as the WebSocket server**: browsers can't listen.
- **The bridge in the build's own page through `wasm-bindgen`** (`web-sys`
  `WebSocket`): the web build's loader is macroquad's, without
  `wasm-bindgen` (game ADR-0034); a plugin of our own is the pattern it
  already uses.
- **macroquad's bundled `quad_net` plugin**: it is in the vendored bundle
  but unused, binary-first and not ours to change; 1142 needs our own
  queue, limits and close reasons anyway.
- **An HTTP bridge with long polling**: two requests a message, and the
  same origin rules to hold; a WebSocket carries one line a message both
  ways.
- **The bridge as a contract operation**: it runs until stopped and
  answers nothing; printing lines keeps `attach`'s schema and the
  contract's version as they are.
- **TLS on the LAN** (`wss://`, a certificate per machine): a debug build
  on a developer's own network; the cost of certificates outweighs a
  token that is opt-in and logged.
