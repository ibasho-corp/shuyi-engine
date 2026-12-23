---
id: "4283"
title: "`cargo xtask fix key` gives a CI log the same key as the same failure seen locally"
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

# 4283 — `fix key` gives a CI log the local failure's key

## Context

From the audit of 2026-12-22. A failure many sessions see has one owner
because every session computes the same key for it (`cargo xtask fix`, ticket
3755, done; `crates/xtask/src/fix.rs`). The `run-gates` skill documents
`fix key <gate> --from <file>`, and 3755's notes say a GitHub job's log keys
as a local run's. That holds only for an uncoloured `cargo` log. Read from
the code, not run on a real log:

- **Colours.** CI sets `CARGO_TERM_COLOR: always`
  (`.github/workflows/ci.yml:33`), and `fix.rs` strips none. A coloured
  `error` has escape codes before its colon, so `starts_with("error:")`
  (`fix.rs:205`) misses every rustc and Clippy error.
- **nextest.** CI's `test` and `xtask-tests` jobs run nextest (`ci.yml:225`
  and `:2199`), which prints `FAIL [ 0.123s] shuyi-core::it rules::fails`.
  `failed_tests` (`fix.rs:168`) reads only `test a::b ... FAILED`. nextest
  may repeat that line in the test's captured output: step 1 finds out.
- **The summary line.** `SUMMARIES` (`fix.rs:181`) has cargo's `error: test
  failed` and not nextest's `error: test run failed`. With the colours
  stripped alone, every nextest failure would share the key of that line.
- **The fallback.** With no test and no diagnostic found, `keys` hashes the
  whole log (`fix.rs:95-102`), commit ids and test counts included. No other
  session ever computes that key.
- **Paths.** `Places::of(root)` knows the local checkout and not the
  runner's (`/home/runner/work/…`), which matters when a log is read on
  another machine.

`crates/xtask/src/flaky.rs:362-518` already reads these logs, with tests:
timestamps, colours, both runners, doctests and every nextest status.
`fix.rs` holds a second, weaker reader.

What it costs: a session that claims from a CI log takes a key nobody else
has, so two sessions fix one break. No case was counted.

**Either order with 4252:** if 4252 is done, use its reading of a failed
step's lines, moved into the shared module; if not, write it here, and 4252
reads the failed step's lines from that module.

## Nick input

None.

## Scope

**In:**
- **One reader of CI's logs**, `crates/xtask/src/ci_log.rs`, in both builds
  of xtask: `strip_ansi`, `is_timestamp`, `failed_tests` and what they use,
  moved from `flaky.rs`, and `failed_step`: the lines from the last
  `##[group]Run` before the job's `##[error]` to that line. `flaky.rs` and
  `fix.rs` use it.
- **`fix::keys`:** cuts a GitHub log to its failed step; strips the colours;
  takes the failed tests from the shared reader, each name through
  `normalise` as today (a doctest's `(line 12)` stays out of the key), its
  ` - should panic` ending dropped, as cargo writes it and nextest doesn't.
- `error: test run failed` joins `SUMMARIES`.
- **The hosted runners' checkouts** (Linux, macOS and Windows) join the roots
  `Places` takes out, for a log read elsewhere.
- **Local keys stay as they are**, but for a `should panic` test's, so claims
  on `origin` keep their meaning.

**Out (do not do):**
- The issue a red `main` opens, which will read these keys: 3580.
- Re-running a job that failed on the network: 4252.
- How a claim is stored and renewed: 4717.

## Implementation steps

1. Take the raw logs of four failed CI jobs (`gh api
   repos/{owner}/{repo}/actions/jobs/<id>/logs`): a nextest failure, a Clippy
   error, a doctest and an xtask check. Run `fix key` on each today, and
   write the keys in the notes beside the key of the same failure made
   locally. Drop from the Scope what turns out right already.
2. Cut each log to a fixture under `crates/xtask/tests/fixtures/fix/`: the
   failed step, with no name or address in it.
3. Move the reader, with its tests, and point `flaky.rs` at it.
4. `fix.rs`: `keys` as the Scope says; delete its `failed_tests`.
5. `reference/shared-failures.md`: how to get a job's log and its key.

## Acceptance criteria

- [ ] One test per fixture: the CI log and the local output of the same
      failure give equal keys (nextest against `cargo test`, a coloured
      Clippy error against a plain one, a doctest, an xtask check).
- [ ] Two nextest logs with different failed tests share no key.
- [ ] The key of one known local failure is byte for byte what it was (a
      constant in the test).
- [ ] A log that fails before any test (an install step) gives a key made of
      its failed step, the same for two runs of it.
- [ ] `flaky`'s tests pass, and `fix.rs` has no reader of test names of its
      own. The completion notes' `Guard:` line names the fixtures' test.
- [ ] xtask's tests pass with and without `--no-default-features`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`fix/tests.rs`): the pairs above, over the fixtures.
- Unit (`ci_log.rs`): the moved tests; `failed_step` on a log with two steps,
  one that recovered and one that failed, and on a log with no group.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
