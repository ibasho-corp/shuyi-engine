---
id: "4568"
title: "The agent eval can run one task on two engine commits in turn and say whether an agent got faster"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4568 — The agent eval compares two engine commits

## Context

From the audit of 2026-12-22. Many open tickets promise that an agent makes
a game with fewer steps, fewer tokens or less waiting. No number can show
it. The agent eval (2525, done) runs a real agent on a task, but it can't
answer "did this change help?":

- **There is no before.** `agent-eval.yml` takes a task and a count, and
  `eval-run` takes the engine from `GITHUB_SHA`. Every run tests `main`'s
  tip.
- **Before and after would be averaged.** `summary()` in
  `crates/xtask/src/eval/record.rs` groups by task, agent and ISO week. Two
  commits run in one week give one median. The commits are only listed.
- **The numbers that would show it aren't summed up.** `turns` is recorded
  with no median. `median_tokens` adds cache reads one for one: in the one
  good run (3987's notes) about 5.89 of 6.08 million tokens were cache
  reads, which is mostly the count of turns times the size of the context.

2562 and 3432 compare Shuyi with other engines. No open ticket compares
Shuyi with itself.

**What it can detect is unknown.** Agents are noisy. If the logarithm of a
run's minutes had a standard deviation of 0.3 (a guess), a pair's ratio
would have 0.42, and a 95 % interval by Student's t would need a change of
about 2.9 times over three pairs, and about 1.4 times over nine. So the
answer always prints its interval, and "no difference shown" is a normal
result.

## Nick input

None to build it. **Running** a comparison uses his Claude plan, so whoever
starts one asks him first, with the number of runs, as 4005 does. This
ticket makes no agent run.

## Scope

**In:**
- **`agent-eval.yml` gains `base`** (a commit) and **`pairs`**. With `base`,
  the workflow makes `pairs` pairs of runs of the one named `task`: one run
  on `base`, one on `main`'s tip, each pair in the other order from the last. It is
  started by hand only (`D-2026-12-14.14`).
- **`base` must be an ancestor of `main`**, checked with `git merge-base
  --is-ancestor` in the `plan` job. The environment with the token is
  `main`'s alone, and no commit that `main` never held may run in it.
- **One job a pair**, so a pair is never split and none passes GitHub's
  360 minutes (two 60-minute boxes and the slack). The jobs run one at a
  time, as now.
- **An arm is an engine commit**, passed to `Setup.engine` in place of
  `GITHUB_SHA`. The base's `shuyi` is built from a second checkout, and it
  makes that arm's game and MCP entry, as a user of that commit would have
  them. `main`'s xtask, task file and grader serve both arms.
- **Fail before spending:** both arms' games are made, and their MCP
  entries read, before the first agent starts. A base too old for a flag the
  runner passes (`new --engine-rev`, `mcp install --dry-run`) is refused
  there, naming it.
- **The plan reserves both runs of a pair or neither**, at `per_run_usd`
  each, and its summary says how many pairs were left out. Nick's numbers in
  `evals/budget.ron` stay.
- **The record** of such a run gains `comparison` (the workflow run's id),
  `pair` and `arm` (`base` or `head`). `with_lost` knows them.
  `summary.json` leaves these runs out, so the site's page is unchanged.
- **`cargo xtask eval-compare <results.json> <comparison>`**, run by the
  `record` job into its summary: for wall minutes, cargo minutes, agent
  minutes, turns, output tokens and cost, each pair's ratio, the geometric
  mean and its 95 % interval (Student's t on the logarithms), with
  "no difference shown" when the interval holds 1; and each arm's checks
  passed. A pair with a lost, withheld or timed-out run is listed and left
  out of the mean. Fewer than three pairs print ratios and no interval.
- **`evals/README.md`:** how to start one, what it costs, how to read it,
  and that a comparison holds for one task, model and CLI version.

**Out (do not do):**
- Comparing models, agents or engines: 3986, 2562 and 3432.
- A page for comparisons on the site, and a schedule.
- What cargo's minutes count: 4566 corrects them.
- Shorter tasks, which give more pairs for the same plan: 4569.
- `main` as the only thing CI may run with the token: that stays.

**Estimated size:** about 950 lines (code 420, tests 400, docs and workflow
130).

**Split:** past 1,000 lines, split off `eval-compare` (step 5) into a new
ticket. The records then hold all it needs.

## Implementation steps

1. Read the runs there are on `eval-results`. Note the spread of minutes and
   turns for any task with three or more; say it is unknown if there is
   none.
2. `plan.rs`: a comparison's matrix, one entry a pair with its order, and
   the whole-pair reservation.
3. `run.rs` and `run/process.rs`: `eval-run --base <checkout> --base-commit
   <sha> --order <base-first|main-first>` makes both arms, then runs them. Take the maker
   and the MCP command for each arm from its own checkout (`Tools::real`).
4. `record.rs`: the fields, `with_lost`, and `summary` leaving them out.
5. `compare.rs`: the numbers, with a small table of t values. No new
   dependency.
6. The workflow: the inputs through the environment, as `TASK` is; the
   ancestor check; the second checkout and its build.
7. The README.

## Acceptance criteria

- [ ] A plan for 4 pairs reserves 8 runs, alternates the order, and with
      room in the month for 5 runs makes 2 pairs and says so (tests).
- [ ] A base that isn't an ancestor of the head is refused (a test over a
      scratch repository).
- [ ] With fake tools, a pair runs both arms with their own engine commit in
      the given order, and each record names its arm (a test, Linux).
- [ ] Made-up pairs whose head is exactly half the base give a ratio of
      0.50; equal pairs give 1.00 and "no difference shown"; noisy ones give
      an interval worked out by hand (tests).
- [ ] A lost run takes its pair out of the mean, and the answer says so.
- [ ] `summary.json` is the same with and without comparison records (a
      test).
- [ ] A base whose maker fails stops the job before the agent's step.
- [ ] zizmor, `check-pins` and `check-workflows` pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `plan.rs`, `record.rs` and `compare.rs`, as above.
- Integration, Linux: a pair with the fakes of `eval/run`'s tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
