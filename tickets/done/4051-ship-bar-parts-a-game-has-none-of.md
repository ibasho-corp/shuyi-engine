---
id: "4051"
title: "A play guide says which ship-bar parts its game has none of (win, lose, restart, levels, key bindings), with a reason"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4051 — A play guide says which ship-bar parts its game has none of

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an endless idle game
   played with the pointer alone, as its owner decided (the game's pull
   request https://github.com/ibasho-corp/wurmvor-idle/pull/18): no win,
   no loss, no run to restart, no levels, and no key to rebind. The
   request is this engine ticket. (Its pointer half was a ticket of its
   own, 4058, joined here on 2026-12-21: both add the same map, code and
   list.)
2. **The job:** such a game passes `verify --complete` by saying, in its
   play guide, which parts it has none of and why, instead of faking a
   win or showing a Key bindings screen nobody needs. Its route from the
   title into play may be clicks.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `verify --complete`
   (`crates/cli/src/contract/verify/ship.rs`) requires every part of the
   ship bar: among them `win` (SH2206), `lose` (SH2207), `restart`
   (SH2208) and `levels` (SH2209), as the module's table says. An
   endless, sandbox, idle or management game has none of these, so it
   can never pass. 4048 (done) is the precedent for a per-game fact in
   `play.ron`'s `ship:` (`pause_at`). The `settings` part (`SH2204`,
   `settings()`, about line 475) also wants the screen `Ship::rebinding`
   names, `"key_bindings"` by default, which a game with no keys lacks.
   And `menus()` (about line 360) takes only `Step::Act` and `Step::Wait`
   and needs an `act("Confirm")`.
5. **An example from another genre:** a sandbox builder; a management
   sim with no end; a point-and-click adventure or a solitaire played by
   mouse and touch, with an options screen and no key bindings.

Amended 2026-12-22 (audit): the new problem code has no fixed number,
since other open tickets take codes from the same table.

**Seen again** in 0.1.1's smoke test (2026-12-27, `evals/smoke/0.1.1.md`,
miss 2): a box-pushing puzzle whose every move can be undone has no loss, so
its `lose` part (`SH2207`) can't pass.

## Nick input

None.

## Open questions

- Q1 [fact] What is the next code, and where is its page? | default: the next free `SH22xx` when this lands, `crates/cli/errors/` | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] Does an endless game waive `restart` too? | default: yes, each part it lacks | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] May a part that would pass be waived, and how are names checked? | default: yes; string keys checked | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] (needs Q3) What does `--guide` print? | default: part, `waived`, reason | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `play.ron`'s `ship:` gains `not_ours: { <part>: "<reason>" }`, for
  `win`, `lose`, `restart`, `levels` and `rebinding` only. A part named
  there is reported `waived` with its reason, not failed.
- `rebinding` waives only the Key bindings half of `settings`: the part
  then needs only the screen `Ship::settings` names, and its verdict
  carries the reason.
- `ShipVerdict` (line 138) gains an additive `waived` list in its text
  and JSON output, and the JSON schema is updated.
- An empty reason, any other part, or `rebinding` waived while
  `ship.rebinding` names a screen other than the default, is refused
  with a new problem code (the next free `SH22xx`, after `SH2213`) and
  its page in `crates/cli/errors/`.
- `verify --guide` prints each waived part with its reason.
- `docs/contract.md`, and the `shuyi-test` and `shuyi-ship` skills.
- **Either order with 3472** (pointer steps in the script): if 3472 is
  done, `menus()` takes its click steps (`ClickText`, `Click`,
  `ClickHit`) as well as actions, and a route holding a click needs no
  `act("Confirm")`; `pause` and `restart` take them too. If not, nothing
  to do here (3472 adds those arms when it lands).
- **Either order with 2432** (the pointer-only statement): if 2432 is
  done, add a provided `Controls::pointer_only()` (the statement
  `GameControls` learned from the game, read through
  `GameTools::controls`) and refuse waiving `rebinding`, with the same
  code, for a game that doesn't state `POINTER_ONLY`. If not, any game
  may waive it with a reason, and 2432 adds the method and the check when
  it lands.
- **Either order with 4081:** if 4081 is done, a waived part asks for no
  route in `ship:`, and a waived `rebinding` for none to the Key bindings
  screen; if not, nothing to do (4081 reads the waived parts when it
  lands).
- **Either order with 4560:** if 4560 is done, a waived part counts as
  held for its export gate, and `--part` on it answers the waiver; if not,
  nothing to do (4560 reads the waived parts when it lands).
- **Either order with 3388:** if 3388 is done, its part `native` can't be
  waived either: `not_ours` refuses it like `web`; if not, nothing to do
  (3388 adds `native` as a part no game can waive).

- **Settled by the cold read:**
  - The new code is the next free `SH22xx` when this lands, in `crates/cli/src/contract/codes.rs`, with its page `crates/cli/errors/SH22xx.md`.
  - A waived part skips its check whatever the game has; an endless game waives each of the four it lacks.
  - `not_ours` is a map of string keys, checked against the five names.
  - The settings screen stays required: a game played by the pointer
    still has settings (volume, language), and the engine's
    screen is used by the pointer alone (4134, done).
  - "`ship.rebinding` names another screen" means it differs from its
    default `"key_bindings"`: `Ship` keeps its `serde(default)`, and no
    field becomes an `Option`.
  - `--guide` prints each waived part, `waived`, and its reason.

**Out (do not do):**
- Waiving `title`, `menus`, `pause`, `settings`, `hud`, `audio`,
  `credits`, `placeholder` or `web`: every game has these.
- The pointer steps themselves: 3472. The pointer-only statement and its
  `check --target` rule: 2432. The engine's Options screen by the pointer
  alone: 4134.

**Estimated size:** about 800 lines (code 330, tests 330, docs 140).

## Implementation steps

1. Read `ship.rs`, 4048's `pause_at` and its tests, and `docs/contract.md`.
2. Add `not_ours` to `Ship`, the `waived` list to `ShipVerdict`, and the
   check of names and reasons with its new code.
3. Print the reasons in `--guide`.
4. The Key bindings half of `settings`, and the clauses with 3472 and
   2432, as each says.
5. Update the schema, `docs/contract.md`, the skills and the problem
   page.

## Acceptance criteria

- [x] A fixture with `not_ours: { win: "endless" }` and no win scenario passes the `win` part as waived, and the bar passes if the rest does.
- [x] `not_ours: { title: "…" }` fails with the new code.
- [x] `not_ours: { lose: "" }` fails with the new code.
- [x] A fixture with `not_ours: { rebinding: "played with the pointer alone" }`, an `"options"` screen and no `"key_bindings"` screen passes `settings` as waived, with the reason in the text and JSON output.
- [x] The same fixture with no `"options"` screen fails `settings` with `SH2204`, naming `ship.settings`.
- [x] `not_ours: { rebinding: "…" }` with `ship.rebinding` naming another screen fails with the new code.
- [x] `verify --guide` prints each waived part and its reason.
- [x] A play guide without `not_ours` gets the same verdict as before (the existing fixtures pass unchanged).
- [x] The JSON output schema lists `waived`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each allowed part waived; each refused case.
- Integration: contract fixtures for a waived and a refused guide.

## Completion notes

- `play.ron`'s `ship:` takes `not_ours: { win: "why" }` for `win`, `lose`,
  `restart`, `levels` and `rebinding`. A waived part isn't checked. It
  passes, carries `waived: [{part, reason}]`, and reads `waived` in the
  text. `rebinding` waives only the key bindings screen of `settings`.
- A part every game has, a name that is no part, an empty reason, and
  `rebinding` waived beside another `ship.rebinding` are `SH2214`, each
  with its own message.
- The part names are written bare (`win`, not `"win"`), as the criteria
  write them.
- The tools list was 198 bytes over its budget with the new answer field,
  so the `verify` and `attach` tool descriptions are shorter.
- 3472 isn't on `main` (its pull request, #1274, waits to merge). Whoever
  lands second adds in `ship.rs`: `menus()` takes `ClickText`, `Click` and
  `ClickHit` as well as actions, and a route holding a click needs no
  `act("Confirm")`; `pause` and `restart` already play any step. #1274
  and this also both add a line to `schemas/versions.json`: the second
  makes its fingerprint again.
- 2432, 3388, 4081 and 4560 aren't done: nothing of theirs is here.
- Coordinated: no peers told (the conductor's instruction).
- `shuyi-ship` is unchanged: it says nothing of the ship bar and is at its
  size cap.

Behaviour: shuyi-cli: `verify --complete`'s verdicts gain `waived` for a game that writes `ship.not_ours`; `SH2214` refuses a bad one.

Game: nothing to adopt, the game that asked is not Visions of Shuyi's.

Follow-ups: 3472, 2432
