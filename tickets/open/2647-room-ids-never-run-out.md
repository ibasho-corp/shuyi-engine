---
id: "2647"
title: "Make room ids never run out: after 65,536 rooms in a director's life, Play answers Busy forever"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2647 — Make room ids never run out

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`RoomId` is `pub struct RoomId(pub u16)` (`crates/net/src/director.rs:97`),
documented "never reused while its director runs" (`director.rs:88`).
`Director::open` (`director.rs:477-479`) does `RoomId(u16::try_from(
self.next_room).ok()?)`, and `next_room` only grows. **The
counterexample:** open and close 65,536 rooms; the next `Play` is
answered `Busy` with zero rooms open, and nothing is logged (the
finder's reproduction). With the default `idle_close_s: 60`, a server
that opens about one non-warm room a minute loses every non-warm room
in about 45 days. The trails server 2618 deploys would hit it.

The same shape, much further off: `PeerId` is `pub struct PeerId(pub
u32)` (`crates/net/src/transport.rs:19`), handed out by an `AtomicU32`
counter (`crates/server/src/serve.rs:38`, `conn.rs:135`). It wraps after
2^32 links and could then hand out an id still open in `Links::open`
(`crates/server/src/hub.rs:80`).

The game doesn't use `RoomId` (`gh search code --repo
ibasho-corp/visions-of-shuyi RoomId`: no hits).

No message carries a room's id (`crates/net/src/room/wire.rs`), so a
wider one changes no byte on the wire. Reusing ids would end the promise
that a log line names one room (`director.rs:28-29`), which
`a_room_id_is_never_reused` (`director/tests.rs:334`) and the churn test
(`tests/director.rs:410`) prove.

The audit of 2026-12-22 proposes to close this ticket: 2646 fixes the
same director, server and churn test, and its scope now holds all of this
one's.

Amended 2026-12-22 (audit): `RoomId` is widened to `u32` instead of
reusing ids, and the ticket is proposed for closing into 2646.

## Nick input

None.

## Scope

**In:**
- `RoomId(pub u32)`: `open` takes `RoomId(self.next_room)` and moves on
  with `checked_add`. Ids are still never reused.
- The server's `PeerId` counter skips an id still in `Links::open`.
- The churn test checks, when a `Busy` is answered, that `rooms_max`
  rooms are open.

**Out (do not do):**
- Widening `PeerId` (a public type the game's net code may name).

## Implementation steps

1. In `crates/net/src/director.rs`, widen `RoomId` and use `next_room`
   as it is; three test lines follow (`director/tests.rs:64` and `:345`,
   `tests/director.rs:207`).
2. In `crates/server/src/conn.rs`, take the next `PeerId` and skip it
   while `Links::open` holds it (the hub owns `Links`: ask it, or keep a
   set of live ids beside the counter).
3. In `crates/net/tests/director.rs`, check each `Busy` in `Server::tick`
   as its event is handled: a room may close later in the same tick.
4. Add the room-id test in `crates/net/src/director/tests.rs`.

## Acceptance criteria

- [ ] A director whose `next_room` is set to 65,535 opens two more rooms,
      ids 65,535 and 65,536, and answers no `Busy` (the guard,
      `AGENTS.md` rule 14); `a_room_id_is_never_reused` still passes.
- [ ] The churn test asserts that `Busy` is answered only with
      `rooms_max` rooms open.
- [ ] A server test: with the counter set near `u32::MAX` and an id held
      open, the next peer skips it.
- [ ] The completion notes have a `Breaking:` line (`RoomId`'s field is a
      `u32`), a `Behaviour:` line (`Play` still opens rooms after 65,536
      of them) and a `Guard:` line naming the room-id test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s and `shuyi-server`'s clippy and tests pass locally.

## Tests required

- Unit: the room past id 65,535; the wrapped `PeerId` skip.
- Property: the churn test with its `Busy` check.

## Completion notes

*(Filled in by the session that completes the ticket.)*
