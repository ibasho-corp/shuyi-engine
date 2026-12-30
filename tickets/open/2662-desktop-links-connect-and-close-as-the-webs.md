---
id: "2662"
title: "A desktop game connects and hears a close as the web's does: the same URLs, the same close codes, and the server's next address when the first hangs"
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

# 2662 — A desktop game connects and hears a close as the web's does

## Context

From the audit of 2026-12-22. Read from the code, not run.

`crates/app/src/net.rs:12` promises of `WsClient`: "The game's code is the
same on both." Ticket 2617 wrote the desktop's side with `tungstenite`,
and 1142 the web's over the browser's own socket. Three things differ.

- **The URL.** The web checks it with `check_url`
  (`crates/app/src/net/web.rs:271`). The desktop has weaker rules of its
  own in `target` (`crates/app/src/net/native.rs:217-247`):
  `uri.port_u16().unwrap_or(80 or 443)`. The `http` crate takes any text as
  a port and gives `None` for one that is no `u16`. So `ws://host:99999`
  dials port 80 without a word. A URL with a fragment connects on the
  desktop and is refused on the web.
- **The close code.** `serve` drops the server's close frame
  (`Ok(Message::Close(_))`, `native.rs:516`), and the link always ends as
  `WsClose::Normal`. The web's `close_of` (`web.rs:205-222`) says `Normal`
  for 1000, 1001 and 1005 and `Error("the link closed with code N: …")` for
  the rest. Today `shuyi-server`'s 1009 (a message over its limit) is the
  one code of ours that differs. A server that a game's maker wrote loses
  all of its own, such as 4000 "room full".
- **The address.** `dial` (`native.rs:376-397`) says it connects "to the
  first of `host`'s addresses that answers", and gives each address all of
  the time that is left. When the first one swallows the packets without an
  answer (an IPv6 address on a network that routes it nowhere), it uses the
  whole 5 seconds, and the next turn gives `TimedOut` with the second
  address never tried. A browser on the same machine tries the other family
  after a moment. An address that refuses fails fast and is no problem.

## Nick input

None.

## Scope

**In:**
- **One URL check:** `WsClient::connect` calls `check_url` before
  `imp::Client::connect` on every platform. `target` keeps the parse and
  loses its own checks of the scheme and the host; the web's call goes.
- **One reading of a close code:** `close_of(code, reason)` moves to
  `net.rs`, used by both. On the desktop, a close that the server started
  ends the link with what its code and reason say (no frame is 1005). A
  close that the game asked for stays `Normal`.
- **Every address gets its turn:** the addresses alternate between IPv6 and
  IPv4, the system's first one first, and each but the last gets half of
  the time that is left. With one of each and the default 5 seconds, the
  second is tried after 2.5 seconds at the latest.
- **Either order with 2665:** if 2665 is done, a close that a failed write
  or read follows is read by `close_of` too; if not, nothing to do (2665
  ends it as every close ends then).

**Out (do not do):**
- Racing the addresses on several threads (RFC 8305). It connects sooner
  and leaves threads behind that outlive the call. The comment at `dial`
  says why the simple form was kept.
- A link that dies after it opened (2656).
- The thread's idle wakeups (2642).

## Implementation steps

1. Move the check into `WsClient::connect`, and take the two dead branches
   out of `target`. A port left empty (`ws://h:/`) still means the
   scheme's own.
2. Move `close_of` to `net.rs` as `fn close_of(code: u16, reason: &str) ->
   WsClose`, and call it from `web.rs`'s `Closed::Opened`.
3. In `serve`, keep the server's code and reason where the close arrives,
   unless the game closed first, and return it at both ends of a closing
   link: the `CLOSE_WAIT` deadline, and a read that gives
   `ConnectionClosed`.
4. Split `dial`'s policy into a function that takes the connect as a
   closure, `Fn(&SocketAddr, Duration) -> io::Result<T>`, so that its tests
   need no network. Keep a timeout of `Duration::MAX` working, and leave
   `Shared::dialing` and the drop that doesn't wait as they are.
5. Say in `WsClose::Normal`'s and `Error`'s docs which codes are which.

## Acceptance criteria

- [ ] `a_url_that_isnt_a_websockets_is_refused_at_once`
      (`crates/app/tests/net.rs`) also refuses `ws://127.0.0.1:99999`,
      `ws://127.0.0.1:bad` and `ws://127.0.0.1/#room`.
- [ ] One table of (code, reason, expected `WsClose`), with no frame, 1000,
      1001, 1009, 4000 and an empty reason, runs against the web's fake
      socket and against a `tungstenite` server on 127.0.0.1.
- [ ] A server that closes with 1009 after the game called `close` gives
      `Normal`.
- [ ] With a fake connect: a first address that never answers and a second
      that does gives a stream after half of the time; every address
      refusing gives `Refused`; every address hanging gives `TimedOut` at
      the deadline and not later.
- [ ] The other tests of `crates/app/tests/net.rs` pass unchanged.
- [ ] The completion notes have a `Behaviour:` line for each of the three
      (a desktop game now hears `Error` where it heard `Normal`), and a
      `Guard:` line naming the shared table and the URL test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-app`'s clippy and tests with the `net` feature pass locally.

## Tests required

- Unit: `close_of`'s table; the order of the addresses; the dial policy
  over a fake connect.
- Integration: the codes and the URLs, in `crates/app/tests/net.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
