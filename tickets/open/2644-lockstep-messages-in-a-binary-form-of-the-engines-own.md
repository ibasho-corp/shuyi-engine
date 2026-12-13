---
id: "2644"
title: "Lockstep's messages in a binary form of the engine's own, to take RON's 159 KB out of a game's web build"
type: feature
milestone: "Engine: networking"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["1140"]
nick_input: none
completed:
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

- [ ] The `.wasm` of Hello, Grid playing in lockstep is at least 100 KB
      smaller than with RON, measured as 1140 measured it, or the ticket
      ends with the measurement and RON kept.
- [ ] Decoding any bytes never panics (the fuzz target, its kept inputs).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each serde shape's bytes; each decoding error.
- Property: any sample command comes back from its bytes.
- Fuzz: the kept inputs, replayed on stable.

## Progress

- Steps 1–3: the form (`lockstep::wire::form`, in `shuyi-net`, private),
  its unit and property tests, `Message` on it, `PROTOCOL` 2, the fuzz
  driver's sample nests, the kept inputs written again; `cargo test -p
  shuyi-net --all-features` passes. Next: step 4, the measurement.

## Completion notes
