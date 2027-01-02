---
id: "2427"
title: "Make a keymap consistent and complete: fixed keys leave other actions' lists, and check --target names each layout that leaves a required action with no key"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2427 — Make a keymap consistent and complete

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

Two invariants a keymap is assumed to hold, and nothing checks:

- **Chords and actions agree.** `Keymap::new`
  (`crates/ui/src/input/keymap.rs:73-75`) puts each of
  `ActionSet::fixed_keys()` (`crates/assets/src/keymap/action_set.rs:165`)
  into the lookup with `put`, but never removes that chord from the
  action it displaces in `chords`, as the loop above it does
  (`keymap.rs:66-70`). **The counterexample:** an action set whose
  `fixed_keys()` gives `F1` to `Help` while its keymap binds `F1` to
  `Menu`: pressing `F1` fires `Help`, and the help text still says "F1:
  Menu". `LayoutBindings::from_def` (`crates/ui/src/input/bindings.rs:193-210`)
  fills `fixed` only from the non-rebindable actions' chords, not from
  `A::fixed_keys()`, so a player can also rebind an action to a fixed key
  that will never reach it.
- **Every required action has a key.** `GameControls::fit`
  (`crates/ui/src/input/fit.rs`) says "the keymap file's own check
  covers" keyboard targets, but the keymap validators
  (`crates/assets/src/keymap.rs`, `validate_layouts`) never read
  `is_required`. A layout that leaves a required action with no chord
  loads, `check --target` passes, and the player can't reach the action.
  ADR-0025 makes the same claim as `fit.rs`.

The second check belongs in `fit`, not in the loader.
`KeymapDef::from_source` sees the file and the `ActionSet` alone, never
the target or what the game says of itself, and its own message tells an
author to list an action "with [] to leave it unbound". A game made only
for targets with no keyboard, or one played with the pointer alone
(`BasicGame::pointer_only`, ADR-0332), leaves them so on purpose. The loader can't warn either: any
entry in its errors fails the load.

Today the fixed-keys half hits no shipped game: the engine's sets and
the game (game `crates/content/src/keymap.rs:53`, `Escape` to `Cancel`)
use only the reserved `Escape`. The required-action check could fail the
game's `check --target` if a layout leaves a required action unbound, so
it is checked against the game's file before landing.

Amended 2026-12-22 (audit): the required-action rule moves from the
keymap loader to `check --target`, and the property is one correct code
satisfies.

## Nick input

None.

## Scope

**In:**
- `Keymap::new` removes a fixed key's chord from the displaced action's
  `chords`.
- `LayoutBindings::is_reserved` refuses a chord `A::fixed_keys()` gives
  to another action.
- `GameControls::fit`, on a target with a keyboard that the keys play (no
  table of buttons of its own, or a game that takes no controller),
  reports with two new `FitRule`s (`#[non_exhaustive]`):
  - `NoKey`, an error: a required action with no chord in a layout and no
    fixed key, naming the layout and the action;
  - `ShadowedKey`, a warning, so `FitRule::is_error` exempts it beside
    `Undeclared`: a layout's chord that another action's fixed key of the
    same group takes.
- `crates/cli/src/contract/target.rs` (`controls`) gives both the setting
  `keymap layouts`: today any rule but `Undeclared` and `NoKeyboard` is
  shown as the target's table.
- An amendment to ADR-0025 says where the check is; its sentence and
  `fit.rs`'s are corrected. A game that never runs `check --target` isn't
  told; the templates' CI runs it for every target.
- `KeymapDef::from_source` accepts what it accepts today.
- **From 2432 (done):** `GameControls::fit` returns early for a game that
  says it is played with the pointer alone (`is_pointer_only`), before any
  keymap rule: `NoKey` goes after that return, with a test that such a
  game gets none.
- **Either order with 3862:** if 3862 is done, nothing to change here:
  this ticket adds no problem to the keymap validators (its two rules are
  `fit`'s), so none needs a line from `Spans` or a content code; if not,
  nothing to do.

**Out (do not do):**
- Input seats and per-player fixed keys (2406).
- Widget reachability (2355 checks that, not keymap reachability).

## Implementation steps

1. Read the game's keymap at its pinned engine revision (`gh api
   repos/ibasho-corp/visions-of-shuyi/contents/shuyi-engine.rev`, then
   `gh search code --repo ibasho-corp/visions-of-shuyi 'keymap.ron'`)
   and check each layout gives every required action a chord; if not,
   say so in the `Behaviour:` line and write a `game#` ticket for the
   fix.
2. In `crates/ui/src/input/keymap.rs`, in the `fixed_keys` loop, retain
   out the chord from `chords` of the action `put` returns.
3. In `crates/ui/src/input/bindings.rs`, add `A::fixed_keys()` to the
   chords `is_reserved` refuses (for another action than the fixed
   key's own).
4. In `crates/ui/src/input/fit.rs`, add the two rules and check them in
   `GameControls::fit`: in its arm for a keyboard target with no table,
   and before it returns early for a game that takes no controller. Add
   their setting in `contract/target.rs`.
5. Write the ADR-0025 amendment, and update `docs/contract.md`'s
   `check --target` section.
6. Add the property and the fixed tests below.

## Acceptance criteria

- [ ] With a non-reserved fixed key that a layout binds to another
      action, `chords_for` of that action no longer lists it, and
      rebinding another action to it is refused (fixed test).
- [ ] `check --target desktop` fails on a layout that leaves a required
      action with no chord and no fixed key, naming the layout and the
      action; the same file still loads, and passes on a target played
      with buttons (fixed tests).
- [ ] A chord another action's fixed key takes is a warning there, and
      the check passes.
- [ ] The proptest `a_keymaps_chords_and_actions_agree` passes (the
      guard, `AGENTS.md` rule 14): `chords_for(a)` contains `c` only if
      `actions(c)` contains `a`, and when `actions(c)` contains `a`, `c`
      is in `chords_for(a)` or `fixed_chords_for(a)`.
- [ ] The game's keymap was checked, and the completion notes say what
      was found (a `game#` ticket if it fails the check).
- [ ] ADR-0025's amendment is written and `fit.rs`'s sentence is true.
- [ ] The completion notes have a `Behaviour:` line for the refused
      rebind and the new check, and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: the fixed-key case; the unbound required action and the shadowed
  chord in `fit`, with and without a controller, and their setting.
- Property: generator of keymaps over a small test action set with two
  groups, one non-reserved fixed key and random layout chords and
  rebinds; property above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
