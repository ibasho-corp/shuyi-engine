---
id: "2425"
title: "A model-based property of Ctx's keyboard layout across profiles, settings changes, keymap reloads and a relaunch, and a saved layout the keymap lacks no longer erased"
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
`Ctx` (`crates/ui/src/ctx.rs`): `use_layout`, `refresh_keymap`,
`choose_layout`, `saved_layout`, `load_settings`, `with_storage`,
`resolve_layout` and `profile_layout` set or read `layout` and
`layout_from`. 2401 fixed a profile with no layout of its own losing the
game's keys; its notes record two cases review found only after the PR.
The guards are six examples in `crates/ui/src/ctx/tests.rs`, which has no
proptest.

One loss is known, read from the code. `load_settings` sets the
settings' layout from `saved_layout`, which drops one the keymap file
lacks, and any later settings change writes the settings without it. So:
the player chose L1; a build ships a keymap without L1; the player
changes the volume; the next build brings L1 back, and the choice is
gone. It is rare, and `refresh_keymap`'s doc promises the opposite ("one
the keymap file gets back is used again").

Amended 2026-12-22 (audit): the model changes other settings too, the
loss above is fixed here, and the scan follows 4610's split of `Ctx`.

## Nick input

None.

## Scope

**In:**
- A model-based proptest over profile, layout, settings and keymap
  operations and a relaunch over the same `MemoryStorage`.
- Six invariants (below).
- **The fix, in the write:** `Ctx` keeps the saved layout the keymap
  lacks beside the settings, and `write_settings` puts it back when the
  settings name no layout. `choose_layout` replaces it.
  `settings().layout()` stays as it is, `None` for a layout the file
  lacks, and the old key still counts then:
  `a_saved_layout_the_keymap_doesnt_list_is_ignored` holds both.
- A scan that every assignment to the layout sits in a listed function.
- The six existing tests kept as fixed cases.
- **Either order with 4610:** if 4610 is done, the layout's code is in
  `crates/ui/src/ctx/layout.rs` and the scan of step 5 reads `ctx.rs` and
  every file of `crates/ui/src/ctx/` but the tests; if not, it reads
  `ctx.rs`, and 4610 widens it.

**Out (do not do):**
- The storage-read failures (4107 does them, in the same
  `load_settings`).
- Changing which layout wins unless an invariant fails (then the fix is
  in scope, with a `Behaviour:` line).

## Implementation steps

1. In `crates/ui/src/ctx/tests.rs`, build toy keymaps with layouts L1,
   L2 and L3, and a default layout that is none, one in the file, or one
   missing from the file.
2. Operations: `AddProfile`, `SwitchProfile(i)`, `ChooseLayout(l)`,
   `UseLayout(l)`, `ChangeSetting` (a volume or the frame cap),
   `SetKeymapLayouts(list)` followed by `refresh_keymap`, and `Relaunch`
   (a new `Ctx` over the same `MemoryStorage`, with the layouts as they
   are then).
3. Invariants, after each operation:
   - I1: a default in the file means a layout is set;
   - I2: the layout set is in the file;
   - I3: the saved layout is one the player chose, never the default
     the game gave;
   - I4: a relaunch gives the same layout as switching to the same
     profile;
   - I5: reordering the file's layouts keeps the player's choice;
   - I6: the layout the profile's saved settings name changes only
     through `ChooseLayout`, or when one saved under the old key is
     taken over.
4. Make the fix the Scope describes; I6 fails before it.
5. A scan test: each `self.layout =` and `self.layout_from =` in
   `ctx.rs` is inside a function named in a list in the test.
6. Keep the six existing layout tests as fixed cases, and add the
   sequence of the Context, which ends with L1 in use.

## Acceptance criteria

- [ ] The model holds over 512 sequences of up to 20 operations.
- [ ] Each of the two cases 2401's notes record fails the model when its
      fix is reverted by hand.
- [ ] A layout the keymap file lacks for one build is in use again in the
      next build that has it, after a volume change between them (a fixed
      test, and a `Behaviour:` line).
- [ ] Guard (AGENTS.md rule 14): the proptest and the assignment scan.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the layout model (steps 1 to 3).
- Unit: the assignment scan; the six existing tests; the layout that goes
  and comes back.

## Completion notes

*(Filled in by the session that completes the ticket.)*
