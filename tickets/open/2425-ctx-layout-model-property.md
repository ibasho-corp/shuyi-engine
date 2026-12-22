---
id: "2425"
title: "A model-based property of Ctx's keyboard layout across profiles, keymap reloads and a relaunch"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2425 — A model-based property of Ctx's keyboard layout

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

Which keyboard layout a player's keys use is a small state machine in
`Ctx` (`crates/ui/src/ctx.rs`). `layout_from` is set or read at lines
634, 1296, 1312-1314, 1581, 1905 and 1980: in `use_layout` (1294),
`refresh_keymap` (1309), `choose_layout` (1578), the settings load
(1905) and `switch_profile` (1958). 2401 fixed a profile with no layout
of its own losing the game's keys; its notes record two cases review
found only after the PR. The guards are six examples in
`crates/ui/src/ctx/tests.rs`, which has no proptest.

## Nick input

None.

## Scope

**In:**
- A model-based proptest over profile, layout and keymap operations and
  a relaunch over the same `MemoryStorage`.
- Five invariants (below).
- A scan that every assignment to the layout sits in a listed function.
- The six existing tests kept as fixed cases.

**Out (do not do):**
- The storage-read failures (4107).
- Changing which layout wins unless an invariant fails (then the fix is
  in scope, with a `Behaviour:` line).

## Implementation steps

1. In `crates/ui/src/ctx/tests.rs`, build toy keymaps with layouts L1,
   L2 and L3, and a default layout that is none, one in the file, or one
   missing from the file.
2. Operations: `AddProfile`, `SwitchProfile(i)`, `ChooseLayout(l)`,
   `UseLayout(l)`, `SetKeymapLayouts(list)` followed by
   `refresh_keymap`, and `Relaunch` (a new `Ctx` over the same
   `MemoryStorage`).
3. Invariants, after each operation:
   - I1: a default in the file means a layout is set;
   - I2: the layout set is in the file;
   - I3: the saved layout is one the player chose, never the default
     the game gave;
   - I4: a relaunch gives the same layout as switching to the same
     profile;
   - I5: reordering the file's layouts keeps the player's choice.
4. A scan test: each `self.layout =` and `self.layout_from =` in
   `ctx.rs` is inside a function named in a list in the test.
5. Keep the six existing layout tests as fixed cases.

## Acceptance criteria

- [ ] The model holds over 512 sequences of up to 20 operations.
- [ ] Each of the two cases 2401's notes record fails the model when its
      fix is reverted by hand.
- [ ] Guard (AGENTS.md rule 14): the proptest and the assignment scan.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the layout model (steps 1 to 3).
- Unit: the assignment scan; the six existing tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
