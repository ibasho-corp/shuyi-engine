# ADR-0310: A planning bot's copies are checked at its first decision of a game in release, at every one in debug

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4597 (this), 4340 (a rollout keeps one copy a seed)
- **Amends:** ADR-0027 §2 (which copies' lists are compared); ADR-0029 §3 (which copies' lists are compared)
- **Governs:** `crates/core/src/bots/rollout.rs`, `crates/core/src/bots/plan.rs`

## Context

- ADR-0027 §2 compares the legal commands of every copy with the root's,
  in every build, to find a `determinize` that changes them. A rollout
  decision of 8 candidates on 4 copies lists the commands 33 times.
- On Hello, Grid's rollout hero in an optimized build those lists are
  5–6 % of a decision (271 decisions, five rounds each of 8 × 4 and
  4 × 8 candidates and copies). A game whose list is dear pays more.
- A game balances its stages with millions of decisions, in optimized
  builds. Such a `determinize` is wrong in the game's code, not in one
  state's data, so the first decision nearly always shows it.

## Decision

1. **With debug assertions, every decision checks every copy**, as
   before: the game's tests, and `bench`, run so.
2. **Without them, a bot checks its first decision of a game**: every
   copy of that decision. A decision at a turn before the bot's last one
   is another game's first.
3. **The message is the same.** A candidate the copy refuses still
   panics at every decision of every build: applying it is the work, so
   the check is free.
4. `Checking` in `rollout.rs` holds the rule for `Rollout` and
   `TurnPlan`.

## Consequences

- A `determinize` wrong only later in a game panics in a debug build and
  not in a release one, where the bot plans on that copy. Its choice is
  still a command of the root, so the game goes on.
- A bot kept for a second game that starts at or after the turn its last
  decision was on doesn't check again. An `Entrant` makes its bots anew
  for each try.
- The commands a bot chooses, its units and its draws don't change.

## Alternatives considered

- **No check in release** — a game played only in optimized builds would
  never hear of the bug.
- **A setting of the bot's** — a persona's file would hold a matter of
  the build, and a game would have to know to turn it on.
