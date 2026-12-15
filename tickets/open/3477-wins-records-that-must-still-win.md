---
id: "3477"
title: "Wins: records a game keeps that must still play to their outcome, checked by `shuyi prove`, in its CI and before a release export"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3477 — Wins that must still win

## Context

Found by the 2026-11-28 comparison with Vitric. `vitric gate` makes a
winning recording a **delivery certificate**: a bit-exact replay, a
required terminal event and per-tick assertions, refused at ship time if
any fails.

Shuyi has:
- `replay`, which runs a record twice and names the first step whose
  hashes differ (`docs/contract.md`);
- golden tables of hashes (2116).

Neither asks the question a ship gate asks: **after this change, does
the known way through the game still win?** A hash golden breaks on any
change, even an intended one. `replay` passes a record that now loses.
And a record stamped by another build is refused (`SH3007`), so every
content change would strand the records.

## Nick input

None.

## Scope

**In:**
- **`wins.ron`** at the game's root:
  `[(record: "wins/stage-1.record", outcome: "Won", within: Some(40),
  hold: [Is("/hero/hp", "3")])]`.
  - `outcome` is the game's word for how it ended: `replay`'s `outcome`,
    by the outcome's serde variant name for a turn game, and
    `replay::ticks`'s `outcome` words for a tick game.
  - `within` is the most steps.
  - `hold` holds expectations on the last state's data, through
    `shuyi_cli::expect` (`crates/cli/src/expect.rs`, which 3475, done,
    moved there from xtask).
  - **Either order with 3472** (held keys, pointer and wheel steps):
    nothing passes between the two. `shuyi_cli::expect` is 3475's, and a
    win replays a record's commands, never a script's steps.
- **`shuyi prove [--win <record>]... [--write <record>]`**, an `Op`
  (`Op::Prove`, runs the game):
  - Each win plays once through the game's `GameTools::replay`, with
    `any_stamp: true`. The stamp is reported, never refused: a win is
    meant to survive changes.
  - It passes when the run ends with `outcome` within `within`, `hold`
    holds, and no step panicked.
  - `ProveOutput { wins: Vec<WinVerdict> }`: each with its record,
    `passed`, the outcome reached, the steps, and for a failure the step
    where play ended or the expectation that failed.
  - `--write <record>` adds a win: from a solver line (3476's
    `record`), a playtest try's record (2544), or a soak record (2527).
    It writes the entry with the outcome the record now reaches.
- **Before a release:** `shuyi.ron`'s `export` part gains `prove: bool`
  (default `false`). When true, `export --release` runs `prove` first
  and refuses on a failure (`SH3008`, listing the failed wins), as it
  refuses on `check --target` errors.
- **The grid template:** the grid stage's part writes `wins.ron` with
  the stage's solved line, made by `prove --write` from `prove_stage`'s
  commands. Its `soak.yml`-style workflow gains a `prove` step. The
  base's `ci.yml` and `AGENTS.md` don't change. The stage's
  `crates/rules/AGENTS.md` tools table gets a row.
- Hello, Grid keeps two wins; CI's examples job proves them.
- `skills/shuyi-ship` (before a release) and `skills/shuyi-debug-replay`
  (a failed win is a record to bisect); `docs/contract.md`.

- **Either order with 3485** (The shuyi-playtest-agent skill; written 2026-11-28 from the analysis of other engines): 3485 builds beside this ticket and its scope says what it takes from here. If 3485 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3485 does its part when it lands).

**Out (do not do):**
- Perturbing wins to find what breaks them: 3478.
- Wins as whole-game session records (screens, music): a `session`
  form can come after 2519's records prove stable.
- Per-step assertions in the middle of a win (Vitric's per-tick
  assertions): `hold` is on the end state only. The soak's invariants
  (2527) check every step.

**Estimated size:** about 1,100 lines (code 500, tests 400, docs and
data 200).

**Split:** past 1,000 lines, split off the export gate and the
template's workflow step into a ticket of their own.

## Implementation steps

1. Read `contract/replay.rs` (`ReplayInput`, `turns`, `ticks`, the
   stamp check), `contract/export.rs` (the `check --target` refusal) and
   the grid stage's `tools.rs`.
2. Write `contract/prove.rs`: `WinsFile`, `ProveInput`, `ProveOutput`,
   `prove`, `write_win`, `text`.
3. Add `Op::Prove` everywhere the ops are listed (as in 2527); schemas
   and `versions.json`; MCP.
4. Add `export.prove` to the project file's schema
   (`crates/cli/src/project.rs`) and the refusal.
5. Template, Hello, Grid, skills, docs.

## Acceptance criteria

- [ ] Hello, Grid's two wins pass. Make the goal tile a wall in a test
      copy of the stage, and the first fails, naming the step play
      stopped at and the outcome reached (none).
- [ ] A win stamped by an older build runs, and its stamp shows in the
      answer.
- [ ] With `export.prove: true`, `export linux --release` on a game with
      a failing win refuses with `SH3008` before building.
- [ ] `prove --write` from a `solve` record writes an entry that then
      passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `WinsFile` parsing; verdicts on fake replays.
- Integration: Hello, Grid; the export refusal on a temporary game; the
  template's gates.

## Completion notes
