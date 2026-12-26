---
id: "2659"
title: "A lockstep match under way isn't ended by a stranger's wrong hello, and an end that stops closes its links so nobody waits for it"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2659 — A wrong client ends no lockstep match, and a stopped end leaves nobody waiting

## Context

From the audit of 2026-12-22. Read from the code, not run. Lockstep is
1140's (done), its handshake ADR-0215 §3's.

**1. One wrong hello stops everyone.** When a link that holds no seat
sends bytes that are no message, `Exchange::receive` closes that link
alone: "it breaks no match" (`crates/net/src/lockstep/exchange.rs:332-336`).
When it sends a well-formed `Hello` of another build, seed, number of
seats or seat, `greet` stops the whole session for good
(`exchange.rs:363-368`, `halt(Stop::Refused)`). So in a match of three at
turn 40, a friend on an old build who types the same code ends it for the
two who play on. ADR-0215 §3 decided that a refusal stops the session. It
thought of the first meeting of two builds, not of a match under way; its
last point says that an end caught up "plays on while a peer is away".

**2. An end that stops says nothing.** Only a desync is told to the peers.
`Stop::Unhashable` (`crates/net/src/lockstep/session.rs:187`, `223`),
`Refused` and `Broken` stop this end and leave its other links open. Those
peers still see it seated, `ready()` stays true, `stop()` is `None`, and
they wait for its turn for ever.

No link between two players' machines exists yet, so nobody meets this
today. 1141 (room codes) and 1143 (LAN) let such links in.

## Nick input

None.

## Scope

**In:**
- **A wrong hello closes its own link once a match is under way:** when it
  comes from a link with no seat, and another peer's hello has passed or a
  turn has been played here. The match goes on.
- **`Exchange::refused()`** gives the last link closed that way, its
  `PeerId` and its `Refusal`, so a screen can say "someone on another
  version tried to join". `LockstepSession` passes it on.
- **Before that, a wrong hello still stops the session** with
  `Stop::Refused`, so that two players of two builds both read why. A peer
  that holds a seat and says a wrong hello still stops it too.
- **`Exchange::halt` takes the transport** and closes every link, after
  what was sent. `broken`, `greet`'s stop and both `Unhashable` paths use
  it. The peers get `Disconnected`, and their `ready()` turns false.
- **A desync keeps its links,** on purpose: it sends `Parted`, and answers
  a peer that comes back (`exchange.rs:213-231`).
- **A short ADR** that amends ADR-0215 §3 (the `write-adr` skill): a
  refusal closes a link, and stops only a match that hasn't begun; a
  stopped end closes its links unless it stopped at a desync.

**Out (do not do):**
- The refusal's type, `Refusal::Build` (2606 does it).
- Starting a stopped session again. A new session from the same rules is
  caught up by any peer that still plays.
- Making lockstep safe against a hostile peer: it is for friends
  (ADR-0006 §4).
- A claimed `have` that is never forgotten (2650).

## Implementation steps

1. Write the two failing tests (the first two criteria).
2. `greet`: on a failed `Setup::check`, forget and disconnect the link as
   now. Then record it and return, when this end is under way and the peer
   holds no seat; else stop.
3. `halt(&mut self, transport, stop)`: record the stop, then disconnect
   each linked peer. A private `stopped_at` keeps the desync's path apart:
   `desync` and a `Parted` told by a peer use that one. A stopped end must
   not answer a peer that connects later, except at a desync, as today.
4. Follow the new signature in `session.rs`, `lockstep/debug.rs:244` and
   `lockstep/tests.rs:496`.
5. The docs of `Stop::Refused` and `Exchange`, `lockstep.rs`'s module docs
   (*The handshake*), and *When it fails* in `skills/shuyi-net/SKILL.md`.

## Acceptance criteria

- [ ] A match of 3 seats at turn 5 gets, one after another, a link with
      another protocol, build, seed, number of seats, a seat already
      this end's and a seat past the match's. Each is closed, `refused()`
      names what differs, and the match plays to its end with equal
      hashes.
- [ ] An end whose state won't hash stops, in `command` and in `update`;
      each of its peers gets `Disconnected`, and its `ready()` is false.
- [ ] The same for an end that stops because one peer of two broke the
      protocol: the other peer is told.
- [ ] `another_build_is_refused_on_both_ends_naming_what_differs`
      (`crates/net/tests/lockstep.rs`) and the desync tests, a peer that
      comes back to one included, pass unchanged.
- [ ] The ADR exists with its `Amends:` line for ADR-0215 §3.
- [ ] The completion notes have a `Breaking:` line with its `migration`
      block (`Exchange::halt`), a `Behaviour:` line and a `Guard:` line
      naming the strangers' test and the stopped end's (`AGENTS.md`
      rule 14).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s clippy and tests pass locally, with the `testing` and `debug` features.

## Tests required

- Unit (`crates/net/src/lockstep/tests.rs`): each way to stop, and what
  its peers see; a wrong hello before and after the first good one.
- Integration (`crates/net/tests/lockstep.rs`): the match of three.

## Completion notes

*(Filled in by the session that completes the ticket.)*
