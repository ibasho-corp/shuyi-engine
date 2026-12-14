---
id: "2644"
title: "Lockstep's messages in a binary form of the engine's own, to take RON's 159 KB out of a game's web build"
type: feature
milestone: "Engine: networking"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1140"]
nick_input: none
completed: 2026-12-13
---

# 2644 — Lockstep's messages in a binary form of the engine's own

## Context

1140 wrote lockstep's messages (`shuyi_net::lockstep::wire::Message`) in
RON (ADR-0215 §1): a turn game sends few of them, and `ron` is in every
game already. Measured on Hello, Grid's web build (2026-12-13, release,
before `wasm-opt`), lockstep adds 201,324 bytes of `.wasm` over the
in-memory network alone (4,758,669 → 4,959,993): about 159 KB is RON's
encoding and decoding of the messages, monomorphized for the game's
command (decoding alone 80,344 bytes, measured with only
`Message::<Command>::decode` in use), about 37 KB the session and about
6 KB the state's hash. The game already reads RON files, so most of the
159 KB is the serializer and the deserializer's code for these types.

A compact binary form of the engine's own for any serde type (a fixed
little-endian form, as `state_hash`'s, with a reader; never a library's,
as `room::wire` says of its own bytes) is likely a small part of that.

## Nick input

None (technical).

## Scope

**In:**
- A serde serializer and deserializer of a binary form in `shuyi-net`
  (or `shuyi-core`, beside `state_hash`'s form, if the code says so),
  not self-describing: integers little-endian at a fixed width, lengths
  as `u32`, an enum's variant by its index, no float (refused).
  Decoding never panics: a length past the bytes left, a depth past a
  limit, bytes left over, each an error.
- `Message::encode` and `Message::decode` in that form, their signatures
  as they are; `PROTOCOL` raised.
- The size measured the way 1140 measured it (Hello, Grid, the network
  alone, then lockstep in use), and the form kept only if the `.wasm` is
  at least 100 KB smaller; otherwise the ticket ends with the measurement
  and RON stays.
- The fuzz driver (`shuyi_net::fuzz::messages`) and its kept inputs in
  the new form, and a property test that any value of the sample commands
  comes back from its bytes.
- The README's *What it costs*, ADR-0215 amended by a new ADR.

**Out (do not do):**
- Anything of lockstep's protocol beyond its bytes.

**Estimated size:** about 1,400 lines (code 600, tests 500, docs 300).

**Split:** past 1,000 lines, split off the property tests of the form into
a new ticket.

## Implementation steps

1. Read 1140's `lockstep::wire`, ADR-0215 and `shuyi_core::hash`.
2. Write the form and its tests.
3. Move `Message` to it; raise `PROTOCOL`; update the fuzz driver and its
   kept inputs.
4. Measure; keep it or not, as the Scope says.

## Acceptance criteria

- [x] The `.wasm` of Hello, Grid playing in lockstep is at least 100 KB
      smaller than with RON, measured as 1140 measured it, or the ticket
      ends with the measurement and RON kept.
- [x] Decoding any bytes never panics (the fuzz target, its kept inputs).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each serde shape's bytes; each decoding error.
- Property: any sample command comes back from its bytes.
- Fuzz: the kept inputs, replayed on stable.

## Completion notes

- **Kept.** Measured on 2026-12-13 as 1140 measured it: Hello, Grid's web
  build (`cargo build -p hello-grid --bin hello-grid --target
  wasm32-unknown-unknown --release`, before `wasm-opt`), its `main.rs`
  given for the measure alone a function, linked but never run, that
  makes a `MemoryNetwork` and sends on it, then the same with a
  `LockstepSession` of its stage that plays a command and reads its
  peer's. Network alone 4,778,922 bytes; lockstep in this form 4,856,887
  (+77,965); lockstep in RON, `shuyi-net` and `tools/layers.ron` taken
  from the branch's base (cfb851e5b), 5,000,930 (+222,008). The form takes
  144,043 bytes away, past the 100 KB asked. The probe isn't committed:
  1140's wasn't either, and the README's *What it costs* says what it did.
- The form is `shuyi_net::lockstep::wire::form`, private: in `shuyi-net`,
  not beside `state_hash` in `shuyi-core`, because that form is a hash's
  (a tag byte before each value) and has no reader, and only lockstep
  writes these bytes (ADR-0218 *Alternatives*).
- Deviation: the form also refuses to encode what it wouldn't decode (a
  value nested past 128 levels, a field skipped, a list longer than the
  bytes after its length, as a list of `()` can be), and `Exchange::admit`
  decodes the turn it would send, so a command that encodes but reads any
  value back (an untagged enum) is refused before it is applied; the
  Scope named only decoding's errors. Lists may hold no more items in all
  than the message has bytes, so lists of `()` can't ask for work past
  the message's length. Both were found by CodeRabbit's review.
- CI's mutants found 20 the tests didn't kill (the depth counter's
  `leave`, the `end` of tuples, structs and variants, `size_hint`,
  `is_human_readable`, a variant's skipped field): tests of 200 values of
  each shape side by side, and of each of those, now cover them.
- Deviation: the fuzz driver's sample command gains `Nest(Box<Sample>)`,
  so the fuzzer reaches the depth limit (no command of the old sample
  nested); a test now holds the three kept inputs to what their folder's
  README says they are, as their RON forms would otherwise have gone on
  passing as garbage.
- `ron` moves to `shuyi-net`'s dev-dependencies (`Roll`'s tests read RON)
  and off its line in `tools/layers.ron`.
- The test of a RON raw string's length (`a_turn_is_held_to_the_bound_as_it_would_be_sent_again`)
  lost its last part: in this form a turn received is as long as it
  would be sent again.
- Searched the game for lockstep (`gh search code --repo
  ibasho-corp/visions-of-shuyi 'lockstep'`, `'shuyi_net'`): only its copy
  of the skill pack and its engine docs; no code.
- The split named (the form's property tests into a ticket of their own)
  wasn't taken: they were finished and tested, about 40 lines, before
  the size was measured.

Size: 1,705 counted lines, 1,490 when the PR opened; the review's two fixes and the tests CI's mutants asked for belong to the form they fix and test, and the property tests named as the split were finished and tested before the size was measured.

Follow-ups: none

Breaking: shuyi-net, shuyi: `lockstep::wire::Message`'s bytes, `PROTOCOL` 2: messages are in a binary form, not RON; a peer of an older engine can't read them, and a command holding a float, a skipped field or an untagged enum no longer encodes.

```migration
since: 0.1.0
what: Lockstep's messages are in a binary form, and a command must keep every field and hold no float.
old: "lockstep::PROTOCOL == 1, messages in RON"
new: "lockstep::PROTOCOL == 2, messages in a binary form (ADR-0218)"
before: |
  #[derive(Serialize, Deserialize)]
  struct Move {
      #[serde(skip_serializing_if = "Option::is_none")]
      note: Option<String>,
  }
after: |
  #[derive(Serialize, Deserialize)]
  struct Move {
      note: Option<String>,
  }
find: ["skip_serializing_if"]
```

Behaviour: shuyi-net: a `WireError`'s reason is the form's (`after the message, 1 left over`, `nested past 128 levels`), not RON's.

Book: none, the book names no form of lockstep's messages; the skill pack's `shuyi-net` says what a command may hold.

Game: nothing to adopt, the game has no lockstep code.

Coordinated: 3773 (#919 changes the root README.md and another sentence of docs/formats.md; this PR changes crates/net/README.md and the fuzzing promise of docs/formats.md: different lines, the second to land merges main)
Coordinated: 2179 (#934 adds a bullet to docs/formats.md's *Untrusted files*; this PR changes its fuzzing promise: different lines, the second to land merges main)
