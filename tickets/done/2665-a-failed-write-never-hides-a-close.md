---
id: "2665"
title: "A desktop game hears a server's close as a close, not as the error of a write or a socket that failed around it"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 2665 — A failed write never hides a server's close

## Context

Seen on 2026-12-30 in the CI of pull request #1205 (`render` job, Linux,
head `3b7b9b48c`, a diff that touches neither `shuyi-app` nor the
network): `a_close_from_the_server_is_closed`
(`crates/app/tests/net.rs:172`) got
`[Open, Closed(Error("Broken pipe (os error 32)"))]` and wanted
`[Open, Closed(Normal)]`.

It is a bug in the client, not only in the test: a game sees a normal
close as an error. Read in `crates/app/src/net/native.rs`, not run. In
`serve`, every failed write returns at once with the write's own error,
whether or not the server's close frame has arrived:

- the flush at the top of each turn (lines 483-490), which comes
  **before** the turn's `socket.read()` (line 495), so a close frame
  waiting in the socket is never read;
- the same flush after the close frame **was** read (`closing` is set,
  lines 516-518): it writes tungstenite's close reply, and its error still
  ends the link as `Error`;
- a send's `socket.write` (line 555), a ping's (`pings.send_due`,
  lines 544-545) and the game's own `socket.close` (line 562);
- a read that fails after the close frame was read (line 527). tungstenite
  0.30 turns only `ConnectionReset` into `ConnectionClosed` there
  (`protocol/mod.rs:836-846`).

The server in the test closes, then drops the socket when its echo of a
later send fails (`tests/net.rs:45-47`, `61-70`), while the client still
has sends waiting. A server that closes and drops while a game is sending
does the same.

It came back: 2617 met it ("the server's close comes with 100 sends
queued, which failed with a write after the close") and fixed one
instance, by taking no more sends once the close frame is **read**. A
write that fails before that read, and the reply's own flush, were left.

## Nick input

None.

## Scope

**In:** the whole class in the desktop's `serve`: no socket error hides a
close frame that has arrived.

- **A failed write doesn't end the link at once.** The client keeps the
  error, writes nothing more, and reads on: until the close frame, the
  end of the stream, a read that fails, or `CLOSE_WAIT`. Messages read on
  the way are handed to the game as usual.
- **With a close frame read, before or after the failure,** the link ends
  as that close. Without one, it ends with the first error, as today.
- **A close the game asked for** ends `Normal` when its write fails
  because the server is already gone.
- **Every kind a gone peer gives:** `BrokenPipe` (Linux, macOS),
  `ConnectionReset` and `ConnectionAborted` (Windows 10054 and 10053, and
  reset on the others), and over TLS a read's `UnexpectedEof` (a server
  that drops without `close_notify`). The rule is by where the error comes
  from, not by a list of kinds, so a new kind is covered.
- **Either order with 2662:** if 2662 is done, the close that wins here is
  read by its `close_of`, from the code and reason it keeps; if not,
  nothing to do (it ends `Normal`, as every close does today, and 2662
  adds the reading).

**Out (do not do):**
- A `tools/flaky.ron` entry: this is a bug, fixed here.
- The web's client: the browser owns its socket and reads the close
  itself.
- A link that goes silent (2656) and the thread's idle wakeups (2642).
- Recovering a close frame the system threw away. From general knowledge,
  not measured: a reset on Windows can discard bytes received and not yet
  read. Then `Error` is what happened.

## Implementation steps

1. Make `serve` (and `Pings::send_due`) generic over the stream,
   `S: Read + Write`, so that a test can hand it a scripted one.
2. Keep `failed: Option<WsClose>` beside `closing`. The five write sites
   and the read after a failure set it, with the `CLOSE_WAIT` deadline,
   in place of returning. While it is set, skip the flush, the pings and
   the commands (a `Close` command makes the end `Normal`).
3. While draining, read past `INBOUND_CAP`, by at most one more
   `INBOUND_CAP`: the close frame is behind the messages still waiting.
4. tungstenite's `read` flushes a waiting pong first and returns that
   flush's error (`protocol/mod.rs:457-470`). Keep reading after it, so a
   server's ping before its close doesn't end the drain.
5. Decide the end in one place from "close frame read", "the game asked"
   and `failed`.
6. In `tests/net.rs`, `Server::Close` stops echoing and reads until the
   client's close, as a server should. Add a server that closes and drops
   at once, with sends waiting (not on Windows, see *Out*).

## Acceptance criteria

- [x] Over a scripted stream that gives a close frame and fails its
      writes, `serve` returns `Normal` for each of `BrokenPipe`,
      `ConnectionReset` and `ConnectionAborted`, at each write: a send,
      a ping, the close reply, the game's close and the flush before the
      frame is read.
- [x] The same when a ping frame comes before the close frame.
- [x] A read that fails with `UnexpectedEof` or `ConnectionAborted` after
      the close frame gives `Normal`.
- [x] A write that fails with no close frame to read still gives
      `Error` with that write's text, within `CLOSE_WAIT`.
- [x] `a_close_from_the_server_is_closed` and the other tests of
      `crates/app/tests/net.rs` pass.
- [x] The completion notes have a `Behaviour:` line, and a `Guard:` line
      naming the scripted stream's table (`AGENTS.md` rule 14).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and `shuyi-app`'s clippy and tests with the `net` feature pass locally.

## Tests required

- Unit: the scripted stream's table of write sites and error kinds, in
  `crates/app/src/net/native.rs`'s tests. It needs no network, so it says
  the same on every platform.
- Integration: the dropping server, in `crates/app/tests/net.rs`.

## Completion notes

**What was done.** On the desktop, a write that fails on an open link is
kept by the connection under TLS and the WebSocket (`Wire` in
`native.rs`), and no write returns an error from then on. `serve` reads on
for the close frame for `CLOSE_WAIT`, past the inbound cap by one cap
more. With a close frame read the link ends `Normal`, and so does a close
the game asked for; else it ends with the first write's error. 2662 isn't
done, so a close is `Normal` with no code or reason.

**Deviations.**

- The error is caught where it comes from, in the stream, not at each of
  the five write sites: tungstenite's own flushes of a pong or a close
  reply inside a read, and rustls's inside a TLS read, are covered too,
  and no write site can be added that misses it.
- With 2656's silence limit: a link whose write failed is a closing one,
  so it is never `TimedOut` while the close frame is looked for.

**Not run.** The dropping server of `crates/app/tests/net.rs` is not built
on Windows, so only CI runs it; no TLS link with a failed write.

Behaviour: shuyi-app: on a desktop, a server's close ends the link as `WsClose::Normal` when a write fails around it, where it ended as `WsClose::Error`; so does a close the game asked of a server already gone.

Guard: `a_write_that_fails_never_hides_the_close_frame` (the scripted stream's table of write sites and error kinds in `crates/app/src/net/native/tests.rs`), with `a_write_that_fails_with_no_close_frame_is_that_error`.

Follow-ups: none

Coordinated: no peers told (the conductor's instruction)

Book: none, 2854 writes the book's chapter on online play; no chapter teaches a link's close.

Skills: none, no schema, template, format or problem code changed.
