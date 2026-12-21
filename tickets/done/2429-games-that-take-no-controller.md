---
id: "2429"
title: "A game may take no controller, and action_set! marks an action optional"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 2429 — A game may take no controller, and action_set! marks an action optional

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game made with
   `shuyi new --template blank`, played with the pointer alone, on the
   desktop and the web, on the turn path. It has no game ticket of its
   own for this yet: the request is this engine ticket.
2. **The job:** a game played only with a mouse and keys ships without
   every action needing a controller button, and its Key bindings
   screen lets the player leave with keys only.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `action_set!` (4124,
   `crates/shuyi/src/action_set_macro.rs`) makes every action required
   and rebindable; its only flag is `repeat` (the `@repeat` arms at
   lines 62–73), and its doc says "every action is required and
   rebindable" (line 45). `ActionSet::is_required`
   (`crates/assets/src/keymap/action_set.rs:149`) is the trait's.
   `KeyBindingsScreen` (`crates/ui/src/screens/key_bindings.rs`) shows a
   controller side and holds that every required action needs a key and
   a button before the player leaves. A game with no controller support
   can't say so: it either writes the trait by hand or fills a pad
   column nobody plays with. This ticket adds two things: an `optional`
   flag in the macro, and a game-level statement that the game takes no
   controller, which the screen and `shuyi check --target` read.
5. **An example from another genre:** a management sim or a card game
   that ships on desktop only, mouse first, with a few keyboard
   shortcuts; a city builder's "toggle grid" key that need not have a
   binding at all.

ADR-0025 (controls fit: screens declare actions, targets have button
tables) is the rule this extends: a target with no keyboard can't play
such a game, and `check --target` must say so.

## Nick input

None.

## Open questions

- Q1 [technical] Where does the "no controller" statement live? | default: a `GameData` constant `CONTROLLER` | settled by agent: Scope, *Settled while working* (a provided method, `GameData::takes_controller`, as a game on `BasicData` can't override a constant)
- Q2 [fact] How does `check --target` know a target has no keyboard? | default: its profile's button table has none | settled by doc: ADR-0025
- Q3 [fact] Where do a new problem code and its page go? | default: the code in `crates/cli/src/contract/codes.rs`, the page `crates/cli/errors/SH<code>.md` | settled by doc: `crates/cli/errors/SH2213.md`
- Q6 [fact] Where do the macro's compile-fail cases go? | default: trybuild | settled by doc: `crates/xtask/compile-messages/action_set_macro.rs` (the repository has no trybuild; `cargo xtask compile-messages` builds each fixture and reads its `//~` lines)
- Q7 [technical] (needs Q1) How does a target's problem carry a problem code, when `TargetProblem` has none? | default: on the answer (`Answer::with_code`), the problem itself in the target's report | settled by agent: Scope, *Settled while working*
- Q8 [technical] (needs Q1) Does a button the keymap still binds act in a game that takes no controller? | default: yes, the engine takes nothing away; it shows and asks for keys only | settled by agent: Scope, *Settled while working*
- Q4 [technical] (needs Q1) How do engine screens that print a controller glyph learn it? | default: through `Ctx`'s game data | settled by agent: Scope, *Settled by the cold read*
- Q5 [technical] (needs Q1) Do the loader and `leave()` accept an optional action with no binding? | default: yes, only required actions are checked | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `action_set!` accepts `: optional` and `: optional repeat` after an
  action, and its generated `is_required` answers `false` for those.
  The `compile_error!` for an unknown flag names the new ones.
- A game-level statement "this game takes no controller". The ADR
  picks its home between two options and records why: an absent pad
  table in the game's `keymap.ron`, or a `GameData` constant
  (`const CONTROLLER: bool = true` by default). Under it:
  - `KeyBindingsScreen` hides the controller side (no side switch row,
    no button slots), and leaving asks only for a key for each required
    action;
  - `shuyi check --target <t>` refuses a target with no keyboard for
    such a game, with a new problem code and its page in `crates/cli/errors/` (as `SH2213.md` is);
  - the engine's own screens that print a controller glyph print the
    key only.
- The ADR, the `shuyi-input` skill and the book's input chapter.
- Every new public type follows ADR-0039: the statement's type, if one
  is added, is `#[non_exhaustive]`.
- **Either order with 2432:** if 2432 is done, the game takes no
  controller under its pointer-only statement too (read at
  `Ctx::shows_controller` and where the tools build `GameControls`), and
  this ticket's ADR amends 2432's; if not, nothing to do (2432 reads its
  statement at those two places when it lands).

- **Settled by the cold read:**
  - The statement is a `GameData` constant, `const CONTROLLER: bool = true` by default: explicit, and `check --target` reads it without parsing the keymap. The ADR records why the absent pad table was not chosen.
  - A target has no keyboard when its profile's button table has no keyboard (ADR-0025's target tables, `targets/`).
  - The engine screens learn the constant through `Ctx`'s game data, as they learn the game's other constants; the ones that print a controller glyph are found with a grep of `crates/ui/src/screens/` for the pad glyph helpers.
  - The keymap loader and `leave()` already accept a non-required action with no binding: only required actions are checked (`crates/assets/src/keymap.rs`).

- **Settled while working:**
  - The statement is a provided method, not a constant:
    `GameData::takes_controller(&self) -> bool`, `true` by default. A
    game on the short path (`shuyi new --template blank`, as the game
    that asked) has the engine's `BasicData` for its data and can't
    override a constant of a trait it doesn't implement; it says
    `BasicGame::no_controller()`, and a game with its own `GameData`
    overrides the method.
  - The engine reads it in one place for its screens,
    `Ctx::shows_controller()`: `false` only for a game that takes no
    controller on a platform with a keyboard. `Game` keeps `Ctx::device`
    on the keyboard then, so every help line names keys, and the Key
    bindings screen shows its keys alone.
  - The engine takes nothing away: a button the keymap file still binds
    keeps acting. The keymap file is unchanged (its `pad` table still
    lists every action, `[]` for none).
  - `check --target` learns it through `GameControls::with_controller`;
    the refusal is `FitRule::NoKeyboard`, a `Controls` problem in the
    target's report, and the answer carries the new code, `SH3027`
    (`TargetProblem` has no code of its own).
  - The compile-fail cases are `cargo xtask compile-messages` fixtures
    (`crates/xtask/compile-messages/`), as the repository has no trybuild.

**Out (do not do):**
- Removing pad support from any engine screen for games that take a
  controller.
- Games with no keyboard: a pad-only game already works, and a game
  played with the pointer alone is 2432's.
- Making a keymap consistent and complete (2427): this ticket changes
  only which actions are required, not how a keymap is repaired.

**Estimated size:** about 1,100 lines (code 450, tests 400, docs 250).

**Split:** past 1,000 lines, split off the `check --target` refusal and
its problem code into a new ticket.

## Implementation steps

1. Read 4124's macro, `crates/assets/src/keymap/action_set.rs`,
   `crates/ui/src/screens/key_bindings.rs` and its tests, and ADR-0025.
2. Write the ADR: the statement's home, what each engine screen does
   under it, and the new code.
3. Add the `optional` flag to the macro's arms, with trybuild cases for
   `optional`, `optional repeat` and an unknown flag.
4. Add the statement, and make `KeyBindingsScreen` read it: no side
   row, no button slots, `leave()` checks keys only.
5. Add the `check --target` refusal and its problem page.
6. Update the `shuyi-input` skill, the book's input chapter and the
   macro's doc.

## Acceptance criteria

- [x] An action marked `optional` in `action_set!` has `is_required() == false`; one without the flag stays required.
- [x] A game that takes no controller shows a Key bindings screen with no controller side, and leaving it needs only a key for each required action (a Harness test).
- [x] A game that takes a controller sees its Key bindings screen unchanged (the existing snapshots pass untouched).
- [x] `shuyi check --target playdate` on a game that takes no controller fails with the new code; on a target with a keyboard it passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the macro's generated `is_required` for each flag form.
- Compile-fail (trybuild): an unknown flag's message names `optional`.
- Snapshot / integration: the Key bindings screen of a no-controller
  game; a Harness test that leaves it with keys only; a `check
  --target` test for the new code.

## Completion notes

What was done:

- **The macro.** `shuyi::action_set!` takes `: optional` and
  `: optional repeat` after an action, and its `is_required` answers
  `false` for those (`crates/shuyi/src/action_set_macro.rs`). Anything
  else after an action, `repeat optional` too, is a `compile_error!`
  listing the flags; two fixtures of `cargo xtask compile-messages` hold
  the message (`crates/xtask/compile-messages/action_set_macro.rs` and
  `action_set_macro_flag_order.rs`).
- **The statement.** `GameData::takes_controller` (`true` by default),
  which a game on the short path answers with
  `BasicGame::no_controller()` (`BasicData::no_controller`). The
  engine's screens read `Ctx::shows_controller()`: `Game` keeps
  `Ctx::device` on the keyboard while it is false, so every help line
  names keys, and the Key bindings screen shows its keys alone (no row
  to switch sides, no button slots) and closes once each required
  action has a key (`KeyBindingsScreen::is_keyboard_only`).
- **The check.** `GameControls::with_controller` and
  `FitRule::NoKeyboard`: `check --target` checks no buttons for such a
  game, and fails a target with no keyboard, the answer carrying the new
  code `SH3027` (`crates/cli/errors/SH3027.md`). `BasicTools::controls`
  passes the game's answer.
- ADR-0246. The `shuyi-input` skill (a new section, *A game that takes
  no controller*), the book's chapter 4 (a paragraph and the snippet
  `no_controller` under *Rebinding*, and `: optional` in the macro's
  snippet) and chapter 9 (a line on the check, linking `SH3027`'s page),
  and `docs/contract.md`'s `check --target`.
- Tests: `crates/shuyi/tests/action_set.rs` (each flag form),
  `crates/shuyi/tests/no_controller.rs` (a short-path game whose player
  leaves the Key bindings screen with keys only, and the same game
  taking a controller held for its buttons), the Key bindings screen's
  unit tests and a snapshot of its own, `crates/ui/src/input/fit/tests.rs`,
  `crates/cli/src/contract/check.rs` and `crates/cli/src/basic/tests.rs`.

Checked: the fourth criterion by the binary on a real game, the Snake
example (`examples/snake`, a short-path game that lists the Playdate)
with `.no_controller()` added to its `game()` for the run and taken out
again: `cargo shuyi check --target playdate` exits 1 with the problem
about `targets."playdate"` and `error[SH3027]` (`--json`: `ok` false,
`code` `SH3027`), and `--target desktop` says OK. Two tests hold it:
`targets` (the function behind `check --target`) on a game whose tools
say it takes no controller, for `playdate`, `desktop` and `all`, and
`BasicTools::controls` on a `BasicGame` with and without
`no_controller`, over the shipped profiles of `desktop`, `web`,
`playdate` and `steam-deck`.

Deviations:

- The statement is a provided method, not the constant the cold read
  settled (Q1): a game on the short path, as the game that asked, has
  the engine's `BasicData` and can't override a constant of a trait it
  doesn't implement. ADR-0246 records it.
- The compile-fail cases are `compile-messages` fixtures, as the
  repository has no trybuild (Q6).
- `SH3027` is on the answer, and the problem in the target's report
  names `targets."<id>"`: `TargetProblem` has no code of its own (Q7).
- A button the keymap file still binds keeps acting (Q8): the statement
  hides the controller, it turns nothing off, and the keymap file's
  format is unchanged.
- Files the ticket didn't name: `site/snippets/src/actions.rs` (the
  book's code is compiled there: `keys_only_game`, and `FarmAction`'s
  `Overview` is now `optional`); `crates/cli/schemas/check.output.json`
  and `export.output.json`, where only the description of a problem's
  `setting` changed, so `versions.json` gains a line that keeps the
  contract at version 62; `check.rs`'s `targets` gave its reading of the
  controls to a helper, `controls_of`, to stay under clippy's hundred
  lines.
- The book says it in few words: chapters 4 and 9 were at their caps
  in `tools/book-budget.ron` (`cargo xtask check-book`), so the whole of
  it is in the `shuyi-input` skill, the website's how-to, and in
  `SH3027`'s page.
- The PR is past the ticket's split point (1,000 lines): the
  `check --target` refusal was written and tested before the count
  passed it, so it lands here (`work-ticket` §3, a split keeps finished
  work).
- 2432's clause on this ticket is rewritten as what now holds, with what
  this ticket hands it: its `POINTER_ONLY` constant has the same fault
  as `CONTROLLER` had, and the two places that read the statement.

Behaviour: shuyi: `action_set!`'s compile error for a word that is no
flag of an action now lists `optional` and `optional repeat` beside
`repeat`.

No break: every public item is an addition (`cargo xtask api`). Nothing
in the game must change: it builds `GameControls::new(keymap)`, which
takes a controller as before, and writes its `Action` by hand (searched
its repository for `action_set!`, `GameControls`, `FitRule`,
`takes_controller` and `no_controller`).

Coordinated: 2430 (both write `crates/ui/src/ctx.rs`, `crates/ui/src/game.rs`, the `shuyi-input` skill and the book's `actions.md`, in different lines; the second to land merges `main`)
Coordinated: 2431 (both write `crates/ui/src/game.rs`, the `shuyi-input` skill and the book's `actions.md`; 2431 lands first and this ticket merges `main` after it. Its `Game::step` is at clippy's line limit, so the device rule here is a helper, `Game::help_device`)
Coordinated: 2893 (its search test needs the word "rebinding" in the input how-to, written from the `shuyi-input` skill: the skill keeps it)
Coordinated: 2894 and 4239 were told the files (`[shuyi-intent]`); no file overlaps.

Follow-ups: none
