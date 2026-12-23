---
id: "3375"
title: "The bench gate plays an ECS step, a partial A* path, a text-run menu and a quest update under heap and instruction budgets"
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3375 — The bench gate plays the new kits

## Context

Found by the retro of PRs #838–#941 (2026-12-14), its proposed ticket
3.2. Four kits landed in that window with no runtime cost measured
anywhere:

- the ECS, `shuyi-ecs` (#907, ticket 2107; its dump and hash #934,
  2179);
- the grid's point-to-point A\*, `shuyi_core::find_path` (#903, 2117);
- the menu's text look, `shuyi_ui::widgets::menu::text` (#931, 3297);
- the quest log, `shuyi_core::quest::QuestLog::update` (#923, 2177).

The only runtime performance gate is CI's `bench` job
(`.github/workflows/ci.yml`, its comment at lines 1589–1602 and the job
at 1603; `gate("bench", …)` in `crates/xtask/src/gates.rs:576`, CI only).
It plays Hello, Grid's eight scenarios (`examples/hello-grid/bench/`)
under Callgrind (ticket 3008, ADR-0081) and the toy's two fixtures
(`crates/cli/toy/bench/`). No example calls any of the four kits
(`grep -rln "find_path\|QuestLog\|menu::text\|shuyi_ecs" examples
crates/cli/toy` finds nothing), so a regression in one of them passes
every gate.

The retro found three of them costly as written: `World::hash` builds a
tree of every value with a formatted path each (`crates/ecs/src/dump.rs`,
`form`, lines 289–340); `find_path` keeps a `BTreeMap` node per tile and
floods the whole map when the goal is out of reach, with no limit
(`crates/core/src/path/find.rs`, `search` at 110–180 and `find_path` at
294–370); the text menu words every label into a `String` and lays most
labels out two or three times a frame (`menu/text.rs`, `labels` at
85–87 and `paint` at 118–196). 2181 and 2182 fix those. This ticket
comes first, so their gain is measured and then held: 2182 waits on it.

What a frame's instructions are compared with today is a target's
`frame_instructions` (`targets/*.ron`: 2,000,000 on `playdate`,
20,000,000 on `desktop`). A kit's cost hidden in a whole frame of that
size moves nothing, so each kit scenario gets a budget of its own: a
share of a target's frame, which is the requirement, on top of what the
toy's frame costs without the kit.

The game is not touched: its pin (`shuyi-engine.rev`, `670e4f93`, of
2026-12-12) predates all four kits.

**Either order with 2196:** if 2196 is done, nothing to do (its notes have
its own before and after); if not, nothing to do (2196 adds a dead-end
search scenario to the list this ticket makes).

**Either order with 2198:** if 2198 is done, nothing to do (its notes have
its own before and after); if not, nothing to do (2198 adds a flow-field
scenario to the list this ticket makes).

Amended 2026-12-22 (audit): this ticket adds its five scenarios and no
others; further kits are tickets after it.

## Nick input

None.

## Scope

**In:**
- **A scenario's own budget.** `Scenario` (`crates/cli/src/bench.rs`,
  line 98) gains `budget: ScenarioBudget`, `#[serde(default)]`, with
  `frame_instructions: Option<u64>` and `peak_heap_bytes: Option<u64>`
  (the names of a target's `Budgets`, `crates/assets/src/target.rs:296`).
  It is checked on every target the scenario plays for, beside the
  target's own budget, and an over-budget line names it in place of a
  target: `kit-quest-update: frame 4 took 61200 instructions, over the
  scenario's budget of 50000`. Additive: `FORMAT_VERSION` stays 1, and
  a file without it reads as today. `report.rs`'s `Budget` rows gain the
  scenario's own (a `target` of `scenario`, or a field: the worker's
  choice, said in the PR) so the table shows it.
- **The toy plays the kits.** `crates/cli/src/toy.rs` gains a start
  option `--kit <name>`, like `--burn-frame` (lines 16–18, 73–80,
  `fixture` at 121), which starts a stage that does one kit's work once
  a frame and draws nothing else:
  - `ecs-step`: a `shuyi_ecs::World` of 1,000 entities, each with a
    position and a velocity, and 100 with a third part; a schedule of
    three systems (move, a count of `Changed` positions into a
    resource, and a despawn and respawn of 10 entities by `Commands`);
    each frame runs the schedule once and then `World::hash`;
  - `path-partial`: `find_path` on a 128 × 128 map whose goal is walled
    off, `partial` on, four-way, once a frame;
  - `text-menu`: a menu of 40 plain-text items, 8 shown and scrolled to
    the middle, painted in the text look (`menu::text::paint`) each
    frame. The toy has no font (`crates/cli/src/toy.rs`, line 5: its
    `FontTable` is empty, and `paint` draws nothing without one), so
    the tests' font, `shuyi_ui::frame::text::test_font`
    (`crates/ui/src/frame/text.rs:444–445`, `#[cfg(test)]` today and
    used by `menu/text/tests.rs`), is built under the `toy` feature too,
    and this kit puts it in the toy's fonts;
  - `quest-update`: 64 quests in id order, of 4 objectives each, their
    tests over number variables, over a story that doesn't change, `QuestLog::update` once a frame after a
    first call that starts them all;
  - `idle`: the same stage with no kit, the baseline.
  Like `--burn-frame`, `--kit` gives the session the real clock and
  heap. It can't be given with `--field`, `--plasma` or another `--kit`
  (an error naming the clash), and an unknown name is an error listing
  the five. Each stage is built once, at the start, never in a frame.
  The ECS kit needs `shuyi-ecs` in `shuyi-cli`: an optional dependency
  the `toy` feature turns on, so no game's tool program builds it, and
  `shuyi-ecs` added to `"shuyi-cli"`'s `engine` list in
  `tools/layers.ron` (line 289) with its reason, in this PR (`AGENTS.md`
  rule 5).
- **Five scenarios**, `crates/cli/toy/bench/kit-<name>.bench.ron`,
  each 2 frames of warm-up and 10 measured: `frames: 12, measure:
  Frames(first: 3, last: 12)`, no script.
- **Their budgets.** Each kit scenario's `frame_instructions` is the
  `kit-idle` scenario's most, rounded up to the next 10,000, plus the
  kit's share, which is the requirement:

  | Scenario | Share | Of |
  | -------- | ----- | -- |
  | `kit-quest-update` | 50,000 | 1/40 of a Playdate frame |
  | `kit-text-menu` | 200,000 | 1/10 of a Playdate frame |
  | `kit-path-partial` | 500,000 | 1/4 of a Playdate frame |
  | `kit-ecs-step` | 5,000,000 | 1/4 of a desktop frame |

  The idle number is measured once in CI (a run of the job with the
  five scenarios ungated), on the kit's own target (`kit-idle` plays on
  both `playdate` and `desktop`, ungated, since the Playdate's session
  converts each frame), written in each file's comment with the run it
  came from, and is the toy's, not a kit's. A
  kit over its budget today is not gated up to its measured number:
  its scenario is left without `budget`, reported but not gated, its
  file's comment says which ticket gates it, and the PR records its
  number. `kit-path-partial` is one: no limit exists until 2182, so it
  floods 16,384 tiles. `kit-text-menu` and `kit-quest-update`: measure
  (2182 gates the one left ungated). `kit-ecs-step`: **Either order
  with 2181:** if 2181 is done, gate it at its share; if not, measure,
  and gate it only if it is within its share already (2181 gates it
  otherwise).
- **The heap.** The A\*, menu and quest scenarios run against `--target
  playdate` (its 10 MB `peak_heap_bytes`) and the ECS one against
  `--target desktop`, so a kit that holds memory fails there too. No
  kit sets its own `peak_heap_bytes`.
- **CI.** A step of the `bench` job, after the toy's fixtures, plays the
  five kit scenarios from `crates/cli/toy` (one `bench --scenario
  kit-<name> --target <id>` each, into
  `crates/cli/toy/dist/bench/kits/<name>`), twice, and fails a frame
  whose count differs between the runs, as Hello, Grid's step does
  (`ci.yml` lines 1636–1642). Their tables go in the job's summary and
  their reports in the `bench-report` artifact. Rewrite the job's
  comment (1589–1602) to say so.
  **Either order with 3319:** if 3319 is done, the kits' reports are
  compared with `main`'s as Hello, Grid's is, in the same step; if not,
  nothing to do (3319 compares the kits' reports too).
- **Docs:** `docs/targets/README.md` (*how a game adds scenarios*) gains
  the `budget` field and an example; the module docs of
  `crates/cli/src/bench.rs` name it.

**Out (do not do):**
- any kit past the five: a solver's search, a bot's decision, a flow
  field, sprite fills, outlined text. `--kit` is built so that each is a
  small ticket after this one;
- making any kit cheaper: 2181 (the ECS hash) and 2182 (A\*, the text
  menu, the quest log, the dead-end store);
- the warm-call heap tests of each kit (`shuyi-alloc-count`, as
  `crates/sound/tests/mix_alloc.rs` does): they belong to the ticket that
  makes each call allocate less, so 2181 and 2182 write them;
- heap calls per frame in `bench` and a `steady_frame_allocs` budget:
  3020 (parked) plans them;
- `targets` and `gate` in a scenario: 2718 adds them if it needs them;
- changing any target's budget in `targets/` (ADR-0008 §6), and raising
  a kit's share to pass.

**Estimated size:** about 1,000 lines (code 560, tests 240, docs 100,
scenarios and CI 100).

**Split:** past 900 lines, split off the ECS kit (`ecs-step`, its
scenario and the `shuyi-cli` → `shuyi-ecs` edge) into a new ticket.

## Implementation steps

1. Read ADR-0081, `crates/cli/src/bench.rs` (`Scenario`, the budget
   comparison near line 490), `bench/report.rs` (`Budget`, `over`) and
   `bench/tests.rs` (how the toy's fixtures are played uncounted).
2. Add `ScenarioBudget` to `Scenario` and to the comparison and the
   report, with unit tests.
3. Add `--kit` to the toy (`crates/cli/src/toy.rs`), each kit a stage
   built once at its start; the `shuyi-ecs` dependency and its
   `layers.ron` line.
4. Write the five scenarios; run them in CI once without budgets; set
   the budgets from the table, or leave a kit ungated as *Their
   budgets* says.
5. Add the CI step and rewrite the job's comment; the docs.

## Acceptance criteria

- [ ] A fixture scenario with `budget: (frame_instructions: Some(1))`
      fails on `desktop`, naming the scenario's budget, and the same
      file without it passes (a unit test of the comparison, and the
      CI step).
- [ ] A `.bench.ron` without `budget` reads and plays as before
      (Hello, Grid's eight scenarios unchanged).
- [ ] The five kit scenarios play in the `bench` job, twice, with equal
      counts, and their tables are in the job's summary.
- [ ] Each kit within its share is gated at it; each one that isn't is
      ungated, its file names the ticket that gates it, and the PR
      gives its number and `kit-idle`'s.
- [ ] `cargo xtask check-layers` passes with the `shuyi-cli` →
      `shuyi-ecs` line, and a game's tool program built without the
      toy's feature has no `shuyi-ecs` (`cargo tree -p shuyi-cli -e
      normal` without `toy`).
- [ ] No budget in `targets/` changed in this PR.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a scenario's budget read, defaulted, compared and reported;
  each `--kit` value starts its stage, and an unknown one is an error
  naming the five.
- Integration: the toy's kit scenarios played uncounted in
  `bench/tests.rs`, as its fixtures are.
- CI: the `bench` job's kit step, twice.

## Completion notes

*(Filled in by the session that completes the ticket.)*
