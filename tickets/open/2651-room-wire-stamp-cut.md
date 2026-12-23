---
id: "2651"
title: "Stop the room wire's 255-byte stamp cut from making the server refuse clients of its own build"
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

# 2651 — Stop the room wire's 255-byte stamp cut from making the server refuse clients of its own build

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`put_text` (`crates/net/src/room/wire.rs:531-536`) cuts each text of a
`Made` stamp at `floor_char_boundary(255)`. The director
(`crates/net/src/director.rs:514`) compares the decoded, cut stamp with
its own full `self.made`. Nothing caps `Made::new`'s texts
(`crates/core/src/made.rs:124`).

**The counterexample:** a server and a client of one build whose game
word is 300 bytes long. The client's `Hello` arrives cut to 255 bytes,
`made.check(&self.made)` fails, and the director answers
`Refusal::OtherBuild`: `refused.other_build` is 1 (the finder's
reproduction).

Real game words (name, version, `git describe`) are far under 255 bytes,
so the impact is low.

The audit of 2026-12-22 proposes to close this ticket: 2646 fixes it more
simply, with `Director::new` cutting its own stamp by the wire's rule, so
a build always welcomes itself and no error path is needed. Its proptest
over texts of 0 to 600 bytes moves there too.

## Nick input

None.

## Scope

**In:**
- `Director::new` refuses a stamp with a text over 255 bytes, with a
  clear error naming the text; the server refuses it at start the same
  way.
- A unit test of the 300-byte case and a proptest that a director
  always welcomes its own build.

**Out (do not do):**
- Widening the wire's text length.
- Changing `Made` itself.

## Implementation steps

1. In `crates/net/src/room/wire.rs`, add `pub(crate) const MAX_TEXT:
   usize = 255` and use it in `put_text`.
2. Make `Director::new` return an error (or add a checked constructor
   the server calls) when any text of its `Made` is longer than
   `MAX_TEXT` bytes; the error names the field. `shuyi-server`'s start
   reports it.
3. Add the tests in `crates/net/src/director/tests.rs`.

## Acceptance criteria

- [ ] A director built with a 300-byte game word is refused at build
      with an error naming the field (unit test).
- [ ] A proptest over stamps of 0 to 600 bytes of arbitrary Unicode:
      either the director refuses the stamp at build, or it welcomes a
      client with the same stamp (the guard, `AGENTS.md` rule 14).
- [ ] The completion notes have a `Behaviour:` line (a long stamp is
      refused at start) and a `Guard:` line naming the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s clippy and tests pass locally.

## Tests required

- Unit: the 300-byte game word.
- Property: stamps of 0 to 600 bytes (generator: arbitrary `String`s,
  multi-byte characters included, near the 255 edge; fixed inputs: 255
  ASCII bytes, and 254 bytes followed by a 2-byte character).

## Completion notes

*(Filled in by the session that completes the ticket.)*
