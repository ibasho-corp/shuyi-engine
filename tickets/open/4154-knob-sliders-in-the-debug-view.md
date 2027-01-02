---
id: "4154"
title: "Knob sliders in the debug menu: a game hands in a stage's balance knobs, a change restarts the stage with it, and a kept one goes to the game's own write function"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/debug", "crates/ui/Cargo.toml", "crates/shuyi/Cargo.toml", "crates/core/src/bots/balance.rs", "examples/hello-grid/src"]
---

# 4154 — Knob sliders in the debug menu

> **For after 0.3.0's 4922** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1). 4922 puts sliders in the page while a game is made, over `files/tuning.ron`. This ticket's page in a game's own window takes its numbers and their ranges from that file too, where there is one.

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 22) found that Claude Code Game Studios (43,882 stars,
`github.com/Donchitos/Claude-Code-Game-Studios`) generates tuning
sliders for a game's numbers, so a person can feel a change before the
agent writes it.

Shuyi already knows a stage's tuning numbers. A game that offers
`autobalance` writes them as knobs (`shuyi_core::Knob<S>`,
`crates/core/src/bots/balance.rs:33`): a name, a range of whole steps
with 0 as authored, `apply`, and words for each step. A person playing a
debug build can't move one and feel the result. 2356 adds typed debug
commands and a console, which is near it but types values one by one.

The page can't read the game's `autobalance_plan`:

- The plan is a method of `GameTools` in shuyi-cli. shuyi-cli depends on
  shuyi-ui, and `tools/layers.ron` lets shuyi-ui use only shuyi-core and
  shuyi-assets. The window game doesn't link shuyi-cli.
- The plan hides the stage's type: `AutobalancePlan::stage` is a `Box<dyn
  TunableStage>`, whose one method is `search`.
- Only the game knows how a changed stage becomes a running screen.

So the game hands its knobs to the debug menu itself, as it does its other
tools (`DebugEntry`, `crates/ui/src/debug.rs:107`). The stage's type `S`
stays in the game's code, and nothing is erased.

**Either order with 2356:** if 2356 is done, the sliders' changes also
appear in its console's history as commands; if not, nothing to do
(2356 adds that when it lands).

**Either order with 3234:** if 3234 is done, a knob's row is its
`Slider`; if not, the page draws a plain row that Left and Right step, and
3234 puts its `Slider` there.

Amended 2026-12-22 (audit): the page is built from knobs the game hands
in, not read from `autobalance_plan`, which shuyi-ui can't see.

## Nick input

None.

## Scope

**In:**
- **`DebugEntry::knobs`**, which makes a menu entry from: a label, the
  stage as authored, its knobs (`Vec<Box<dyn Knob<S>>>`), a function that
  opens the game's screen on a stage, and an optional *keep* function
  (`Fn(&S) -> Result<Vec<String>, String>`, the files it wrote). `S` is
  `Clone + 'static`.
- **The page it opens**, `KnobScreen` in `crates/ui/src/debug/knobs.rs`: a
  row for each knob over its own range, with the knob's words for the
  step. Its look is a skin over a plain view, as the debug menu's is.
- **A move restarts the stage.** The page always starts from the stage as
  authored and applies every knob that isn't at 0, in order, each to the
  result of the one before, as the search does (`Search::build`,
  `balance.rs:290`). That becomes one public function both call. A
  running simulation is never edited.
- A step a knob can't apply (`apply` gives `None`) is shown as such, and
  the stage stays as it was.
- ***Keep*** calls the game's function and shows the files it names, or
  its error. A game that already has a `Tunable` gives the same function
  to both. Without one there is no *Keep*, as on the web. ***Reset***
  puts every knob back to 0.
- The page is driven by actions (`AGENTS.md` rule 8).
- **A feature.** `Knob` is behind shuyi-core's `bots`, so the entry and
  the page are behind a new `bots` feature of shuyi-ui
  (`["shuyi-core/bots"]`). The front-door crate's `bots`
  (`crates/shuyi/Cargo.toml:80`) turns it on too.
- **Hello, Grid.** `Trip`, `HeadStart` and `knobs()` move out of
  `src/tools.rs`, which only the `tools` feature builds, to a module that
  the plan and the debug menu both use. The menu's list, empty today
  (`src/lib.rs:633`), gets the entry, and `StageScreen::of` opens the
  stage. It gives no *Keep*: its plan writes `balance.ron`, and the game
  plays `rules::Tuning::default`, so a kept change would do nothing.

**Out (do not do):**
- Knobs over values other than a stage's (a game's global settings).
- Live edits that keep the run's state.
- Any change to `AutobalancePlan` or to the tool contract.

**Estimated size:** about 900 lines (code 500, tests 300, docs 100).

## Implementation steps

1. Make `Search::build` a public function over a stage, its knobs and
   their steps, and have the search call it.
2. Add shuyi-ui's `bots` feature, with its place in the crate's docs.rs
   list and in `API_CRATES`, and turn it on from `shuyi`'s.
3. Write `KnobScreen`, its view and its painter, then `DebugEntry::knobs`.
4. Restart on a change; *Keep*; *Reset*.
5. Move Hello, Grid's knobs and add its entry.
6. Docs: the `shuyi-balance-bots` skill (a *Keep* that shares the plan's
   write function) and the debug menu's part of the book.

## Acceptance criteria

- [ ] In Hello, Grid, moving the trip knob one step opens the stage with
  the new trip chance (`Stage::tuning`), and *Reset* brings the authored
  one back.
- [ ] Two knobs moved give the stage the search's function gives for the
  same steps, whatever order they were moved in.
- [ ] *Keep* calls the game's function once, with the stage shown, and
  shows its files or its error. An entry without one shows no *Keep*.
- [ ] A menu given no knobs entry shows none.
- [ ] shuyi-ui builds without its `bots` feature, and then has no
  `KnobScreen`. `cargo xtask check-layers` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the page over a small stage type of the test's own, with *Keep*
  passing and failing, and a knob that can't apply.
- Integration: Hello, Grid through the headless Harness, as above.
- Snapshot: the page's look.

## Completion notes
