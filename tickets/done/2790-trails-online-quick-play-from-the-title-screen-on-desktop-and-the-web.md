---
id: "2790"
title: "trails online: quick play from the title screen, riding in a server's room, on desktop and the web"
type: feature
milestone: "Engine: examples"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2789", "2617", "1142", "2621", "2653"]
nick_input: none
completed: 2027-01-02
---

# 2790 — trails online: quick play from the title screen

## Context

This is the player's side of Nick's decision of 2026-11-25
(`docs/decisions.md`): press "Play online", land in a room already under
way with bots and other players, take a bot's seat, and leave whenever;
a bot takes the seat back.

What it builds on:

- **Trails** (2788): `Round`, the bots, the screens and the skin.
  **From 2788 (done):** the scene is `screens::scene(&Round)`, plain
  data, and the skin `screens::paint(&Scene, &Palette, Option<ImageId>,
  &mut GlyphBuffer)` paints it over the arena's pixels
  (`screens::ARENA_PX`); the offline arena's line of wins and its end of
  a round are `screens::Stage`'s own drawing, for the online arena to
  copy or share.
  **`trails-server`** (2789): `impl RoomGame for Trails` behind the
  `room` feature, and the server binary.
  **From 2789 (done):** `trails::room::Trails` (feature `room`, pure,
  `shuyi/net`) is the room's game: `Trails::load()` builds it from the
  embedded files, so `RoomClient::new(Trails::load()?)` follows a room;
  its `made()` is `trails::made()`, which the `Hello` sends. The dev
  server is `cargo run -p trails --no-default-features --features server
  --bin trails-server`, on `ws://127.0.0.1:7777/play`. A room of bots
  from seed 1 plays the same rounds `Offline` plays from seed 1
  (`tests/golden/room.ron` against `tests/golden/trails.ron`).
- **`RoomClient`** (2621): follows a room from its `Step` frames, keeps
  a jitter buffer of one to two steps, steps its own copy of the
  deterministic `Round` with exactly the server's inputs, checks the
  server's hash every 15 steps, and asks for a catch-up on a mismatch.
  It doesn't predict: about one step of input delay at 15 steps a
  second (ADR-0155, 2613).
- **From 2621 (done):** what the screen calls on a `RoomClient<Trails>`
  (`shuyi_net::room`).
  - `on_frame(&bytes)` for each `Reliable` message from the server;
    `advance()` once a step of the room, 15 a second for Trails (2653's
    `InputSteps` gives one `SeatInput` for each), which answers
    `Advance::Stepped(n)`, `Waiting`, `Resync(bytes)` (send them) or
    `Closed`.
  - Each step of the room: send `input(&seat_input)` when it is `Some`, else
    `alive()` when it is `Some`; `leave()` on the way out.
  - To draw: `sim()`, `my_seat()`, `place()`, `roster()`, `wins()`,
    `round()`; `events()` holds what the last `advance` applied, so
    each sound plays once.
  - No accessor names a round's winner: `wins()` gains one for its seat
    when the round ends (`RoundOver`), so a screen that shows who won
    compares the wins before and after.
- **The director's handshake** (2615): `Hello { protocol, made }`, then
  `Play`; answers `Welcome`, `Refused { why: OtherBuild | Busy {
  retry_after_s } | Protocol }`.
  - **From 2615 (done):** the game builds the `Hello` with
    `ClientMsg::hello(made)` and reads `Welcome` and `Refused` itself
    with `Frame::decode`: `RoomClient::on_frame` passes over them. A
    welcomed client out of a room (waiting after `Busy`, or after
    `Leave`) is let go after five silent seconds, as a room lets go of
    its players: it sends `RoomClient::alive()`'s `Alive` meanwhile.
- **2653's client** (`shuyi-net`), which must be done first: one type over
  `RoomGame` that says hello, asks to play, waits and asks again when
  busy, keeps the link alive, resyncs, and holds the `RoomClient`. It
  gives a screen its state, the sim, the events and the last round's
  winner. The two bullets above say what it does inside, so this ticket
  reads none of those messages itself.
  - **From 2653 (done):** it is `shuyi_net::room::RoomSession<Trails>`.
    `update(&mut transport, &seat_input)` once for each input of an
    `InputSteps::new(Trails::STEPS_PER_SECOND)`; `state()` is a
    `SessionState` (`Connecting`, `Finding`, `Riding { seat }`, `Watching`,
    `Busy { steps_left }`, `Refused(why)`, `Lost(why)`, `Left`); `sim()`,
    `events()`, `roster()`, `wins()`, `round()`, `last_winner()` and
    `warning()` are what else a screen reads; `leave(&mut transport)` ends
    it. `crates/net/README.md`'s *How to start* has the loop.
- **Transports:** native, 2617's WebSocket client in `shuyi-app` behind
  its `net` feature; web, 1142's binary messages over our own miniquad
  JS plugin (`net.js`, from 2522), since the web build has no
  `wasm-bindgen` (game ADR-0034). Screens reach either through the
  `shuyi` front door's `net` feature, never a target `cfg!`
  (ADR-0060): `shuyi::net::connect(url)` gives a `Transport` on both
  (2617 native, 1142 web), and `shuyi::net::page_server()` (1142)
  reads the page's `?server=`.
- **From 1142 (done):** on the web, `connect` is the browser's
  WebSocket, polled once a frame: a connect that fails before it opens
  is `DisconnectReason::Refused` whatever the cause (the browser says no
  more), one that doesn't open in 5 seconds `TimedOut`, and a lost link
  `Error("the link closed with code 1006")`. `page_server()` is `None`
  on native, and passes over (logging once) a `server` that isn't a
  `ws://` or `wss://` URL of at most 256 bytes. `shuyi/net` added
  18,215 bytes to snake's web `.wasm` before wasm-opt. To try the web
  build by hand: serve `dist/web` on 127.0.0.1 and open it with
  `?server=ws://127.0.0.1:<port>` against the local server; 1142's
  `cargo run -p shuyi-app --example ws-echo --features net -- <port>`
  echoes for a transport check. A page in a hidden pane tab runs no
  frames, so its `poll` (and the timeout) waits until the tab is shown.
- **The address.** 2618 publishes the live server as
  `site/static/trails/server.ron` (`wss://<ip>/play`), served at the
  site's `/trails/server.ron`, outside `examples/trails/` because
  `pages.yml` replaces that folder with the web build. The certificate
  is on an IP address and may be renewed or the IP changed after a
  reclaim, so the address is read at run time, never compiled in.
- **Rule 13** (decision of 2026-11-24): an optional dependency that
  makes games bigger is a toggle. 2617's `net` feature is off by
  default in `shuyi-app`; trails turns it on for its own desktop and
  web builds and says what it costs.

Amended 2026-12-22 (audit): the screen steps the client at the room's
rate, not the game's, and whichever of this ticket and 2618 is done
second checks the join on the live server.

## Nick input

None.

## Scope

**In:** in `examples/trails`.

- **A feature `online = ["room", "shuyi/net", "shuyi-app?/net"]`**,
  in `default` for the window builds (desktop, web, Steam Deck), never
  in the Playdate's. Measure what it adds to the desktop binary
  (`--release`, stripped) and to the web build's `.wasm`, and write both
  in the README and the completion notes.
- **`src/online.rs`** (a folder `src/online/` if it grows), behind
  `online`:
  - it opens the transport to the address below and hands it to 2653's
    client for `Trails`, once for each `SeatInput` that
    `shuyi_ui::tick::InputSteps` (2653) gives at the room's 15 steps a
    second, from the arena's actions;
  - the screens draw that client's state, and the room's `Round` with
    2788's scene and skin. No state machine of its own.
- **Screens**:
  - The title gains "Play online" beside "Ride" when the game is built
    with `online` (a function of the feature, never a target `cfg!`).
    Anything about the target is asked of `ctx.platform`.
  - **Connecting** and **Finding a room**: a line each, Cancel back to
    the title.
  - **Online arena**: the room's round, drawn as offline; the player's
    own rider marked "you"; each bot's seat marked "bot" in the HUD (no
    names: none are sent); wins from `RoundStart`. When the player's
    rider crashes, a line "Watching until the next round". The round
    over overlay as offline. Pause is not offered (the room doesn't
    stop); Cancel asks "Leave the room?" and sends `Leave`.
  - **Messages**: `Busy`, "All rooms are full. Trying again in N s";
    `OtherBuild`, "A new version is out. Reload the page" on the web,
    "A new version is out" on native (asked of `ctx.platform`);
    connection lost, "Lost the connection", then back to the title,
    where offline play is still there.
  - Every text in `en.ron`, every action in `keymap.ron`.
- **The server's address**, resolved in this order by a pure function
  (`online::address`) with unit tests:
  1. the launch's own: `?server=<url>` in the page's query on the web
     (`shuyi::net::page_server()`, 1142), `--server <url>` on
     native; a malformed one is ignored with a log line;
  2. a `server.ron` read at run time: on the web, the site's
     `../../trails/server.ron` relative to the page (2618's file),
     through macroquad's loader; on native, `server.ron` beside the
     executable; never packed into the game;
  3. the default in trails' `files/online.ron`:
     `ws://127.0.0.1:7777/play`, the dev server of 2789.

  A `ws://` address from a page served over `https://` is refused with
  a message (browsers block it); `wss://` is required there.
- **Either order with 2618:** if 2618 is done, check that the published
  web build, opened from the site in Chromium and in Firefox, rides in a
  room on the live server, and that a second tab sees its rider; if not,
  nothing to do (2618 makes that check when it lands).
- **README**: "Play online": how to point a build at a local server
  (`--server`, `?server=`), and the sizes measured above.
- `Book:` and `Skills:` lines in the completion notes (2854's chapter
  walks through this screen; 2855's skill teaches it).

**Out (do not do):**
- Predicting the player's own rider: a follow-up under 1147 (rollback,
  2604).
- Names, chat, friends, room codes, a room browser, spectating without
  playing.
- Reconnecting into the same seat: a reconnect is a fresh `Play`.
- The server, its deploy and its address file (2789, 2618).
- Online play on the Playdate (no network there).

**Estimated size:** about 650 lines (code 330, tests 250, text and
docs 70).

## Implementation steps

1. Read 2653's client, 2617's native client and 1142's web transport, and
   2788's screens and skin.
2. The client for `Trails`, and a test of it over `MemoryNetwork` with
   seeded loss and delay.
3. The screens and their text.
4. `online::address` and its tests; the run-time `server.ron` read on
   both targets.
5. A native end-to-end test against `trails-server` on 127.0.0.1.
6. The web check in the browser pane (two tabs, below).
7. The size measurement, the README, the completion notes.

## Acceptance criteria

- [x] In one process, a `Director<Trails>` (2615) and three of 2653's
      clients over a `MemoryNetwork` with seeded loss and delay ride
      the same room, and every client's `Round` hash equals the
      server's at every checked step.
- [x] `examples/trails/src` names no `ClientMsg` and no `Frame` outside its
      tests.
- [x] A client that leaves (or goes silent past 2614's timeout) is
      replaced by a bot at the next step; a client that joins takes the
      lowest bot seat with a living rider, or watches until the next
      round when none is alive.
- [x] Integration tests through the Harness read the scene: title →
      "Finding a room" → the arena with the player's seat → "Lost the
      connection" when the server stops → the title.
- [x] `Busy` shows its line and retries after `retry_after_s`;
      `OtherBuild` shows its line and does not retry.
- [x] `online::address` picks the launch's address, then `server.ron`,
      then the default, and refuses `ws://` from an `https://` page.
- [x] A native end-to-end test plays 60 steps against `trails-server`
      on 127.0.0.1 in Linux CI.
- [ ] ~~If 2618 is done: the published web build rides in a room on the
      live server, in both browsers, and a second tab sees it.~~ (not
      done: moved to 2618)
- [x] Two browser tabs of the web build on a local `trails-server` ride
      in one room and see each other's riders (checked by hand in the
      browser pane, as 1142's note above says; recorded in the completion
      notes).
- [x] The desktop and web size added by `online` is in the README and
      the completion notes.
- [x] Offline play is unchanged: 2788's goldens and record pass, and the
      Playdate build has no `online`.
- [x] `cargo shuyi check-keys` and `check-text` pass.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass, `wasm` included.

## Tests required

- Unit: `online::address` (each source, the order, a malformed one,
  `ws://` from `https://`).
- Integration: `tests/online.rs` (director and clients over
  `MemoryNetwork`); `tests/it/online_screens.rs` (the screens through
  the scene).
- End to end: `tests/e2e.rs`, against `trails-server`, run in Linux CI
  only (`#[cfg_attr(not(target_os = "linux"), ignore)]` with a reason).
- Manual: two browser tabs, recorded.

## Completion notes

**What was done.** Trails' title has a second line, *play online*, which
rides in a server's room on the desktop and in a page.

- `examples/trails/src/online.rs` (`Online`, `Host`, `Link`) opens the
  transport and steps 2653's `RoomSession<Trails>` once for each
  `SeatInput` of an `InputSteps` at 15 steps a second. `online/address.rs`
  picks the server; `online/screen.rs` is the screen, its `View` plain
  data; `online/launch.rs` is what the window's binary gives it: the
  launch's address, `server.ron`, whether the page is secure, and
  `shuyi::net::connect`. Nothing under `src/` names a `ClientMsg` or a
  `Frame`.
- `server.ron` is one line, `(server: "wss://<ip>/play")`; 2618 and 2619
  now say so.
- `shuyi::net::page_is_secure()` is new in the engine (`shuyi-app`'s
  `net`, and `net.js`, now version 3).
- Tests: `tests/online.rs`, `tests/it/online_screens.rs`, `tests/e2e.rs`,
  and the unit tests of the address, of `server.ron` read from a folder,
  of a malformed `files/online.ron` and of the line of wins.
- CI's mutation run missed 30 changes on the pull request. Each now has a
  test that fails on it, or its code is simpler and can't have it, except
  the hand-written `Debug` of `Host` and `Link`, which
  `.cargo/mutants.toml` leaves out with why. A `files/online.ron` with an
  empty address is now an error too.

**Size added by `online`.** Windows, release, stripped: 7,325,184 to
9,033,728 bytes (+1,708,544, the WebSocket client and its TLS). The
page's `.wasm` after `wasm-opt`: 4,458,152 to 4,549,936 (+91,784).

**Seen by hand**, at 42a7db3e1 (from 2653's branch at 930c2a479, not from
the tip of `main`), the web build again with the two fixes after it:
`trails-server` on 127.0.0.1:7777, a debug desktop build driven over its
live link and the release web build in the Browser pane (Chromium):

- The desktop joined first: "Finding a room", then the arena. Then two
  tabs joined. `/stats` said one room, 3 humans and 5 bots, and every
  refusal count stayed 0.
- At the same half second of one round, the first tab's blue rider had
  turned up and the second tab's orange rider had turned left and up, and
  each tab showed both trails alike, with the desktop's red rider. Each
  marked its own rider with the ring and `you`.
- A player out of the round read "Watching until the next round", and the
  next round seated all three again. "Leave the room?" came up over a
  moving room.
- The desktop stayed in the room for 13 minutes. With the server's process stopped, both builds said "Lost the
  connection", and the desktop went back to its title.
- The desktop's address came from `--server`, from a `server.ron` beside
  the executable, and, with both malformed, from the game's own file,
  with a log line for each passed over.
- **A hidden tab loses its seat.** Each tab lost its link 35 to 38
  seconds after the last look at it: the pane had hidden it (a
  `visibilitychange` was recorded), the engine suspends a hidden page,
  and the server lets go of a player silent for 5 seconds. That is
  2614's rule, and the README says it.
- The pane was covered, so the browser ran no animation frames: a timer
  in a worker called the page's own frame function 62 times a second.
  How smooth a page is with a player in front of it was not seen, nor
  Firefox.
- The first pictures showed "Watching until the next round" unreadable
  over the arena: fixed, with a picture of it in the tests.

**Deviations.**

- `page_is_secure` is outside the ticket's "in `examples/trails`": the
  game can't refuse `ws://` on an `https://` page without knowing it is
  on one, and a screen has no target `cfg!`.
- A `ws://` address found on a secure page is refused with the message,
  never passed over for a `wss://` one after it. On the site before
  2618's file is there, the game's own file is a `ws://` one, so the page
  says "No server for this page yet: it needs a wss:// one".
- `tests/e2e.rs` starts `shuyi_server::Server` over `Trails` in its own
  process, as `tests/server.rs` does and the binary's `run` does, to
  learn the port and stop it. It passed on Windows with `--ignored`; CI
  runs it on Linux.
- `server.ron` is read with `shuyi::app::read_voice_manifest`, the
  backend's reader of one text file on a disk or a site, whatever the
  file, not with macroquad's loader, which trails doesn't depend on.
- The line over the arena says "bots" once, before the bots' wins: eight
  seats with a word each don't fit 50 cells. Past 99 wins it says "99+".
- The player's rider has a dark ring beside the "you" of the line, as
  its seat can be any colour.
- `Trails`' `BasicGame::background` is now `KEEP_RUNNING` without
  `paused()`: a paused window would be let go by the room. Offline, the
  lost focus still opens the pause menu, which stops the round.
- `check-text` failed on a line of 2789's `trails-server.rs` (the
  `--version` stamp): marked as no player's text.
- Between two rounds Cancel leaves at once, as offline.
- The title's snapshot gains the line. The goldens and the playthrough's
  record didn't change.

Size: 2,056 counted lines, not split as the link, the address, the screen and their tests are one path from the title to a room, finished and tested together; it would split at the screen, which the title can't offer alone.

Overlaps: #1339 (3295) changes `examples/trails/src/lib.rs` and its README beside this ticket's `background` line; #1313 a snapshot of trails' pause menu; #1327, #1316 and #1312 `tools/imports.ron`.

Book: none, 2854 writes the book's chapter on online play and walks through this screen.

Skills: none, 2855 teaches online tick games in the skill pack; no schema, template, format or problem code changed.

Breaking: none. `page_is_secure` is an addition.

Coordinated: no peers told (the conductor's instruction)

Follow-ups: none
