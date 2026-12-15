---
id: "4002"
title: "`shuyi verify --complete`: a game's completeness bar as a `ship:` section in `play.ron`, each item checked through the contract"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 4002 — verify --complete

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

An agent working unattended for hours needs a done bar it can check
itself; the Reddit run's prompt had a 17-point Definition of Done.
`play.ron` (3475) already names a game's loop, how it is won and lost,
and scenarios (`verify --guide` reads the controls from the game's
keymap, not `play.ron`); the template's `play.ron` has one
scenario, "the title opens". This extends that schema; it adds no
second file.

## Nick input

`None.`

## Open questions

- Q1 [technical] What does `ship:` hold, when every item's check is fixed by the engine? | default: only the game's own facts: the steps into play (`play`), the pause steps and screen, the settings, rebinding and credits screens' names, the HUD's pointers, the restart steps and where the scene counts the levels with their fewest; each with the engine's default where it has one | settled by agent: *Design* below
- Q2 [technical] How is each item read through the contract? | default: a fresh `session` (title, menus, pause, HUD, levels, restart), the scenarios' outcomes (win, lose), `controls().listed()` (the settings, rebinding and credits screens), the bundle `bake` gives (`audio.ron`), `lang` and `about` (placeholders), and `export web` (the web build) | settled by agent: *Design* below
- Q3 [technical] One problem code per item, or one for the bar? | default: one per item, `SH2201`–`SH2213`, a new content block `SH22nn` beside `lint`'s `SH21nn`, so `explain` says how to fix that item | settled by agent: *Design* below
- Q4 [technical] `--complete` with `--scenario` or `--guide`? | default: refused (`SH0001`): win, lose and restart read every scenario's outcome, and the guide plays nothing | settled by agent: *Design* below

## Design

`play.ron`'s `ship:` (optional; every field has a default) and what
`verify --complete` checks, item by item, after playing every scenario:

| Item | Code | Checked |
| ---- | ---- | ------- |
| `title` | SH2201 | a fresh game's top screen is `ship.title` (`"title"`) |
| `menus` | SH2202 | `ship.play`, actions only with a Confirm, leaves the title |
| `pause` | SH2203 | after `play`, `ship.pause` (`[act("Cancel")]`) opens `ship.pause_screen` (`"pause"`) |
| `settings` | SH2204 | the game's screens include `ship.settings` (`"options"`) and `ship.rebinding` (`"key_bindings"`) |
| `hud` | SH2205 | after `play`, each of `ship.hud`'s pointers has a value; none listed fails |
| `win` | SH2206 | `win` is written and a scenario ends won |
| `lose` | SH2207 | `lose` is written and a scenario ends lost |
| `restart` | SH2208 | after the first scenario that ends (lost first), `ship.restart` (`[act("Confirm")]`) starts a new run: neither end holds, the title isn't on top |
| `levels` | SH2209 | after `play`, `ship.levels.at` counts at least `ship.levels.min` (a number, or a list's length) |
| `audio` | SH2210 | `audio.ron` in the game's files names a music cue and a sound cue |
| `credits` | SH2211 | the game's screens include `ship.credits` (`"credits"`) |
| `placeholder` | SH2212 | no text of the game's languages, nor `about`, holds `{{` or `TODO` |
| `web` | SH2213 | `export web` builds, into `target/shuyi/verify/web` |

## Scope

**In:**
- A `ship:` section in `play.ron` listing the parts a game must have:
  a reachable title, menus by Confirm, pause, settings with rebinding,
  HUD values in the scene, win, lose and restart, at least N levels,
  music and sound cues in `audio.ron`, credits, no placeholder text
  (`{{`, `TODO`), and a web export that builds.
- Each item read through the contract (scene, events, screens, assets),
  never the game's source.
- `verify --complete` answers item by item, each failure with a
  problem code that `explain` describes; on MCP too.
- The template's `play.ron` gets the bar, commented.

**Out (do not do):**
- Judging the look (4003). Measuring fun.

**Estimated size:** about 900 lines (code 400, tests 300, docs 200).

## Implementation steps

1. Extend the `play.ron` schema and `crates/cli/src/contract/verify.rs`.
2. Add the problem codes and their explain texts.
3. Add the bar to the template, a Learn page section, and the shuyi-test skill's section.

## Acceptance criteria

- [x] On a fresh `shuyi new` game it lists exactly the missing items.
- [x] Each failure has a problem code that `explain` describes (the problem-code table test).
- [x] The schema change is additive: an old `play.ron` without `ship:` still verifies.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Contract tests on fixture games; the problem-code table test.

## Completion notes

Done as the *Design* table says:

- `play.ron` gains an optional `ship:` (`shuyi_cli::contract::verify::ship`:
  `Ship`, `Levels`, `ShipVerdict`), every field defaulted, checked as the
  file reads (`SH2001` for a step that can't play or a pointer that isn't
  one). `verify --complete` (`complete` over MCP) plays every scenario,
  then answers the bar's 13 parts in `ship`, each failure with its code
  `SH2201`–`SH2213` (a new content block beside `lint`'s `SH21nn`), a row
  in `codes.rs` and a page in `crates/cli/errors/`. Each part is read
  through `GameTools` (a fresh `session`, the scenarios' outcomes,
  `controls`' screens, `bake`'s bundle for `audio.ron`, `lang`, and
  `export web` into `target/shuyi/verify/web`), never the game's source.
- The template's base `play.ron` writes the bar out with its defaults,
  commented; the grid stage's part adds its way into play
  (`act("Confirm")`) and its HUD's value (`/scene/data/turn`). The base's
  `about` now starts `TODO:`, so a new game's bar names it.
- Acceptance, on a real game: `shuyi new … --template grid
  --engine-path <this checkout>` at `2e6ecea8f`, then `cargo shuyi verify
  --complete` there: its 4 scenarios passed and the bar listed exactly
  `pause` (SH2203), `settings` (SH2204), `lose` (SH2207), `levels`
  (SH2209), `audio` (SH2210), `credits` (SH2211) and `placeholder`
  (SH2212); `title`, `menus`, `hud`, `win`, `restart` and `web` (the web
  export built) held. The new game's own `cargo test` passed. The test
  `a_new_games_bar_lists_exactly_the_parts_it_lacks` keeps it: the
  template's two `play.ron` files merged as `new` merges them, on a
  fixture game shaped like the grid game.
- Deviations: none in scope. To fit `verify`'s new input field under the
  MCP tool list's budget (it only goes down), `verify`'s description and
  inputs were shortened, and `export`'s description no longer repeats
  what its `release`, `run`, `without` and `tag` fields say. And
  `tools/context-budget.ron`'s cap on a new grid game's `AGENTS.md`
  files goes from 17,800 to 8,500 bytes, as `check-context` asks: 3792
  (#949) had shrunk them to about 7,800, and this PR's template line
  brought them to 8,054.

Behaviour: shuyi-cli: a new game's `play.ron` from `shuyi new` has a `ship:` bar, and its `about` starts with `TODO:` (the placeholder `verify --complete` names).
Behaviour: shuyi-cli: the MCP tools `verify` and `export` have shorter descriptions; `export`'s leaves `release`, `run`, `without` and `tag` to their input fields.

No break: every new field is optional, and `PlayFile`, `VerifyInput` and `VerifyOutput` were `#[non_exhaustive]` already (`cargo xtask contract`: no break of a client; the contract stays at 62). The game's `play.ron` has no `ship:` and reads as before (searched `ibasho-corp/visions-of-shuyi` for `verify` in `play.ron` and for `VerifyInput`).

Book: the testing chapter (`site/content/learn/book/testing.md`) has a section, *When is it finished?*
Skills: `skills/shuyi-test/SKILL.md` has the bar under the game's scenarios.

Size: 1,937 counted lines, the parts can't land apart: the acceptance is the whole list of a new game's missing parts, and the 13 parts share the play helpers; finished and tested as one.

Follow-ups: none

Coordinated: 3799, 3975, 3980 (`crates/cli/src/template/plans.golden`: whichever lands later merges main, re-blesses it with `SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`, never by hand, then runs `cargo xtask sound-parity give-up`)
Coordinated: 4006 (#986 lands first; this PR then merges main, regenerates the schemas, appends its own `versions.json` line, and makes room in descriptions under #986's lowered `TOOLS_LIST_BUDGET`, never raising it)
Coordinated: 4007 (`versions.json`, `codes.rs`, the tool-list budget: whichever lands later regenerates the schemas, appends its line and makes room; the code rows are in apart blocks)
