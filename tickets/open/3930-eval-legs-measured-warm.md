---
id: "3930"
title: "The eval's legs are measured on main's warm caches, its longest at 16 minutes or less, and tools/ci-jobs.ron's eval row from them"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3923"]
nick_input: none
completed:
---

# 3930 — The eval's legs are measured on main's warm caches, its longest at 16 minutes or less, and tools/ci-jobs.ron's eval row from them

## Context

3924 split CI's `eval` job into three legs (`eval (<i>/3)`, `cargo
xtask eval-reference --all --shard <i>/3 --with-template`), each with
its own rust-cache key `eval-<i>`. The old single job took 31.2 minutes
cold on PR #860.

3924's PR (#871) could measure the legs only cold. Nothing had saved an
`eval-<i>` cache yet, and pull requests' caches are evicted before
`main`'s survive (3923). Its first run (CI run 48734384941) logged "No
cache found" in each leg, and the legs took:

| Leg | Task | Job, min |
| --- | --- | --- |
| `eval (1/3)` | box-pushing | 18.5 |
| `eval (2/3)` | snake | 13.7 |
| `eval (3/3)` | tic-tac-toe | 8.8 |

Box-pushing's reference took 9.3 min of leg 1, its template 3.0 min, and
building xtask and making the games 3.7 min. 3924 set a goal of 16
minutes or less for the longest leg, expected only with `main`'s caches.
This ticket measures the legs with those caches, and 3924's last
acceptance criterion moves here.

## Nick input

None.

## Scope

**In:**
- Once 3923 is done and a push run of `main` has saved `eval-1`,
  `eval-2` and `eval-3` caches (`gh api
  "repos/ibasho-corp/shuyi-engine/actions/caches?ref=refs/heads/main"`),
  measure each leg over at least three runs that restored them.
- `cargo xtask ci-jobs --measure` writes `tools/ci-jobs.ron`'s `eval`
  row (its longest leg) from those runs.
- If the longest leg is over 16 minutes warm, deal the tasks over four
  legs (`shard: [1, 2, 3, 4]`, `--shard <i>/4`, the job's name `eval
  (<i>/4)`), and measure again.

**Out (do not do):**
- The caches' policy: 3923.
- When `eval` runs: 3553.
- What the eval grades.

**Estimated size:** about 30 lines (the ledger's row, the notes, and
the matrix if a fourth leg is needed).

## Implementation steps

1. Check `main`'s caches for the three `eval-<i>` keys.
2. Measure at least three runs, and write each leg's time in the
   completion notes, beside 3924's cold ones above.
3. Write `tools/ci-jobs.ron`'s `eval` row with `cargo xtask ci-jobs
   --measure`.
4. Over 16 minutes: the fourth leg, and measure again.

## Acceptance criteria

- [ ] Each leg's warm time over at least three runs is in the notes, and
      the longest is 16 minutes or less.
- [ ] `tools/ci-jobs.ron`'s `eval` row is the measured longest leg.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- CI: the measured runs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
