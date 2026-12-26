---
id: "4539"
title: "replay takes a bot's try by its entrant and seed, with no record to copy into a file first"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/replay.rs", "crates/cli/src/contract/cli.rs", "crates/cli/src/contract/flags.rs"]
---

# 4539 — replay takes a bot's try

## Context

Found by the audit of 2026-12-22, by reading the code.

To see where a bot's play went wrong, an agent follows
`skills/shuyi-debug-replay/SKILL.md`: run `playtest --json`, find the try,
write its `record` out of the answer into a new file, then `replay` that
file. Over MCP the agent has to type the record back, since
`ReplayInput::record` (`crates/cli/src/contract/replay.rs`) is a file's path
and nothing else. A 200-command record is about 2 KB to copy without a slip.

The copy isn't needed. A try is decided by its stage, entrant, seed and turn
limit. `GameTools::playtest_plan` gives the plan, whose `play(entrant index,
seed, turns)` answers a `PlayedTry` with the record
(`crates/cli/src/game.rs`), and `GameTools::replay` takes a
`Record { file, text }`. No new hook in the game is needed.

The gain, counted from the calls: playtest, write a file, replay becomes
playtest, replay. With the seed known it is one call.

## Nick input

None.

## Scope

**In:**
- **`ReplayTry`** in `contract/replay.rs`: `stage: Option<String>`,
  `entrant: String`, `seed: u64`, `turns: Option<u32>`. It is an input:
  `#[non_exhaustive]`, `deny_unknown_fields`, built with
  `ReplayTry::new(entrant, seed)`.
- **`ReplayInput` gains `bot_try: Option<ReplayTry>`**, named `try` in JSON
  (`#[serde(rename = "try")]`). `record` stays a `String` in Rust and gets
  `#[serde(default)]`, so JSON may leave it out. Exactly one of `record` and
  `try` is given. `other`, `crash` and `any_stamp` don't go with `try`. Each
  wrong mix is `SH0001`, named.
- **On the command line:** `shuyi replay --entrant NAME --seed N [--stage
  ID] [--turns N]`, with their rows in `RENAMED` (`contract/flags.rs`).
- **What it does:**
  1. The stage is chosen as `playtest` chooses one, and `turns` defaults to
     the game's (`GameTools::playtest_defaults`).
  2. `playtest_plan` is asked with that stage, entrant, seed and turns and
     `tries: 1`. The entrant's index comes from `playtest::choose`. A group
     that names several entrants is `SH0001`.
  3. `play` runs once, inside `caught`, and its record goes to
     `GameTools::replay` as `Record { file: "<entrant>, seed <n>", text }`.
     The run then goes on as a record's does: twice, compared, stamped.
- **A game that keeps no record** (`keep_commands` false, or a `PlayedTry`
  with no `record`) answers `codes::NOT_OFFERED`, saying the plan keeps none.
- **A check on the way:** when the replay's `outcome` and the try's
  `outcome` differ, a limit says so and gives both. The rules, or what the
  bot was given, then depend on something the record doesn't hold.
- **The game's own start options are not taken.** `GameTools::replay` gets
  none, so a try whose options change the stage would replay on another
  stage. The docs say so, and that such a try is replayed from its record.
- **Either order with 4506:** if 4506 is done, its window and `--from`,
  `--to` and `--all-steps` work on a try too; if not, nothing to do (4506
  cuts what this answers).
- `docs/contract.md` (*replay*), the `REPLAY` tool description, the schemas,
  `versions.json`, and steps 1 and 2 of `shuyi-debug-replay`: the try first,
  the record's file when it is to be kept as a test.

**Out (do not do):**
- Keeping tries or records between calls.
- `replay` of a crash report or a session record by seed.
- Changing what `playtest` answers (4507 does it).

## Implementation steps

1. Add the type and the field; move the checks of the mix into
   `ReplayInput::check`, called by both the command line and dispatch.
2. Read the four flags in `replay_args` (`contract/cli.rs`), and extend
   `replay::usage`.
3. Write `record_of_try(game, &ReplayTry) -> Result<(Record, Option<String>),
   (Code, String)>`, the record and the try's outcome, and use it in
   `replay`.
4. Teach the contract's fake game (`contract/fake.rs`) to give a plan whose
   record its `replay` reads, for the tests.
5. Docs, skill, schemas, `cargo xtask contract`.

## Acceptance criteria

- [ ] On Hello, Grid, `replay --entrant <bot> --seed 7` gives the steps and
      hashes that `replay` gives of the record `playtest` lists for seed 7
      (a test compares them, for each entrant).
- [ ] The same on Snake, whose record is a `TickRecord`.
- [ ] An unknown entrant names those there are; `record` with `try`, and
      neither, are each `SH0001`.
- [ ] A plan with `keep_commands: false` answers `NOT_OFFERED`.
- [ ] A fake game whose replay ends another way than its try answers the
      limit that names both outcomes.
- [ ] It writes no history and no file.
- [ ] `cargo xtask contract` finds no break.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the refusals, over the fake game; the flags' mapping
  (`contract/flags` tests).
- Integration: the two comparisons above, in `examples/hello-grid` and
  `examples/snake`; the worked example of `shuyi-debug-replay`.

## Completion notes
