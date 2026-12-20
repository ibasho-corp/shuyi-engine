---
id: "4058"
title: "The ship bar passes a game played with the pointer alone: its settings part waives the Key bindings screen with a reason, and its menus part takes clicks"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4058 — The ship bar passes a game played with the pointer alone

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game played
   with the pointer alone, as its owner decided (the game's pull request
   https://github.com/ibasho-corp/wurmvor-idle/pull/18, "Mouse only: no
   keyboard shortcuts"). It binds no key of its own, so it has no Key
   bindings screen to show. The request is this engine ticket.
2. **The job:** a game with no keys to rebind passes `verify --complete`
   by saying so in its play guide, with its reason, instead of showing a
   Key bindings screen nobody needs; and its route from the title into
   play may be clicks.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `verify --complete`
   (`crates/cli/src/contract/verify/ship.rs`) checks the `settings` part
   (`SH2204`) as "the game's screens include `Ship::settings` and
   `Ship::rebinding`", and `Ship::rebinding` defaults to the engine's
   `"key_bindings"` (lines 85–88, 110–111, and `settings()` at about
   line 475). A game played only by the pointer has nothing to rebind,
   so it fails the part however good its settings screen. 4051 lets a
   play guide waive `win`, `lose`, `restart` and `levels` with a reason
   (`not_ours`), and refuses to waive `settings` ("every game has
   these"): right for the settings screen, not for the rebinding half.
   The `menus` part (`menus()`, about line 360) takes only `Step::Act`
   and `Step::Wait` steps and needs an `act("Confirm")`; a game whose
   menus answer clicks, or whose six moves have no key (2432), can't
   write its route that way once the script has pointer steps (3472).
5. **An example from another genre:** a point-and-click adventure or a
   solitaire played with the mouse and by touch, which ships with an
   options screen (volume, language) and no key bindings.

## Nick input

None.

## Open questions

- Q1 [technical] A new field, or a fifth name in 4051's `not_ours`? | default: `rebinding` in `not_ours` | settled by agent: Scope, *Settled when written*
- Q2 [fact] What is the next free `SH22xx` code? | default: `SH2214` (4051 plans it too) | settled by doc: `crates/cli/src/contract/codes.rs`, line 123 (`SH2213` is the last)
- Q3 [technical] (needs Q1) Is the settings screen still required when `rebinding` is waived? | default: yes | settled by agent: Scope, *Settled when written*
- Q4 [technical] (needs Q1) How is "`ship.rebinding` also written" told apart from its default? | default: it is a conflict when `ship.rebinding` isn't the default `"key_bindings"` | settled by agent: Scope, *Settled when written*

## Scope

**In:**
- `play.ron`'s `ship:` takes `not_ours: { rebinding: "<reason>" }`. With
  it, the `settings` part needs only `Ship::settings` among the game's
  screens, and its verdict carries the reason (`waived` beside the part,
  as 4051's `ShipVerdict` list does). `verify --guide` prints it.
- An empty reason, or `rebinding` waived while `ship.rebinding` is also
  written, is refused with a problem code: the first free `SH22xx`
  (`SH2214` today), with its page in `crates/cli/errors/`.
- `docs/contract.md`'s ship bar table, the JSON schema of the verdict,
  and the `shuyi-ship` and `shuyi-test` skills.
- **Either order with 4051:** if 4051 is done, add `rebinding` to its
  `not_ours` names (waiving only the Key bindings half of `settings`),
  and reuse its code and its `waived` list; if not, build `not_ours`
  here with `rebinding` as its only name, the `waived` list and the code,
  and 4051 adds its four names to the same map and code when it lands.
- **Either order with 3472:** if 3472 is done, `menus()` takes its
  `ClickText` and `Click` steps as well as actions, and a route holding a
  click needs no `act("Confirm")`; `pause` and `restart` take them too;
  if not, nothing to do here (3472 adds those arms when it lands).
- **Either order with 2432:** if 2432 is done, add a provided
  `Controls::pointer_only()` (the statement `GameControls` learned from
  the game, read through `GameTools::controls`) and refuse waiving
  `rebinding` (the same code) for a game that doesn't state
  `POINTER_ONLY`; if not, any game may waive it with a reason, and 2432
  adds the method and the check when it lands.

- **Settled when written:**
  - One map of waived parts, not a second field: `rebinding` is a
    fifth name in 4051's `not_ours`, so a play guide says what its game
    has none of in one place.
  - The settings screen stays required: a game played by the pointer
    still has settings (volume, language), and 4134 makes the engine's
    screen usable by the pointer.
  - "`ship.rebinding` also written" means it differs from its default
    `"key_bindings"`: `Ship` keeps its `serde(default)`, and no field
    becomes an `Option`.
  - The code is shared with 4051: whichever lands first takes the first
    free `SH22xx`, and the other reuses it.

**Out (do not do):**
- Waiving the `settings` screen itself, `title`, `menus`, `pause`,
  `hud`, `audio`, `credits`, `placeholder` or `web`.
- The pointer steps in the script: 3472.
- The pointer-only statement and its `check --target` rule: 2432.
- Making the engine's Options screen usable by the pointer alone: 4134.

**Estimated size:** about 600 lines (code 250, tests 250, docs 100).

## Implementation steps

1. Read `ship.rs` and its tests, 4051 and 3472, and `docs/contract.md`.
2. Add `rebinding` to `not_ours` (or `not_ours` itself, per the clause
   with 4051), the check of its reason, and the waived verdict.
3. Print it in `--guide`; update the schema, the problem page, the docs
   and the skills.
4. The clauses with 3472 and 2432, as each says.

## Acceptance criteria

- [ ] A fixture with `not_ours: { rebinding: "played with the pointer alone" }`, an `"options"` screen and no `"key_bindings"` screen passes `settings` as waived, with the reason in the text and JSON output.
- [ ] The same fixture with no `"options"` screen fails `settings` with `SH2204`, naming `ship.settings`.
- [ ] `not_ours: { rebinding: "" }` fails with the new code.
- [ ] A play guide without `not_ours` gets the same verdict as before (the existing fixtures pass unchanged).
- [ ] `verify --guide` prints the waived part and its reason.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the waived `settings`; each refused case.
- Integration: contract fixtures for a waived and a refused guide.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
