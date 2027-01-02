---
id: "4743"
title: "Two tests of verify's ship bar no longer share one scratch folder"
type: bug
milestone: After MVP
tier: 3
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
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

- [x] The two tests pass 200 times side by side.
- [x] Two calls of `folder` with one name give two folders (a test).
- [x] The completion notes list the helpers looked over.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: two folders of one name.

## Completion notes

Done on 2027-01-02. Only test code changed. Each of four scratch-folder
helpers now adds a per-call counter to its folder's name:

- `folder` (`crates/cli/src/contract/verify/ship/tests.rs`). Before the
  change, the two `refused` tests run side by side failed 175 of 200
  times; after it, 0 of 200. `cargo test -p shuyi-cli --lib
  contract::verify` also passed 20 runs in a row.
- `scratch` (`crates/cli/src/contract/attach/tests.rs`): one test asked
  for `refused` twice.
- `Tree::new` (`crates/xtask/src/siblings.rs`): two tests asked for
  `nested`.
- `empty_folder` (`crates/xtask/src/sound_parity/tests.rs`): two tests
  asked for `crashed`, and two for `no-output`.

Helpers looked over: every function under `crates/` that calls
`std::env::temp_dir()`, with its callers' names, followed through wrappers
and closures. Besides the four above, no two calls of one helper that
makes a folder pass one name. Helpers with a counter already (`ci_reuse`,
`ids/git_tests`, `known_bugs`, `changelog/bump`, `try_package`,
`recipient/ledger`, `wasm_opt`) need nothing. Two places build one path
twice but never make or remove it, so they stay: `shuyi-mcp-nowhere-<pid>`
(two tests of `mcp/server/tests.rs`) and the `repo` path of
`golden/tests.rs`.

4090 was the same bug; this change closes it too.

Docs: none, no item, format or rule a reader would look up changed.

Sound parity: none, only the scratch folders of the gate's tests changed.

Coordinated: no peers told (the conductor's instruction)

Follow-ups: none

Guard: `two_folders_of_one_name_are_two_folders` (verify's ship bar) and
the like beside the other three helpers. No check yet stops a new helper
from repeating a name; 4025 adds the one `Scratch` and the guard against
`temp_dir()` in tests, and now says its names are unique for each call.
