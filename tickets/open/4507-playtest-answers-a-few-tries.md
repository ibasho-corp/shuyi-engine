---
id: "4507"
title: "playtest and autobalance answer their verdicts and a few tries an entrant, not every try with its record"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/playtest.rs", "crates/cli/src/contract/autobalance.rs", "crates/cli/src/contract/dispatch.rs", "crates/cli/src/contract/cli.rs"]
---

# 4507 — A playtest answers a few tries

## Context

Found by the audit of 2026-12-22, by reading the code (three auditors).

`playtest` plays 100 tries of each entrant by default (`DEFAULT_TRIES`,
`crates/cli/src/contract/playtest.rs`) and takes up to 10,000. Its JSON
answer lists every one of them twice over: `report.entrants[].tries` has
the seed, outcome, turns and measures, and `entrants[].tries` the seed, the
count of commands and the record, a string that holds every command.

- **Size, modelled and not measured:** a try is about 800 bytes
  pretty-printed with a 24-command record, so Hello, Grid's two entrants at
  the default come to about 2 × 100 × 800 B = 160 KB. What an agent acts on
  (checks, summary, outcomes, spreads, quantiles) is a few KB.
- **No way to ask for less over MCP.** `--brief` is the command line's
  alone, and changes only the text.
- **`autobalance`** answers two whole `PlaytestReport`s, `before` and
  `after`, with a line for every try of each.

[ADR-0088](../../docs/adr/0088-one-operation-plays-a-games-bots-playtest-keeps-the-commands-and-record-of-each-try-and-the-entrant-gives-the-record.md)
§3 chose to answer every record and accepted the growth. But a try is
decided by its stage, entrant, seed and turn limit, so a record left out is
one call away: the same call with `seed: N, tries: 1`.

The fields and their types stay and the lists get shorter, so this is a
`Behaviour:` line and no contract break (ADR-0150).

## Nick input

None.

## Scope

**In:**
- **`keep_tries: Option<u32>`** on `PlaytestInput` and `AutobalanceInput`
  (`--keep-tries N`): how many tries of each entrant the answer lists, 3 if
  left out. 0 lists none. A number at or past the tries played lists all, as
  today.
- **Which tries are kept**, the same on every machine:
  1. the lowest seed with no outcome (`unfinished`);
  2. the lowest seed of each outcome, in the order of the outcome names in
     `outcomes`;
  3. the lowest seeds left, up to the number.

  Both lists of an entrant hold the same seeds, in seed order.
- **`Played` gains `tries_left_out`** (`u32`, `#[serde(default)]`), and
  `AutobalanceOutput` the same. When one is over 0, a limit says how to read
  a try: `playtest` with `entrants: [name]`, `seed: N`, `tries: 1` and
  `no_history: true`. `no_history` matters: a run of one try is otherwise
  kept as that entrant's last run, and the next run's `previous` and `was`
  read it.
- **Cut last.** A function `keep_some(outputs, keep)` runs after judging,
  the tallies, the limits and the history. `playtest::playtest` and
  `playtest::kept`, which games' tests call, still give every try.
  `contract/dispatch.rs` cuts after `kept`, for MCP and `--json`.
- **The command line's text and `--report FILE` keep every try.**
  `playtest_said` in `contract/cli.rs` asks for all, writes the report,
  renders the text, and cuts only what `--json` prints. `playtest.yml`,
  3447 and 3481 read the report file.
- **Shipped readers** that point past the third try pass `--keep-tries 20`:
  `skills/shuyi-balance-bots/example.ron` (`tries/4/record`,
  `tries/19/seed`) and `skills/shuyi-stage-grid/example.ron`
  (`tries/4/record`). Step 1 of `shuyi-debug-replay` and line 37 of
  `shuyi-balance-bots` say how to get one try's record.
- **Either order with 4519** (`playtest --vary` plays several values of one
  number): if 4519 is done, its own cut of the lists goes, and `vary` keeps
  0 tries unless `keep_tries` says more; if not, nothing to do (4519 uses
  this cut).
- **Either order with 4078:** if 4078 is done, a broken try is always
  among those listed, and its test that lists the other 19 tries passes
  `keep_tries: 20`; if not, 4078 does both.
- An ADR amending ADR-0088 §3; `docs/contract.md` (*playtest*,
  *autobalance*), the two tools' descriptions, the schemas and
  `versions.json`.

**Out (do not do):**
- A stored whole answer behind a `ref`, and a byte `budget` (3707 does it).
- Not building the records of tries that are left out. The cost is memory
  and time in the tool, not the answer.
- `--brief`, which stays as it is.

## Implementation steps

1. Measure first: the bytes of `playtest --json` at the default tries on
   Hello, Grid, compact and pretty-printed. Put them in the notes.
2. Add the fields, the flags and the usages. `contract/flags.rs`' tests
   check the mapping.
3. Write `keep_some` and its choice of seeds with unit tests.
4. Call it from `dispatch.rs` and `cli.rs`.
5. Fix the shipped examples; run `cargo xtask skill-examples
   shuyi-balance-bots shuyi-stage-grid shuyi-debug-replay`.
6. The ADR, docs, schemas.

## Acceptance criteria

- [ ] Hello, Grid's default playtest answers at most 3 tries an entrant and
      under 10 KB of compact JSON; the notes have the size before and after.
- [ ] Its checks, outcomes, spreads, quantiles, summary and history line
      equal those of the same run with `keep_tries: 100`.
- [ ] Of tries where seed 7 alone is unfinished, seed 7 is listed.
- [ ] The call the limit names gives the record that `keep_tries: 100` lists
      for that seed, and writes no history.
- [ ] `--report FILE` holds every try with and without `--json`.
- [ ] The grid template's `tests/stage.rs` passes unchanged.
- [ ] `cargo xtask contract` finds no break; a `Behaviour:` line says it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the choice of seeds: more outcomes than the number, no outcome at
  all, 0, and a number past the tries.
- **Guard:** the size bound above, as a test in `examples/hello-grid`.
- Integration: `playtest_said` with `--report` and `--json` together.

## Completion notes
