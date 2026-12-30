---
id: "4743"
title: "Two tests of verify's ship bar no longer share one scratch folder"
type: bug
milestone: After MVP
tier: 3
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4743 — Two tests of verify's ship bar no longer share one scratch folder

## Context

Found by 3387's session (2026-12-30), whose change touches none of this:
`cargo test -p shuyi-cli --lib` failed once with
`contract::verify::ship::tests::a_file_refused_in_play_fails_each_part_that_plays_to_it`,
`Os { code: 3, kind: NotFound }` at `fs::write` in `folder`
(`crates/cli/src/contract/verify/ship/tests.rs`).

`folder(name, …)` makes `shuyi-ship-<name>-<process id>` in the system's
temporary folder and removes it first. Two tests of that file pass the same
name, `"refused"` (the one above, and the one that calls
`folder("refused", PLAY)`). Run side by side in one process, one removes the
folder between the other's `create_dir_all` and its `write`.

## Nick input

None.

## Scope

**In:**
- `folder` makes a folder no other call gets, whatever its name:
  `tempfile::tempdir()`, or a counter beside the process id.
- The other test helpers of `crates/` that name a folder in
  `std::env::temp_dir()` by a name and the process id alone are looked over
  for two calls with one name, and changed the same way where they have them.

**Out (do not do):**
- Changing helpers whose names can't repeat.

## Implementation steps

1. Reproduce it: run the two tests in a loop with `--test-threads 2`.
2. Change `folder`, then look over the others (`temp_dir().join(format`).

## Acceptance criteria

- [ ] The two tests pass 200 times side by side.
- [ ] Two calls of `folder` with one name give two folders (a test).
- [ ] The completion notes list the helpers looked over.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: two folders of one name.

## Completion notes

*(Filled in by the session that completes the ticket.)*
