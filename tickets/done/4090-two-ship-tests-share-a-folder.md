---
id: "4090"
title: Two tests of verify --complete share a scratch folder and fail each other
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 4090 — Two tests of `verify --complete` share a scratch folder

## Context

Found by 2558 on 2026-12-30: `cargo test -p shuyi-cli --lib
contract::verify` fails about half its runs on Windows with
`a_file_refused_in_play_fails_each_part_that_plays_to_it` panicking at
`verify ran`. In `crates/cli/src/contract/verify/ship/tests.rs`, `folder`
names its folder by its argument and the process id. That test
(`complete("refused", …)`) and `complete_plays_every_scenario_and_no_guide`
(`folder("refused", …)`) both pass `refused`, so in one process one removes
the folder the other reads.

## Nick input

None.

## Scope

**In:** a folder of its own for each call of a test's scratch helper in this
file, so two tests can't name one folder; look for other helpers in
`crates/cli` that name a folder by a caller's word and the process id alone,
and fix them the same way.

**Out (do not do):** changing what the tests check.

## Implementation steps

1. Add to the helper's folder name something no two calls share (a counter,
   or the caller's test thread name).
2. Grep `crates/cli` for `std::process::id()` in test helpers and apply it.

## Acceptance criteria

- [x] Two calls of the helper with one name give two folders (a test).
- [x] `cargo test -p shuyi-cli --lib contract::verify` passes twenty runs in a row.

## Tests required

- Unit: the two-folders test above.

## Completion notes

A duplicate of 4743, which fixed it (2027-01-02): each call of `folder`
now gets a folder of its own, a test holds that, and `cargo test -p
shuyi-cli --lib contract::verify` passed 20 runs in a row. 4743's notes
list the other helpers looked over.

Follow-ups: none

Guard: `two_folders_of_one_name_are_two_folders`; for the class, see 4743's
`Guard:` line.
