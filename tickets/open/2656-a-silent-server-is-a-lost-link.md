---
id: "2656"
title: "A player whose link dies silently is told within seconds, on desktop and the web, instead of watching a frozen room"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 2656 — A player whose link dies silently is told within seconds

## Context

From the audit of 2026-12-22, which two auditors found apart. Read from
the code, not run.

The server notices a dead client: a room lets a player go after 5 silent
seconds, and `shuyi-server` closes a link after 15
(`crates/server/src/conn.rs:34`). No client notices a dead server.

- **Desktop:** the client pings each 2 seconds, and `Pings::due`
  (`crates/app/src/net/native.rs:604`) only waits longer before the next
  ping when no pong came. `serve` (`native.rs:456-573`) ends on a socket
  error, a close or a drop, never on silence.
- **Web:** a page can't ping, and `Link::poll`
  (`crates/app/src/net/web.rs:117`) reports what the browser says and
  nothing else.
- **The room's client:** once its buffer is dry, `RoomClient::advance`
  returns `Advance::Waiting` for ever (`crates/net/src/room/client.rs:233`).
  It counts its own silence (`quiet`), not the room's.

When the Wi-Fi drops or a router forgets the link, no error comes until
the system's TCP gives up. From general knowledge, not measured, that is
tens of seconds on Windows and can be many minutes on Linux. Until then
the game shows a frozen arena, while a bot already has the seat.
`DisconnectReason::TimedOut` is documented as "Nothing came from the peer
for too long" (`crates/net/src/transport.rs:104`), and a client's transport
gives it for a slow connect alone.

## Nick input

None.

## Scope

**In:**
- **The desktop's link ends as `WsClose::TimedOut`** when nothing at all
  was read for `WsOptions::silent_timeout` (new, `with_silent_timeout`,
  default 10 seconds) while a ping waits for its pong or a send can't be
  written. A server answers a ping by the WebSocket standard, so a live
  link is never silent that long. With the default ping it takes 10 to 12
  seconds.
- **`RoomClient` says the room is silent:** `advance` returns a new
  `Advance::Silent` in place of `Waiting` once it has had its first
  catch-up and `PAUSE_STEPS + 5 * STEPS_PER_SECOND` advances have passed
  with no frame (8 seconds in trails). A room sends a `Step` each step
  except in its pause. The next frame ends it. This is what covers the
  web. It counts advances, not time, so a hidden page that isn't stepped
  never mistakes its own pause for the server's.
- The words that speak of the connect alone: `WsClose::TimedOut`'s doc and
  its `Display` ("the connect timed out", `crates/app/src/net.rs:183`),
  `shuyi::net::connect`'s doc and `crates/net/README.md`'s.
- **Either order with 2642:** if 2642 is done, its blocking wait also ends
  at the silence's deadline; if not, nothing to do (2642 counts that
  deadline in its wait).
- **Either order with 2653:** if 2653 is done, its client's state becomes
  lost at `Advance::Silent`, and when a `Hello` or a `Play` has had no
  answer for as long; if not, nothing to do (2653 maps both).
  **From 2653 (done):** it is `shuyi_net::room::RoomSession`. `play`
  (`crates/net/src/room/session.rs`) matches each `Advance`: give `Lost`
  a variant for the silence there, and count the steps in
  `SessionState::Finding` beside it.

**Out (do not do):**
- Reconnecting by itself: the game or 2653's client decides.
- A silence rule in the web's `Link`: only the server's own traffic could
  feed it, and a room's client already counts it.
- Lockstep in a browser over a relay, which needs a message to keep alive
  (1141).

## Implementation steps

1. `WsOptions`: the field, its default as a const, its setter and getter.
2. In `serve`, keep `heard: Instant`, set at each message read, pongs and
   pings included. Judge the silence only after a read that returned
   `WouldBlock`, and before the `continue`s of a closing link and an
   unflushed send. Two traps:
   - Past `INBOUND_CAP` the thread reads nothing on purpose
     (`native.rs:494`): set `heard` on each such turn, so a game that is
     loading isn't cut off.
   - After the machine slept, the waiting ping looks old before the socket
     was read once. Reading first settles it.
3. `RoomClient`: a count of advances since `on_frame` took a frame, and
   `Advance::Silent` (`Advance` is `#[non_exhaustive]`, so it is additive).
   Steps that still wait are applied first.
4. The docs above, and `RoomClient`'s own.

## Acceptance criteria

- [ ] Against `Server::Deaf` with a ping each 5 ms and a silent timeout of
      200 ms, the client gives `Closed(TimedOut)` within a second.
- [ ] The same with a send larger than the system's buffers hold, which
      stays unflushed.
- [ ] Against `Server::Flood`, a client that doesn't poll for a second,
      five times its silent timeout, stays open and then gets all 12
      messages.
- [ ] `a_server_that_never_pongs_gives_no_round_trip` and the other tests
      of `crates/app/tests/net.rs` pass unchanged.
- [ ] A `RoomClient<Dots>` over a `MemoryNetwork` whose server's way
      stalls returns `Silent` at the advance the Scope gives and not one
      sooner, never in a pause between rounds, and `Stepped` again after
      the stall.
- [ ] The completion notes have a `Behaviour:` line for the new close and
      the changed text, and a `Guard:` line naming the deaf server's test
      and the stall's (`AGENTS.md` rule 14).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the clippy and tests of `shuyi-app` (feature `net`), `shuyi-net` and `shuyi` pass locally.

## Tests required

- Unit (`crates/net/src/room/client/tests.rs`): the count, its reset by any
  frame, and the pause.
- Integration: the deaf server, the stalled send and the unpolled flood in
  `crates/app/tests/net.rs`; the stall in `crates/net/tests/rooms.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
