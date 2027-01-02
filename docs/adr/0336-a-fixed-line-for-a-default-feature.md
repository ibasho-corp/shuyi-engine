# ADR-0336: A default feature gained or lost is a `Behaviour:` line of a fixed form, which CI asks for and `changes` reads

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 3798; 3084 (the default that a game missed)
- **Extends:** ADR-0108 (one kind of `Behaviour:` line has a fixed form and a gate); ADR-0171 (what `changes` reads of a game's `Cargo.toml`)
- **Governs:** `crates/xtask/src/api.rs`,
  `crates/cli/src/contract/changes/`, `tickets/README.md`

## Context

A game that turns a crate's default features off names the ones it keeps,
so it doesn't get a feature that later joins the default. 3084 made
`in-house-sound` a default and said so in prose; a game's pin move passed
the sentence over and went on without it. ADR-0108 has no gate, as most
behaviour changes leave no mark a tool can see. A default list does: it
is data in each crate's manifest.

## Decision

1. The line is
   ``Behaviour: <crate>[, <crate>…]: default features gain `<feature>` ``
   or ``… lose `<feature>` ``, one per feature, followed by nothing or by
   `: <more>`.
2. `cargo xtask api --pr-branch` reads each catalog crate's `default`
   list of the base and the head from `cargo metadata`, and fails a
   ticket's PR whose notes lack the line for a crate and a feature.
3. `shuyi changes` reads the `gain` lines of each entry and lists each
   `Cargo.toml` line that has the crate's default features off and
   doesn't name the feature, in `defaults`.
4. `xtask` and `shuyi-cli` share no crate, so each reads the form itself,
   and both are tested on the examples of `tickets/README.md`.

## Consequences

- The next default change announces itself, and points at the game's
  line.
- A line written before this form (3084's) is not read.
- A feature reached only through another doesn't count as named, so a
  game may be told to name one it already has.
- A PR for no ticket's work (a Crew pin, a Dependabot bump) isn't asked,
  as for `Book:` lines.

## Alternatives considered

- **Reading free prose** for feature names: it can't be gated, and was
  what failed.
- **A field of `changes.json`** for default changes: the feed would grow
  for what the line's text already carries, and installed tools read the
  line today as text.
- **`shuyi doctor`**: it checks the machine, and nothing runs it at a pin
  move.
