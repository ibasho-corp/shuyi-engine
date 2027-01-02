# ADR-0330: A large number is 18 decimal digits and a power of ten, in integers that cut

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 2798; 3614 (the idle template part)
- **Extends:** ADR-0002 §2 (no float in a simulation); ADR-0302 §2 (the formatter takes one more kind of number)
- **Governs:** `crates/core/src/bignum.rs`, `crates/core/src/bignum/`, `examples/embers/`

## Context

An idle game's numbers grow past an `i64` (9.2 × 10^18) within hours, and
the genre usually counts in floats. A simulation here has none
(ADR-0002 §2): a save, a replay and a record must give the same state on
every target. The player reads three or four digits of such a number, in
decimal, cut and never rounded up (ADR-0302).

## Decision

1. **`shuyi_core::BigNum`** is an `i64` mantissa of 18 decimal digits and
   an `i32` power of ten, normalised, so equal numbers are equal fields
   and hash the same. It has `+ - * /`, `pow(u32)`, `Ord`, `Sum` and
   serde, and no float anywhere, not even to convert from one.
2. **It cuts toward zero** where the digits run out, in every operation,
   and **saturates** at `MAX` and `MIN` (about 10^1,000,000,000): no
   operation panics but a division by zero, which `checked_div` answers.
3. **A sum's order may show in its last digit**, as in any number of fixed
   precision. So rules that merge or split a time (`TimedTurns`) step it
   by a fixed unit, a second say, whatever the command's length.
   `examples/embers` does, and tests it.
4. **Saved as a pair**, `(15, 302)`, its mantissa without trailing zeros:
   exact, short, and readable in a diff.
5. **A message takes one** as `Arg::Big`. Each style writes it as it
   writes an integer while it is short, then as `1.5e303` with the
   language's own decimal mark.

## Consequences

- A game counts in `BigNum` with the operators it knows, and its record
  replays to the same hash on x64, ARM64 and wasm32 (golden tables).
- It is slower than an `i64`: a game counts in it only what outgrows one.
- Small amounts added to a huge one vanish, 18 digits down.

## Alternatives considered

- **`f64`, or a float mantissa with an exponent**, the genre's usual: fast,
  but banned in a simulation, and powers differ by platform.
- **A binary mantissa**: cheaper to normalise, but 0.1 isn't exact, and
  the digits shown need a conversion that can be off by one.
- **Arbitrary-precision integers**: exact, but a dependency or much code,
  an allocation a number, and a cost that grows with the number, for
  digits nobody reads.
- **`i128`**: ends at 1.7 × 10^38, which an idle game passes too.
