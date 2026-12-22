---
id: "4051"
title: "A play guide says which ship-bar parts its game has none of (win, lose, restart, levels), with a reason"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4051 — A play guide says which ship-bar parts its game has none of

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an endless idle game:
   no win, no loss, no run to restart and no levels. The request is this
   engine ticket.
2. **The job:** an endless game passes `verify --complete` by saying, in
   its play guide, which parts it has none of and why, instead of
   faking a win.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `verify --complete`
   (`crates/cli/src/contract/verify/ship.rs`) requires every part of the
   ship bar: among them `win` (SH2206), `lose` (SH2207), `restart`
   (SH2208) and `levels` (SH2209), as the module's table says. An
   endless, sandbox, idle or management game has none of these, so it
   can never pass. 4048 (done) is the precedent for a per-game fact in
   `play.ron`'s `ship:` (`pause_at`).
5. **An example from another genre:** a sandbox builder; a management
   sim with no end; a toy.

## Nick input

None.

## Open questions

- Q1 [fact] What is the next code, and where is its page? | default: `SH2214`, `crates/cli/errors/` | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] Does an endless game waive `restart` too? | default: yes, each part it lacks | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] May a part that would pass be waived, and how are names checked? | default: yes; string keys checked | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] (needs Q3) What does `--guide` print? | default: part, `waived`, reason | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `play.ron`'s `ship:` gains `not_ours: { <part>: "<reason>" }`, for
  `win`, `lose`, `restart` and `levels` only. A part named there is
  reported `waived` with its reason, not failed.
- `ShipVerdict` (line 138) gains an additive `waived` list in its text
  and JSON output, and the JSON schema is updated.
- An empty reason, or any other part, is refused with a new problem
  code (the next free `SH22xx`, after `SH2213`) and its
  page in `crates/cli/errors/`.
- `verify --guide` prints each waived part with its reason.
- `docs/contract.md`, and the `shuyi-test` and `shuyi-ship` skills.
- **Either order with 4058:** if 4058 is done, `not_ours` is there with
  its `rebinding` name, its `waived` list and its code: add the four
  names here to the same map and reuse the code; if not, build them
  here, and 4058 adds `rebinding` to this map and code when it lands.

- **Settled by the cold read:**
  - The new code is `SH2214`, the first free after `SH2213`, in `crates/cli/src/contract/codes.rs`, with `crates/cli/errors/SH2214.md`.
  - A waived part skips its check whatever the game has; an endless game waives each of the four it lacks.
  - `not_ours` is a map of string keys, checked against the four names.
  - `--guide` prints each waived part, `waived`, and its reason.

**Out (do not do):**
- Waiving `title`, `menus`, `pause`, `settings`, `hud`, `audio`,
  `credits`, `placeholder` or `web`: every game has these. (The Key
  bindings half of `settings`, for a game played with the pointer
  alone, is 4058's `rebinding`.)

**Estimated size:** about 500 lines (code 200, tests 200, docs 100).

## Implementation steps

1. Read `ship.rs`, 4048's `pause_at` and its tests, and `docs/contract.md`.
2. Add `not_ours` to `Ship`, the `waived` list to `ShipVerdict`, and the
   check of names and reasons with its new code.
3. Print the reasons in `--guide`.
4. Update the schema, `docs/contract.md`, the skills and the problem
   page.

## Acceptance criteria

- [ ] A fixture with `not_ours: { win: "endless" }` and no win scenario passes the `win` part as waived, and the bar passes if the rest does.
- [ ] `not_ours: { title: "…" }` fails with the new code.
- [ ] `not_ours: { lose: "" }` fails with the new code.
- [ ] A play guide without `not_ours` gets the same verdict as before (the existing fixtures pass unchanged).
- [ ] The JSON output schema lists `waived`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each allowed part waived; each refused case.
- Integration: contract fixtures for a waived and a refused guide.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
