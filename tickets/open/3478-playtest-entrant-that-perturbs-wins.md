---
id: "3478"
title: "Wins seed the playtest: an entrant that plays a known win with one step dropped, swapped or replaced, and the report says how often the win survives"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3477", "4043"]
nick_input: none
completed:
---

# 3478 — Perturbed wins as a playtest entrant

## Context

Vitric's certificates also **seed its playtest swarm**, which perturbs
the known solution (reorder, branch, drop a step) to find what breaks
it. A win that no small change survives is a knife-edge level. A
perturbation that panics or makes a refused command change the state is
a bug.

3477 keeps a game's wins (a `play.ron` scenario with a `record:`). Shuyi's playtest entrants
(`shuyi_core::bots::playtest::Entrant`) are bots; none starts from a
known line. 4043 builds an entrant from parts (`BotEntrant`) and a turn
game's plan from entrants (`PlaytestPlan::turns`), which this ticket uses.

What counts as surviving matters. Once the changed line is over, a random
bot one step from the goal of a small level nearly always walks in, so
"the game was won in the end" would measure the random bot. The win must
come while the changed line is still being played.

Amended 2026-12-22 (audit): survival is judged on the changed line alone,
a change must alter the line, and only one-sided games are in scope.

## Nick input

None.

## Scope

**In:**
- `shuyi_core::bots::perturb` (`no_std`):
  - `perturbed(start: &R, line: &[R::Command], seed)` gives the line with
    one change, picked by `bot_seed(seed)`: first a kind among those that
    have a change to offer, then one of its changes. Every change offered
    alters the line:
    - drop command `i`;
    - swap commands `i` and `i+1`, only when they differ;
    - replace command `i` with a different one of the `legal_commands`
      there.
  - `Perturb<R>`, a `Bot<R>` that plays the changed line. It asks
    `TurnRules::check` before each command: a refused command ends a play
    with a `PlayError`. At the first refusal, or past the last command,
    the line is over and it plays `RandomBot`, which can still find a
    panic.
  - Its measure compares the commands applied with the changed line.
    `line.won` is 1 when the game ended with the win's outcome and every
    command so far was the line's, else 0. `perturbed.kind` and
    `perturbed.at` name the change.
- `playtest::perturbed_entrant(name, start, commands, won)`, on 4043's
  `BotEntrant`. Every try starts from the record's own start, its luck
  included: the try's seed picks only the change, and the try's record
  keeps the win's seed, so `replay` plays it. It refuses, with why, a line
  that doesn't win unchanged, and a game where another side moves too.
- The grid stage's playtest plan gains an entrant `win-perturbed` from
  the first `play.ron` scenario that has a `record:` (3477), in
  `PlaytestPlan::turns`, with a `Rate` check on `line.won` of band 0–100
  that never fails. The report shows the share of tries that still win.
- `skills/shuyi-balance-bots`: reading a low survival share.

**Out (do not do):**
- Tick games.
- A record with commands of several sides (Hello, Grid's holds the foe's):
  a change of one side's command puts the others out of step, so the share
  would say nothing of the level.
- More than one change per try.

## Implementation steps

1. Read `bots.rs` (`Bot`, `RandomBot`), `bots/playtest.rs` (`Measure`,
   `Entrant`, `play_try`, `bot_seed`), 4043's `BotEntrant` and
   `PlaytestPlan::turns`, and 3477's scenario.
2. Write `bots/perturb.rs` and its tests, with a small corridor game
   beside `bots/fixtures.rs`' games.
3. Add the entrant helper and the grid stage's entrant.

## Acceptance criteria

- [ ] On a fixture corridor won by "right ×4", no swap is offered, and
      `line.won` is 0 in all of 100 tries.
- [ ] With a line that holds a spare command (a wait, then "right ×4"),
      dropping the spare one gives `line.won` 1.
- [ ] A line whose changed command is refused plays on with no
      `PlayError`, and its `line.won` is 0 even when the random bot wins.
- [ ] A line that doesn't win, and a two-sided game, are refused with why.
- [ ] The same seed always makes the same change.
- [ ] `cargo shuyi replay` of a `win-perturbed` try's record agrees at
      every step.
- [ ] A new grid game's `playtest` lists `win-perturbed`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each change kind, and none that leaves the line as it was; the
  seed rule; `line.won` before and after the line is over.
- Integration: the grid template's playtest.

## Completion notes
