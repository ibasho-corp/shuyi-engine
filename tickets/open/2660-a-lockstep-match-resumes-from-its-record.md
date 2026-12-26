---
id: "2660"
title: "A lockstep match goes on from its saved record after every player has closed the game"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2660 — A lockstep match goes on from its saved record

## Context

From the audit of 2026-12-22. Read from the code.

A lockstep peer that restarts gets the whole match back from the others
(1140, ADR-0215 §3). When every player closes the game, or two friends
both reload their page, nobody holds it. The match is lost. Turn games
between friends often last longer than one sitting.

What to save is there already. `LockstepSession::played()` gives every
command with its seat and hash, its docs call it "with the seed, the
game's record" (`crates/net/src/lockstep/session.rs:118`), and `Played`
derives `Serialize` and `Deserialize`. Nothing takes it back: `new`
(`session.rs:73`) is the one constructor, it starts at turn 0 with an empty
exchange, and `exchange()` is read-only. A game can't get round it. Rules
rebuilt at turn 20 give a session that says it has played 0 commands to a
state that isn't turn 0's, which its peer reads as a desync.

No open ticket plans it: searched on 2026-12-22 for resume, rejoin,
correspondence and saved match. 2551 leaves recording and replaying an
online match out.

## Nick input

None.

## Scope

**In:**
- **`LockstepSession::resume(rules, setup, whose_turn, record) ->
  Result<Self, ResumeError>`**: `rules` as `new` takes them, at turn 0;
  `record` a `Vec<Played<R::Command>>`. For each entry, in order, it checks
  that `whose_turn` gives the entry's seat, applies the command, and
  compares the state's hash with the entry's.
- **`ResumeError`**, `#[non_exhaustive]` (ADR-0039), names the turn and
  why: another seat's turn, a command the rules refuse, a hash that
  differs, a state that won't hash, or a command that lockstep can't send
  (too long, or it doesn't encode). A saved file is untrusted: a bad one is
  an error and never a panic.
- **What the two ends do next is the handshake's, unchanged.** A resumed
  end waits for every seat's hello before it plays. Two records of
  different lengths meet through the normal catch-up, and two that part
  are a desync at the turn where they do.
- The step in `skills/shuyi-net/SKILL.md`: save `played()`, the seed and
  this end's seat after each turn, and resume from them.

**Out (do not do):**
- A file format, or where a game keeps the record: a game's save is the
  game's (`Played` is serde).
- Finding the other player again: 1141's codes and 1145's sessions.
- A record of a tick game's rooms: a room belongs to its server.
- A driver of `Exchange` other than the session. 2720 can already hand a
  record to `Exchange::play`, turn by turn.

## Implementation steps

1. In `exchange.rs`, split what `admit` checks from the transport's own
   limit: a `pub(super)` helper that holds a command to `MAX_TURN` and to
   its decode, used by `admit` and by the next step.
2. A `pub(super) fn recall(&mut self, played: Played<C>) -> Result<(),
   Unplayable>` that records a turn with nothing linked: it pushes to
   `played` and `hashes`.
3. `resume` in `session.rs`, on `new` and `recall`; `ResumeError` with its
   `Display`, as `CommandError` has.
4. Docs: `lockstep.rs`'s *Reconnecting*, the README's lockstep part, and a
   doc example on `resume` that saves a game of `TicTacToe` and goes on.

## Acceptance criteria

- [ ] Two sessions play 6 turns over a `MemoryNetwork` with seeded faults.
      Both records are written as RON and read back, and the sessions and
      the network are dropped. One end resumes with 6 turns and one with 5,
      on a new network. They play to the end, and the hashes equal those of
      the same game played without a break.
- [ ] A resumed session gives `CommandError::Waiting` before its peer's
      hello, whosever turn it is.
- [ ] A record with one command, one seat or one hash changed is refused,
      and the error names that turn. An empty record equals `new`.
- [ ] A record that parted from the peer's at turn 3 stops both ends at a
      desync.
- [ ] No byte on the wire changes: `PROTOCOL` stays 2, and the kept inputs
      of `crates/net/tests/fuzz-regressions/` replay.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s clippy and tests pass locally.

## Tests required

- Unit: each `ResumeError`, and its text.
- Property: any game of random legal tic-tac-toe moves, cut at any turn and
  resumed from its record, has the hashes of the uncut game.
- Integration (`crates/net/tests/lockstep.rs`): the first criterion.

## Completion notes

*(Filled in by the session that completes the ticket.)*
