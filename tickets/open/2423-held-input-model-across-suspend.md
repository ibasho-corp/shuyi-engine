---
id: "2423"
title: "Model-test every held-input store across suspend, resume, focus loss and a keymap change, at InputState and through the Harness"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2423 — Model-test held input across suspend, resume, focus loss and keymap changes

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

2411 fixed a key let go while the game is suspended staying held after
the resume. 2137 added `set_keymap`'s release. Both were tested by
example: `crates/ui/tests/it/resume.rs` is 61 lines of examples. The
input model proptest (`crates/ui/src/input/tests.rs:841-849`, `Step` and
`arb_step`) has only `KeyDown`, `KeyUp`, `PadDown`, `PadUp` and `Wait`:
no point where held input is released. The release points live in
`crates/ui/src/game.rs`: `forget_held_input` (line 534) and
`release_after_resume` (line 545). A new store of held input, or a new
release point, is not covered by any property.

## Nick input

None.

## Scope

**In:**
- `ReleaseAll` and `SetKeymap` steps in the `InputState` model, with a
  `stale` set in the model.
- A Harness-level model proptest over key and pad events, suspend,
  resume, focus lost and gained, and waits.
- 2411's sequences kept as fixed cases.

**Out (do not do):**
- Hold or toggle per action, and the repeat speed set by the player
  (2404, parked).
- The frame pacer's held pointer input (2424).

## Implementation steps

1. In `crates/ui/src/input/tests.rs`, add `ReleaseAll` and
   `SetKeymap(n)` (one of two toy keymaps) to `Step` and `arb_step`. The
   model keeps a `stale` set: inputs that are down but no longer count
   since the last release point, until they go up and down again.
2. Property: an action is held only while an input bound to it went down
   after the last release point and hasn't gone up; it repeats only
   then.
3. Add `crates/ui/tests/it/resume_model.rs` (listed in `main.rs`): a
   proptest over the Harness with key and pad events, `Suspend`,
   `Resume`, `FocusLost`, `FocusGained` and waits, where key-ups during
   a suspend are dropped (as an OS does). Same invariant as step 2,
   read from the game's actions each frame.
4. Keep 2411's sequences from `resume.rs` as fixed cases in the new
   file.

## Acceptance criteria

- [ ] Both properties hold over 512 cases.
- [ ] Removing the call to `release_after_resume` fails the Harness
      property (checked by hand).
- [ ] Guard (AGENTS.md rule 14): the two proptests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the `InputState` model with release points; the Harness
  model.
- Unit: 2411's sequences.

## Completion notes

*(Filled in by the session that completes the ticket.)*
