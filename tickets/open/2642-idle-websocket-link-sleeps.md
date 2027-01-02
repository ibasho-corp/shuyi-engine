---
id: "2642"
title: "An idle native WebSocket link sleeps: its thread wakes for the socket, the game and its next ping, not every 1 ms"
type: bug
milestone: "Engine: networking"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2642 — An idle native WebSocket link sleeps

## Context

From the retro of PRs #720–#830 (2026-12-04). The desktop's WebSocket
client (`shuyi_app::net::WsClient`, ticket 2617, #760; ADR-0155) runs
`tungstenite` on a thread of its own over a non-blocking socket
(`crates/app/src/net/native.rs`). Its open link's loop (`serve`) waits
for nothing: when no message came in, it waits for the game's next send
with `commands.recv_timeout(IDLE)` (`next_command`, `native.rs`, lines
547 and 650–659), or sleeps `IDLE` while a send is unflushed or a close
is under way (lines 529–543), with `IDLE` = 1 ms (line 31). An open link
with nothing to carry wakes its thread up to about 1,000 times a second
for as long as the game stays online: trails' title screen with quick
play connected, a lobby, a round with no input. Checked against `main` at
`f19bea265`.

That is CPU and battery for nothing on a laptop or a Steam Deck. Ticket
2321 (done) fixed the same class in the frame loop: a loop that spins
with nothing to do and keeps a core busy. Its fix paced the frame; this
thread has no frame to pace, so it must wait on its two sources, the
socket and the game. Nothing measures a thread's wakeups today, so this
one came in unseen.

Each turn today flushes, reads one message, sends a ping when one is due
(`Pings::send_due`, line 544; every 2 s by default, 2643), then takes one
command. Latency must not get worse: a send leaves at once today (the
thread is woken by the channel within `recv_timeout`), and a message that
arrives is read after at most one `IDLE` wait. That wait is 1 ms where
the system's timer allows it; on Windows it may be longer (step 7
measures it).

The pings are the third thing the thread must wake for: with only the
socket and the game to wake it, a quiet link would send none, and
`WsStats::round_trip` would stay empty or go stale.

Amended 2026-12-22 (audit): the wait now ends for the next ping too, and
the inbound cap's test gains the lower bound it lacks.

## Nick input

None.

## Scope

**In:**
- **The link's thread blocks while idle,** woken by whichever comes
  first: the socket readable (or writable, while tungstenite holds bytes
  it couldn't write), a command from the game (`send`, `close`), the
  client dropped (`cancelled`), the close's deadline, or the next ping's
  time. With `mio`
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
- **The next ping's time:** a new `Pings::next_due(&self) -> Instant`,
  the later of `next_at` and, while a ping waits for its pong, that
  ping's time plus `every * UNANSWERED`. `due` uses it too, so the two
  never disagree. It adds with `checked_add` and falls back to `FAR`, as
  `Pings::new` does, since `ping_every` may be `Duration::MAX`. It bounds
  the wait only when a ping could be sent: nothing unflushed and no close
  under way. Otherwise an overdue ping would make the timeout zero and
  the thread would spin.
- **Either order with 2656:** if 2656 is done, the blocking wait's timeout
  is also bounded by the silence's deadline (`WsOptions::silent_timeout`
  after `Silence::since` in `native.rs`: when a ping first waited for its
  pong, or a send was first unflushed, with no byte read after it), and time spent past the inbound cap still doesn't count; if
  not, nothing to do (2656 adds that deadline to the wait).
- **Past the inbound cap** (`INBOUND_CAP`, line 38), the thread doesn't
  read: it drops readable interest on the socket, which would be
  readable at once and spin, and waits for the game's `poll` to drain
  (the waker, woken by `Client::poll` when it takes bytes below the
  cap). It keeps writable interest while tungstenite holds bytes it
  couldn't write, so a send stalled at the cap leaves as soon as the
  socket takes it, as the 1 ms loop's flush does today.
- **The cap's test can fail both ways.**
  `received_messages_wait_in_tcp_past_the_inbound_cap`
  (`crates/app/tests/net.rs`, line 356) sleeps 500 ms, polls once and
  asserts only that at most 4 MiB and one message came. A client that
  stops reading at 1 MiB passes. The server floods 12 messages of 512
  KiB, so a right client always takes 8 of them (4 MiB) before it stops:
  the test also asserts at least 4 MiB in that first poll. On a miss it
  tries again on a new connection with twice the wait, up to 4 s (a poll
  drains the bytes, so the same link can't be asked twice).
- **The guard:** `WsStats` (`crates/app/src/net.rs`, about line 262,
  `#[non_exhaustive]` with private fields) gains `wakeups()`: how many
  times the client's thread woke in its open link's loop (0 on the web,
  where there is no thread). Additive, so no break: CI's `api` job
  lists it. A test in `crates/app/tests/net.rs` holds an open link to
  the echo server idle for 500 ms and asserts at most 20 wakeups (today
  about 500 with a 1 ms timer; no ping falls in it at the default 2 s),
  then sends one message and gets it back within 50 ms.
- **The size:** measure a stripped release game with `net` (snake, as
  `crates/app/Cargo.toml`'s `net` comment measured it, lines 90–100) on
  Windows GNU and Linux, before and after, and write the new numbers in
  that comment (rule 13: `net` is already the toggle, off by default).

**Out (do not do):**
- The handshake's waits (`wait`, `native.rs` line 444): bounded by the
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
   cap, or a close; send a ping that is due; take every waiting command
   with `try_recv`; then, if the turn did nothing (a ping sent is
   something: the next turn flushes it), wait on the poller. The timeout
   is the soonest of the close's deadline, an asked close's
   `2 * CLOSE_WAIT` and, as the Scope says, `Pings::next_due`. Interest
   is readable, plus writable while the last flush returned `WouldBlock`:
   a ping or a close frame may be stuck, not only a send, and
   `unflushed` counts sends alone. Count each return from the wait in
   `Shared::wakeups`.
4. `Client::send`, `Client::close`, `Drop` and `Client::poll` (when it
   brings the inbound bytes back under the cap) wake the waker after
   they act.
5. `WsStats::wakeups()`, filled where `WsClient::stats` fills the rest,
   with its rustdoc; 0 on the web.
6. The tests (*Scope*). Write the inbound cap's lower bound first,
   against today's loop. Every other test of `crates/app/tests/net.rs`
   passes unchanged: the hundred messages in order, the closes, the
   drops that don't wait, the ping that times the round trip.
7. On Windows, measure an echo's `round_trip` over loopback before and
   after, and write both in the completion notes. A 1 ms `recv_timeout`
   may last as long as the system's timer tick there (about 15.6 ms
   unless something in the process raises it; no file under `crates/`
   does), which would delay each message in today. Not measured.
8. Measure the size and update the `net` comment.

## Acceptance criteria

- [ ] An open, idle link wakes its thread at most 20 times in 500 ms
      (`WsStats::wakeups`), plain and over TLS; with the old 1 ms loop
      put back by hand, the test fails (checked once).
- [ ] A message sent after the idle wait comes back from the echo server
      within 50 ms.
- [ ] A link with `ping_every` at 100 ms, left alone for 1 s, has a
      `round_trip` and between 10 and 40 wakeups: it keeps pinging, and
      wakes for the pings and pongs only. With a `ping_every` of 5 ms and
      a send the server never takes, 300 ms add at most 20 wakeups.
- [ ] `received_messages_wait_in_tcp_past_the_inbound_cap` asserts at
      least 4 MiB in the first poll as well as the upper bound; it fails
      with the cap's check in `serve` removed, and with the cap at 1 MiB
      (each checked once by hand).
- [ ] Every other existing test of `crates/app/tests/net.rs` passes
      unchanged, `a_ping_times_the_round_trip_once_the_link_is_open` and
      `dropping_an_open_client_ends_its_thread_at_once` included.
- [ ] At the inbound cap, a send that stalled in tungstenite's buffer
      reaches the server once the server reads again, with no `poll`
      from the game in between (the test below).
- [ ] `cargo deny check` passes; no crate enters `Cargo.lock` if `mio`
      is the choice.
- [ ] `crates/app/Cargo.toml`'s `net` comment gives the new sizes, and
      the completion notes give the Windows round trip before and after.
- [ ] The completion notes have a `Guard:` line naming the test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (`crates/app/tests/net.rs`): the idle link's wakeups,
  plain and `wss://` with the test root; the send after it; the steady
  pings; the overdue ping behind a stalled send; the inbound cap's two
  bounds; a close asked while idle ends the link within `2 * CLOSE_WAIT`; a client
  dropped while idle ends its thread at once; a send stalled at the
  inbound cap: a new test server mode floods the client past
  `INBOUND_CAP` without reading, then reads after about 300 ms and
  reports the bytes it took. The client sends more than the system's
  buffers hold (as `a_close_ends_the_link_behind_a_send_the_server_never_takes`
  does) and never polls, and the server takes all of it within a few
  seconds.
- Unit: none.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
