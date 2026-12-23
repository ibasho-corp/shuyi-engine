---
id: "3447"
title: "shuyi playtest --merge: join the reports of one stage's run split into seed ranges, judged as one run"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3447 — `shuyi playtest --merge`

## Context

- **The game ticket:** game#1404
  (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1404-playtest-merge-on-the-engines.md`),
  from the game's third engine-friction sweep, game#1397 (row C17). It
  is not a blocker. Game#1207 (the game's playtest command on the
  engine's) needs it too.
- **The job:** a game whose slowest stages take too long for one CI job
  plays each stage in two or more seed ranges, then judges all the
  tries as one run.
- **The friction numbers:** sweep game#1397.
  - What the game would keep: 0 lines.
  - What it has today: about 85 production lines in the game's
    `crates/tools/src/playtest.rs` (`merge_files` and `merge`, game
    ticket 0173), plus its `--merge` flag.
  - Ratio: there is nothing to keep, so no ratio. Outcome 1, an engine
    feature.
  - Game#1207 needs more than this: a workflow split into jobs, the
    plan's own lines, a stop when sure and a shared queue (the audit of
    2026-12-22; the worker reads game#1207 first).
- **What the engine has:** `shuyi playtest` with `--seed`, `--tries`
  and `--report <json>` (`crates/cli/src/contract/playtest.rs`). It has
  no way to join reports, and a report lacks what a join must check:
  - `PlaytestOutput` doesn't say the turn cap, the first seed, the tries
    asked for, the game's start options, the date or the commit. The last
    three are only in the history's `Record`.
  - `judge` (`crates/core/src/bots/playtest.rs`) joins the parts of one
    entrant and sorts them by seed, but a seed given twice counts twice.
    The same file merged with itself would look like twice the evidence.
  - A run cut short by `--time` keeps its first seeds only, so joining it
    with the next part leaves a hole nobody sees.
- **The generic shape:** `shuyi playtest --merge a.json b.json …`.
  - It reads the `--report` JSON of each part.
  - It refuses parts that can't be one run (Scope), naming what differs
    and which part.
  - It joins every part's tries in seed order and judges them once by
    the first part's checks, so `blocked` is that of one run.
  - It prints the same summary as a run, and its exit code follows
    `blocked`.
- **An example from a game that isn't tactics:** a roguelike's 2,000
  seeded floors, split across four CI jobs.

Amended 2026-12-22 (audit): the report says how it was run, a merge refuses seeds that repeat or leave a hole, and splitting a run into jobs is 4573's.

## Nick input

None.

## Scope

**In:**
- **The report says how it was run.** `PlaytestOutput` gains
  `asked: Option<PlaytestAsked>` (serde default): `turns`, `seed`, `tries`,
  `start` (the game's options as given), `date` and `commit`.
  `PlaytestAsked` is a new public type, `#[non_exhaustive]` as
  `Previous` is. `kept` fills it for every run, one with `--no-history`
  too, which returns before the date and commit are read today.
- `--merge` on the command and on the contract's `playtest` operation.
- **What a merge refuses**, each naming the part and what is wrong
  (`SH0001`):
  - a part with no `asked`, from an older `shuyi`: run it again;
  - parts whose `Answer::contract` differs (it is in every answer
    already), or a part with no `result` (a part its own checks blocked
    has one, and joins);
  - parts that differ in the stage, the entrants, the turn cap, the start
    options, the checks or the `commit`: tries of two builds of a game
    are not one run;
  - one seed in two parts, for any entrant;
  - a hole between two parts' seeds, naming the missing seeds, and that
    `--time` cut the part before it when its tries played are fewer than
    asked;
  - a part of `--every-stage`, which holds several stages.
- **What a merged answer holds:**
  - the tries judged once (`judge`), and each entrant's `outcomes`,
    `turns`, `measures`, `quantiles` and kept `tries` worked out again
    over all of them;
  - the summary items, from the game's plan (`summarize`), so a merge
    runs in the game's tool program as a run does;
  - `seconds_per_try` weighted by each part's tries, `seconds` summed,
    and `tries_played` counted;
  - `asked` with the first seed, all the tries, and the first part's date
    and commit;
  - a limit when `--time` cut the last part: how many tries it lacks.
- A `--report` for the merged result, which can be merged again.
- The history line: a merge writes one history record, unless
  `--no-history` is given.
- **The API is additive.** It adds a flag, a field and a type.

- **Either order with 3481** (`shuyi playtest --against`; written 2026-11-28 from the analysis of other engines): 3481 builds beside this ticket and its scope says what it takes from here. If 3481 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3481 does its part when it lands).
- **Either order with 4590:** if 4590 is done, a merged report's lines are made by the plan again from the joined tries, never joined as text, and parts whose notes differ are refused with the rest of the list above; if not, nothing to do (4590 does both when it lands).

**Out (do not do):**
- Splitting a run into jobs (4573 does it, and lifts the refusal of a
  part of `--every-stage`).
- Merging different stages into one report.

## Implementation steps

1. Read the game's `merge` (public repository,
   `crates/tools/src/playtest.rs`) for its rules and errors.
2. Add `PlaytestAsked`, fill it, and regenerate the schemas.
3. Add the flag to `crates/cli/src/contract/playtest.rs`. Read the
   reports, check that they agree and that their seeds join, concatenate
   the tries, and re-judge with the engine's own judging of a run.
4. Summarize and write the history through the existing paths.
5. Update the `shuyi-balance-bots` skill and the book's playtest page.

## Acceptance criteria

- [ ] Seeds 0–49 and 50–99, merged, give the same checks, `blocked` and
      counts as one run of seeds 0–99 (fixture game).
- [ ] Parts with different stages, checks, turn caps, start options or
      commits are refused with the name of what differs and the part's
      number.
- [ ] The same file given twice is refused, naming a seed. 0–49 with
      60–99 is refused, naming 50–59.
- [ ] A part of 10 tries at 1 s each and one of 90 at 2 s each give
      1.9 s a try.
- [ ] A report written with `--no-history` has its date and commit.
- [ ] The exit code is non-zero when the merged run is blocked.
- [ ] The book's chapter is updated (2802), or the completion notes
      have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated, or the completion notes
      have a `Skills:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each refusal above, the weighted time, and a part cut by
  `--time` in the middle and at the end.
- Integration: two `--report` runs on the template game, merged and
  compared with one run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
