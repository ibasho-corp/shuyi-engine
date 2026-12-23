---
id: "4518"
title: "The balance skill's example bots draw their own luck and keep a record of each try, and its autobalance code compiles"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4518 — The balance skill's example bots draw their own luck and keep a record of each try, and its autobalance code compiles

## Context

From the audit of 2026-12-22, by reading. `skills/shuyi-balance-bots` is
what an agent copies to give a game named bots. Three things in it are
wrong.

1. **The random bot shares the stage's luck.** `Hero::start` is
   `stage.determinize(Player, seed)` (`example/bots.rs:64`), which
   `example.ron:27` writes as `rng: SimRng::new(seed)`. The random hero is
   `RandomBot::new(seed)` (`bots.rs:79`), the same generator in the same
   state. Each turn the bot draws one index over its open steps and the
   wanderer one over its own, both in `Dir::ALL` order. So when both have
   the same steps open, they step the same way. The rate that
   `playtest.ron` was tuned on ("the random bot won 1 of them") was
   measured on such pairs. How far it is off is not known.
   [ADR-0135](../../docs/adr/0135-the-bots-data-as-files.md) §5 decided
   this: an entrant that seeds a bot passes `bot_seed(seed)`.
   The rollout bot and its playout bot share the raw seed too
   (`bots.rs:84-92`).
2. **Following the example loses the records.** `Hero` has no
   `Entrant::record`, so the per-try record that the template's plain
   plan gives, and that step 1 of the same skill tells the reader to
   replay, is gone once the bots are named.
3. **The autobalance code doesn't compile on top of the example.**
   `references/autobalance.md:16` imports `GridMap` a second time
   (`bots.rs:11`); line 96 calls `play_tries`, which `bots.rs` doesn't
   import; and the closure returns a `Tried` where `Tunable` takes a
   `StagePlay`, which answers a `PlayedTry` (`crates/cli/src/game.rs:428`).
   `example.ron` leaves autobalance out, so nothing builds it.

(A fourth, the *Worked example* section that describes another example, is
4553's.)

2133 (done) fixed point 1 in Hello, Grid and the grid template. It
didn't hold because it fixed the two places it named and left the rule in
a doc comment, so the skill's copy kept the fault. The same fault is in
the book's snippet, `site/snippets/src/testing.rs:77`: `RandomBot::new(seed)`
on a garden seeded with `seed`.

## Nick input

None.

## Scope

**In:**
- **`example/bots.rs`:** `Hero::bots` calls `(self.bot)(bot_seed(seed))`;
  the rollout's playout bot gets a seed of its own (the bot's plus 1,
  wrapping); `Hero::record` returns the stage's `StageRecord` (seed,
  commands, `crate::made()`) as RON, as the template's `bot_try` does.
- **The numbers follow:** `playtest.ron`'s bands and comment, and
  `example.ron`'s interval (1 to 23), from a new run of 20 tries.
- **The snippet** seeds its random bot with `bot_seed(seed)`.
- **The autobalance code as a file**, `example/tuning.rs`, written by two
  more steps of the same `example.ron` (no second game to build), and run
  with `autobalance --budget 3`. `references/autobalance.md` says what
  each part does and points to the file in place of holding the code.
- **`SKILL.md`:** step 2 names `bot_seed` for turn bots, as line 209 does
  for pilots.
- **Either order with 4553** (the *Worked example* section rewritten from
  the script): if 4553 is done, add the replay and the autobalance run to
  its section; if not, nothing to do (4553 writes them in).
- **A check of the class** in `crates/xtask`, a test over the tracked
  `.rs` files of `skills/`, `templates/`, `site/` and
  `evals/references/`: a file that builds one of the engine's seeded
  players (`RandomBot::new(`, `Rollout::new(`, `TurnPlan::new(`,
  `RandomPilot::new(`, `LookaheadPilot::new(`) also names `bot_seed(`.
  Its message says why, and names ADR-0135 §5.
- **Either order with 4043** (`BotEntrant` and `PlaytestPlan::turns`): if
  4043 is done, the example builds `BotEntrant`s, whose bots are handed
  their own seed, and the check also accepts a file that builds one; if
  not, `Hero` stays an `Entrant` written by hand, and 4043 moves it.

**Out (do not do):**
- The rest of the *Worked example* section, and the check that a section
  matches its script (4553 does both).
- Having the runner (`play_try`) hand `Entrant::bots` the derived seed.
  ADR-0135 weighed it and refused it, and a game that already calls
  `bot_seed` would derive twice, so its counts would move.
- `examples/hello-grid/tests`, where `RandomBot::new(seed)` is meant.
- New bots, checks or knobs.

## Implementation steps

1. Write the xtask test. It fails on `bots.rs` and `testing.rs`.
2. Fix `bots.rs` and the snippet. Run `cargo xtask skill-examples
   shuyi-balance-bots`, read the new counts, and set the bands and the
   interval from them. If the random bot's rate moved by more than 10
   points, say so in the notes.
3. Add to `example.ron`: `replay` of a record of the named bots'
   playtest, `tuning.rs`, its method in `tools.rs`, and the
   `autobalance` run.
4. Rewrite the reference and step 2 of `SKILL.md`.

## Acceptance criteria

- [ ] **Guard:** the xtask test fails when `bot_seed` is taken out of
      `bots.rs`, of the snippet, or of the template's `tools.rs`.
- [ ] **Guard:** `cargo xtask skill-examples shuyi-balance-bots` builds
      the autobalance code, and `autobalance --budget 3` answers with
      `ok: true`.
- [ ] In that example, `replay` of `/result/0/entrants/0/tries/0/record`
      from the named bots' playtest agrees at every step.
- [ ] `playtest.ron`'s comment and `example.ron`'s interval are the ones
      the run gives, and all three checks hold.
- [ ] `references/autobalance.md` holds no code that nothing builds.
- [ ] The completion notes have a `Behaviour:` line for a game that
      copied the example: its random bot's counts move.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the xtask check on a small folder with one file of each kind.
- Integration: the skill's example; the snippets' tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
