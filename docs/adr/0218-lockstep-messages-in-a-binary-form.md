# ADR-0218: Lockstep's messages in a binary form of the engine's own

- **Status:** Accepted
- **Date:** 2026-12-13
- **Related tickets:** 2644 (this), 1140 (lockstep, in RON)
- **Amends:** ADR-0215 §1 (lockstep's messages in a binary form of
  `shuyi-net`'s own, not RON); ADR-0155 §4 (`shuyi-net` depends on
  `serde`, and on `ron` only in its tests)
- **Governs:** `crates/net/src/lockstep/wire.rs`,
  `crates/net/src/lockstep/wire/`, `crates/net/src/fuzz.rs`,
  `crates/net/tests/fuzz-regressions/`

## Context

ADR-0215 §1 wrote lockstep's messages (`Message<C>`: `Hello`, `Turn`,
`Past`, `Parted`) in RON: a turn game sends a few a turn, and `ron` is
in every game already. Its *Consequences* measured what that costs on
Hello, Grid's web build (release, before `wasm-opt`): lockstep adds
201,324 bytes of `.wasm` over the in-memory network alone, about 159 KB
of it RON's encoding and decoding of the messages, monomorphized for the
game's command. The game reads RON files already, but not these types:
the serializer and deserializer's code for `Message<C>` is new code in
every game that plays in lockstep. Its *Alternatives* left a binary form
of the engine's own to 2644, kept only if it is at least 100 KB smaller.

What else holds:

- Both peers of a match run one build (the handshake checks the `Made`),
  so the form needs no version of its own beyond lockstep's `PROTOCOL`.
- The messages are untrusted bytes from a peer (ADR-0172's threat
  model): decoding never panics, and stops a value nested too deep.
- `state_hash` (ADR-0022 §4) already feeds any serde value to a hash in a
  fixed form of its own, with a tag byte before each value; it writes no
  bytes and has no reader.
- Every peer holds a turn to `MAX_TURN` by its length as it would be sent
  again, its number, seat and hash at their largest (ADR-0215 §2).

## Decision

### 1. The form

`shuyi_net::lockstep::wire::form`, private to the crate: a serde
serializer (`to_bytes`) and deserializer (`from_bytes`) of a form that
is not self-describing. A value is read by its type alone:

- integers little-endian at their own width (`u8` one byte, `i32` four,
  `u128` sixteen); a `bool` one byte, 0 or 1; a `char` its `u32`;
- a string or a byte string: its length as a `u32`, then its bytes;
- a sequence or a map: its number of items as a `u32`, then each, a
  map's key before its value;
- an option: a byte, 0 for none, 1 then its value;
- a struct, a tuple and their kinds: their fields in order, no length,
  no names; a unit: nothing;
- an enum: its variant's index as a `u32`, then its fields;
- no float: one doesn't encode or decode (ADR-0002: no floats in a
  simulation's commands).

### 2. Decoding never panics, and encoding refuses what decoding would

Decoding stops with a reason, never a panic, at:

- bytes that end early, and bytes left over after the message;
- a length past the bytes left after it (so a list's length can't ask
  for more items than bytes, nor a string for more bytes);
- lists holding more items in all than the message has bytes: a list of
  `()` takes no bytes, and lists of them, each fitting the bytes after
  its length, could otherwise ask for work that grows as the square of
  the message's length, before the exchange holds a turn to `MAX_TURN`;
- a value nested past 128 levels (an option's value, a newtype's, an
  enum's variant and every sequence, map, tuple and struct are each a
  level), as RON's limit was;
- a byte that is no `bool` or option, a `u32` that is no `char`, a
  string that isn't UTF-8, a variant index past the enum's;
- a type that asks for any value (`deserialize_any`, `ignored_any`: an
  untagged enum, a flattened struct), which a form that isn't
  self-describing can't answer.

Encoding refuses the values whose bytes wouldn't decode: one nested past
128 levels, a field skipped (`skip_serializing_if`), a list longer than
the bytes after its length, and lists of more items than the message's
bytes. A type that encodes but reads any value back (an untagged enum)
is found only by decoding, so `Exchange::admit` decodes the turn it
would send: a command whose turn doesn't come back from its bytes is
refused before it is applied (`LockstepSession::command`'s
`CommandError::Unencodable`), and a command that is played is one every
peer decodes.

### 3. `Message` on it, `PROTOCOL` 2

`Message::encode` and `Message::decode` keep their signatures and write
and read this form; `PROTOCOL` is 2. `Hello` is variant 0, its first
field the protocol, in every later `PROTOCOL`, so a peer of another
version reads why it is refused. A peer of protocol 1 (RON) and one of 2
read each other's hello as bytes that aren't a message: each closes the
link (ADR-0215 §3), and neither plays. Both run one build in any match
that plays, so the two never meet but in a test.

A message's length no longer depends on its values but on its strings
and lists: `Exchange::turn_len` measures as before, and a turn received
is as long as it would be sent again.

### 4. Kept, by measurement

Measured as 1140 measured it (below, *Consequences*): the form is kept
because the web build of Hello, Grid playing in lockstep is at least
100 KB smaller with it than with RON.

### 5. Fuzzed as before

The fuzz driver (`shuyi_net::fuzz::messages`) is unchanged but for its
sample command, which gains a variant holding itself (`Nest`), so the
fuzzer reaches the depth limit. The kept inputs in
`crates/net/tests/fuzz-regressions/` are written again in this form, and
a test reads each as what that folder's `README.md` says it is.

## Consequences

- Measured on 2026-12-13, Hello, Grid's web build (release, before
  `wasm-opt`) making a `LockstepSession` of its stage over a
  `MemoryNetwork`, playing a command and reading its peer's, against the
  same game using the `MemoryNetwork` alone (4,778,922 bytes): lockstep
  adds 77,965 bytes in this form (4,856,887) and 222,008 in RON
  (5,000,930), each build of the same commit but `shuyi-net`. The form
  takes 144,043 bytes away, past the 100 KB 2644 asked: of RON's about
  159 KB for the messages, about 15 KB is left.
- A message is shorter on the network: a turn of tic-tac-toe is 18
  bytes, against 45 in RON.
- A message no longer reads as text in a capture; the debug view and the
  record show the commands, which are what a person reads.
- `shuyi-net` no longer depends on `ron` but in its tests (`Roll` read
  back from a saved game's RON).
- A game's command can't be an untagged enum, skip a field or hold a
  float. The first two were never in a turn game's commands; the third
  the rules' fence already refuses.

## Alternatives considered

- **RON, kept:** ADR-0215 §1; it costs the measured difference in every
  game that plays in lockstep.
- **`postcard` or `bincode`:** a new outside crate in a pure module for
  a form of a few hundred lines, its output then a dependency's, whose
  version a game's build pins and ours doesn't choose (as `room::wire`
  says of its own bytes).
- **The form beside `state_hash` in `shuyi-core`:** that form is a
  hash's, with a tag byte before each value so two values of one type
  never feed it alike; a message needs no tags, and a reader the hash
  doesn't. Only lockstep writes these bytes, so the form lives with it.
- **Lengths as variable-width integers:** a few bytes fewer a message,
  and a second way to write one length, which decoding must refuse.
- **Variant indexes as one byte:** serde gives a `u32`; an enum of more
  than 256 variants would need a second form.
