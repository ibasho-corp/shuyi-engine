---
id: "3478"
title: "Wins seed the playtest: an entrant that plays a known win with one step dropped, swapped or replaced, and the report says how often the win survives"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3477"]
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
known line.

## Nick input

None.

## Scope

**In:**
- `shuyi_core::bots::perturb` (`no_std`): `Perturb<R>`, a `Bot<R>` built
  from a win's commands and a seed. For try `seed` it applies one
  change, chosen by `bot_seed(seed)`:
  - drop command `i`;
  - swap commands `i` and `i+1`;
  - replace command `i` with another of `legal_commands` at that point.

  After the line ends (or a command is refused), it plays
  `RandomBot`. The change is named in a measure (`perturbed.kind`,
  `perturbed.at`).
- `playtest::perturbed_entrant(name, start, commands, measure)`: an
  `Entrant` over one stage.
- The grid stage's playtest plan gains an entrant `win-perturbed` from
  the first `play.ron` scenario that has a `record:` (3477), with a `Rate` check of band 0–100
  that never fails. The report shows the share of tries that still win.
- `skills/shuyi-balance-bots`: reading a low survival share.

**Out (do not do):**
- Tick games (2164 and Q1).
- More than one change per try.

## Implementation steps

1. Read `bots.rs` (`Bot`, `RandomBot`), `bots/playtest.rs` (`Entrant`,
   `play_try`, `bot_seed`).
2. Write `bots/perturb.rs` and its tests over `bots/fixtures.rs`' games.
3. Add the entrant helper and the grid stage's entrant.

## Acceptance criteria

- [ ] On a fixture corridor whose only win is "right ×4", every drop or
      swap loses, and the report's share for `win-perturbed` is 0–5%.
- [ ] The same seed always makes the same change.
- [ ] A new grid game's `playtest` lists `win-perturbed`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each change kind; the seed rule.
- Integration: the grid template's playtest.

## Completion notes
