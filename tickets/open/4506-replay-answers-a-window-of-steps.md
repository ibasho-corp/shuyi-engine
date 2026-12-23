---
id: "4506"
title: "replay answers the steps that matter once: a long record's answer is a window of steps, not every step of two equal runs"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/replay.rs", "crates/cli/src/contract/cli.rs", "docs/contract.md"]
---

# 4506 — replay answers a window of steps

## Context

Found by the audit of 2026-12-22, by reading the code (five auditors,
one finding).

`replay` answers every step of both runs
(`crates/cli/src/contract/replay.rs`, `replay`: `runs: runs.to_vec()`).

- With one record, the usual call, the second run is the same record run
  again. When the two agree, each step is answered twice with the same
  content.
- `ticks` makes one `ReplayStep` per simulation step. A minute of a tick
  game is 3,600 steps, so 7,202 step objects. An idle step is about 94
  bytes of compact JSON (counted from the struct's fields). That is about
  680 KB, and the MCP server sends the answer pretty-printed as text, about
  200 bytes a step or 1.4 MB, and again as `structuredContent`
  (`crates/cli/src/mcp/server.rs`, `tool_result`). No agent can read it.
- The text for people prints a line per step too (`replay::text`).

[ADR-0148](../../docs/adr/0148-a-grid-stage-may-run-in-real-time.md)
accepted one step per tick as "a few hundred a minute". At 60 steps a
second it is 3,600.

A smaller fault in the same function: with a second record, `refusals` and
`panicked` read `runs[0]` alone, so a refused command or a panic in `other`
is never named in the limits.

[ADR-0150](../../docs/adr/0150-the-contracts-version-rises-only-on-a-break.md)
keeps the version when fields and types stay. This ticket shortens lists
and adds fields, so it is a `Behaviour:` line, not a contract break.

## Nick input

None.

## Scope

**In:**
- **The tool keeps whole runs; the answer is cut last.** `GameTools::replay`,
  `turns`, `ticks` and `first_difference` don't change. A new private
  `shown(run, around, asked)` in `replay.rs` cuts each run just before
  `Answer::new`, in `replay` and in `crash`.
- **One run when both agree.** A record run twice with no difference answers
  one run. The limit says "the record ran twice in one process, the same at
  every step: …", and keeps the rest of today's text. With `other`, both
  runs stay.
- **The default window.** A run of at most 200 steps after step 0 is
  answered whole, so a turn game's record reads as today. A longer one
  answers, in step order and each once:
  - step 0 and the last 10 steps;
  - 10 steps before and 5 after the first difference, or else the panic;
  - the first 10 refused steps;
  - the last 40 steps that have an event.
- **Asking for others.** `ReplayInput` gains `from` and `to` (steps, both
  ends included, either may be left out) and `all_steps`. On the command
  line they are `--from N`, `--to N` and `--all-steps`. `all_steps` with
  `from` or `to`, or `from` past `to`, is `SH0001`.
- **`ReplayRun` gains** `step_count` (the steps run after step 0) and
  `omitted` (the steps left out), both `#[serde(default)]`. The type is
  `#[non_exhaustive]` already. When `omitted` is over 0, a limit gives the
  count and names `--from`, `--to` and `--all-steps`.
- **The text** prints the same steps, with a line `… N steps left out`
  where some are missing, and its header reads `step_count`.
- **`refusals` and the panic's limit** read every run that isn't a repeat.
- An ADR amending ADR-0148's consequence and saying what `replay` answers.
- `docs/contract.md` (*replay*, *replay --crash*), the `REPLAY` tool
  description, the schemas, `versions.json`, and steps 2 and 3 of the
  `shuyi-debug-replay` skill.
- **Either order with 4539** (`replay` takes a bot's try by its entrant and
  seed): if 4539 is done, the window, `from`, `to` and `all_steps` work on
  a try too; if not, nothing to do (4539 goes through this cut).

**Out (do not do):**
- Leaving out `null` and empty fields of a step: that breaks the answer's
  schema, and the window already does the work.
- Changing `ReplayStep::hash` from text to a number (a public type).
- Catching a tick game's panic (4078 does it). `shown` centres on whatever
  step has a `panic`.
- Naming the parts of the state that differ (4314 does it).
- Refusing a foreign stamp before the record runs: the game reads its own
  record format, so the tool learns the stamp only from the run.

## Implementation steps

1. Measure first: a test builds a 3,600-step `TickRecord` over the tests'
   `Held` sim, replays it through a fake game, and prints the size of the
   answer compact and as `serde_json::to_string_pretty`. Write both numbers
   in the completion notes.
2. Add the input fields. `replay_args` in `contract/cli.rs` filters flags
   without values: rewrite it as a loop that reads `--from` and `--to`, and
   give a wrong argument its own error. Update `replay::usage`.
3. Write `shown` over a set of wanted step numbers (a `BTreeSet<usize>`),
   with its unit tests.
4. Cut the runs in `replay` and `crash`; fix the two limits; change `text`.
5. Update the tests that read whole long runs or the repeated run:
   - `replay.rs`, `replay_runs_one_record_twice_or_two_side_by_side`
     (`runs.len() == 2` and `runs[0] == runs[1]`);
   - `examples/hello-grid/tests/it/contract.rs:344`;
   - `examples/snake/tests/it/contract.rs:84`,
     `examples/snake/tests/it/playtest.rs:84` and
     `examples/trails/tests/it/contract.rs:71`, which set `all_steps` where
     their record is longer than 200 steps.
   The grid template's `tests/stage.rs:388` and `:432` and
   `evals/references/tic-tac-toe` must pass unchanged. If a bot's record
   there is longer than 200 steps, raise the bound and say so.
6. The ADR, docs, skill, schemas (`cargo shuyi schema --out
   crates/cli/schemas`) and `cargo xtask contract`.

## Acceptance criteria

- [ ] An agreeing 3,600-step record answers one run, under 20 KB compact and
      under 40 KB pretty-printed (about 1.4 MB before, by arithmetic; the
      notes have the measured size).
- [ ] Two 3,600-step records that part at step 1,800 answer both runs, each
      with steps 1,790 to 1,805, and `first_difference` as before.
- [ ] `--all-steps` answers the steps today's code answers, in each run it
      answers; `--from 100 --to 140` answers exactly those 41.
- [ ] A 60-command turn record answers every step, once.
- [ ] A refused command only in the second record is named in the limits.
- [ ] `replay --crash` on a long record answers the panicking step.
- [ ] `cargo xtask contract` finds no break, and the notes have a
      `Behaviour:` line for the single run and one for the window.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `shown` on a run shorter than, equal to and one past the bound; a
  difference at step 0 and at the last step; a step wanted for two reasons
  is answered once.
- **Guard:** the size test on the 3,600-step record, which fails if the
  default answer grows past the bound.
- Integration: the worked example of `shuyi-debug-replay`
  (`cargo xtask skill-examples shuyi-debug-replay`).

## Completion notes
