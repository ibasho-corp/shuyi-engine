---
id: "2661"
title: "shuyi-server's connection deadlines are tested on a paused clock, and a player cut for a text message gives its seat back at once"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2661 — shuyi-server's connection deadlines are tested, and a cut player's seat is free at once

## Context

From the audit of 2026-12-22. Read from the code, not run. 2616 (done)
wrote `shuyi-server`.

**Its defence against slow clients has no test.**
`crates/server/src/conn.rs` holds four deadlines (`conn.rs:26-37`): 5
seconds for a request's head, a ping each 5, 15 of silence, and 2 for a
close. It is the crate's one module with logic and no unit tests. Only the
good side of the first is tested, a head that takes 3 seconds
(`crates/server/tests/it/http.rs:90`). Take the `timeout` away from
`read_head` (`conn.rs:77`) and every test still passes, while 200 sockets
that each send one byte would hold `max_conns` for ever. The crate docs
promise "within 5 seconds". The 15 seconds are a backstop: a room and the
director let a silent player go after 5, with tests of their own. Tests in
real time would take 5 to 17 seconds each, which is likely why there are
none.

**A bug in the same loop.** When a player sends a text message,
`Player::play` waits for `bye`, up to 2 seconds for the client's own close,
and only then tells the director that the player is gone (`conn.rs:212-215`,
`252-258`). A client that breaks the protocol may never answer. For those 2
seconds its seat isn't the bot's, and the room goes on sending to it while
nothing reads its queue. With `queue_max` 16 at 15 steps a second, about 30
frames come; the queue fills, and `/stats` counts a `queue_cuts`, "they
stopped reading", which isn't what happened. The default of 64 holds them.
A client that answers its close frees its seat within a round trip.

## Nick input

None.

## Scope

**In:**
- **`Inbound::Gone` goes first, the close after,** in every arm of `play`'s
  loop alike: the text message, the message over the limit, the silence,
  and the flush that answers a client's own close. Only the first shows the
  fault today.
- **`conn/tests.rs`**, on tokio's paused clock over
  `tokio::io::duplex`: no socket, no real wait.
- `route` and `answer` take any stream, as `read_head`, `link` and
  `Player` already do. `serve` keeps the `TcpStream` for `try_write` and
  `set_nodelay`.
- **Either order with 2640:** if 2640 is done, `route` takes any stream
  already, and the tests cover its TLS handshake's share of the 5 seconds
  too; if not, this ticket makes `route` and `answer` generic.

**Out (do not do):**
- The deadlines' values, and settings for them.
- `hub.rs`'s clock: it reads `std::time::Instant`, which the pause doesn't
  move. These tests end at the channel to the director's task.
- The client's own rule for a silent server (2656).

## Implementation steps

1. Let `play`'s loop break with the reason and what is left to do: close
   with a code, flush, or nothing. Send `Gone`, then do it. This is safe:
   `Links::poll` drops the link's kill sender, `bye` doesn't wait on it,
   and the `Playing` guard and the slot live until the task ends, so a stop
   still waits and the socket still counts.
2. Make `route` and `answer` generic: `AsyncRead + AsyncWrite + Unpin +
   Send + 'static`, since the link runs in a task of its own.
3. Add `test-util` to the crate's tokio **dev-dependency** (a feature of a
   crate already in the lock).
4. `serve/tests.rs`' `shared()` drops the receiver of the inbound channel,
   so a link would end at once. Give `Shared` one test builder that hands
   back the receiver too, used by both test modules.
5. Write the tests, `#[tokio::test(start_paused = true)]`.
6. Cut the 3-second wait of the head-in-pieces test over a real socket to
   50 ms: the paused tests hold the limit now.

## Acceptance criteria

- [ ] A head whole at 4.9 seconds is answered. One unfinished at 5.1 is
      dropped with no answer, and its slot is given back.
- [ ] A player who answers no ping for 15 seconds gives
      `Gone(TimedOut)` and is sent a close with `Away`.
- [ ] The pong of the last ping gives one `RoundTrip`; the same again, or
      an older one, gives none.
- [ ] A client that never answers a close is dropped at 2 seconds.
- [ ] A dropped kill sender ends a task that is stuck in a write.
- [ ] With each of the four timeouts taken out by hand, a named test fails
      (checked once, said in the completion notes).
- [ ] Over sockets, a client sends a text message and never reads again:
      `/stats` shows its seat a bot's within 500 ms, and with `queue_max`
      16 `queue_cuts` stays 0.
- [ ] `conn/tests.rs` runs in under a second.
- [ ] The completion notes have a `Guard:` line naming both.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-server`'s clippy and tests pass locally.

## Tests required

- Unit (`crates/server/src/conn/tests.rs`): the deadlines, in one table
  where cases share a shape.
- Integration (`crates/server/tests/it/play.rs`): the text message.

## Completion notes

*(Filled in by the session that completes the ticket.)*
