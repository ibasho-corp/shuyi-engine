---
id: "4324"
title: "A pilot that keeps an action held presses it once, so a playtest never plays input no player could give"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4324 — A pilot that keeps an action held presses it once

## Context

From the audit of 2026-12-22; three auditors found it apart, by reading.
[ADR-0183](../../docs/adr/0183-pilots-for-tick-games.md) §1 and the docs
of `crates/core/src/bots/tick.rs:17-19` promise that a pilot gives what a
player's driver gives: "a press once, a held action until it is let go".
`LookaheadPilot` doesn't.

- Every `every` steps it decides again and starts the chosen `Move` at
  step 0 (`bots/tick.rs:222-226`). `Move::input_at(0)` is the move's
  whole input, its press included (`crates/core/src/tick.rs:314-320`).
- `Hands::give` (`bots/tick.rs:43-52`) only calls
  `SeatInput::releasing`, which adds a release for an action no longer
  held (`tick.rs:125-132`).

So when the same hold wins twice, `hold(RIGHT, 4)` with `with_every(4)`
say, the fifth step is `pressed: [RIGHT], held: [RIGHT], released: []`
with RIGHT down since the first. With the default `every: 1` that is a
press on every step. A tap followed by a hold of the same action also
gives two presses with no release between.

No player can make that input: in `TickDriver`'s latch an action's
presses and releases alternate (`crates/ui/src/tick.rs:101-107`), and
`SeatInput`'s docs say a step that has both let go and pressed again
(`tick.rs:70-72`). A simulation that jumps or fires on `is_pressed` sees
the bot fire at every decision with the button down. The pilot's clones
go through the same `Hands`, so it plans on that input too, and the
playtest can call a level passable by play nobody can do.

Nothing here shows it today: Snake's pilot only taps
(`examples/snake/src/tools.rs`), and the core's toy `Dot` treats a second
press like a hold. It will hit the first action game whose pilot has a
held move and whose rules read `is_pressed`. The one test that plays
a hold (`bots/tick/tests.rs:86-95`) reads only the first input. No
earlier ticket fixed this; 2164 (done) wrote it.

## Nick input

None.

## Scope

**In:**
- **One rule, on `SeatInput`** in `crates/core/src/tick.rs`:
  `after(self, before: &SeatInput) -> Self`, this input as a player gives
  it in the step after `before`. For each action:
  - held before, and pressed and held now: the hold goes on, so its press
    is dropped, unless this input lists the action in `released` (let go
    and pressed again on purpose);
  - tapped before (pressed, not held), and pressed now: its release is
    added, so the step lets go and presses again;
  - down before and not held now: released, as `releasing` does.
- **`Hands` keeps the last `SeatInput`** in place of `down`, and `give`
  calls `after`. Both pilots and the clones go through it already.
- **Why the press is dropped**, and not paired with a release: the
  pilot's module and ADR-0183 promise a hold that lasts, and a release at
  every decision would cut a jump whose height hangs on the hold. A pilot
  that wants a second press has a tap, or a wait, between. Say it in the
  docs of `Move` and `LookaheadPilot::new`, in ADR-0183 (the `write-adr`
  skill says how an accepted ADR is changed), and in
  `skills/shuyi-balance-bots/SKILL.md`, *A game that steps in time*.
- **Either order with 2163** (reach in a tick game): if 2163 is done, its
  search gives each move's first step through `after`; if not, 2163 uses
  `after` when it lands.

**Out (do not do):**
- `SeatInput::releasing`: it stays as it is, public.
- Checking a move the game wrote: `held` with no `pressed` stays the
  caller's.
- Slicing the pilot's decision: 3009.
- The soak's random inputs: 2549, which keeps the same rule in its own
  generator.
- `TickDriver`: its latch is right.

## Implementation steps

1. Write the property test below and see it fail on `LookaheadPilot`.
2. Add `SeatInput::after` with a doc example, then `Hands`.
3. Run Snake's `cargo shuyi playtest --tries 20 --json` before and after:
   its moves are taps, so the two are equal.
4. The docs, the ADR, the skill.

## Acceptance criteria

- [ ] **Guard:** a property test over random moves (`held` within
      `pressed`, `released` empty), `every` from 1 to 8 and both pilots
      walks the inputs given, and the inputs a clone gets, and asserts:
      an action already down is pressed only in a step that releases it
      too, and an action that isn't down is never released. It failed
      before the fix (the notes have its output).
- [ ] `hold(RIGHT, 4)` chosen three times in a row with `with_every(4)`
      gives one press in 12 steps, and its release in the step after.
- [ ] A tap then a hold of one action gives a step with its release and
      its press.
- [ ] A move whose input lists the action in `released` presses again.
- [ ] Snake's playtest JSON is unchanged but for its timings.
- [ ] The completion notes have a `Behaviour:` line: a pilot whose move
      holds an action no longer presses it at each decision.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each case of `after`.
- Property: the guard above, in `crates/core/src/bots/tick/tests.rs`.
- Integration: Snake's playtest test passes unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
