---
id: "4711"
title: "Five groups of tests stop waiting for, starting and building what they don't check"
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

# 4711 — Five groups of tests stop waiting for, starting and building what they don't check

## Context

CI's test legs run on three or four cores that are full, so a phase gets
shorter only when the tests do less. 3944 takes the nine slowest tests. The
audit of 2026-12-22 found five groups that are no single slowest test but
spend their time on something they never check. The counts are read from the
code; no time here was measured.

- **Export packages ask Cargo for the notices.** `desktop::pack`
  (`crates/cli/src/export/desktop.rs:348`) always writes `NOTICES.txt`
  through `ExportCx::native_notices`, which starts `cargo tree` and `cargo
  metadata` on the engine's workspace (`notices.rs:332`). The tests pack a
  stand-in program 26 times (18 in `export/disclosure/tests.rs`, 6 in
  `export/tests.rs`, 2 in `export/tests/identity.rs`): 52 Cargo processes.
  One test reads what the notices say. The rest check canaries, packs, files
  beside the program and the launcher. nextest gives each test its own
  process, so a cache in a `static` would not help.
- **The MCP child tests sleep out waits.** `!appears(&file, n)`
  (`crates/cli/src/mcp/child/tests.rs:228`) always takes its whole `n`
  seconds when the code is right: 6 s on every system in
  `a_dropped_program_ends_what_cargo_run_started`, and 2 s six times on Unix
  (`:305`, `:345`, `:363`, `:478` twice, `:544`).
  `a_host_that_stops_is_said_at_once…` waits out the real 10 s `STOPPING`.
- **The preview server's deadline test** waits its 2 s deadline out twice
  (`crates/cli/src/preview/server/tests.rs:197`). 3542 raised it from 200 ms
  because the first frame shares it. Its neighbour
  `the_reapers_thread_ends_an_idle_session_by_itself` (`tests/limits.rs:369`)
  asserts one open session after a start with a 100 ms idle limit: a stall of
  100 ms there would fail it. That is read from the code, never seen.
- **The toy game is loaded for nothing.** `toy::Toy::new` parses `toy/en.ron`,
  a language pack, a `.dlg` scene and the sample keymap
  (`crates/ui/src/toy.rs:755`), in unoptimized code.
  - `toy::grid::Kit::new` (`toy/grid.rs:229`) does that for a palette, an
    image table and two lights. Eight property tests call it in their body,
    256 cases each: 2,048 loads.
  - `view` in `screens/key_bindings/glyph/tests.rs:46` calls `ctx()` for each
    of its 18 rows, in about 66 views: about 1,190 loads.
- **`tutorial-steps` is tested on the book.** Five tests of
  `crates/xtask/src/tutorial_steps/tests.rs` copy all of `site/tutorial`
  (about 310 files each) and start about 104 git processes. They lean on its
  text: `a_line_changed_in_the_first_step…` needs a line that stands once in
  every step's `main.rs`, and else fails with an `unwrap` on `None`. So an
  edit of the book can fail xtask's tests. CI's `cargo xtask tutorial-steps
  --check` already holds the real folders.

## Nick input

None.

## Scope

**In:** the five groups, with no case and no assertion lost but the ones
named below.

**Out (do not do):**
- The nine tests of 3944's table, the Playdate edition and the hooks'
  writers among them (3944 does them).
- A cache of the parsed toy in a `static`: under nextest it helps almost no
  test. Only if step 7's times ask for it, in a ticket of its own.
- The debug builds in the test
  `hello_grids_exports_pass_though_the_engines_tests_turn_its_link_on`: each
  checks something the release build doesn't.
- The removal of the tests' folders (4025, 4087).

## Implementation steps

1. Measure first: nextest's times of these tests on the newest CI run of each
   leg, in a table in the notes. Leave out a group that sums to under 2 s on
   every leg, unless it is the book's (that one is for independence).
2. **Export.** Split `desktop::pack` into itself and a `pub(crate)` function
   that takes the notices' writer as a parameter; `pack` passes
   `native_notices`. A test helper passes one that writes `NOTICES.txt` from
   one fixed `Work`. Keep the real notices in
   `the_windows_package_is_a_zip_of_the_program_the_notices_and_the_players_note`
   and in `the_linux_package_is_a_tar_gz…`.
3. **The MCP child.**
   - After a passed `!survives(&pid, …)`, `!appears(&file, 2)` becomes
     `!file.exists()`. The check stays: a child that ended by itself has
     written the file by then, which is how a broken `kill_group` shows.
   - The cargo test starts its program with `Program::start(…)`, takes
     `program.copied` out, drops the program and expects that channel to say
     within 10 s that stderr closed. cargo and what it ran both hold that
     pipe. The stand-in sleeps 60 s, so a survivor can't pass.
   - `Program` gets a `grace: Duration` field, `STOPPING` by default. The
     host test sets 5 s: more than the `SAID` + 2 s it asserts, so waiting
     the grace out inline still fails.
4. **The preview.** Start under a 60 s deadline, then set
   `server.limits.deadline` to 50 ms before the press, as `limits.rs:267`
   changes `memory`. `stalled(false)` has 50 ms from its start. In the reaper
   test drop `assert_eq!(open(&server), 1)`: `start` already asserts a 200
   and a session's id.
5. **The toy.** One function each for the toy's image table and its day
   palette, used by `Toy::with_debug_info` and by `Kit::new`, which then
   loads no `Toy`. `glyph/tests.rs`'s `view` takes `&Ctx`, and `slot_x` is
   `SLOTS_X + i * SLOT_PITCH`, which `every_chord_name_fits_a_slot` compares
   with `Layout`'s own answer.
6. **The tutorial.** `steps`, `make`, `check`, `read_locks`, `lock_of`,
   `first_difference` and `keep_locks` take the lock groups as a parameter,
   today's `LOCK_GROUPS` for the command. The tests build four steps of three
   short files, the three patches written in the test as text.
   `every_step_takes_one_lock_and_every_lock_is_kept` stays on the book.
7. Measure again.

## Acceptance criteria

- [ ] The notes have each group's seconds on each leg, before and after.
- [ ] No test but the two named starts Cargo from `desktop::pack` (a counter
      or a panicking writer in the helper shows it while working).
- [ ] With `kill_group` made to do nothing, each of the Unix tests of step 3
      fails, and with `Program::drop`'s `child.end()` removed the cargo test
      fails on every system (the first line of each failure in the notes).
- [ ] The deadline test takes under 0.5 s, and fails when `Worker::call`
      stops ending a late worker. The reaper test passes with a 200 ms sleep
      put after `start`.
- [ ] A test: `Kit::new()`'s palette, images and lights equal those of
      `Toy::new()`.
- [ ] `rg 'copy_of_the_steps' crates/xtask/src` finds nothing, and no test of
      `tutorial_steps` but the lock one reads `site/`.
- [ ] Guard: `Kit`'s equality test, and the notes' command that lists what is
      left of `appears(` with a `!` before it: none.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The changed tests, with their assertions as they are but where a step says
  otherwise.
- Unit: `Kit` beside `Toy`.
- By hand, once, the broken copies of the third and fourth criteria.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
