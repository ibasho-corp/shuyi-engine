---
id: "4042"
title: "A tick game's playtest from parts"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4042 — A tick game's playtest from parts

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [30:34]: is it too hard at the start? It stays where 0.2.0's list has it; only this part is for 0.3.0's 4347.

- `Measured` also gets `.steps(name)`, which counts the steps it observed. A unit test on an exact number.
- Snake doesn't use it, so its JSON stays equal.
- `skills/shuyi-balance-bots/SKILL.md`: "How long does a life last? Measure it with `.steps("life")`, and check its median with a `Quantile`."
- A criterion: a `Quantile` over `.steps` fails on both sides of its band (a test).

## Context

The end goal asks for snake "in few lines" (`docs/decisions.md`,
D-2026-10-19.10). 2921 (`docs/research/2921-where-snakes-lines-go.md`)
counted Snake at 937 code lines and set 410 over the arcade base as the
target. Since then 3465, 3275, 3273, 2162 and 2298 took it to 780
(2921's script on 2026-12-16: `src/`, `build.rs`,
`examples/tools.rs`). But 2164 (#759) added a playtest, written after
2921's table, that is 96 of `src/tools.rs`'s 161 code lines. The outside
review of 2026-12-16 counted Snake at "about 1,100 lines of non-test
Rust" (1,140 with comments).

The 96 lines, in `examples/snake/src/tools.rs`:

- `Course` (5), `Steer` (5), `ENTRANTS` (10) and `directions` (10:
  four `UiAction`s mapped through `ActionIds::id`);
- `Eaten` and its `TickMeasure` (13): counts `Event::Ate` and reads
  the length at the end;
- `impl TickEntrant<Course, Snake> for Steer` (28): the name, the
  start, the pilots (a `RandomPilot` every 8 steps, or a
  `LookaheadPilot` over taps and a wait), the measure, the outcome as
  its `Debug`, and the record;
- `playtest_checks` (3) and `playtest_plan` (22), which read
  `playtest.ron` and keep the checks whose entrants all play. That
  filter is copied in `examples/hello-grid/src/tools.rs:546`.

Only `promise` (8) is Snake's own. Every tick game with bots writes
the same shape: 2787's arcade part, 2776's maze chase, and an agent
asked for `evals/tasks/snake.ron`. `TickEntrant`
(`crates/core/src/bots/playtest/ticks.rs:29`) is a trait of six
methods. `PlaytestPlan::ticks` (`crates/cli/src/game.rs:297`) takes
boxed entrants and a `PlaytestChecks` closure. `Move`
(`crates/core/src/tick.rs:296`) has only `new`.

Amended 2026-12-22 (audit): `PilotEntrant` hands its pilots the bots'
seed and not the try's, and the tick games that have their own playtest
move onto these parts.

## Nick input

None.

## Open questions

- Q1 [technical] Are `PilotEntrant`'s parts `fn` pointers or boxed closures? | default: `fn` pointers for `start` and `outcome`, and a boxed `Fn(u64) -> Vec<Box<dyn Pilot<S>>> + Send + Sync` for the pilots, so a set of pilots can capture a plan worked out beforehand | open
- Q2 [technical] Where does `playing` live? | default: `crates/cli/src/game.rs` beside `PlaytestChecks`, since only the tools use it; `Check::list_from_ron` in core beside `Check` | open

## Scope

**In:**
- In `crates/core/src/bots/playtest/ticks.rs`, `PilotEntrant<St, S:
  TickSim>`, a `TickEntrant` built from a name and functions:
  `PilotEntrant::new(name, start: fn(&St, u64) -> S, pilots)`,
  `.with_outcome(fn(&S) -> Option<O>)` for any `O: Debug`, written as
  its `Debug` as Snake's is, `.with_measure(fn() -> Box<dyn
  TickMeasure<S>>)`, and `.with_record(fn(u64) -> TickRecord)`.
  `#[non_exhaustive]` with private fields (ADR-0039), and `Send + Sync`.
- `PilotEntrant` calls its pilots function with `bot_seed(seed)`, not
  the try's seed, and its docs say so (ADR-0135 section 5;
  `crates/core/src/bots/playtest/ticks.rs:36`). `start` and
  `with_record` still get the try's seed. Snake drops its own `bot_seed`
  call (`examples/snake/src/tools.rs:132`), so its playtest JSON stays
  equal.
- Ready measures in the same module: `EventCount<S>` (a measure named
  `name` counting the events a `fn(&S::Event) -> bool` accepts),
  `AtEnd<S>` (named `name`, read from the end state by `fn(&S) ->
  i64`), and `Measured<S>`, several as one
  (`Measured::new().counting("score", ate).at_end("length", length)`).
- `Move::tap(action: ActionId)` and `Move::wait(steps: u32)` in
  `crates/core/src/tick.rs`, and `ActionIds::ids(&[Self]) ->
  Vec<ActionId>` in `crates/ui/src/tick.rs`.
- `Check::list_from_ron(text) -> Result<Vec<Check>, String>` and
  `playing(checks: Vec<Check>) -> PlaytestChecks`, which keeps the
  checks whose entrants all play.
- Snake moves onto them. `promise` and `Course` stay its own.
  hello-grid's filter becomes `playing`.
- The `shuyi-balance-bots` skill and the book's *Testing* page, where
  they show a tick game's entrant. A `PilotEntrant`'s pilots add only
  their seat to the seed they are handed.
- **Either order with 2776 and 2787:** if one is done, move its playtest
  (written as Snake's was) onto these parts; if not, nothing to do (each
  builds its entrants from them, its clause says so).
- **Either order with 3482:** if 3482 is done, `PilotEntrant` also takes
  `.with_stall_key(...)` (its `TickEntrant::stall_key`), and Snake's key
  moves onto it; if not, nothing to do (3482 adds it when it lands).

**Out (do not do):**
- Turn games' entrants and plans: 4043.
- Changing `TickEntrant`, `TickMeasure` or `PlaytestPlan::ticks`.

**Estimated size:** about 900 lines (code 300, tests 350, Snake and
hello-grid 100, docs 150).

## Implementation steps

1. Read `ticks.rs` and its tests (the `Dot` sim and its `Steer`),
   `crates/core/src/bots/tick.rs` (`RandomPilot`, `LookaheadPilot`),
   and `examples/snake/src/tools.rs`.
2. Write `PilotEntrant`, `EventCount`, `AtEnd` and `Measured`, with
   unit tests over `Dot`.
3. Add `Move::tap`, `Move::wait` and `ActionIds::ids`.
4. Add `Check::list_from_ron` and `playing`.
5. Before touching Snake, save `cargo shuyi playtest --tries 20 --json`
   on it. Then rewrite its playtest: one `playtest_plan` building two
   `PilotEntrant`s, a `Measured`, and `playing(Check::list_from_ron(...)?)`.
   Delete `Steer`, `ENTRANTS`, `directions`, `Eaten`, the
   `impl TickEntrant` and `playtest_checks`.
6. Compare the playtest's JSON with the saved one. Move hello-grid's
   filter onto `playing`. Update the skill and the book page.

## Acceptance criteria

- [ ] `examples/snake/src/tools.rs` has no `impl TickEntrant` and no
      `impl TickMeasure`, and its code lines (`cargo xtask
      template-lines examples/snake --json`) are at least 45 fewer than
      161.
- [ ] Snake's `cargo shuyi playtest --tries 20 --json` gives the same
      tries, measures, outcomes and checks as before the change.
- [ ] `cargo shuyi replay` of a record that playtest wrote agrees at
      every step.
- [ ] A `PilotEntrant` with no measure gives empty `Measures`, and one
      with no record keeps none.
- [ ] A test's `PilotEntrant` shows its pilots function never gets the
      seed `start` got: it gets `bot_seed` of it.
- [ ] `playing` keeps exactly the checks Snake's and hello-grid's
      closures kept, by a test over a `playtest.ron` naming an entrant
      that doesn't play.
- [ ] If 3464 is done, Snake's row in `tools/eval-lines.ron` is
      lowered to the number its check names.
- [ ] The new public types follow ADR-0039, and `cargo xtask api` lists
      them with no break.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a `PilotEntrant` over `ticks/tests.rs`'s `Dot` plays the same
  tries as the hand-written `Steer`. `EventCount`, `AtEnd`, and
  `Measured` of two. `Move::tap` and `Move::wait`. `playing` with an
  entrant missing.
- Property: for any seed, a `PilotEntrant` and the equivalent
  hand-written entrant give equal `PlayedTicks`.
- Snapshot / integration: Snake's `tests/it/playtest.rs` passes
  unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
