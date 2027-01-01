---
id: "2424"
title: "A skipped web frame never turns a press cut short by a focus loss into a click: a property over Held::take_input and every order of skipped and run polls"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 2424 — A skipped frame never turns a press cut short into a click

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

2422 made a focus loss take back a press the frame pacer still holds,
so a press cut short is never a click. The pacer keeps a skipped
frame's input in `Held` (`crates/app/src/pacing.rs:265`) and hands it
over in `Held::take_input` (line 294). Its guards are three examples
(the tests from line 459 on). Every other order of skipped and run polls
around a focus loss is untested, and `crates/app` has no proptest.

**From 4167 (done):** the frame cap skips no frame inside the wasm any more,
so nothing of it holds input. `Held` and `take_input` stay for one wait
alone: the frames in which the browser says whether it can decode a game's
`.wav` and `.ogg` sounds (4173's `vet_sounds`, ADR-0267), a few at the
game's start. "Skipped" below means such a frame. The property is worth
less than when this was written, and the code it tests is the same.

## Nick input

None.

## Scope

**In:**
- `proptest` as a `shuyi-app` dev-dependency, if it isn't there yet.
- A property over generated polls and skip masks for `take_input`.
- 2422's three cases kept as fixed cases.

**Out (do not do):**
- The in-house sound's kept commands (3379).
- Changing `take_input` unless the property fails (then the fix is in
  scope, with a `Behaviour:` line).

## Implementation steps

1. Add `proptest` to `crates/app/Cargo.toml`'s `[dev-dependencies]` if
   it isn't there.
2. In `pacing.rs`'s tests, generate 1..20 polls, each a list of
   `Replayed` events (`crates/app/src/keys.rs:266`) among button down,
   button up and focus lost, with the pointer reading that matches, and
   a random mask of which frames are skipped.
3. Property, over the events delivered to the game:
   - downs and ups of a button alternate;
   - a down and up pair is delivered only if no focus loss falls between
     them, unless the down was already delivered;
   - a touch ends in `PointerLeft`;
   - the run with skips is a subsequence of the run without skips, less
     whole down and up pairs.
4. Keep 2422's three cases as fixed cases.

## Acceptance criteria

- [ ] ~~The property holds over 1,024 cases.~~ (not done: dropped, the code it tests is gone (4634))
- [ ] ~~Removing the take-back in `take_input` fails it (checked by hand).~~ (not done: dropped, the code it tests is gone (4634))
- [ ] ~~Guard (AGENTS.md rule 14): the proptest in `pacing.rs`.~~ (not done: dropped, the code it tests is gone (4634))
- [ ] ~~The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.~~ (not done: dropped, the code it tests is gone (4634))
- [ ] ~~The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).~~ (not done: dropped, the code it tests is gone (4634))
- [ ] ~~Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).~~ (not done: dropped, the code it tests is gone (4634))
- [ ] ~~`gates --fast` and the touched crates' clippy and tests pass locally.~~ (not done: dropped, the code it tests is gone (4634))

## Tests required

- Property: polls and skip masks (steps 2 and 3).
- Unit: 2422's three cases.

## Completion notes

**Dropped, with nothing built (2026-12-31).** 4634 loads a game's sounds
while the game runs, so no frame runs without it any more, and no input is
held for a later one: `Held`, `take_input` and the take-back of a kept press
are deleted. A press cut short in the frame that reads it is still
`crates/app/src/keys/merge_tests.rs`'s
(`a_press_the_focus_loss_cut_short_is_taken_back`).

Book: none, no code.

Skills: none, no code.

Follow-ups: none
