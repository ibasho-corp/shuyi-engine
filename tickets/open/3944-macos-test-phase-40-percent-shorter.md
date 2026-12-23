---
id: "3944"
title: "The slowest tests stop waiting and repeating themselves, and test as much as before"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3944 — The slowest tests stop waiting and repeating themselves, and test as much as before

## Context

3932 made the tests that build hello-grid's tools reuse the workspace's
test build, and left this ticket the rest: CI's test phase shortens only
if the tests do less work. macOS' three cores are full.

The slow tests, by nextest's times on `main`'s run 51199492650
(2026-12-22), in seconds. Why each is slow is read from its code; the
goals are estimates, for the slowest leg:

| Test | Linux | macOS | Windows | Why | Goal |
| --- | --- | --- | --- | --- | --- |
| `trails::it` `props::a_record_replays_through_offline…` | 60.7 | 75.1 | 36.3 | replays each record twice, hashing the whole state at every step | 25 |
| `shuyi-cli` `export::tests::editions::a_playdate_editions_pack…` | 40.7 | 51.7 | 46.4 | compiles `shuyi-assets` in a temp folder, always cold in CI | 10 |
| `shuyi-sound::mix_queue` `every_frame_a_worker_writes…` | 0.1 | 31.8 | 43.6 | two threads hand over a 64-frame ring by `yield_now`, on full cores | 10 |
| `shuyi-sound::mix_queue` `every_command_arrives…` | 3.2 | 37.1 | 0.9 | the same | 10 |
| `shuyi-cli` `git_hooks::tests::every_writer_of_the_hooks_path…` | 6.8 | 13.8 | 56.4 | runs all of `doctor::checks` for each case, and reads one row | 20 |
| `trails::server` `a_player_follows_300_steps…` | 20.1 | 23.1 | 23.6 | 300 steps of the clock at 15 a second | 7 |
| `shuyi-server::it` `play::two_players_share_a_room…` | 22.0 | 22.0 | 22.2 | the same, and a 2 s wait at the stop | 12 |
| `shuyi-cli::it` `binary::docs_answers_the_acceptance_queries` | 10.7 | 10.4 | 8.3 | ten processes, each building the search index | 4 |
| `shuyi-cli` `test_port_tests::a_connect_to_it_is_refused_soon` | 0.0 | 0.0 | 6.1 | three connects in turn, two seconds each on Windows | 3 |

On macOS the nine sum to 265 seconds, and at their goals to about 92. The
173 seconds between them are 58 over three cores, so the phase shortens by
about a minute at best.

The ticket's first table (PR #888, 2026-12-12) counted xtask's tests,
which 4236 moved to a job of their own, and its goal, macOS' phase 40%
under 443 seconds, counted them too. macOS now runs on pushes to `main`
and on some pull requests only (4202).

**Either order with 4251:** if 4251 is done, its rebuild is out of the phases already; if not, leave the time of `builds.rs`' test (306 to 491 seconds) out of every comparison. The goals above are per test and hold either way.

Amended 2026-12-22 (audit): the slow tests are named with their causes and
goals from today's logs, xtask's modules leave, the goal is per test, and
the schemas built once and the repeated `doctor` runs joined the scope.

## Nick input

None.

## Scope

**In:** each test of the table, with no case and no assertion lost.
- **The trails replay.** Step an `Offline` directly while the record is
  made, keeping its hash every 60 steps and at the end. Then call `replay`
  once and compare at those steps: the record equals the play, which is
  more than a replay equal to itself.

  If it is still over its goal, time the hashing apart from the bots
  first. Then try these in turn, and keep only what pays:
  1. `[profile.dev.package.shuyi-core] opt-level = 1` in the root
     `Cargo.toml`: the hasher's methods aren't generic, so they are
     compiled there. Every crate waits for `shuyi-core`, so keep it only
     if a clean test build grows by less than the tests save.
  2. `Offline`'s `arena` out of its hash (`#[serde(skip)]`). It never
     changes during a game and is 20.7 of about 32 KB a hash on the
     64 × 36 arena (2,304 cells at 9 bytes, beside 2,304 at 5 or more),
     and the record's `made` stamp already covers the arena's file. The
     example's golden values change then; no engine API does.
- **The Playdate edition.** The stand-in's tool program (`TOOLS` in
  `editions.rs`) depends on no engine crate, so nothing of `shuyi-assets`
  is compiled. The simplest form: the test writes each content folder's
  pack into it with the existing `pack_of` (`editions.rs:124`), and the
  stand-in's `bake` copies that embedded file to `--out`. The test still
  proves that the bake comes from the edition's folder. `tool_game`'s
  fixed target folder, `shuyi-editions-tool-game-target` under the
  temporary folder (`editions.rs:672`), and its `.cargo/config.toml` go
  too: the stand-in builds in its own scratch root. Every checkout shares
  that folder today, so two test runs at once share one built `tools`
  program, and `cargo run` (`contract/bake.rs:393`) frees its lock before
  it starts it: one run could start the other's program (read in the
  code, never seen). Nothing trims the folder either (the audit found 22
  builds of `shuyi-assets` in it on Nick's PC).
- **`mix_queue`.** An override in `.config/nextest.toml` for
  `binary_id(shuyi-sound::mix_queue)` with `threads-required = 2`. It
  reserves two test slots, not two cores, so measure it. The counts stay.
- **The hooks' writers.** `In::output` in `git_hooks/tests.rs` answers
  `None` for every program but `git`: doctor's `git-hooks` row asks only
  `git`. And `setup-linux.sh` runs a second time only `if sets`
  (`git_hooks/tests.rs:243-247`): where the first run sets nothing, line
  217 already asserts that it changed nothing. On Windows that is 8 of the
  9 cases, so 18 script runs become 10 (counted by the audit).
- **The schemas and the MCP tool list are built once, not once a use**
  (read from the code, not timed). `contract::schemas()`
  (`crates/cli/src/contract.rs:590`) builds all 70 schema files on each
  call, and `mcp::tools_in` (`crates/cli/src/mcp.rs:1625`) builds 33 tools
  from them. Four tests repeat that, about 170 sets in all:
  `mcp/resources/tests.rs:205` reads each schema resource and each read
  builds all 70 (`mcp/resources.rs:164`); the `hint` closure in
  `mcp/tests.rs:285` calls `tools()` about 36 times; the loop at
  `mcp/tests.rs:408` calls it for each of 33 tools; `contract/tests.rs:215`
  calls `schemas()` for each of 26 ops. Take the calls out of the closure
  and the two loops. Keep the schema files in a private `LazyLock` that
  `schemas()` clones, that `resources::text` and `resources::list` read by
  name, and that the tool list is made from. `Server::new`, then
  `listing_groups` (`mcp/server.rs:561`, `:586`) and `rooted` (`:897`),
  then clone it instead of building it again. `skill_of`
  (`mcp/resources.rs:95`) reads one file through a whole skill pack: borrow
  from a private shared `Pack`, and keep the public `Pack::embedded()` as
  it is. Measure the four tests before and after. CI runs one process a
  test (nextest), so a static shares nothing between tests there: the gain
  is these four and the tests with several servers. Only the embedded
  copies may be static, since 3414 reads them from disk in debug builds.
- **The real `doctor`, once.** The suite runs it six times:
  `examples/hello-grid/tests/it/contract.rs` once, the test of
  `crates/cli/src/contract/cli.rs` once, the dispatch test twice, and
  `crates/cli/tests/it/binary.rs:472` and `:483`. Time each probe on a cold
  Windows runner first: the four tests holding these runs took 48.6, 26.6,
  21.5 and 11.1 s there in one logged run, nobody has found which program
  is slow, and the middle two run other operations too. Then keep the
  binary's `doctor --json` as the one real run and give the others a
  scripted probe (hello-grid's `doctor` test doesn't use the game). What
  only a real run asserts moves to that one: that Rust is found
  (`doctor_finds_the_rust_this_test_was_built_with`), and the text's
  first line (`:483`), unless a unit test holds it. Expect roughly 10 to
  25 s of summed Windows time (an estimate), and little on macOS, which is
  this ticket's target.
- **The two rooms.**
  - `shuyi-server`: `follow` takes any `RoomGame`, and the 300-step test
    plays `Dots`' rules at 30 steps a second, through a wrapper in
    `tests/it/common.rs` as `Loud` is one. Not faster at first: a client
    resyncs when it is 60 steps behind (`FAR_BEHIND`), 2 seconds at 30,
    and the test asserts no resync.
  - That test drops both clients before `server.stop()`, so the server
    doesn't wait out its flush.
  - `common::ends` reads on after `Close` to the link's end, so the
    client's own close is sent. The server then doesn't wait 2 seconds in
    `the_log_names_no_address`, `a_stop_sends_every_player_closing` and
    `a_text_message_cuts_its_player`.
  - trails: 60 steps instead of 300, at the room's own 15 a second. They
    carry about four hashes: ask for at least 3 seen and 1 checked. The
    long follow over a socket stays in `shuyi-server`'s test, and
    `tests/room.rs` plays ten whole rounds.
- **`docs`.** Three processes stay: `play a sound --json`, `"" --json`
  (exit 2, `SH0001`) and `play a sound` for people. The unit tests in
  `crates/cli/src/contract/docs/tests.rs` hold the other queries on one
  shared index. One is weaker there: make `a_problem_code_finds_its_page`
  ask that the page is the **first** hit, as this test does.
- **The refused port.** Its three connects run on three threads, each with
  its own time.
- **Two whose cause nobody found:** `shuyi-cli::it`
  `mcp::an_agent_starts_hello_grid…` (31.7 seconds on Linux, where the
  tools were built just before it) and hello-grid's
  `doctor_finds_the_rust_this_test_was_built_with` (48.6 on Windows, 0.5
  on Linux). Print the seconds of each of their calls once. A call that is
  slow for a user too gets a ticket of its own.

**Out (do not do):**
- Bigger runners, moving tests to another job.
- The notices' Cargo calls in the other export tests, the MCP child's and
  the preview's waits, and the toy's loads (4711 does them).
- The second build of the workspace, and the MCP test's build on Windows:
  4251.
- `shuyi-net`'s director churn: 2646 changes that test.
- The opt-levels a game gets: 3384.
- The compile's cache (3923).
- Dropping a case to save time, or a check that no other test holds.

**Estimated size:** about 550 lines (code 80, tests 400, configuration
20, docs 50), estimated from the steps.

## Implementation steps

1. Read the nine tests' times from the newest three CI logs of each leg,
   beside the table.
2. The small ones: the hooks' writers, the refused port, `docs`, `ends`
   and the stop, `mix_queue`'s override.
3. The two rooms. Run the 300-step test 50 times with the machine busy;
   no resync.
4. The Playdate edition.
5. The schemas and the tool list built once, the four tests timed before
   and after.
6. The `doctor` runs: time the probes on a cold Windows runner, then
   script all but one.
7. The trails replay, one change at a time, each timed.
8. The two unexplained ones, then three CI runs, measured.

## Acceptance criteria

- [ ] On three CI runs, each test of the table is at or under its goal on
      every leg it ran on, or the notes say what it still spends its time
      on.
- [ ] The notes list each removed process, step or replay with the test
      that still holds what it checked.
- [ ] The notes give each leg's nextest `Summary` seconds before and
      after.
- [ ] The notes give the calls' seconds of the two unexplained tests, and
      name the ticket of each slow call.
- [ ] Reading every schema resource builds each schema once: a test
      compares the shared files' addresses over two reads, and the four
      tests' times before and after are in the notes.
- [ ] One test runs the real `doctor`, and the notes give each probe's
      time on a cold Windows runner.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The changed tests still reach each case they reached (coverage of the
  modules changed is not lower).
- CI: three runs, measured. The macOS leg's come from pushes to `main` or
  from pull requests that run it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
