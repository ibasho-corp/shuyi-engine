---
id: "2642"
title: "An idle native WebSocket link costs no periodic wakeups: its thread waits on the socket and on the game, not on a 1 ms timer"
type: bug
milestone: "Engine: networking"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2642 — An idle native WebSocket link costs no periodic wakeups

## Context

From the retro of PRs #720–#830 (2026-12-04). The desktop's WebSocket
client (`shuyi_app::net::WsClient`, ticket 2617, #760; ADR-0155) runs
`tungstenite` on a thread of its own over a non-blocking socket
(`crates/app/src/net/native.rs`). Its open link's loop (`serve`) waits
for nothing: when no message came in, it waits for the game's next send
with `commands.recv_timeout(IDLE)` (`native.rs`, lines 526–532), or
sleeps `IDLE` while a send is unflushed or a close is under way (lines
513–524), with `IDLE` = 1 ms (line 29). An open link with nothing to
carry wakes its thread about 1,000 times a second for as long as the game
stays online: trails' title screen with quick play connected, a lobby, a
round with no input. Checked against `main` at `0839c3e5`.

That is CPU and battery for nothing on a laptop or a Steam Deck. Ticket
2321 (done) fixed the same class in the frame loop: a loop that spins
with nothing to do and keeps a core busy. Its fix paced the frame; this
thread has no frame to pace, so it must wait on its two sources, the
socket and the game. Nothing measures a thread's wakeups today, so this
one came in unseen.

Each turn today flushes, reads one message, then takes one command.
Latency must not get worse: a send leaves at once today (the thread is
woken by the channel within `recv_timeout`), and a message that arrives
is read within about 1 ms. Both stay so.

## Nick input

None.

## Scope

**In:**
- **The link's thread blocks while idle,** woken by whichever comes
  first: the socket readable (or writable, while tungstenite holds bytes
  it couldn't write), a command from the game (`send`, `close`), the
  client dropped (`cancelled`), or the close's deadline. With `mio`
  (MIT, already in `Cargo.lock` through `shuyi-server`'s `tokio`, so no
  crate enters the lock; features `os-poll` and `net`): a `Poll` with
  the TCP socket registered and a `Waker` that `Client::send`,
  `Client::close` and `Drop` wake after they put their command or flag.
  The implementer may take the `polling` crate instead (MIT OR
  Apache-2.0) if it fits better; the PR says which and checks the license
  with `cargo deny check licenses`. Either one sits behind `shuyi-app`'s
  `net` feature only.
- **TLS's buffered bytes:** with `wss://`, rustls may hold plaintext
  already read from the socket. The thread waits only after a read
  returned `WouldBlock`, so it never sleeps on data it already has.
- **Past the inbound cap** (`INBOUND_CAP`, line 35), the thread doesn't
  read: it drops readable interest on the socket, which would be
  readable at once and spin, and waits for the game's `poll` to drain
  (the waker, woken by `Client::poll` when it takes bytes below the
  cap). It keeps writable interest while tungstenite holds bytes it
  couldn't write, so a send stalled at the cap leaves as soon as the
  socket takes it, as the 1 ms loop's flush does today.
- **The guard:** `WsStats` (`crates/app/src/net.rs`, about line 242,
  `#[non_exhaustive]` with private fields) gains `wakeups()`: how many
  times the client's thread woke in its open link's loop (0 on the web,
  where there is no thread). Additive, so no break: CI's `api` job
  lists it. A test in `crates/app/tests/net.rs` holds an open link to
  the echo server idle for 500 ms and asserts at most 20 wakeups (today
  about 500), then sends one message and gets it back within 50 ms.
- **The size:** measure a stripped release game with `net` (snake, as
  `crates/app/Cargo.toml`'s `net` comment measured it, lines 90–100) on
  Windows GNU and Linux, before and after, and write the new numbers in
  that comment (rule 13: `net` is already the toggle, off by default).

**Out (do not do):**
- The handshake's waits (`wait`, `native.rs` line 432): bounded by the
  connect timeout, a few at most, gone once the link opens.
- The web build's client (`crates/app/src/net/web.rs`): it has no thread
  and reads the plugin's queue once a frame.
- `shuyi attach --serve`'s 5 ms waits
  (`crates/cli/src/contract/attach/serve.rs`, `IDLE` and `POLL`): a
  developer's tool on loopback, not in a shipped game.
- The in-house sound's feeder thread (`crates/app/src/audio/in_house.rs`,
  about line 571, every 10 ms): it feeds the mix and must run while
  sound plays; its idle wakeups are the sound backend's to judge.
- `shuyi-server` (tokio already waits on its sockets).
- An async runtime in `shuyi-app`.

## Implementation steps

1. Add `mio` (or `polling`) as an optional dependency of `shuyi-app`,
   named in the `net` feature's list, with a comment saying what it does
   and its license. Check it with `cargo deny check`.
2. In `native.rs`, after the handshake, register the `TcpStream` (the
   plain one, or the one under rustls's `StreamOwned`) with the poller,
   and keep a `Waker` in `Shared` (an `Option` set once the link opens;
   until then the thread doesn't block and the waker isn't needed).
3. Rewrite `serve`'s turn: flush; read until `WouldBlock`, the inbound
   cap, or a close; take every waiting command with `try_recv`; then, if
   the turn did nothing, wait on the poller with a timeout of the
   close's remaining time (or none). Interest is readable, plus writable
   while bytes are unflushed. Count each return from the wait in
   `Shared::wakeups`.
4. `Client::send`, `Client::close`, `Drop` and `Client::poll` (when it
   brings the inbound bytes back under the cap) wake the waker after
   they act.
5. `WsStats::wakeups()`, filled where `WsClient::stats` fills the rest,
   with its rustdoc; 0 on the web.
6. The test (*Scope*). Keep every test of `crates/app/tests/net.rs`
   passing unchanged: the hundred messages in order, the closes, the
   caps, the drops that don't wait.
7. Measure the size and update the `net` comment.

## Acceptance criteria

- [ ] An open, idle link wakes its thread at most 20 times in 500 ms
      (`WsStats::wakeups`), plain and over TLS; with the old 1 ms loop
      put back by hand, the test fails (checked once).
- [ ] A message sent after the idle wait comes back from the echo server
      within 50 ms.
- [ ] Every existing test of `crates/app/tests/net.rs` passes unchanged,
      `received_messages_wait_in_tcp_past_the_inbound_cap` and
      `dropping_an_open_client_ends_its_thread_at_once` included.
- [ ] At the inbound cap, a send that stalled in tungstenite's buffer
      reaches the server once the server reads again, with no `poll`
      from the game in between (the test below).
- [ ] `cargo deny check` passes; no crate enters `Cargo.lock` if `mio`
      is the choice.
- [ ] `crates/app/Cargo.toml`'s `net` comment gives the new sizes.
- [ ] The completion notes have a `Guard:` line naming the test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (`crates/app/tests/net.rs`): the idle link's wakeups,
  plain and `wss://` with the test root; the send after it; a close
  asked while idle ends the link within `2 * CLOSE_WAIT`; a client
  dropped while idle ends its thread at once; a send stalled at the
  inbound cap: a new test server mode floods the client past
  `INBOUND_CAP` without reading, then reads after about 300 ms and
  reports the bytes it took. The client sends more than the system's
  buffers hold (as `a_close_ends_the_link_behind_a_send_the_server_never_takes`
  does) and never polls, and the server takes all of it within a few
  seconds.
- Unit: none beyond the existing ones.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
