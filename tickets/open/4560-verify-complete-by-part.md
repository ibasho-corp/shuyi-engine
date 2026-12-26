---
id: "4560"
title: "`verify --complete` checks one part on request, runs `check` as a part, builds the export only when the cheap parts hold, and says what it never looked at"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/verify.rs", "crates/cli/src/contract/verify/ship.rs", "crates/cli/src/contract/codes.rs", "crates/cli/errors", "docs/contract.md"]
---

# 4560 — `verify --complete` checks one part on request, cheap parts first

## Context

Found by the audit of 2026-12-22, by reading the code.

A new game's `AGENTS.md` says the game is finished when `cargo shuyi
verify --complete` passes (4002, done). An agent runs it, fixes a part and
runs it again. Three things make that loop slow, or its answer weaker than
it sounds:

- **Every round builds the web export.** `ship::bar`
  (`crates/cli/src/contract/verify/ship.rs:227`) ends with `web()` (line
  290), whatever failed before it. That is a cargo build for wasm32. When
  `credits` or a scenario has failed, the bar can't pass, so the build
  tells the agent nothing it can use yet. 3388 adds a native export and a
  run of the program to the same loop.
- **No part can be asked for alone.** `--complete` refuses `--scenario` and
  `--guide` (`verify.rs:362`), and there is no way to say "only `hud`".
  Fixing one part plays every scenario again.
- **It can pass while `check` fails.** The bar runs neither the content
  check nor `check --target all`. A game whose smallest text is too small
  for a target it lists passes. And no answer says what was never examined.

How long the web build takes in this loop isn't measured. CI's
`export-web` step took up to 2.9 minutes (the most of four runs, a cold
runner). A warm rebuild on a PC is shorter. What is certain: one export
build is saved in each round where something cheaper fails.

## Nick input

None.

## Scope

**In:**
- **`--part <name>`**, any number of times (`parts: Vec<String>` in
  `VerifyInput`, additive). It checks only those parts of the bar. A name
  that isn't a part is refused with the list of parts. It is refused with
  `--guide` and `--scenario`, and needs no `--complete` beside it.
  - Only `win`, `lose` and `restart` need the scenarios. With other parts
    alone, no scenario plays.
  - The answer is `ok` when the parts asked for hold, and a limit says how
    many parts weren't asked for. So it can't be read as "finished".
- **The parts as a table**: each row has its name, its code, whether it
  needs the scenarios, whether it is an export, and its check. `bar` walks
  the table, so a part added later gets `--part` and the gate below with
  its row. `ShipVerdict::item`'s doc and the usage text list the parts from
  the table's order.
- **Exports last, and only when they can matter.** An export part runs when
  every scenario and every other part asked for held, or when `--part`
  names it. Otherwise its verdict is `passed: false` with a new field
  `skipped: true`, no code, and the reason: "not built: fix the parts above
  first; `--part web` builds it alone". The text output marks it `skip`.
- **A part `check`**, first in the table: `check::check` on the content,
  then `check::targets` for `all` when `shuyi.ron` lists targets
  (`crates/cli/src/contract/check.rs:91` and `:208`). An error fails it,
  naming the first and counting the rest. Warnings don't. It gets the next
  free `SH22xx` code and its page.
- **What the bar doesn't look at**: one limit on every `--complete` answer,
  "not examined: lint (`shuyi lint`), balance (`shuyi playtest`)". It names
  only operations that exist today.
- `docs/contract.md` (*verify*), SH2213's page, and the `shuyi-test` and
  `shuyi-ship` skills: fix one part with `--part`, then run `--complete`.
- A `Behaviour:` line: the bar gains `check`, and `web` may be skipped.

- **Either order with 3388:** if 3388 is done, its `native` part becomes an
  export row of the table, under the same gate; if not, nothing to do (3388
  adds `native` as an export row).
- **Either order with 4051:** if 4051 is done, a part its `not_ours` waives
  counts as held for the gate, and `--part` on it answers the waiver; if
  not, nothing to do (4051 keeps a waived part from holding back an
  export).

**Out (do not do):**
- A new operation that runs everything. `verify --complete` stays the one
  meaning of "finished", so there aren't two.
- Running `lint` inside the bar: it starts clippy. The limit names it.
- Fewer game starts inside the bar (four headless sessions today). Nobody
  measured what they cost.
- What each part asks of a game: 4081 and 4562.

**Estimated size:** about 700 lines (code 280, tests 300, docs 120).

## Implementation steps

1. The table and `bar` over it, with today's parts in today's order. The
   existing tests in `verify/ship/tests.rs` pass unchanged.
2. `parts` in `VerifyInput`, `parse_args`, `usage` and the refusals. In
   `verify_with`, choose the scenarios from the parts asked for.
3. `ShipVerdict::skipped` (`#[serde(default)]`, left out when false), the
   gate, and `text`'s `skip` mark. `ok` stays false when a part was
   skipped.
4. The `check` part: load the project as `ship::web` does
   (`Project::load(root)`), then call the two functions. Its code and page.
5. The limit, the docs, the skills and the schemas (`versions.json` gets
   its line).

## Acceptance criteria

- [ ] On a fixture whose `web` closure counts its calls: 0 calls when
      `credits` fails, 0 when a scenario fails, 1 when all else holds, 1
      with `--part web` though `credits` fails.
- [ ] `--part hud` plays no scenario (the fake counts sessions), and
      answers only `hud`, with the limit that says the rest wasn't asked.
- [ ] `--part hudd` answers `SH0001` and lists the parts.
- [ ] A skipped `web` leaves the answer not ok, with no problem code on it.
- [ ] A fixture with a content error fails `check`, and so does one whose
      text is too small for a target it lists. A warning alone passes.
- [ ] **Guard:** a test walks the table and checks that each row is
      reachable by `--part`, listed in the usage, and named in
      `docs/contract.md`.
- [ ] The examples and the grid template that pass the bar today still do.
- [ ] The completion notes give the seconds of `verify --complete` on a
      grid game with one failing cheap part, before and after, cold and
      warm.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the gate, the parts' choice of scenarios, the refusals.
- Integration: the fixtures above through the contract's fake game; the
  schema snapshots.

## Completion notes

*(Filled in by the session that completes the ticket.)*
