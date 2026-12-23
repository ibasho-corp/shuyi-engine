---
id: "4716"
title: "net, sound, guard, xtask and the front door link one integration-test program each, if a trial on net shows it pays"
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

# 4716 — One integration-test program per crate, if a trial on net shows it pays

## Context

Cargo makes a program of each file directly under a crate's `tests/`, and
compiles and links each with the crate and all it depends on. ADR-0206 counted
99 test programs in the workspace. `shuyi-ui`, `-platform`, `-assets`, `-cli`
and `-server` keep theirs as modules of one, `tests/it/main.rs` ("One test
program; each file is a module"), and leave apart only what must be alone.
Five crates never followed (counted 2026-12-22):

| Crate | Programs | Files |
| --- | --: | --- |
| `shuyi-net` | 7 | director, faults, fuzz, links, lockstep, net_channel, rooms |
| `shuyi-sound` | 5 | adapters, coded, mix_alloc, mix_golden, mix_queue |
| `shuyi-guard` | 4 | forms, hook, pre_push, rules |
| `xtask` | 4 | cli, install_rust, post_checkout, sha256 |
| `shuyi` | 3 | action_set, net, no_controller |

23 programs could be five to seven, so 16 to 18 fewer links in each full test
build. Separate programs also can't share code: `net`'s `rooms.rs` and
`director.rs` each write a server loop and a `Player`, `guard` compiles
`common/mod.rs` twice, `xtask` `test_exe.rs` twice. nextest gives each test a
process of its own anyway.

**The seconds are not known**, and there are costs:

- editing one test file then compiles all of the crate's;
- `net` and `sound` run on wasm32, where a failing test ends its program and
  hides the ones after it (`ci.yml`'s `determinism` comment);
- many open tickets name these files by path.

lld made each link 2 to 4 times faster (3980), so the gain may be small. That
is why the ticket starts with one crate and a number.

## Nick input

None.

## Scope

**In:** the trial on `shuyi-net`; then, if it pays, the other four.

**Out (do not do):**
- `shuyi-core` (its golden tables run on wasm32 alone in their program, and
  `lean_try` counts heap calls), `shuyi-app` (its crash hook and log sink are
  the whole process's), `shuyi-script`.
- The programs `ui`, `assets` and `server` keep apart.
- Changing or dropping a test. xtask's own CLI cases are 4030's.
- Forcing `rooms.rs` and `director.rs` into one generic `Player`: share only
  what is the same today (about 50 to 80 lines).

## Implementation steps

1. **The trial.** On `shuyi-net`, measure `cargo test -p shuyi-net --no-run`
   after touching its `src/lib.rs`, and after touching `tests/rooms.rs`, five
   times each, on Nick's PC with nothing else running and once in a CI job.
   Add up the sizes of its test programs in `target/debug/deps`.
2. Move its files to `tests/it/` with `git mv`, a `main.rs` of `mod` lines,
   whole-file `#![cfg(…)]` lines onto the `mod`s. Measure again.
3. **Decide.** Go on if the build after a change of `src/lib.rs` is at least
   20 % shorter. If it isn't, put the files back, write the numbers here,
   close the ticket as not worth it, and do no other crate.
4. The other four, each in one commit:
   - `sound`: `adapters` and `coded` are `[[test]]` entries with
     `required-features` in its `Cargo.toml`. Those become `#[cfg(feature =
     …)]` on the `mod` lines and the entries go. Compare the test lists with
     the features on: a mistake here stops tests without a word. `mix_alloc`
     and `mix_queue` count heap calls or need two cores: keep each apart unless
     shown safe, and say so in its first line.
   - `guard` and `xtask`: `common` and `test_exe` become one module each.
   - `shuyi`: `net.rs` needs its features; the other two share the box
     pusher's files.
5. Fix what names the old paths or test names: `rg
   'crates/(net|sound|guard|xtask|shuyi)/tests/' docs .claude skills tickets/open
   .github`, the `fuzz-regressions` README files' `--test fuzz`,
   `.config/nextest.toml`, `tools/flaky.ron`. An open ticket gets its path
   changed and nothing else.
6. A guard: `cargo xtask` (beside `check-paths`) lists the crates whose
   `tests/` has more than one file at the top with no first-line reason
   (`//! Its own program: …`), and fails on one. Give the programs kept
   apart in every crate that line.

## Acceptance criteria

- [ ] The trial's numbers are in the notes: seconds before and after for both
      edits, and megabytes in `deps`.
- [ ] If the trial failed: nothing else changed, and the notes say so. The
      boxes below are then dropped.
- [ ] `cargo test -p <crate> --all-features -- --list` names the same tests
      before and after but for the module's prefix, for each crate, and also
      on wasm32 for `net` and `sound`.
- [ ] `cargo test` (threads of one process) and `cargo nextest run` both pass
      for each crate.
- [ ] Guard: a second file put into `crates/net/tests/` without its reason
      fails the check.
- [ ] No path in the docs, skills or open tickets names a file that moved.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The moved tests, unchanged in what they assert.
- Unit: the check on a crate with one program, with two, and with a second
  that says why.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
