---
id: "4543"
title: "run and step name each action the test Harness held back because the top screen doesn't declare it"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/screen.rs", "crates/cli/src/contract/session.rs", "crates/cli/src/contract/run.rs", "crates/cli/src/mcp/news.rs"]
---

# 4543 — Answers name the actions held back

## Context

Found by the audit of 2026-12-22, by reading the code.

A tool's game runs in a Harness that turns the screens' action guard on
(`Harness::on`, `crates/platform/src/harness.rs`;
[ADR-0025](../../docs/adr/0025-controls-fit-screens-declare-actions-targets-have-button-tables-and-the-harness-holds-back-the-rest.md)).
`ScreenStack::update` (`crates/ui/src/screen.rs`) then takes out of the
input every action the top screen's `Screen::actions` doesn't list, and
notes it in `undeclared`.

An agent adds an action to a screen's `update` and forgets `fn actions`. In
the window the key works, since a real build has no guard. In `run` and
`step` nothing happens, and nothing says why: `RunOutput` and `StepOutput`
have no field for it, and no code in `crates/cli` reads
`Harness::undeclared`. The book's testing chapter explains the trap by hand
(`site/content/learn/book/testing.md`, "A key that does nothing").

`is_held` of an undeclared action panics with a clear message already. The
silent case is a press read from `actions`, `presses` or `released`.

A broken promise in the same list: `Harness::keep_logs(false)` says a long
run "holds the same amount however many frames it runs", but `undeclared`
grows by an entry for each press held back, key repeats included. The test
of 10,000 frames plays none, so it can't see it. The cost is small.

## Nick input

None.

## Scope

**In:**
- **One entry a pair.** `ScreenStack` keeps each (screen, action) pair once,
  in the order first held back, with how many times it was.
  `ScreenStack::undeclared`, `Game::undeclared_actions` and
  `Harness::undeclared` keep their signatures and give the pairs. New beside
  them: `ScreenStack::undeclared_counts() -> &[u32]`, in the same order, and
  the same through `Game` and `Harness`.
- **`Session::held_back(&self) -> Vec<HeldBack>`** (`contract/session.rs`),
  by default empty. `Headless` answers it from the Harness, each action by
  its `ActionSet::name`. `HeldBack { screen, action, count }` is
  `#[non_exhaustive]`.
- **`RunOutput` and `StepOutput` gain `held_back`**, left out when empty, as
  `dropped` is. With `answer: "new"`, `step` answers the pairs whose count
  rose since the last answer that carried them, with the rise as `count`: a
  cursor in `mcp/news.rs`.
- **One limit** when the list isn't empty: "the top screen doesn't declare
  these actions (`Screen::actions`), so the tools hold them back, though a
  window would not: <screen>: <action>, …; declare each the screen reads".
- **Not a problem.** A player presses keys a screen has no use for, so it is
  no log line and `new_problems` doesn't count it.
- The text of `run` for people prints the limit, as it does every limit.
- `docs/contract.md` (*run*, the session's `step`), the book's "A key that
  does nothing" (read `held_back` first), the `shuyi-screen` skill, the
  schemas and `versions.json`.

**Out (do not do):**
- A session from a record (`run --session`) and an attached build: neither
  has the guard (ADR-0072 §6), so the field is empty there. The docs say so.
- Turning the guard on in a window.
- An action a screen lists and doesn't act on (4065 does it).

## Implementation steps

1. Change `ScreenStack`: the pairs, the counts, `undeclared_counts`. Update
   the docs of `undeclared`, which says every action held back is there.
2. Add the accessors on `Game` and `Harness`.
3. Add `HeldBack`, the `Session` method, the two fields and the limit, built
   in one place (`run::limits` or beside it) for `run` and `step`.
4. Add the cursor to `Carried`.
5. Docs, skill, schemas. The field is in two output schemas that
   `TOOLS_LIST_BUDGET` counts: make room there if the list goes over.

## Acceptance criteria

- [ ] A session whose screen reads an action it doesn't declare: a `step`
      that presses it three times answers `held_back` with the screen, the
      action and 3, and the limit.
- [ ] The next `step` with `answer: "new"` and no such press has no
      `held_back` and no such limit; one more press answers a count of 1.
- [ ] `run` answers the same; a game whose screens declare their actions
      answers JSON with no `held_back`.
- [ ] An undeclared action pressed on every one of 10,000 frames leaves one
      pair, and the Harness holds as much as after 1,000.
- [ ] The existing tests of `undeclared` in `shuyi-ui` and `shuyi-platform`
      pass unchanged.
- [ ] `cargo xtask contract` finds no break; `cargo xtask api` finds
      additions only.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the stack with two screens and two actions, pressed in turns.
- **Guard:** `a_harness_without_logs_holds_the_same_after_10_000_frames_as_after_1000`
  also presses an undeclared action on every frame.
- Host: the cursor, as above.

## Completion notes
