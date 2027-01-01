---
id: "4253"
title: "The conflict predictor is gone, and `tickets conflicts` lists only what two tickets really share"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4253 — The conflict predictor is gone, and `tickets conflicts` lists only what two tickets share

## Context

`cargo xtask tickets conflicts` scores how likely two tickets are to
conflict (3568), with weights learned from the merged PRs (3599, 3941) and
a report that replays them (3571). The audit of 2026-12-21 ran `cargo
xtask conflict-report`. Its backtest on the later 1,333 pairs, 104 of
which conflicted:

| Check | Held apart | Caught | Recall | Precision |
| --- | --: | --: | --: | --: |
| registry rule alone | 207 | 39 | 0.375 | 0.188 |
| the predictor, seeded rates | 243 | 38 | 0.365 | 0.156 |
| the predictor, learned weights | 161 | 28 | 0.269 | 0.173 |

So the predictor is right about one time in six, and the plain rule (both
write one registry) does better. Nothing acts on it either: an `apart` is
trusted from 500 permille (`TRUST_PERMILLE`,
`crates/xtask/src/tickets/conflicts.rs:69`), no kind of reason in
`tools/conflict-precision.ron` reaches that, and the `work-ticket` skill's
§1 switches tickets only on a trusted one.

What it costs: `crates/xtask/src/conflict_report.rs` and its folder, 2,885
lines; `tickets/weights.rs`, 168; a 6,850-line fixture; a weekly workflow
whose only output is a job summary; and about 70 seconds of every full
test run (3944 measured it).

Shuyi Crew's profile calls `tickets conflicts {ids} --json`
(`shuyi-crew.ron:12`), so that command and its version 1 answer stay
([ADR-0211](../../docs/adr/0211-ticket-commands-versioned-json.md)).

Amended 2026-12-22 (audit): the give-up files are off the list of what names the report (3079 deleted them), the command's own places are on it, and 4213 and 4701 have clauses.

## Nick input

None.

## Scope

**In:**
- Deleted: `crates/xtask/src/conflict_report.rs` and `conflict_report/`,
  the `conflict-report` command and its usage entry,
  `crates/xtask/src/tickets/weights.rs`, `tools/conflict-weights.ron`,
  `tools/conflict-precision.ron`,
  `crates/xtask/tests/fixtures/conflict-pairs.ron` and
  `.github/workflows/conflict-report.yml`.
- `tickets conflicts` holds a pair `apart` for two reasons only: both
  write an `Exclusive` resource of `tools/resources.ron`, or the ticket is
  already open as a PR. The score, the file and folder rates and the lift
  words' hold go. Other files both write may stay as reasons of a
  `together` pair, with no number.
- Its JSON keeps `shuyi-tickets/conflicts/v1` and every required field:
  `score_permille` is 1000 for `apart` and 0 for `together`, and `trusted`
  is false, as it is today.
- `tickets footprint` answers as today, but its lift words are the seeded
  ones of `tools/resources.ron`.
- The `work-ticket` skill's §1 loses the switch on a trusted `apart`: the
  session says in its one sentence what the tickets share, and keeps its
  pick unless the ticket is already open as a PR.
- What names the deleted files or the command: `main.rs`, `usage.txt`,
  `usage/tests.rs`, `tests/cli.rs`, `tickets/footprint.rs`, `pr_size.rs`
  (`is_generated`), `docs/README.md`'s two rows, the comments of
  `tools/resources.ron`, and the open tickets `git grep -nE
  'conflict[-_]report|conflict-weights' -- tickets/open` finds.
- An ADR that amends ADR-0187 §2 (the score), with the table above.
- **Either order with 3914:** if 3914 is done, nothing to do; if not,
  nothing to do (it judges the other coordination tools, and replays its
  conflicts with `git merge-tree`, not with the report).
- **Either order with 4213:** if 4213 is done, take the entries for
  `conflict_report/` off its guard's allowed list; if not, nothing to do
  (4213 leaves that folder alone).
- **From 4701 (done, ADR-0320):** only a raise of the contract's version
  writes `crates/cli/schemas/versions.json` now, so
  `registry:contract-version` becomes `Ordinary(125)` in
  `tools/resources.ron` (`contract.rs`' measured rate), and the tests that
  use it as their `Exclusive` example take another resource.

**Out (do not do):**
- The messages between sessions, `tickets doubt` and the reserved
  numbers: 3914 judges those.
- A better predictor.

**Estimated size:** about 100 lines added, and about 3,300 lines of code
removed. `pr-size` counts removed lines too, so the notes need a `Size:`
line.

## Implementation steps

1. Rewrite `conflicts.rs`' `pair` and its tests, keeping the schema file
   `tools/ticket-commands/conflicts.v1.schema.json` byte for byte.
2. Delete the report, the weights and the data, then follow the compiler
   and the grep above.
3. The skill, `docs/README.md` and the ADR.

## Acceptance criteria

- [ ] `git grep -nE 'conflict[-_]report|conflict-weights|conflict-precision'`
  finds only tickets, ADRs, research and the decisions.
- [ ] Two tickets that write one `Exclusive` resource are `apart`, naming
  it. Two that share only files or words are `together`.
- [ ] `cargo xtask ticket-commands --check` passes with `conflicts` still
  at v1, and CI's `crew` job passes.
- [ ] The backtest's table is quoted in the ADR as the reason.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the two `apart` reasons, a `together` pair, a ticket's own open
  PR, and the JSON against its schema.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
