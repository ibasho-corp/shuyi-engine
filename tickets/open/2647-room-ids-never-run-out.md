---
id: "2647"
title: "Make room ids never run out: after 65,536 rooms in a director's life, Play answers Busy forever"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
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

## Nick input

None.

## Scope

**In:**
- `Director::open` reuses the lowest id not currently open, so it never
  fails because ids ran out. The doc says "never reused while open".
  (Choose this over widening `RoomId`: it keeps the wire's `u16` and the
  public type; if the wire turns out to need ids that are never reused,
  widen to `u32` instead and write a `Breaking:` line.)
- The server's `PeerId` counter skips an id still in `Links::open`.
- The churn test's `check()` gains "`Busy` implies `rooms.len() ==
  rooms_max`".
- **Either order with 2648:** if 2648 is done, its room fuzz calls
  `check()` and picks the new line up, nothing to do; if not, nothing to
  do (2648 calls `check()` when it lands).

**Out (do not do):**
- Widening `PeerId` (a public type the game's net code may name).

## Implementation steps

1. In `crates/net/src/director.rs`, replace `next_room` with a search
   for the lowest free id among `self.rooms` keys (a `BTreeMap`: walk
   the keys for the first gap), and fix the doc on `RoomId`.
2. In `crates/server/src/conn.rs`, take the next `PeerId` and skip it
   while `Links::open` holds it (the hub owns `Links`: ask it, or keep a
   set of live ids beside the counter).
3. In `crates/net/tests/director.rs`, add the `Busy` line to `Churn::check`.
4. Add the 70,000-room test in `crates/net/src/director/tests.rs`.

## Acceptance criteria

- [ ] A director test opens and closes 70,000 rooms (about 1 s in debug)
      and gets no `Busy` while fewer than `rooms_max` rooms are open (the
      guard, `AGENTS.md` rule 14).
- [ ] `Churn::check` asserts that a `Busy` answer means `rooms.len() ==
      rooms_max`.
- [ ] A server test: with the counter set near `u32::MAX` and an id held
      open, the next peer skips it.
- [ ] `RoomId`'s doc says "never reused while open".
- [ ] The completion notes have a `Behaviour:` line (room ids are reused
      after a room closes) and a `Guard:` line naming the 70,000-room
      test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s and `shuyi-server`'s clippy and tests pass locally.

## Tests required

- Unit: the 70,000-room test; the wrapped `PeerId` skip.
- Property: the churn's `check()` with the new `Busy` line.

## Completion notes

*(Filled in by the session that completes the ticket.)*
